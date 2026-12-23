use crate::models::service::model::Service;
use serde::Serialize;
use serde_json::{Value, json};
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceView {
    pub id: String,
    pub name: String,
    pub minutes: i64,
    pub price_cents: i64,
}
impl From<Service> for ServiceView {
    fn from(p: Service) -> Self {
        Self {
            id: p.id,
            name: p.name,
            minutes: p.minutes,
            price_cents: p.price_cents,
        }
    }
}
pub fn list(items: Vec<Service>) -> Value {
    let items: Vec<ServiceView> = items.into_iter().map(Into::into).collect();
    json!({"services":items})
}
