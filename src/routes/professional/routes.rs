use crate::{AppState, controllers::professional::controller};
use axum::{Router, routing::get};
pub fn router() -> Router<AppState> {
    Router::new().route("/professionals", get(controller::list))
}
