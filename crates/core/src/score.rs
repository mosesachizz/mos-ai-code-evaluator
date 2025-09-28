use crate::{DimensionScore, EvaluationResult};

pub fn weighted_total(scores: &[DimensionScore]) -> f32 {
    let numerator: f32 = scores.iter().map(|d| d.score * d.weight).sum();
    let denominator: f32 = scores.iter().map(|d| d.weight).sum();

    if denominator <= f32::EPSILON {
        return 0.0;
    }

    (numerator / denominator).clamp(0.0, 100.0)
}

pub fn finalize(mut result: EvaluationResult) -> EvaluationResult {
    result.overall_score = weighted_total(&result.dimension_scores);
    result
}

#[cfg(test)]
mod tests {
    use crate::DimensionScore;

    use super::weighted_total;

    #[test]
    fn computes_weighted_score() {
        let scores = vec![
            DimensionScore {
                name: "correctness".to_string(),
                score: 90.0,
                weight: 0.5,
                rationale: String::new(),
            },
            DimensionScore {
                name: "performance".to_string(),
                score: 80.0,
                weight: 0.3,
                rationale: String::new(),
            },
            DimensionScore {
                name: "readability".to_string(),
                score: 70.0,
                weight: 0.2,
                rationale: String::new(),
            },
        ];

        let total = weighted_total(&scores);
        assert!((total - 83.0).abs() < 0.01);
    }
}
