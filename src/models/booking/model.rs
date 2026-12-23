#[derive(Debug, sqlx::FromRow)]
pub struct Booking {
    pub id: String,
    pub customer: String,
    pub service_id: String,
    pub professional_id: String,
    pub start_at: i64,
    pub end_at: i64,
}
