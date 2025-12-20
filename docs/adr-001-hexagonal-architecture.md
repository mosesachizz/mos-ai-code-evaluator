# ADR-001: Hexagonal boundaries for the evaluation engine

## Status
Accepted

## Context
The evaluator combines static analysis, dynamic test scoring, and API orchestration. We need to keep domain logic isolated from infrastructure concerns.

## Decision
Use separate crates for domain (`mos-core`), analysis (`mos-analyzer`), execution (`mos-executor`), and delivery (`mos-api`).

## Consequences
- Domain scoring can be reused by batch workers.
- API and executor implementations remain swappable.
- Additional language runners can be introduced with new executor adapters.
