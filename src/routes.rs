use crate::{
    AppState,
    domain::{Booking, BookingInput, BookingQuery, SlotQuery, iso, overlaps, validate_day},
    error::{ApiError, ApiJson, ApiQuery},
    repository,
};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};
use chrono::{Duration, NaiveDate};
use serde_json::{Value, json};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/services", get(services))
        .route("/professionals", get(professionals))
        .route("/slots", get(slots))
        .route("/bookings", get(list).post(create))
        .route("/bookings/{id}", get(find).delete(cancel))
}
async fn services(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"services":repository::services(&state.pool).await?}),
    ))
}
async fn professionals(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"professionals":repository::professionals(&state.pool).await?}),
    ))
}
async fn slots(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<SlotQuery>,
) -> Result<Json<Value>, ApiError> {
    let now = (state.now)();
    let date = validate_day(&query.date, now)?;
    let service = repository::service(&state.pool, &query.service_id).await?;
    repository::validate_professional(&state.pool, &query.professional_id).await?;
    let opening = date.and_hms_opt(9, 0, 0).unwrap().and_utc().timestamp();
    let closing = date.and_hms_opt(18, 0, 0).unwrap().and_utc().timestamp();
    let occupied =
        repository::occupied(&state.pool, &query.professional_id, opening, closing).await?;
    let mut slots = Vec::new();
    let duration = service.minutes * 60;
    for start in (opening..=closing - duration).step_by(1800) {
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
        slots.push(json!({"startAt":iso(start)?,"endAt":iso(start+duration)?,"available":reason.is_none(),"reason":reason}));
    }
    Ok(Json(
        json!({"date":query.date,"timezone":"UTC","serviceId":query.service_id,"professionalId":query.professional_id,"slots":slots}),
    ))
}
async fn create(
    State(state): State<AppState>,
    ApiJson(input): ApiJson<BookingInput>,
) -> Result<(StatusCode, Json<Booking>), ApiError> {
    let service = repository::service(&state.pool, &input.service_id).await?;
    repository::validate_professional(&state.pool, &input.professional_id).await?;
    let validated = input.validate(service.minutes, (state.now)())?;
    Ok((
        StatusCode::CREATED,
        Json(repository::create(&state.pool, validated).await?),
    ))
}
async fn find(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Booking>, ApiError> {
    Ok(Json(repository::find(&state.pool, &id).await?))
}
async fn cancel(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    repository::cancel(&state.pool, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}
async fn list(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<BookingQuery>,
) -> Result<Json<Value>, ApiError> {
    if !(1..=100).contains(&query.limit.unwrap_or(20)) || !(0..=100_000).contains(&query.offset) {
        return Err(ApiError::validation("Invalid pagination"));
    }
    if let Some(ref id) = query.professional_id {
        repository::validate_professional(&state.pool, id).await?;
    }
    // Historical dates are permitted here; only availability/new bookings use a future horizon.
    let range = if let Some(ref raw) = query.date {
        let date = NaiveDate::parse_from_str(raw, "%Y-%m-%d")
            .map_err(|_| ApiError::validation("Invalid date"))?;
        if raw.len() != 10 || date.format("%Y-%m-%d").to_string() != *raw {
            return Err(ApiError::validation("date must use YYYY-MM-DD"));
        }
        let start = date.and_hms_opt(0, 0, 0).unwrap().and_utc();
        Some((start.timestamp(), (start + Duration::days(1)).timestamp()))
    } else {
        None
    };
    let (bookings, total) = repository::list(&state.pool, &query, range).await?;
    Ok(Json(
        json!({"bookings":bookings,"total":total,"limit":query.limit.unwrap_or(20),"offset":query.offset}),
    ))
}
