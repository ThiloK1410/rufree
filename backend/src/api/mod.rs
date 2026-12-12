use axum::Router;
use axum::routing::get;
use crate::state::State;

pub fn routes() -> Router<State> {
    Router::new()
        .route("/", get(index))
}

async fn index() -> &'static str {
    "This is the API, add paths to access endpoints"
}