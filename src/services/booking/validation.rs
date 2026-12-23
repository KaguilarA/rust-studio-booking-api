use crate::{
    errors::api_error::ApiError,
    interfaces::booking::{input::BookingInput, validated::ValidatedBooking},
};
use chrono::{DateTime, Duration, NaiveDate, Timelike, Utc};

impl BookingInput {
    pub fn validate(self, duration: i64, now: DateTime<Utc>) -> Result<ValidatedBooking, ApiError> {
        let customer = self.customer.trim().to_owned();
        if !(2..=60).contains(&customer.chars().count()) {
            return Err(ApiError::validation(
                "customer must contain 2–60 characters",
            ));
        }
        let start = DateTime::parse_from_rfc3339(&self.start_at)
            .map_err(|_| {
                ApiError::validation("startAt must be RFC3339 with an explicit UTC offset")
            })?
            .with_timezone(&Utc);
        let date = validate_day(&start.format("%Y-%m-%d").to_string(), now)?;
        let end = start + Duration::minutes(duration);
        if start <= now
            || start.second() != 0
            || start.nanosecond() != 0
            || !start.minute().is_multiple_of(30)
            || start.hour() < 9
            || end > date.and_hms_opt(18, 0, 0).unwrap().and_utc()
        {
            return Err(ApiError::validation(
                "Choose a future half-hour slot within 09:00–18:00 UTC",
            ));
        }
        Ok(ValidatedBooking {
            customer,
            service_id: self.service_id,
            professional_id: self.professional_id,
            start: start.timestamp(),
            end: end.timestamp(),
        })
    }
}

pub fn validate_day(raw: &str, now: DateTime<Utc>) -> Result<NaiveDate, ApiError> {
    let date = NaiveDate::parse_from_str(raw, "%Y-%m-%d")
        .map_err(|_| ApiError::validation("date must use YYYY-MM-DD"))?;
    if date.format("%Y-%m-%d").to_string() != raw
        || date < now.date_naive()
        || date > now.date_naive() + Duration::days(6)
    {
        return Err(ApiError::validation(
            "date must be within the next seven calendar days in UTC",
        ));
    }
    Ok(date)
}

pub fn overlaps(start: i64, end: i64, existing_start: i64, existing_end: i64) -> bool {
    start < existing_end && end > existing_start
}

#[cfg(test)]
mod tests {
    use super::*;
    fn now() -> DateTime<Utc> {
        "2026-12-18T08:00:00Z".parse().unwrap()
    }
    fn input(start: &str) -> BookingInput {
        BookingInput {
            customer: "Demo".into(),
            service_id: "cut".into(),
            professional_id: "alex".into(),
            start_at: start.into(),
        }
    }
    #[test]
    fn adjacent_intervals_do_not_conflict() {
        assert!(!overlaps(10, 20, 20, 30));
        assert!(overlaps(10, 21, 20, 30));
    }
    #[test]
    fn slots_require_grid_duration_and_future() {
        assert!(input("2026-12-18T09:00:00Z").validate(30, now()).is_ok());
        for time in [
            "2026-12-18T08:00:00Z",
            "2026-12-18T10:15:00Z",
            "2026-12-18T10:00:01Z",
            "2026-12-18T17:30:00Z",
        ] {
            assert!(input(time).validate(60, now()).is_err());
        }
    }
    #[test]
    fn explicit_offsets_are_normalized_and_horizon_is_bounded() {
        assert_eq!(
            input("2026-12-18T10:00:00+01:00")
                .validate(30, now())
                .unwrap()
                .start,
            input("2026-12-18T09:00:00Z")
                .validate(30, now())
                .unwrap()
                .start
        );
        assert!(validate_day("2026-12-25", now()).is_err());
        assert!(validate_day("2026-12-24", now()).is_ok());
    }
}
