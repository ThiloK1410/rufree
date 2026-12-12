use deadpool_diesel::sqlite::{Manager, Pool, Runtime};

pub(super) fn create_pool(database_url: &str, max_size: usize) -> anyhow::Result<Pool> {
    let manager = Manager::new(database_url, Runtime::Tokio1);
    let pool = Pool::builder(manager).max_size(max_size).build()?;

    Ok(pool)
}
