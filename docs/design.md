# Task Manager v2 - System Design Document

## 1. Overview
A personal, self-hosted task manager API. We are building the backend in Rust using Axum. 

## 2. Tech Stack
- **Language:** Rust
- **Web Framework:** Axum
- **Database:** SQLite (WAL mode)
- **DB Library:** SQLx (compile-time checked queries)
- **ID Generation:** UUIDv7 (time-sortable)
- **Async Runtime:** Tokio
- **Error Handling:** Custom `AppError` enum mapping to HTTP responses.

## 3. Architecture & Layering
We strictly follow Dependency Inversion and Separation of Concerns.
- **Domain Layer:** Structs, enums, and traits. No DB or HTTP code here.
- **Repo Layer:** Implements the traits. Two implementations: `MemoryTaskRepo` (for tests) and `SqliteTaskRepo` (for production).
- **API Layer:** Axum handlers. They depend on `Arc<dyn TaskRepo>`, NOT on SQLx directly.

## 4. Data Model (SQLite)
```sql
CREATE TABLE tasks (
    id           TEXT PRIMARY KEY,           -- UUIDv7
    user_id      TEXT NOT NULL,              -- 'local' for now
    title        TEXT NOT NULL,
    notes        TEXT,
    status       TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open','done','archived')),
    due_at       TEXT,                       -- ISO-8601 UTC
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL
);
CREATE INDEX idx_tasks_user_status_due ON tasks(user_id, status, due_at);

CREATE TABLE task_events (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    task_id      TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    event_type   TEXT NOT NULL,
    occurred_at  TEXT NOT NULL
);

## 5. Core Traits (Low-Level Design)

#[async_trait]
pub trait TaskRepo: Send + Sync {
    async fn list(&self, user_id: &str, filter: TaskFilter, cursor: Option<Uuid>, limit: u32) -> Result<Vec<Task>, TaskRepoError>;
    async fn get(&self, user_id: &str, id: Uuid) -> Result<Option<Task>, TaskRepoError>;
    async fn create(&self, user_id: &str, new_task: NewTask) -> Result<Task, TaskRepoError>;
    async fn update(&self, user_id: &str, id: Uuid, patch: TaskPatch) -> Result<Task, TaskRepoError>;
    async fn delete(&self, user_id: &str, id: Uuid) -> Result<(), TaskRepoError>;
}

6. API Design
GET /api/v1/tasks -> List (accepts ?status=open, ?cursor=..., ?limit=20)

POST /api/v1/tasks -> Create (returns 201 Created)

GET /api/v1/tasks/:id -> Get One (returns 404 if not found)

PATCH /api/v1/tasks/:id -> Partial update (status, title, due date)

DELETE /api/v1/tasks/:id -> Delete (returns 204 No Content)

7. Non-Goals (Do NOT build these)
No user authentication yet (hardcode user_id = "local").

No Redis or Kafka.

No GraphQL.