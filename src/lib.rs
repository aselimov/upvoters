pub mod env;
pub mod routes;
pub mod state;
pub mod test_helpers;
pub mod votes;

use axum::Router;
use axum::http::{HeaderValue, Method, header};
use state::AppState;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

pub fn app(state: AppState) -> Router {
    let origins: Vec<HeaderValue> = state
        .env
        .allowed_origins
        .iter()
        .map(|o| o.parse().expect("Invalid origin in ALLOWED_ORIGINS"))
        .collect();
    let cors = CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([Method::GET, Method::POST, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE])
        .allow_credentials(true);

    routes::router(state)
        .layer(TraceLayer::new_for_http())
        .layer(cors)
}
