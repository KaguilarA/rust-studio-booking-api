use crate::{errors::api_error::ApiError, models::service::model::Service};
use sqlx::SqlitePool;

pub async fn services(pool: &SqlitePool) -> Result<Vec<Service>, ApiError> {
    Ok(sqlx::query_as("SELECT * FROM services ORDER BY minutes")
        .fetch_all(pool)
        .await?)
}

pub async fn find(pool: &SqlitePool, id: &str) -> Result<Option<Service>, ApiError> {
    Ok(sqlx::query_as("SELECT * FROM services WHERE id=?")
        .bind(id)
        .fetch_optional(pool)
        .await?)
}
