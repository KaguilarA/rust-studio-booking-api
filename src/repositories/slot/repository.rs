use crate::errors::api_error::ApiError;
use sqlx::SqlitePool;

pub async fn occupied(
    pool: &SqlitePool,
    professional: &str,
    start: i64,
    end: i64,
) -> Result<Vec<(i64, i64)>, ApiError> {
    Ok(sqlx::query_as(
        "SELECT start_at,end_at FROM bookings WHERE professional_id=? AND start_at<? AND end_at>?",
    )
    .bind(professional)
    .bind(end)
    .bind(start)
    .fetch_all(pool)
    .await?)
}
