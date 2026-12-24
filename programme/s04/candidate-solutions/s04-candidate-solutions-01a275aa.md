---
document_id: "01a275aa-efce-70fd-b295-9e41dc1a9a46"
version: 1
title: "S04 — Candidate solutions"
project: "S04"
unit: "S04"
category: "candidate-solutions"
published_at: "2026-12-14T17:51:23.268195+00:00"
---

# S04 — Candidate solutions

## Candidates

1. Hand-written per-transport routes.
2. One ActionSpec registry with a derive macro (chosen).
3. Code generation at build time from a separate DSL.

Three candidates were considered for S04's solution concept: candidate 1 is hand-written per-transport routes; candidate 2 is one ActionSpec registry with a derive macro, and it is the chosen path; candidate 3 is code generation at build time from a separate DSL. The list records the candidates considered before the choice of candidate 2.

## Criteria

One source of truth; no drift between transports; the lock pins the served spec; the invocation
path audits.

The candidates were weighed against four criteria: one source of truth; no drift between transports; the lock pins the served spec; and the invocation path audits. These are the measures a candidate for S04 must meet, so a candidate that fails any one of them does not satisfy the solution concept.

## Options rejected

Candidate 1 drifts and forks the audit path. Candidate 3 adds a second language surface without
removing the registry. Candidate 2 is the shipped path.

Candidate 1 was rejected because it drifts and forks the audit path. Candidate 3 was rejected because it adds a second language surface without removing the registry. Candidate 2 — one ActionSpec registry with a derive macro — is the chosen and shipped path, and the rejected options remain recorded here so the choice can be read against the criteria.
