use std::sync::OnceLock;

use sqlx::postgres::{PgPool, PgPoolOptions};

static POOL: OnceLock<PgPool> = OnceLock::new();

/// Connects to Postgres and stores the pool for server functions.
pub async fn connect(database_url: &str) -> Result<PgPool, sqlx::Error> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;

    let _ = POOL.set(pool.clone());

    Ok(pool)
}

/// Returns the pool initialised by [`connect`].
pub fn pool() -> Result<&'static PgPool, sqlx::Error> {
    POOL.get().ok_or(sqlx::Error::PoolClosed)
}

/// Applies the migrations embedded at compile time.
pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}
