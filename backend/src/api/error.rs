
use axum::response::{IntoResponse, Response};
use axum::http::StatusCode;
use thiserror::Error;
use crate::db::error::DatabaseError;

pub type ApiResult<T> = Result<T, ApiError>;

/// custom error type which can be returned from handlers
#[derive(Error, Debug)]
pub enum ApiError {
    #[error("resource not found")]
    NotFound,
    #[error("internal server error")]
    Internal,
    #[error("database error")]
    Database(#[from] DatabaseError)
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match &self {
            ApiError::NotFound => {StatusCode::NOT_FOUND}
            ApiError::Internal => {StatusCode::INTERNAL_SERVER_ERROR}
            ApiError::Database(e) => {
                tracing::error!("database error in response: {:?}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };

        status.into_response()
    }
}