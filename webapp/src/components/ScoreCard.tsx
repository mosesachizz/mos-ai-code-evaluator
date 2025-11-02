import type { EvaluationResult } from '../lib/api'

interface ScoreCardProps {
  result: EvaluationResult
}

export function ScoreCard({ result }: ScoreCardProps) {
  return (
    <section>
      <h2>Evaluation Result</h2>
      <p><strong>Overall Score:</strong> {result.overall_score.toFixed(2)}</p>
      <ul>
        {result.dimension_scores.map((dimension) => (
          <li key={dimension.name}>
            {dimension.name}: {dimension.score.toFixed(2)} ({dimension.rationale})
          </li>
        ))}
      </ul>
      <h3>Recommendations</h3>
      <ul>
        {result.recommendations.map((item) => (
          <li key={item}>{item}</li>
        ))}
      </ul>
    </section>
  )
}
