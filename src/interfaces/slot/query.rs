use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotQuery {
    pub date: String,
    pub service_id: String,
    pub professional_id: String,
}
