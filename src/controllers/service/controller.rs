use crate::{
    AppState, errors::api_error::ApiError, services::service::operations as service,
    views::service::view,
};
use axum::{Json, extract::State};
use serde_json::Value;
pub async fn list(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    Ok(Json(view::list(service::list(&state.pool).await?)))
}
