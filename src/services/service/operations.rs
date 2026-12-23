use crate::{
    errors::api_error::ApiError, models::service::model::Service, repositories::service::repository,
};
use sqlx::SqlitePool;
pub async fn list(pool: &SqlitePool) -> Result<Vec<Service>, ApiError> {
    repository::services(pool).await
}
pub async fn require(pool: &SqlitePool, id: &str) -> Result<Service, ApiError> {
    repository::find(pool, id)
        .await?
        .ok_or_else(|| ApiError::validation("Unknown serviceId"))
}
