use crate::{errors::api_error::ApiError, interfaces::booking::query::BookingQuery};
use chrono::{Duration, NaiveDate};
pub fn date_range(query: &BookingQuery) -> Result<Option<(i64, i64)>, ApiError> {
    if let Some(ref raw) = query.date {
        let date = NaiveDate::parse_from_str(raw, "%Y-%m-%d")
            .map_err(|_| ApiError::validation("Invalid date"))?;
        if raw.len() != 10 || date.format("%Y-%m-%d").to_string() != *raw {
            return Err(ApiError::validation("date must use YYYY-MM-DD"));
        }
        let start = date.and_hms_opt(0, 0, 0).unwrap().and_utc();
        Ok(Some((
            start.timestamp(),
            (start + Duration::days(1)).timestamp(),
        )))
    } else {
        Ok(None)
    }
}

pub fn validate_pagination(query: &BookingQuery) -> Result<(), ApiError> {
    if !(1..=100).contains(&query.limit.unwrap_or(20)) || !(0..=100_000).contains(&query.offset) {
        return Err(ApiError::validation("Invalid pagination"));
    }
    Ok(())
}
