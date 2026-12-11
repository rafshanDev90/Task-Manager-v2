pub mod api;
pub mod domain;
pub mod error;
pub mod repo;

use std::str::FromStr;
use std::sync::Arc;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use tokio::net::TcpListener;

use crate::domain::TaskRepo;
use crate::repo::SqliteTaskRepo;

const BIND_ADDR: &str = "127.0.0.1:3000";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt().init();

    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:task.db".to_owned());

    let options = SqliteConnectOptions::from_str(&database_url)?
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new().connect_with(options).await?;
    SqliteTaskRepo::migrate(&pool).await?;

    let repo: Arc<dyn TaskRepo> = Arc::new(SqliteTaskRepo::new(pool));
    let app = api::router(repo);

    let listener = TcpListener::bind(BIND_ADDR).await?;
    tracing::info!("listening on http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;

    Ok(())
}
