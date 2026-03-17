use std::sync::Arc;

use axum::{Router, routing::get};

use crate::votes::{repository::VoteRepository, service::VoteService};

pub fn router() -> Router {
    let vote_service = Arc::new(VoteService::new(VoteRepository::new()));

    Router::new()
        .route("/health", get(health))
        .merge(crate::votes::handlers::router(vote_service))
}

async fn health() -> &'static str {
    "ok"
}
