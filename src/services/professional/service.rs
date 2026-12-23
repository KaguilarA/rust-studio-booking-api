use crate::{
    errors::api_error::ApiError, models::professional::model::Professional,
    repositories::professional::repository,
};
use sqlx::SqlitePool;
pub async fn list(pool: &SqlitePool) -> Result<Vec<Professional>, ApiError> {
    repository::professionals(pool).await
}
pub async fn require(pool: &SqlitePool, id: &str) -> Result<(), ApiError> {
    if !repository::exists(pool, id).await? {
        return Err(ApiError::validation("Unknown professionalId"));
    }
    Ok(())
}
