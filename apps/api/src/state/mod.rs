use std::sync::{Arc, Mutex};

use mos_core::EvaluationSummary;

use crate::services::EvaluationService;

#[derive(Clone)]
pub struct AppState {
    pub evaluation_service: EvaluationService,
    pub metrics: MetricsStore,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            evaluation_service: EvaluationService::new(),
            metrics: MetricsStore::default(),
        }
    }
}

#[derive(Clone, Default)]
pub struct MetricsStore {
    state: Arc<Mutex<Vec<f32>>>,
}

impl MetricsStore {
    pub fn record(&self, score: f32) {
        if let Ok(mut scores) = self.state.lock() {
            scores.push(score);
        }
    }

    pub fn snapshot(&self) -> EvaluationSummary {
        let Ok(scores) = self.state.lock() else {
            return EvaluationSummary {
                average_score: 0.0,
                p95_score: 0.0,
                total_evaluations: 0,
            };
        };

        if scores.is_empty() {
            return EvaluationSummary {
                average_score: 0.0,
                p95_score: 0.0,
                total_evaluations: 0,
            };
        }

        let mut sorted = scores.clone();
        sorted.sort_by(|a, b| a.total_cmp(b));

        let sum: f32 = sorted.iter().sum();
        let avg = sum / sorted.len() as f32;
        let p95_idx = ((sorted.len() as f32) * 0.95).ceil() as usize - 1;
        let p95 = sorted[p95_idx];

        EvaluationSummary {
            average_score: avg,
            p95_score: p95,
            total_evaluations: sorted.len() as u64,
        }
    }
}
