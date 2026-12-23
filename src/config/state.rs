use sqlx::SqlitePool;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub now: fn() -> chrono::DateTime<chrono::Utc>,
}
