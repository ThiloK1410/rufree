use deadpool_diesel::{InteractError, PoolError};
use diesel::result;
use thiserror::Error;


pub type DatabaseResult<T> = Result<T, DatabaseError>;
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum DatabaseError {
    #[error("pool error")]
    PoolError(#[from] PoolError),
    #[error("failed interacting with database connection")]
    InteractError(#[from] InteractError),
    #[error("diesel error in query")]
    DieselError(#[from] result::Error)
}