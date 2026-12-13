mod connection;
mod migrations;
pub(crate) mod error;
pub(crate) mod schema;
mod models;
mod queries;

use connection::create_pool;
use deadpool_diesel::sqlite::Pool;

const DB_FILE: &str = "db.sqlite";
const POOL_SIZE: usize = 8;

pub fn get_db_path() -> String {
    format!("{}/{}", env!("CARGO_MANIFEST_DIR"), DB_FILE)
}

/// A handle to a fully migrated database.
#[derive(Clone)]
pub struct DB {
    pool: Pool,
}

impl DB {
    /// Connects to `db.sqlite` in the crate directory and migrates it.
    pub async fn open_default() -> anyhow::Result<Self> {
        Self::open(&get_db_path()).await
    }

    /// Connects to the database at `url` and migrates it.
    pub async fn open(url: &str) -> anyhow::Result<Self> {
        Self::migrated(create_pool(url, POOL_SIZE)?).await
    }

    /// Opens a fresh, migrated in-memory database.
    #[allow(dead_code)]
    pub async fn in_memory() -> anyhow::Result<Self> {
        Self::migrated(create_pool(":memory:", 1)?).await
    }

    async fn migrated(pool: Pool) -> anyhow::Result<Self> {
        migrations::run_pending(&pool).await?;
        Ok(Self { pool })
    }
}
