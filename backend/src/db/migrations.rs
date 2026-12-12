use deadpool_diesel::sqlite::Pool;
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};

const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

/// Brings the database behind `pool` up to the latest schema.
pub(super) async fn run_pending(pool: &Pool) -> anyhow::Result<()> {
    let conn = pool.get().await?;

    conn.interact(|conn| {
        conn.run_pending_migrations(MIGRATIONS)
            .map(|_applied| ())
            .map_err(anyhow::Error::from_boxed)
    })
    .await
    .map_err(|e| anyhow::anyhow!("migration task failed: {e}"))??;

    Ok(())
}
