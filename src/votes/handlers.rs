use axum::{
    Router,
    extract::{Path, State},
    routing::{get, post},
};

use crate::state::AppState;

use super::dto::CreateVoteRequest;

pub fn router() -> Router<AppState> {
    Router::new()
}
