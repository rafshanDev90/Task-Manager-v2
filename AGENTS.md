# Task Manager v2 — Agent Instructions

## Project Stack
- **Backend:** Rust, Axum, Tokio, SQLx (SQLite with WAL).
- **Frontend:** SvelteKit (do not generate frontend code; assume it's separate).
- **Core Architecture:** Follow the `TaskRepo` and `EventSink` traits defined in `src/domain/traits.rs`.

## Non-Negotiable Conventions
- **Database:** SQLx with compile-time checked queries (`query!`). Use UUIDv7 for IDs.
- **Error Handling:** Use the `AppError` enum in `src/error.rs` for all HTTP error mapping.
- **Testing:** Every new handler must have an integration test using `MemoryTaskRepo`. Run `cargo test` before committing.
- **Style:** Run `cargo fmt` and `cargo clippy -- -D warnings` after every generation.
- **Dependencies:** Do not add new crates without asking. Prefer `tokio::sync::mpsc` for async events; no Kafka.

## Reference Documents
- Our system design is in `docs/DESIGN.md`. Always read it before planning a new feature.
- The API contract is in `docs/API.md`.