use crate::{
    AppState, errors::api_error::ApiError, interfaces::slot::query::SlotQuery,
    middlewares::query::ApiQuery, services::slot::service, views::slot::view,
};
use axum::{Json, extract::State};
use serde_json::Value;
pub async fn list(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<SlotQuery>,
) -> Result<Json<Value>, ApiError> {
    let slots = service::available(&state.pool, &query, (state.now)()).await?;
    Ok(Json(view::list(query, slots)?))
}
