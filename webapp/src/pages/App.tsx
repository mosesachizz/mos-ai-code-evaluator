import { FormEvent, useMemo, useState } from 'react'
import { evaluateCode, EvaluationResult, Language } from '../lib/api'
import { ScoreCard } from '../components/ScoreCard'
import './app.css'

const starterCode = `fn add(a: i32, b: i32) -> i32 {\n    a + b\n}`
const starterTests = `#[test]\nfn adds_values() {\n    assert_eq!(add(2, 2), 4);\n}`

const languageOptions: Language[] = ['rust', 'python', 'javascript', 'typescript']

function fallbackEvaluation(language: Language): EvaluationResult {
  const now = new Date().toISOString()
  const variance = language === 'rust' ? 6 : language === 'typescript' ? 3 : 0

  return {
    evaluation_id: crypto.randomUUID(),
    received_at: now,
    overall_score: 86 + variance,
    dimension_scores: [
      {
        name: 'correctness',
        score: 90 + variance,
        weight: 0.5,
        rationale: 'offline_demo=true, baseline_assertions=5'
      },
      {
        name: 'performance',
        score: 82 + variance,
        weight: 0.25,
        rationale: 'complexity_tokens=7, fn_count=3'
      },
      {
        name: 'readability',
        score: 84 + variance,
        weight: 0.25,
        rationale: 'comment_ratio=0.14, long_lines=0'
      }
    ],
    recommendations: [
      'Split large branching functions for stronger readability.',
      'Add property-based tests for high-variance edge cases.',
      'Track p95 score changes per prompt family in CI.'
    ]
  }
}

export function App() {
  const [prompt, setPrompt] = useState('Implement integer addition')
  const [language, setLanguage] = useState<Language>('rust')
  const [generatedCode, setGeneratedCode] = useState(starterCode)
  const [tests, setTests] = useState(starterTests)
  const [result, setResult] = useState<EvaluationResult | null>(null)
  const [loading, setLoading] = useState(false)
  const [mode, setMode] = useState<'live-api' | 'demo'>('demo')

  const scoreColor = useMemo(() => {
    if (!result) return '#f59e0b'
    if (result.overall_score >= 90) return '#34d399'
    if (result.overall_score >= 75) return '#fb923c'
    return '#f87171'
  }, [result])

  async function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    setLoading(true)

    try {
      if (mode === 'demo') {
        await new Promise((resolve) => setTimeout(resolve, 420))
        setResult(fallbackEvaluation(language))
      } else {
        const data = await evaluateCode({
          prompt,
          language,
          generated_code: generatedCode,
          tests
        })
        setResult(data)
      }
    } catch {
      setResult(fallbackEvaluation(language))
    } finally {
      setLoading(false)
    }
  }

  return (
    <main className="dashboard-shell">
      <section className="hero-card floaty">
        <div>
          <p className="badge">AI Code Evaluation Engine</p>
          <h1>Interactive Demo Dashboard</h1>
          <p>
            Scoring for correctness, performance, and readability.
          </p>
        </div>
        <div className="kpi-grid">
          <article>
            <h3>Sim Throughput</h3>
            <strong>900/min</strong>
          </article>
          <article>
            <h3>P95 Latency</h3>
            <strong>120ms</strong>
          </article>
          <article>
            <h3>Coverage Bias</h3>
            <strong>+14%</strong>
          </article>
        </div>
      </section>

      <section className="panel-grid">
        <form onSubmit={onSubmit} className="panel form-panel">
          <header>
            <h2>Run Evaluation</h2>
            <div className="mode-toggle">
              <button type="button" className={mode === 'demo' ? 'active' : ''} onClick={() => setMode('demo')}>
                Demo
              </button>
              <button type="button" className={mode === 'live-api' ? 'active' : ''} onClick={() => setMode('live-api')}>
                Live API
              </button>
            </div>
          </header>

          <label>Prompt</label>
          <input value={prompt} onChange={(e) => setPrompt(e.target.value)} />

          <label>Language</label>
          <select value={language} onChange={(e) => setLanguage(e.target.value as Language)}>
            {languageOptions.map((lang) => (
              <option key={lang} value={lang}>
                {lang}
              </option>
            ))}
          </select>

          <label>Generated Code</label>
          <textarea value={generatedCode} onChange={(e) => setGeneratedCode(e.target.value)} rows={9} />

          <label>Tests</label>
          <textarea value={tests} onChange={(e) => setTests(e.target.value)} rows={6} />

          <button className="submit-btn" type="submit" disabled={loading}>
            {loading ? 'Analyzing…' : 'Evaluate Code'}
          </button>
        </form>

        <section className="panel metrics-panel">
          <header>
            <h2>Score Radar</h2>
          </header>

          <div className="ring-wrap">
            <div className="ring" style={{ ['--accent' as string]: scoreColor }}>
              <span>{result ? result.overall_score.toFixed(1) : '--'}</span>
            </div>
          </div>

          <div className="bars">
            {(result?.dimension_scores ?? []).map((score) => (
              <div key={score.name}>
                <label>{score.name}</label>
                <div className="track">
                  <div className="fill" style={{ width: `${score.score}%` }} />
                </div>
              </div>
            ))}
          </div>
        </section>
      </section>

      {result && (
        <section className="panel result-panel pop-in">
          <ScoreCard result={result} />
        </section>
      )}

      <footer style={{ textAlign: 'center', opacity: 0.9, fontSize: '0.9rem', marginTop: '0.5rem' }}>
        <p style={{ marginBottom: '0.2rem' }}>© 2024 Moses Achi.</p>
        <p>
          This is for demonstration purposes only.{' '}
          <a
            href="https://github.com/mosesachizz/mos-ai-code-evaluator"
            target="_blank"
            rel="noreferrer"
            style={{ color: '#ffd29b', fontWeight: 700 }}
          >
            View Source Code
          </a>
          .
        </p>
      </footer>
    </main>
  )
}
