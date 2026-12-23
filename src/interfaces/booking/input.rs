use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BookingInput {
    pub customer: String,
    pub service_id: String,
    pub professional_id: String,
    pub start_at: String,
}
