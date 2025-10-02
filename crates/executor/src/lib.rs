use std::time::Duration;

use anyhow::Result;
use async_trait::async_trait;
use mos_core::{DimensionScore, Language};

#[derive(Debug, Clone)]
pub struct ExecutionReport {
    pub correctness: DimensionScore,
    pub recommendations: Vec<String>,
}

#[async_trait]
pub trait TestExecutor: Send + Sync {
    async fn evaluate(
        &self,
        language: &Language,
        code: &str,
        tests: Option<&str>,
    ) -> Result<ExecutionReport>;
}

#[derive(Debug, Default)]
pub struct SimulatedExecutor;

#[async_trait]
impl TestExecutor for SimulatedExecutor {
    async fn evaluate(
        &self,
        language: &Language,
        code: &str,
        tests: Option<&str>,
    ) -> Result<ExecutionReport> {
        tokio::time::sleep(Duration::from_millis(20)).await;

        let assert_count = tests
            .map(|t| t.matches("assert").count() + t.matches("expect(").count())
            .unwrap_or_default() as f32;

        let panic_markers = code.matches("panic!").count() as f32;
        let todo_markers = code.matches("TODO").count() as f32;

        let language_bias = match language {
            Language::Rust => 6.0,
            Language::TypeScript | Language::Python => 4.0,
            Language::JavaScript => 3.0,
        };

        let test_bonus = (assert_count * 4.0).min(30.0);
        let penalties = panic_markers * 10.0 + todo_markers * 7.0;
        let score = (62.0 + language_bias + test_bonus - penalties).clamp(0.0, 100.0);

        let mut recommendations = Vec::new();
        if tests.is_none() {
            recommendations.push(
                "Provide explicit tests to increase confidence in correctness score.".to_string(),
            );
        }
        if todo_markers > 0.0 {
            recommendations
                .push("Resolve TODO markers before shipping generated code.".to_string());
        }

        Ok(ExecutionReport {
            correctness: DimensionScore {
                name: "correctness".to_string(),
                score,
                weight: 0.5,
                rationale: format!(
                    "assertions={assert_count}, panic_markers={panic_markers}, todos={todo_markers}"
                ),
            },
            recommendations,
        })
    }
}
