use crate::{
    domain::{Booking, BookingQuery, BookingRow, Professional, Service, ValidatedBooking},
    error::ApiError,
};
use sqlx::SqlitePool;
use uuid::Uuid;

pub async fn services(pool: &SqlitePool) -> Result<Vec<Service>, ApiError> {
    Ok(sqlx::query_as("SELECT * FROM services ORDER BY minutes")
        .fetch_all(pool)
        .await?)
}
pub async fn professionals(pool: &SqlitePool) -> Result<Vec<Professional>, ApiError> {
    Ok(sqlx::query_as("SELECT * FROM professionals ORDER BY id")
        .fetch_all(pool)
        .await?)
}
pub async fn service(pool: &SqlitePool, id: &str) -> Result<Service, ApiError> {
    sqlx::query_as("SELECT * FROM services WHERE id=?")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| ApiError::validation("Unknown serviceId"))
}
pub async fn validate_professional(pool: &SqlitePool, id: &str) -> Result<(), ApiError> {
    let exists: i64 = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM professionals WHERE id=?)")
        .bind(id)
        .fetch_one(pool)
        .await?;
    if exists == 0 {
        return Err(ApiError::validation("Unknown professionalId"));
    }
    Ok(())
}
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
pub async fn find(pool: &SqlitePool, id: &str) -> Result<Booking, ApiError> {
    let row: BookingRow = sqlx::query_as("SELECT * FROM bookings WHERE id=?")
        .bind(id)
        .fetch_one(pool)
        .await?;
    row.try_into()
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
    let rows: Vec<BookingRow> = sqlx::query_as("SELECT * FROM bookings WHERE (?1 IS NULL OR professional_id=?1) AND (?2 IS NULL OR (start_at>=?2 AND start_at<?3)) ORDER BY start_at,id LIMIT ?4 OFFSET ?5")
    .bind(&query.professional_id)
    .bind(start)
    .bind(end)
    .bind(query.limit.unwrap_or(20))
    .bind(query.offset)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok((
        rows.into_iter()
            .map(TryInto::try_into)
            .collect::<Result<_, _>>()?,
        total,
    ))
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
