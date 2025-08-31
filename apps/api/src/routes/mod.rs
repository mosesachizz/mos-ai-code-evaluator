use axum::{extract::State, http::StatusCode, Json};
use mos_core::{EvaluationRequest, EvaluationSummary};
use serde_json::{json, Value};

use crate::state::AppState;

pub async fn health() -> Json<Value> {
    Json(json!({"status": "ok"}))
}

pub async fn create_evaluation(
    State(state): State<AppState>,
    Json(payload): Json<EvaluationRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let result = state
        .evaluation_service
        .evaluate(payload)
        .await
        .map_err(internal_error)?;

    state.metrics.record(result.overall_score);

    Ok(Json(json!(result)))
}

pub async fn metrics(State(state): State<AppState>) -> Json<EvaluationSummary> {
    Json(state.metrics.snapshot())
}

fn internal_error(error: anyhow::Error) -> (StatusCode, Json<Value>) {
    tracing::error!(?error, "Request failed");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"error": error.to_string()})),
    )
}
