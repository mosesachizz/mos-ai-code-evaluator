mod routes;
mod services;
mod state;
mod telemetry;

use std::net::SocketAddr;

use axum::Router;
use routes::{create_evaluation, health, metrics};
use state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    telemetry::init();

    let state = AppState::new();

    let app = Router::new()
        .route("/health", axum::routing::get(health))
        .route(
            "/api/v1/evaluations",
            axum::routing::post(create_evaluation),
        )
        .route("/api/v1/metrics", axum::routing::get(metrics))
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!(%addr, "Starting MOS API server");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
