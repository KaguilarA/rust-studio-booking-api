use crate::{AppState, controllers::slot::controller};
use axum::{Router, routing::get};
pub fn router() -> Router<AppState> {
    Router::new().route("/slots", get(controller::list))
}
