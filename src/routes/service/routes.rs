use crate::{AppState, controllers::service::controller};
use axum::{Router, routing::get};
pub fn router() -> Router<AppState> {
    Router::new().route("/services", get(controller::list))
}
