pub mod env;
pub mod routes;
pub mod state;
pub mod test_helpers;
pub mod votes;

use axum::Router;
use state::AppState;
use tower_http::trace::TraceLayer;

pub fn app(state: AppState) -> Router {
    routes::router(state).layer(TraceLayer::new_for_http())
}
