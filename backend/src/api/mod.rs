mod user;
mod error;

use axum::Router;
use axum::routing::{get, post};
use crate::api::user::create_user;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(index))
        .route("/user", post(create_user))
}

async fn index() -> &'static str {
    "This is the API, add paths to access endpoints"
}