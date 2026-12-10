//! In-memory [`TaskRepo`] implementation for tests.

use std::collections::HashMap;

use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::domain::{NewTask, Task, TaskFilter, TaskPatch, TaskRepo, TaskRepoError};

/// A task repository backed by a `HashMap` guarded by a Tokio `RwLock`.
#[derive(Debug, Default)]
pub struct MemoryTaskRepo {
    tasks: RwLock<HashMap<Uuid, Task>>,
}

impl MemoryTaskRepo {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl TaskRepo for MemoryTaskRepo {
    async fn list(
        &self,
        user_id: &str,
        filter: TaskFilter,
        cursor: Option<Uuid>,
        limit: u32,
    ) -> Result<Vec<Task>, TaskRepoError> {
        let tasks = self.tasks.read().await;

        let mut tasks: Vec<Task> = tasks
            .values()
            .filter(|task| task.user_id == user_id)
            .filter(|task| filter.status.is_none_or(|status| task.status == status))
            .filter(|task| cursor.is_none_or(|cursor| task.id > cursor))
            .cloned()
            .collect();

        // UUIDv7 is time-sortable, so id order gives stable insertion-order
        // pagination and does not depend on HashMap iteration order.
        tasks.sort_by_key(|task| task.id);
        tasks.truncate(limit as usize);

        Ok(tasks)
    }

    async fn get(&self, user_id: &str, id: Uuid) -> Result<Option<Task>, TaskRepoError> {
        let tasks = self.tasks.read().await;

        Ok(tasks
            .get(&id)
            .filter(|task| task.user_id == user_id)
            .cloned())
    }

    async fn create(&self, user_id: &str, new_task: NewTask) -> Result<Task, TaskRepoError> {
        let task = Task::from_new(user_id, new_task);
        let mut tasks = self.tasks.write().await;

        if tasks.contains_key(&task.id) {
            return Err(TaskRepoError::Conflict(format!(
                "task id {} already exists",
                task.id
            )));
        }

        tasks.insert(task.id, task.clone());
        Ok(task)
    }

    async fn update(
        &self,
        user_id: &str,
        id: Uuid,
        patch: TaskPatch,
    ) -> Result<Task, TaskRepoError> {
        let mut tasks = self.tasks.write().await;
        let task = tasks.get_mut(&id).ok_or(TaskRepoError::NotFound)?;

        if task.user_id != user_id {
            return Err(TaskRepoError::NotFound);
        }

        let has_changes = !patch.is_empty();

        if let Some(title) = patch.title {
            task.title = title;
        }
        if let Some(notes) = patch.notes {
            task.notes = notes;
        }
        if let Some(status) = patch.status {
            task.status = status;
        }
        if let Some(due_at) = patch.due_at {
            task.due_at = due_at;
        }

        if has_changes {
            task.updated_at = next_updated_at(task.updated_at);
        }

        Ok(task.clone())
    }

    async fn delete(&self, user_id: &str, id: Uuid) -> Result<(), TaskRepoError> {
        let mut tasks = self.tasks.write().await;
        let owned = tasks.get(&id).is_some_and(|task| task.user_id == user_id);

        if !owned {
            return Err(TaskRepoError::NotFound);
        }

        tasks.remove(&id);
        Ok(())
    }
}

/// Returns a timestamp strictly later than `previous`, even when the system
/// clock has coarse resolution.
fn next_updated_at(previous: DateTime<Utc>) -> DateTime<Utc> {
    let now = Utc::now();

    if now > previous {
        now
    } else {
        previous + TimeDelta::microseconds(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::TaskStatus;
    use chrono::TimeZone;

    fn new_task(title: &str) -> NewTask {
        NewTask::new(title)
    }

    fn new_task_with_status(title: &str, status: TaskStatus) -> NewTask {
        NewTask {
            title: title.into(),
            notes: None,
            status,
            due_at: None,
        }
    }

    fn due_at() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 12, 17, 0, 0).unwrap()
    }

    #[tokio::test]
    async fn create_and_get_round_trip() {
        let repo = MemoryTaskRepo::new();
        let task = repo
            .create(
                "local",
                NewTask {
                    title: "Write tests".into(),
                    notes: Some("cover the happy path".into()),
                    status: TaskStatus::Open,
                    due_at: Some(due_at()),
                },
            )
            .await
            .unwrap();

        assert_eq!(task.id.get_version_num(), 7);
        assert_eq!(task.user_id, "local");
        assert_eq!(task.title, "Write tests");
        assert_eq!(task.notes.as_deref(), Some("cover the happy path"));
        assert_eq!(task.status, TaskStatus::Open);
        assert_eq!(task.due_at, Some(due_at()));
        assert_eq!(task.created_at, task.updated_at);

        assert_eq!(
            repo.get("local", task.id).await.unwrap(),
            Some(task.clone())
        );
        assert_eq!(repo.get("someone-else", task.id).await.unwrap(), None);
    }

    #[tokio::test]
    async fn list_filters_by_owner_and_status_in_id_order() {
        let repo = MemoryTaskRepo::new();
        let open = repo
            .create(
                "local",
                new_task_with_status("open local", TaskStatus::Open),
            )
            .await
            .unwrap();
        let done = repo
            .create(
                "local",
                new_task_with_status("done local", TaskStatus::Done),
            )
            .await
            .unwrap();
        let other = repo
            .create(
                "someone-else",
                new_task_with_status("open other", TaskStatus::Open),
            )
            .await
            .unwrap();

        let open_only = repo
            .list(
                "local",
                TaskFilter {
                    status: Some(TaskStatus::Open),
                },
                None,
                10,
            )
            .await
            .unwrap();
        assert_eq!(open_only, vec![open.clone()]);

        let all_local = repo
            .list("local", TaskFilter::default(), None, 10)
            .await
            .unwrap();
        let mut expected = vec![open.id, done.id];
        expected.sort();
        assert_eq!(
            all_local.iter().map(|task| task.id).collect::<Vec<_>>(),
            expected
        );
        assert!(!all_local.iter().any(|task| task.id == other.id));
    }

    #[tokio::test]
    async fn list_applies_limit_and_cursor() {
        let repo = MemoryTaskRepo::new();
        let tasks = [
            repo.create("local", new_task("first")).await.unwrap(),
            repo.create("local", new_task("second")).await.unwrap(),
            repo.create("local", new_task("third")).await.unwrap(),
        ];

        let mut ids: Vec<Uuid> = tasks.iter().map(|task| task.id).collect();
        ids.sort();

        let first_page = repo
            .list("local", TaskFilter::default(), None, 1)
            .await
            .unwrap();
        assert_eq!(first_page.len(), 1);
        assert_eq!(first_page[0].id, ids[0]);

        let second_page = repo
            .list("local", TaskFilter::default(), Some(ids[0]), 10)
            .await
            .unwrap();
        assert_eq!(
            second_page.iter().map(|task| task.id).collect::<Vec<_>>(),
            vec![ids[1], ids[2]]
        );

        assert!(
            repo.list("local", TaskFilter::default(), None, 0)
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn update_patches_fields_and_preserves_omitted_fields() {
        let repo = MemoryTaskRepo::new();
        let task = repo
            .create(
                "local",
                NewTask {
                    title: "old title".into(),
                    notes: Some("keep these notes".into()),
                    status: TaskStatus::Open,
                    due_at: Some(due_at()),
                },
            )
            .await
            .unwrap();

        let updated = repo
            .update(
                "local",
                task.id,
                TaskPatch {
                    title: Some("new title".into()),
                    status: Some(TaskStatus::Done),
                    ..TaskPatch::default()
                },
            )
            .await
            .unwrap();

        assert_eq!(updated.title, "new title");
        assert_eq!(updated.status, TaskStatus::Done);
        assert_eq!(updated.notes.as_deref(), Some("keep these notes"));
        assert_eq!(updated.due_at, Some(due_at()));
        assert!(updated.updated_at > task.updated_at);
        assert_eq!(updated.created_at, task.created_at);
    }

    #[tokio::test]
    async fn update_clears_notes_and_due_at_with_some_none() {
        let repo = MemoryTaskRepo::new();
        let task = repo
            .create(
                "local",
                NewTask {
                    title: "clear me".into(),
                    notes: Some("temporary".into()),
                    status: TaskStatus::Open,
                    due_at: Some(due_at()),
                },
            )
            .await
            .unwrap();

        let cleared = repo
            .update(
                "local",
                task.id,
                TaskPatch {
                    notes: Some(None),
                    due_at: Some(None),
                    ..TaskPatch::default()
                },
            )
            .await
            .unwrap();

        assert_eq!(cleared.notes, None);
        assert_eq!(cleared.due_at, None);
        assert!(cleared.updated_at > task.updated_at);
    }

    #[tokio::test]
    async fn update_empty_patch_is_a_noop() {
        let repo = MemoryTaskRepo::new();
        let task = repo.create("local", new_task("unchanged")).await.unwrap();

        let updated = repo
            .update("local", task.id, TaskPatch::default())
            .await
            .unwrap();

        assert_eq!(updated, task);
    }

    #[tokio::test]
    async fn update_missing_or_wrong_owner_returns_not_found() {
        let repo = MemoryTaskRepo::new();
        let task = repo.create("local", new_task("owned")).await.unwrap();

        let patch = TaskPatch {
            title: Some("changed".into()),
            ..TaskPatch::default()
        };

        assert_eq!(
            repo.update("someone-else", task.id, patch.clone()).await,
            Err(TaskRepoError::NotFound)
        );
        assert_eq!(
            repo.update("local", Uuid::now_v7(), patch).await,
            Err(TaskRepoError::NotFound)
        );
    }

    #[tokio::test]
    async fn delete_only_removes_owned_tasks() {
        let repo = MemoryTaskRepo::new();
        let task = repo.create("local", new_task("delete me")).await.unwrap();
        let other = repo
            .create("someone-else", new_task("keep me"))
            .await
            .unwrap();

        assert_eq!(
            repo.delete("someone-else", task.id).await,
            Err(TaskRepoError::NotFound)
        );
        assert_eq!(
            repo.get("local", task.id).await.unwrap(),
            Some(task.clone())
        );

        repo.delete("local", task.id).await.unwrap();
        assert_eq!(repo.get("local", task.id).await.unwrap(), None);
        assert_eq!(
            repo.delete("local", task.id).await,
            Err(TaskRepoError::NotFound)
        );

        repo.delete("someone-else", other.id).await.unwrap();
        assert_eq!(repo.get("someone-else", other.id).await.unwrap(), None);
    }
}
