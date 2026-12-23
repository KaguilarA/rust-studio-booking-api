use crate::{errors::api_error::ApiError, models::professional::model::Professional};
use sqlx::SqlitePool;

pub async fn professionals(pool: &SqlitePool) -> Result<Vec<Professional>, ApiError> {
    Ok(sqlx::query_as("SELECT * FROM professionals ORDER BY id")
        .fetch_all(pool)
        .await?)
}

pub async fn exists(pool: &SqlitePool, id: &str) -> Result<bool, ApiError> {
    let exists: i64 = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM professionals WHERE id=?)")
        .bind(id)
        .fetch_one(pool)
        .await?;
    Ok(exists != 0)
}
