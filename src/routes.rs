use axum::{Router, routing::get};

use crate::state::AppState;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .merge(crate::votes::handlers::router())
        .with_state(state)
}

async fn health() -> &'static str {
    "ok"
}
