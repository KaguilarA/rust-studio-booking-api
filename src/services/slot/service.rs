use crate::{
    errors::api_error::ApiError,
    interfaces::slot::query::SlotQuery,
    models::slot::model::Slot,
    repositories::slot::repository,
    services::{
        booking::validation::{overlaps, validate_day},
        professional::service as professional,
        service::operations as catalog,
    },
};
use chrono::{DateTime, Utc};
use sqlx::SqlitePool;
pub async fn available(
    pool: &SqlitePool,
    query: &SlotQuery,
    now: DateTime<Utc>,
) -> Result<Vec<Slot>, ApiError> {
    let date = validate_day(&query.date, now)?;
    let service = catalog::require(pool, &query.service_id).await?;
    professional::require(pool, &query.professional_id).await?;
    let opening = date.and_hms_opt(9, 0, 0).unwrap().and_utc().timestamp();
    let closing = date.and_hms_opt(18, 0, 0).unwrap().and_utc().timestamp();
    let occupied = repository::occupied(pool, &query.professional_id, opening, closing).await?;
    let duration = service.minutes * 60;
    Ok((opening..=closing - duration)
        .step_by(1800)
        .map(|start| {
            let reason = if start <= now.timestamp() {
                Some("past")
            } else if occupied
                .iter()
                .any(|(a, b)| overlaps(start, start + duration, *a, *b))
            {
                Some("occupied")
            } else {
                None
            };
            Slot {
                start,
                end: start + duration,
                reason,
            }
        })
        .collect())
}
