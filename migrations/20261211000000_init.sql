-- Task Manager v2 initial schema.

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
