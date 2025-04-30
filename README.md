# Fullstack Machine Output Scoring Engine (MOS Engine)

A production-style full-stack platform, built with Rust-first architecture, that evaluates AI-generated code across **correctness**, **performance**, and **readability**. It combines static analysis heuristics with simulated test-execution signals and exposes scoring workflows via an HTTP API and a recruiter-focused animated dashboard.

<a href="https://mosesachizz.github.io/mos-ai-code-evaluator/">
  <img src="/images/app-image.png" width="100%" />
</a>

---

🔗 **[Live Demo](https://mosesachizz.github.io/mos-ai-code-evaluator/)**

</div>

> **Note:** - This dashboard is for demonstration purposes only.

---

## Project Title and Summary
**Machine Output Scoring Engine (MOS Engine)** is a full-stack, Rust-major project for evaluating AI-generated code quality with deterministic scoring, recommendation generation, and an interactive GitHub Pages live demo.

## Problem Statement
AI-generated code can look plausible while silently failing on edge cases, performance constraints, or maintainability standards. Engineering teams need a repeatable way to quantify quality and provide machine-actionable feedback loops.

## Solution
MOS Engine ingests generated code and optional test suites, runs analyzers, computes weighted scores, and returns rich recommendations. The architecture separates domain scoring, static analysis, execution adapters, and delivery layers to support future expansion to new languages and runtime sandboxes.

## Tech Stack
- Rust 2021 (workspace, Axum, Tokio, Tracing)
- TypeScript + React + Vite (animated dashboard UI)
- Docker / Docker Compose
- GitHub Actions CI + GitHub Pages deployment

## Architecture Diagram
```mermaid
flowchart LR
    U[Frontend: React Dashboard] -->|POST /api/v1/evaluations| A[API Layer: Axum]
    A --> S[Evaluation Service]
    S --> SA[Static Analyzer Crate]
    S --> EX[Test Executor Crate]
    SA --> D[Domain Model + Scoring]
    EX --> D
    D --> A
    A --> U
    A --> M[In-Memory Metrics Store]
```

## Architecture Decisions
1. **Hexagonal boundaries via workspace crates**: domain and scoring in `mos-core`, analyzers in `mos-analyzer`, execution adapters in `mos-executor`, transport in `mos-api`.
2. **Scoring is deterministic and auditable**: each dimension includes rationale and weight metadata.
3. **Adapters are swappable**: `TestExecutor` trait enables real sandbox runners or language-specific executors.
4. **Operational-first design**: structured JSON logging, CI checks, Dockerized startup, and Pages deployment for demo visibility.

## Key Features
- Unified scoring across correctness/performance/readability.
- Actionable recommendation generation.
- HTTP API for integrations and automation.
- Live demo dashboard with animated KPI and score visuals.

```rust
pub async fn evaluate(&self, request: EvaluationRequest) -> Result<EvaluationResult> {
    let static_report = analyze(&request.language, &request.generated_code)?;
    let execution_report = self
        .executor
        .evaluate(&request.language, &request.generated_code, request.tests.as_deref())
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
```
This flow demonstrates composition over inheritance, clean dependency inversion through trait-based executors, deterministic scoring finalization, and explicit metadata for traceability.

## Scalability Considerations
- Trait-driven executors allow horizontal scaling via worker pools.
- Stateless API process supports load-balanced replicas.
- In-memory metrics interface can be replaced with Redis/ClickHouse adapters.
- Workspace crate boundaries support independent optimization and benchmarking.

## Security Considerations
- Execution logic abstracted to enable hardened sandbox backends.
- Strict JSON request/response contracts reduce ambiguity.
- Environment variable configuration and containerized deployment path.
- Production recommendation: isolate execution workers with seccomp/gVisor/Firecracker.

## Observability
- Structured JSON logs (`tracing_subscriber`) with environment-based filters.
- Metrics endpoint (`/api/v1/metrics`) returns average/p95/volume.
- CI pipeline enforces format/lint/test quality gates.

## Simulated Throughput Metrics
- Target concurrency: `MAX_EVALUATION_CONCURRENCY=32`
- Average simulated evaluation latency: ~20–60 ms/request
- Estimated single-instance throughput: 500–900 eval/min (simulation mode)
- P95 latency under moderate load: < 120 ms (simulation mode)

## Results (Key Metrics / Outcomes)
- Deterministic weighted scoring model with per-dimension rationale.
- API supports end-to-end evaluation workflow for multiple languages.
- Interactive dashboard provides immediate quality feedback and recruiter-ready visual storytelling.
- CI and Pages deployment support continuous validation and public demo accessibility.

## detailed Setup Instructions
1. Clone repository and copy environment configuration:
   ```bash
   cp .env.example .env
   ```
2. Start API locally:
   ```bash
   cargo run -p mos-api
   ```
3. Start web app:
   ```bash
   cd webapp
   npm install
   npm run dev
   ```
4. Build dashboard for GitHub Pages:
   ```bash
   cd webapp
   npm run build
   ```
5. Validate Rust workspace tests:
   ```bash
   cargo test --workspace
   ```
6. Run using Docker Compose:
   ```bash
   docker compose up --build
   ```

## Future Improvements
- Real sandboxed code execution per language with resource quotas.
- Persistent storage for evaluations and longitudinal model quality trends.
- Authentication, tenant isolation, and signed evaluation artifacts.
- LLM feedback loop that proposes refactors from low-scoring dimensions.

## Repository Structure
```text
mos-ai-code-evaluator
├── .github/
│   └── workflows/
│       ├── ci.yml
│       └── deploy-pages.yml
├── apps/
│   └── api/
│       ├── src/
│       │   ├── routes/
│       │   │   └── mod.rs
│       │   ├── services/
│       │   │   └── mod.rs
│       │   ├── state/
│       │   │   └── mod.rs
│       │   ├── telemetry/
│       │   │   └── mod.rs
│       │   └── main.rs
│       └── Cargo.toml
├── crates/
│   ├── analyzer/
│   │   ├── src/
│   │   │   └── lib.rs
│   │   └── Cargo.toml
│   ├── core/
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── model.rs
│   │   │   └── score.rs
│   │   └── Cargo.toml
│   └── executor/
│       ├── src/
│       │   └── lib.rs
│       └── Cargo.toml
├── docs/
│   └── adr-001-hexagonal-architecture.md
├── images/
│   └── app-image.png
├── scripts/
│   └── dev.sh
├── webapp/
│   ├── src/
│   │   ├── components/
│   │   │   └── ScoreCard.tsx
│   │   ├── lib/
│   │   │   └── api.ts
│   │   ├── pages/
│   │   │   ├── App.tsx
│   │   │   └── app.css
│   │   └── main.tsx
│   ├── index.html
│   ├── package-lock.json
│   ├── package.json
│   ├── tsconfig.app.json
│   ├── tsconfig.json
│   └── vite.config.ts
├── .env.example
├── .gitignore
├── .gitkeep
├── Cargo.lock
├── Cargo.toml
├── Dockerfile
├── LICENSE
├── README.md
└── docker-compose.yml
```

---

## License
This project is licensed under the **MIT License** - see the [LICENSE](LICENSE) file for details.