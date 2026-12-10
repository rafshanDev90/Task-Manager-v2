//! Domain layer: core types and repository contracts.
//!
//! This module intentionally contains no HTTP or database code.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

/// Lifecycle state of a task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    #[default]
    Open,
    Done,
    Archived,
}

/// A persisted task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: Uuid,
    pub user_id: String,
    pub title: String,
    pub notes: Option<String>,
    pub status: TaskStatus,
    pub due_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Task {
    /// Builds a new task, generating a UUIDv7 id and matching timestamps.
    pub fn from_new(user_id: impl Into<String>, new_task: NewTask) -> Self {
        let now = Utc::now();

        Self {
            id: Uuid::now_v7(),
            user_id: user_id.into(),
            title: new_task.title,
            notes: new_task.notes,
            status: new_task.status,
            due_at: new_task.due_at,
            created_at: now,
            updated_at: now,
        }
    }
}

/// Data required to create a task.
#[derive(Debug, Clone, Deserialize)]
pub struct NewTask {
    pub title: String,
    pub notes: Option<String>,
    #[serde(default)]
    pub status: TaskStatus,
    pub due_at: Option<DateTime<Utc>>,
}

impl NewTask {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            notes: None,
            status: TaskStatus::default(),
            due_at: None,
        }
    }
}

/// Partial update for a task.
///
/// The nested `Option`s allow callers to distinguish an omitted field from an
/// explicit `null`, which clears `notes` or `due_at`.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct TaskPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_double_option"
    )]
    pub notes: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<TaskStatus>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_double_option"
    )]
    pub due_at: Option<Option<DateTime<Utc>>>,
}

impl TaskPatch {
    /// Returns `true` when the patch contains no fields to update.
    pub fn is_empty(&self) -> bool {
        self.title.is_none()
            && self.notes.is_none()
            && self.status.is_none()
            && self.due_at.is_none()
    }
}

fn deserialize_double_option<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

/// Filters accepted by the list endpoint.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TaskFilter {
    pub status: Option<TaskStatus>,
}

/// Errors returned by task repository implementations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskRepoError {
    NotFound,
    InvalidInput(String),
    Conflict(String),
    Internal(String),
}

impl std::fmt::Display for TaskRepoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound => write!(f, "task not found"),
            Self::InvalidInput(message) => write!(f, "invalid input: {message}"),
            Self::Conflict(message) => write!(f, "conflict: {message}"),
            Self::Internal(message) => write!(f, "internal repository error: {message}"),
        }
    }
}

impl std::error::Error for TaskRepoError {}

/// Persistence contract for tasks.
///
/// Implementations must enforce ownership by `user_id`. `get` returns
/// `Ok(None)` when the task does not exist, while `update` and `delete` return
/// [`TaskRepoError::NotFound`].
#[async_trait]
pub trait TaskRepo: Send + Sync {
    async fn list(
        &self,
        user_id: &str,
        filter: TaskFilter,
        cursor: Option<Uuid>,
        limit: u32,
    ) -> Result<Vec<Task>, TaskRepoError>;

    async fn get(&self, user_id: &str, id: Uuid) -> Result<Option<Task>, TaskRepoError>;

    async fn create(&self, user_id: &str, new_task: NewTask) -> Result<Task, TaskRepoError>;

    async fn update(
        &self,
        user_id: &str,
        id: Uuid,
        patch: TaskPatch,
    ) -> Result<Task, TaskRepoError>;

    async fn delete(&self, user_id: &str, id: Uuid) -> Result<(), TaskRepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn task_status_uses_snake_case() {
        assert_eq!(
            serde_json::to_value(TaskStatus::Open).unwrap(),
            json!("open")
        );

        let status: TaskStatus = serde_json::from_value(json!("archived")).unwrap();
        assert_eq!(status, TaskStatus::Archived);
    }

    #[test]
    fn task_patch_distinguishes_omitted_and_null() {
        let patch: TaskPatch = serde_json::from_value(json!({})).unwrap();
        assert!(patch.notes.is_none());
        assert!(patch.due_at.is_none());

        let patch: TaskPatch =
            serde_json::from_value(json!({ "notes": null, "due_at": null })).unwrap();
        assert_eq!(patch.notes, Some(None));
        assert_eq!(patch.due_at, Some(None));
    }

    #[test]
    fn task_patch_reads_values() {
        let patch: TaskPatch = serde_json::from_value(json!({
            "title": "Ship it",
            "status": "done",
            "notes": "before friday",
            "due_at": "2026-12-12T17:00:00Z"
        }))
        .unwrap();

        assert_eq!(patch.title.as_deref(), Some("Ship it"));
        assert_eq!(patch.status, Some(TaskStatus::Done));
        assert_eq!(patch.notes, Some(Some("before friday".to_string())));
        assert!(patch.due_at.unwrap().is_some());
        assert!(!patch.is_empty());
    }

    #[test]
    fn from_new_uses_uuid_v7_and_matching_timestamps() {
        let task = Task::from_new("local", NewTask::new("Write domain layer"));

        assert_eq!(task.id.get_version_num(), 7);
        assert_eq!(task.created_at, task.updated_at);
        assert_eq!(task.status, TaskStatus::Open);
        assert_eq!(task.user_id, "local");
    }

    #[test]
    fn new_task_defaults_status_to_open() {
        let new_task: NewTask = serde_json::from_value(json!({ "title": "No status" })).unwrap();

        assert_eq!(new_task.status, TaskStatus::Open);
    }
}
