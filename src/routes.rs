use axum:: {routing::get, Router};

use crate::handlers::{consumers};
use crate::states::AppState;


pub fn app(state: AppState) -> Router{
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/consumers", get(consumers::get_all).post(consumers::create_consumer))
        .route("/consumers/{id}", get(consumers::create_consumer).delete(consumers::delete_consumer).patch(consumers::create_consumer))
        .with_state(state)
}

async fn root() -> & 'static str {
    "server available"
}

async fn health() -> & 'static str {
    "server healthy"
}