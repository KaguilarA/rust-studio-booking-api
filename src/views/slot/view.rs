use crate::{
    errors::api_error::ApiError, interfaces::slot::query::SlotQuery, models::slot::model::Slot,
    views::booking::view::iso,
};
use serde_json::{Value, json};
pub fn list(query: SlotQuery, slots: Vec<Slot>) -> Result<Value, ApiError> {
    let slots:Vec<Value>=slots.into_iter().map(|s|Ok(json!({"startAt":iso(s.start)?,"endAt":iso(s.end)?,"available":s.reason.is_none(),"reason":s.reason}))).collect::<Result<_,ApiError>>()?;
    Ok(
        json!({"date":query.date,"timezone":"UTC","serviceId":query.service_id,"professionalId":query.professional_id,"slots":slots}),
    )
}
