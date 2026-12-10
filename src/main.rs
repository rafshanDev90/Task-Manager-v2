pub mod domain;
pub mod repo;

use sqlx::SqlitePool;

use crate::repo::SqliteTaskRepo;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:task.db".to_owned());

    let pool = SqlitePool::connect(&database_url).await?;
    SqliteTaskRepo::migrate(&pool).await?;

    Ok(())
}
