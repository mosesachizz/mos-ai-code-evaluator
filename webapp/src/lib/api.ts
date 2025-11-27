export type Language = 'rust' | 'python' | 'javascript' | 'typescript'

export interface EvaluationRequest {
  prompt: string
  language: Language
  generated_code: string
  tests?: string
}

export interface DimensionScore {
  name: string
  score: number
  weight: number
  rationale: string
}

export interface EvaluationResult {
  evaluation_id: string
  received_at: string
  overall_score: number
  dimension_scores: DimensionScore[]
  recommendations: string[]
}

const API_BASE = import.meta.env.VITE_API_BASE ?? 'http://localhost:8080'

export async function evaluateCode(payload: EvaluationRequest): Promise<EvaluationResult> {
  const response = await fetch(`${API_BASE}/api/v1/evaluations`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(payload)
  })

  if (!response.ok) {
    throw new Error(`API request failed with status ${response.status}`)
  }

  return response.json()
}
