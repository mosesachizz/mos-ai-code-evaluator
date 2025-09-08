use std::sync::Arc;

use anyhow::Result;
use chrono::Utc;
use mos_analyzer::analyze;
use mos_core::{finalize, EvaluationRequest, EvaluationResult};
use mos_executor::{SimulatedExecutor, TestExecutor};
use uuid::Uuid;

#[derive(Clone)]
pub struct EvaluationService {
    executor: Arc<dyn TestExecutor>,
}

impl EvaluationService {
    pub fn new() -> Self {
        Self {
            executor: Arc::new(SimulatedExecutor),
        }
    }

    pub async fn evaluate(&self, request: EvaluationRequest) -> Result<EvaluationResult> {
        let static_report = analyze(&request.language, &request.generated_code)?;
        let execution_report = self
            .executor
            .evaluate(
                &request.language,
                &request.generated_code,
                request.tests.as_deref(),
            )
            .await?;

        let mut recommendations = Vec::new();
        recommendations.extend(static_report.recommendations);
        recommendations.extend(execution_report.recommendations);

        let result = EvaluationResult {
            evaluation_id: Uuid::new_v4(),
            received_at: Utc::now(),
            overall_score: 0.0,
            dimension_scores: vec![
                execution_report.correctness,
                static_report.performance,
                static_report.readability,
            ],
            recommendations,
        };

        Ok(finalize(result))
    }
}
