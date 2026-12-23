#[derive(Clone, Debug, sqlx::FromRow)]
pub struct Service {
    pub id: String,
    pub name: String,
    pub minutes: i64,
    pub price_cents: i64,
}
