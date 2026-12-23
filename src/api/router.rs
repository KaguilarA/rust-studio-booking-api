use crate::AppState;
use axum::{Router, http::HeaderValue};
use sqlx::SqlitePool;

pub fn app(pool: SqlitePool, origin: HeaderValue) -> Router {
    app_with_clock(pool, origin, chrono::Utc::now)
}
pub fn app_with_clock(
    pool: SqlitePool,
    origin: HeaderValue,
    now: fn() -> chrono::DateTime<chrono::Utc>,
) -> Router {
    crate::routes::system::routes::router()
        .merge(crate::routes::booking::routes::router())
        .merge(crate::routes::slot::routes::router())
        .merge(crate::routes::service::routes::router())
        .merge(crate::routes::professional::routes::router())
        .fallback(crate::controllers::system::controller::not_found)
        .method_not_allowed_fallback(crate::controllers::system::controller::method_not_allowed)
        .with_state(AppState { pool, now })
        .layer(crate::middlewares::http::body_limit())
        .layer(crate::middlewares::http::cors(origin))
        .layer(crate::middlewares::http::trace())
}
