use crate::{errors::api_error::ApiError, models::booking::model::Booking};
use chrono::{DateTime, SecondsFormat};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookingView {
    pub id: String,
    pub customer: String,
    pub service_id: String,
    pub professional_id: String,
    pub start_at: String,
    pub end_at: String,
}

impl TryFrom<Booking> for BookingView {
    type Error = ApiError;
    fn try_from(row: Booking) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            customer: row.customer,
            service_id: row.service_id,
            professional_id: row.professional_id,
            start_at: iso(row.start_at)?,
            end_at: iso(row.end_at)?,
        })
    }
}

pub fn iso(timestamp: i64) -> Result<String, ApiError> {
    DateTime::from_timestamp(timestamp, 0)
        .map(|date| date.to_rfc3339_opts(SecondsFormat::Millis, true))
        .ok_or_else(|| ApiError::validation("Invalid timestamp"))
}

pub fn page(
    bookings: Vec<Booking>,
    total: i64,
    limit: i64,
    offset: i64,
) -> Result<Value, ApiError> {
    let bookings: Vec<BookingView> = bookings
        .into_iter()
        .map(TryInto::try_into)
        .collect::<Result<_, _>>()?;
    Ok(json!({"bookings":bookings,"total":total,"limit":limit,"offset":offset}))
}
