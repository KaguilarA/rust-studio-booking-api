use crate::{
    errors::api_error::ApiError,
    interfaces::booking::{query::BookingQuery, validated::ValidatedBooking},
    models::booking::model::Booking,
};
use sqlx::SqlitePool;
use uuid::Uuid;

pub async fn find(pool: &SqlitePool, id: &str) -> Result<Booking, ApiError> {
    let row: Booking = sqlx::query_as("SELECT * FROM bookings WHERE id=?")
        .bind(id)
        .fetch_one(pool)
        .await?;
    Ok(row)
}

pub async fn create(pool: &SqlitePool, input: ValidatedBooking) -> Result<Booking, ApiError> {
    let id = Uuid::new_v4().to_string();
    // The database trigger owns the conflict check atomically, even across separate pools/processes.
    sqlx::query("INSERT INTO bookings(id,customer,service_id,professional_id,start_at,end_at) VALUES(?,?,?,?,?,?)")
        .bind(&id).bind(input.customer).bind(input.service_id).bind(input.professional_id).bind(input.start).bind(input.end).execute(pool).await?;
    find(pool, &id).await
}

pub async fn list(
    pool: &SqlitePool,
    query: &BookingQuery,
    range: Option<(i64, i64)>,
) -> Result<(Vec<Booking>, i64), ApiError> {
    let (start, end) = range
        .map(|(a, b)| (Some(a), Some(b)))
        .unwrap_or((None, None));
    let mut tx = pool.begin().await?;
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM bookings WHERE (?1 IS NULL OR professional_id=?1) AND (?2 IS NULL OR (start_at>=?2 AND start_at<?3))")
        .bind(&query.professional_id)
        .bind(start)
        .bind(end)
        .fetch_one(&mut *tx)
        .await?;
    let rows: Vec<Booking> = sqlx::query_as("SELECT * FROM bookings WHERE (?1 IS NULL OR professional_id=?1) AND (?2 IS NULL OR (start_at>=?2 AND start_at<?3)) ORDER BY start_at,id LIMIT ?4 OFFSET ?5")
    .bind(&query.professional_id)
    .bind(start)
    .bind(end)
    .bind(query.limit.unwrap_or(20))
    .bind(query.offset)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok((rows, total))
}

pub async fn cancel(pool: &SqlitePool, id: &str) -> Result<(), ApiError> {
    if sqlx::query("DELETE FROM bookings WHERE id=?")
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected()
        == 0
    {
        return Err(ApiError::not_found());
    }
    Ok(())
}
