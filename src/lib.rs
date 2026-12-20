pub mod db;
pub mod domain;
pub mod error;
pub mod repository;
pub mod routes;

use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{HeaderValue, Method, header},
    routing::get,
};
use sqlx::SqlitePool;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub now: fn() -> chrono::DateTime<chrono::Utc>,
}

pub fn app(pool: SqlitePool, origin: HeaderValue) -> Router {
    app_with_clock(pool, origin, chrono::Utc::now)
}
pub fn app_with_clock(
    pool: SqlitePool,
    origin: HeaderValue,
    now: fn() -> chrono::DateTime<chrono::Utc>,
) -> Router {
    routes::router()
        .route(
            "/health",
            get(|| async { axum::Json(serde_json::json!({"status":"ok"})) }),
        )
        .route(
            "/openapi.json",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "application/json")],
                    include_str!("../openapi.json"),
                )
            }),
        )
        .fallback(error::not_found)
        .method_not_allowed_fallback(error::method_not_allowed)
        .with_state(AppState { pool, now })
        .layer(DefaultBodyLimit::max(32 * 1024))
        .layer(
            CorsLayer::new()
                .allow_origin(origin)
                .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
                .allow_headers([header::CONTENT_TYPE]),
        )
        .layer(TraceLayer::new_for_http())
}
