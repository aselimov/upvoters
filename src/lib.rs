pub mod routes;
pub mod votes;

use axum::Router;
use tower_http::trace::TraceLayer;

pub fn app() -> Router {
    routes::router().layer(TraceLayer::new_for_http())
}
