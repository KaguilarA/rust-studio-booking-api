use crate::{
    AppState, errors::api_error::ApiError, services::professional::service,
    views::professional::view,
};
use axum::{Json, extract::State};
use serde_json::Value;
pub async fn list(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    Ok(Json(view::list(service::list(&state.pool).await?)))
}
