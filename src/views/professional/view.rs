use crate::models::professional::model::Professional;
use serde::Serialize;
use serde_json::{Value, json};
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfessionalView {
    pub id: String,
    pub name: String,
}
impl From<Professional> for ProfessionalView {
    fn from(p: Professional) -> Self {
        Self {
            id: p.id,
            name: p.name,
        }
    }
}
pub fn list(items: Vec<Professional>) -> Value {
    let items: Vec<ProfessionalView> = items.into_iter().map(Into::into).collect();
    json!({"professionals":items})
}
