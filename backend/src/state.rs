use crate::db::DB;

#[derive(Clone)]
pub struct AppState {
    pub db: DB,
}

impl AppState {
    pub fn new(db: DB) -> Self {
        Self { db }
    }
}
