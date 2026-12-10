//! SQLite-backed [`TaskRepo`] implementation.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::{NewTask, Task, TaskFilter, TaskPatch, TaskRepo, TaskRepoError, TaskStatus};
use crate::repo::next_updated_at;

/// A task repository backed by a SQLite connection pool.
#[derive(Clone, Debug)]
pub struct SqliteTaskRepo {
    pool: SqlitePool,
}

impl SqliteTaskRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Runs all pending migrations from `./migrations`.
    pub async fn migrate(pool: &SqlitePool) -> Result<(), TaskRepoError> {
        sqlx::migrate!("./migrations")
            .run(pool)
            .await
            .map_err(|error| TaskRepoError::Internal(error.to_string()))
    }
}

#[derive(Debug, sqlx::FromRow)]
struct TaskRow {
    id: String,
    user_id: String,
    title: String,
    notes: Option<String>,
    status: String,
    due_at: Option<String>,
    created_at: String,
    updated_at: String,
}

impl TryFrom<TaskRow> for Task {
    type Error = TaskRepoError;

    fn try_from(row: TaskRow) -> Result<Self, Self::Error> {
        let due_at = row
            .due_at
            .as_deref()
            .map(|value| parse_db_datetime(value, "due_at"))
            .transpose()?;

        Ok(Self {
            id: Uuid::parse_str(&row.id).map_err(|error| {
                TaskRepoError::Internal(format!("invalid task id in database: {error}"))
            })?,
            user_id: row.user_id,
            title: row.title,
            notes: row.notes,
            status: status_from_str(&row.status)?,
            due_at,
            created_at: parse_db_datetime(&row.created_at, "created_at")?,
            updated_at: parse_db_datetime(&row.updated_at, "updated_at")?,
        })
    }
}

fn parse_db_datetime(value: &str, field: &str) -> Result<DateTime<Utc>, TaskRepoError> {
    DateTime::parse_from_rfc3339(value)
        .map(|datetime| datetime.with_timezone(&Utc))
        .map_err(|error| TaskRepoError::Internal(format!("invalid {field} in database: {error}")))
}

#[async_trait]
impl TaskRepo for SqliteTaskRepo {
    async fn list(
        &self,
        user_id: &str,
        filter: TaskFilter,
        cursor: Option<Uuid>,
        limit: u32,
    ) -> Result<Vec<Task>, TaskRepoError> {
        let status = filter.status.map(status_to_str);
        let cursor = cursor.map(|id| id.to_string());
        let cursor = cursor.as_deref();

        let rows = sqlx::query_as!(
            TaskRow,
            r#"
            SELECT id as "id!", user_id, title, notes, status, due_at, created_at, updated_at
            FROM tasks
            WHERE user_id = ?
              AND (? IS NULL OR status = ?)
              AND (? IS NULL OR id > ?)
            ORDER BY id ASC
            LIMIT ?
            "#,
            user_id,
            status,
            status,
            cursor,
            cursor,
            i64::from(limit),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        rows.into_iter().map(Task::try_from).collect()
    }

    async fn get(&self, user_id: &str, id: Uuid) -> Result<Option<Task>, TaskRepoError> {
        let row = sqlx::query_as!(
            TaskRow,
            r#"
            SELECT id as "id!", user_id, title, notes, status, due_at, created_at, updated_at
            FROM tasks
            WHERE id = ? AND user_id = ?
            "#,
            id.to_string(),
            user_id,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        row.map(Task::try_from).transpose()
    }

    async fn create(&self, user_id: &str, new_task: NewTask) -> Result<Task, TaskRepoError> {
        let task = Task::from_new(user_id, new_task);
        let id = task.id.to_string();

        sqlx::query!(
            r#"
            INSERT INTO tasks (id, user_id, title, notes, status, due_at, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#,
            id,
            &task.user_id,
            &task.title,
            task.notes.as_deref(),
            status_to_str(task.status),
            task.due_at.as_ref(),
            &task.created_at,
            &task.updated_at,
        )
        .execute(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        Ok(task)
    }

    async fn update(
        &self,
        user_id: &str,
        id: Uuid,
        patch: TaskPatch,
    ) -> Result<Task, TaskRepoError> {
        let mut transaction = self.pool.begin().await.map_err(map_sqlx_error)?;

        let row = sqlx::query_as!(
            TaskRow,
            r#"
            SELECT id as "id!", user_id, title, notes, status, due_at, created_at, updated_at
            FROM tasks
            WHERE id = ? AND user_id = ?
            "#,
            id.to_string(),
            user_id,
        )
        .fetch_optional(&mut *transaction)
        .await
        .map_err(map_sqlx_error)?;

        let Some(row) = row else {
            return Err(TaskRepoError::NotFound);
        };

        let mut task = Task::try_from(row)?;

        if patch.is_empty() {
            transaction.commit().await.map_err(map_sqlx_error)?;
            return Ok(task);
        }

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

        task.updated_at = next_updated_at(task.updated_at);

        sqlx::query!(
            r#"
            UPDATE tasks
            SET title = ?, notes = ?, status = ?, due_at = ?, updated_at = ?
            WHERE id = ? AND user_id = ?
            "#,
            &task.title,
            task.notes.as_deref(),
            status_to_str(task.status),
            task.due_at.as_ref(),
            &task.updated_at,
            task.id.to_string(),
            &task.user_id,
        )
        .execute(&mut *transaction)
        .await
        .map_err(map_sqlx_error)?;

        transaction.commit().await.map_err(map_sqlx_error)?;

        Ok(task)
    }

    async fn delete(&self, user_id: &str, id: Uuid) -> Result<(), TaskRepoError> {
        let result = sqlx::query!(
            r#"
            DELETE FROM tasks
            WHERE id = ? AND user_id = ?
            "#,
            id.to_string(),
            user_id,
        )
        .execute(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        if result.rows_affected() == 0 {
            Err(TaskRepoError::NotFound)
        } else {
            Ok(())
        }
    }
}

fn status_to_str(status: TaskStatus) -> &'static str {
    match status {
        TaskStatus::Open => "open",
        TaskStatus::Done => "done",
        TaskStatus::Archived => "archived",
    }
}

fn status_from_str(status: &str) -> Result<TaskStatus, TaskRepoError> {
    match status {
        "open" => Ok(TaskStatus::Open),
        "done" => Ok(TaskStatus::Done),
        "archived" => Ok(TaskStatus::Archived),
        other => Err(TaskRepoError::Internal(format!(
            "invalid task status in database: {other}"
        ))),
    }
}

fn map_sqlx_error(error: sqlx::Error) -> TaskRepoError {
    match error {
        sqlx::Error::RowNotFound => TaskRepoError::NotFound,
        sqlx::Error::Database(database_error) if database_error.is_unique_violation() => {
            TaskRepoError::Conflict(database_error.message().to_owned())
        }
        other => TaskRepoError::Internal(other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::TaskStatus;
    use chrono::TimeZone;
    use sqlx::sqlite::SqlitePoolOptions;

    async fn setup() -> SqliteTaskRepo {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("failed to create in-memory SQLite database");

        SqliteTaskRepo::migrate(&pool)
            .await
            .expect("failed to run migrations");

        SqliteTaskRepo::new(pool)
    }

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
        let repo = setup().await;
        let task = repo
            .create(
                "local",
                NewTask {
                    title: "Write SQLite repo".into(),
                    notes: Some("use query macros".into()),
                    status: TaskStatus::Open,
                    due_at: Some(due_at()),
                },
            )
            .await
            .unwrap();

        assert_eq!(task.id.get_version_num(), 7);
        assert_eq!(task.user_id, "local");
        assert_eq!(task.title, "Write SQLite repo");
        assert_eq!(task.notes.as_deref(), Some("use query macros"));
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
        let repo = setup().await;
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
        let repo = setup().await;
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
        let repo = setup().await;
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
        let repo = setup().await;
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
        let repo = setup().await;
        let task = repo.create("local", new_task("unchanged")).await.unwrap();

        let updated = repo
            .update("local", task.id, TaskPatch::default())
            .await
            .unwrap();

        assert_eq!(updated, task);
    }

    #[tokio::test]
    async fn update_missing_or_wrong_owner_returns_not_found() {
        let repo = setup().await;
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
        let repo = setup().await;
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

    #[tokio::test]
    async fn unique_violations_map_to_conflict() {
        let repo = setup().await;
        let task = repo.create("local", new_task("first")).await.unwrap();

        let error = sqlx::query!(
            r#"
            INSERT INTO tasks (id, user_id, title, status, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?)
            "#,
            task.id.to_string(),
            "local",
            "duplicate",
            "open",
            &task.created_at,
            &task.updated_at,
        )
        .execute(&repo.pool)
        .await
        .unwrap_err();

        assert!(matches!(map_sqlx_error(error), TaskRepoError::Conflict(_)));
    }

    #[test]
    fn maps_row_not_found_to_not_found() {
        assert_eq!(
            map_sqlx_error(sqlx::Error::RowNotFound),
            TaskRepoError::NotFound
        );
    }
}
