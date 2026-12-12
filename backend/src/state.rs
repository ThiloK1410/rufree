use crate::db::DB;

#[derive(Clone)]
pub struct State {
    pub db: DB,
}

impl State {
    pub fn new(db: DB) -> Self {
        Self { db }
    }
}
