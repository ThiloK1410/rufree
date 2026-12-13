use axum::extract::State;
use axum::Json;
use shared::user::{NewUser, User};
use crate::api::error::ApiResult;
use crate::state::AppState;

pub async fn create_user(State(state): State<AppState>, Json(new_user): Json<NewUser>) -> ApiResult<Json<User>> {
    Ok(Json(state.db.create_user(new_user.name).await?.into()))
}