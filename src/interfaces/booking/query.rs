use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookingQuery {
    pub professional_id: Option<String>,
    pub date: Option<String>,
    pub limit: Option<i64>,
    #[serde(default)]
    pub offset: i64,
}
