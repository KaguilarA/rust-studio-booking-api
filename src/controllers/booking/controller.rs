use crate::{
    AppState,
    errors::api_error::ApiError,
    interfaces::booking::{input::BookingInput, query::BookingQuery},
    middlewares::{json::ApiJson, query::ApiQuery},
    services::booking::service,
    views::booking::view::{self, BookingView},
};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde_json::Value;
pub async fn create(
    State(state): State<AppState>,
    ApiJson(input): ApiJson<BookingInput>,
) -> Result<(StatusCode, Json<BookingView>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(
            service::create(&state.pool, input, (state.now)())
                .await?
                .try_into()?,
        ),
    ))
}
pub async fn find(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<BookingView>, ApiError> {
    Ok(Json(service::find(&state.pool, &id).await?.try_into()?))
}
pub async fn cancel(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    service::cancel(&state.pool, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}
pub async fn list(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<BookingQuery>,
) -> Result<Json<Value>, ApiError> {
    let (bookings, total) = service::list(&state.pool, &query).await?;
    Ok(Json(view::page(
        bookings,
        total,
        query.limit.unwrap_or(20),
        query.offset,
    )?))
}
