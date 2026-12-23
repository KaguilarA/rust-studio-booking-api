use crate::{
    errors::api_error::ApiError,
    interfaces::booking::{input::BookingInput, query::BookingQuery},
    models::booking::model::Booking,
    repositories::booking::repository,
    services::{
        booking::filter, professional::service as professional, service::operations as catalog,
    },
};
use chrono::{DateTime, Utc};
use sqlx::SqlitePool;
pub async fn create(
    pool: &SqlitePool,
    input: BookingInput,
    now: DateTime<Utc>,
) -> Result<Booking, ApiError> {
    let service = catalog::require(pool, &input.service_id).await?;
    professional::require(pool, &input.professional_id).await?;
    repository::create(pool, input.validate(service.minutes, now)?).await
}
pub async fn find(pool: &SqlitePool, id: &str) -> Result<Booking, ApiError> {
    repository::find(pool, id).await
}
pub async fn cancel(pool: &SqlitePool, id: &str) -> Result<(), ApiError> {
    repository::cancel(pool, id).await
}
pub async fn list(
    pool: &SqlitePool,
    query: &BookingQuery,
) -> Result<(Vec<Booking>, i64), ApiError> {
    // Keep pagination and resource validation ahead of historical date parsing.
    filter::validate_pagination(query)?;
    if let Some(ref id) = query.professional_id {
        professional::require(pool, id).await?;
    }
    repository::list(pool, query, filter::date_range(query)?).await
}
