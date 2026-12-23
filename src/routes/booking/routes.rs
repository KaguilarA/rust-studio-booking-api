use crate::{AppState, controllers::booking::controller};
use axum::{Router, routing::get};
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/bookings", get(controller::list).post(controller::create))
        .route(
            "/bookings/{id}",
            get(controller::find).delete(controller::cancel),
        )
}
