use anyhow::Result;
use mos_core::{DimensionScore, Language};
use regex::Regex;

#[derive(Debug, Clone)]
pub struct StaticAnalysisReport {
    pub readability: DimensionScore,
    pub performance: DimensionScore,
    pub recommendations: Vec<String>,
}

pub fn analyze(language: &Language, code: &str) -> Result<StaticAnalysisReport> {
    let lines: Vec<&str> = code.lines().collect();
    let total_lines = lines.len().max(1) as f32;

    let comment_ratio = lines
        .iter()
        .filter(|line| is_comment(language, line.trim()))
        .count() as f32
        / total_lines;

    let long_lines = lines.iter().filter(|line| line.len() > 100).count() as f32;
    let long_line_penalty = (long_lines / total_lines) * 30.0;

    let fn_count = count_functions(language, code) as f32;
    let complexity_count = count_complexity_tokens(language, code) as f32;

    let readability_score = (85.0 + comment_ratio * 25.0 - long_line_penalty).clamp(0.0, 100.0);

    let complexity_penalty = if fn_count > 0.0 {
        (complexity_count / fn_count) * 6.0
    } else {
        complexity_count * 2.0
    };

    let performance_score = (92.0 - complexity_penalty).clamp(0.0, 100.0);

    let mut recommendations = Vec::new();
    if comment_ratio < 0.08 {
        recommendations.push("Increase explanatory comments for complex sections.".to_string());
    }
    if long_lines > 0.0 {
        recommendations
            .push("Wrap long lines to improve maintainability and reviewability.".to_string());
    }
    if complexity_count > fn_count * 3.0 {
        recommendations
            .push("Refactor heavy branching/looping paths into smaller functions.".to_string());
    }

    Ok(StaticAnalysisReport {
        readability: DimensionScore {
            name: "readability".to_string(),
            score: readability_score,
            weight: 0.25,
            rationale: format!(
                "comment_ratio={:.2}, long_line_penalty={:.1}",
                comment_ratio, long_line_penalty
            ),
        },
        performance: DimensionScore {
            name: "performance".to_string(),
            score: performance_score,
            weight: 0.25,
            rationale: format!("functions={fn_count}, complexity_tokens={complexity_count}"),
        },
        recommendations,
    })
}

fn is_comment(language: &Language, line: &str) -> bool {
    match language {
        Language::Python => line.starts_with('#'),
        Language::Rust | Language::JavaScript | Language::TypeScript => {
            line.starts_with("//") || line.starts_with("/*")
        }
    }
}

fn count_functions(language: &Language, code: &str) -> usize {
    let pattern = match language {
        Language::Python => r"\bdef\s+\w+",
        Language::Rust => r"\bfn\s+\w+",
        Language::JavaScript | Language::TypeScript => r"\bfunction\s+\w+|=>",
    };
    Regex::new(pattern)
        .ok()
        .map(|re| re.find_iter(code).count())
        .unwrap_or_default()
}

fn count_complexity_tokens(language: &Language, code: &str) -> usize {
    let pattern = match language {
        Language::Python => r"\b(if|elif|for|while|except|match)\b",
        _ => r"\b(if|else|for|while|match|catch|loop)\b",
    };

    Regex::new(pattern)
        .ok()
        .map(|re| re.find_iter(code).count())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use mos_core::Language;

    use super::analyze;

    #[test]
    fn static_analysis_scores_are_bounded() {
        let input = "fn solve() { if true { for i in 0..5 { println!(\"{i}\"); } } }";
        let report = analyze(&Language::Rust, input).expect("analysis should succeed");

        assert!((0.0..=100.0).contains(&report.readability.score));
        assert!((0.0..=100.0).contains(&report.performance.score));
    }
}
