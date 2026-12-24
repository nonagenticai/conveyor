---
document_id: "01a2805c-caac-71c1-aecd-fb392fe1c02e"
version: 1
title: "Epic — S05 Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE"
project: "S05"
unit: "S05"
category: "epic"
published_at: "2026-12-16T19:38:30.392596+00:00"
---

# Epic — S05 Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE

## Epic

replay a board export, win a two-client race and survive the 1k-card load — zero deltas on 1,000 cards, one 200 and one 412 with the current representation, p95 ≤ 120 ms at 20 rps, the exact webhook shape, SSE within 200 ms, and no second store

The project row `01a1d039-0d29-796d-967b-1e819a4dd40a` is `active` at version 16 (tranche 4, phase G). Plan: docs/plans/slices/S05-board.md

Acceptance is discharged by `acceptance/programme/S05.toml` and its executable capability check `S05-board-gate` (`scripts/check-s05-board-gate.py --self-test`): the named tests and harnesses exercise the declared gate clause by clause: replay a board export, win a two-client race and survive the 1k-card load — zero deltas on 1,000 cards, one 200 and one 412 with the current representation, p95 ≤ 120 ms at 20 rps, the exact webhook shape, SSE within 200 ms, and no second store

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| replay a board export | proved by the named executable tests, bound by `S05-board-gate` | `scripts/check-s05-board-gate.py --self-test` |
| win a two-client race and survive the 1k-card load — zero deltas on 1,000 cards | proved by the named executable tests, bound by `S05-board-gate` | `scripts/check-s05-board-gate.py --self-test` |
| one 200 and one 412 with the current representation | proved by the named executable tests, bound by `S05-board-gate` | `scripts/check-s05-board-gate.py --self-test` |
| p95 ≤ 120 ms at 20 rps | proved by the named executable tests, bound by `S05-board-gate` | `scripts/check-s05-board-gate.py --self-test` |
| the exact webhook shape | proved by the named executable tests, bound by `S05-board-gate` | `scripts/check-s05-board-gate.py --self-test` |
| SSE within 200 ms | proved by the named executable tests, bound by `S05-board-gate` | `scripts/check-s05-board-gate.py --self-test` |
| and no second store | proved by the named executable tests, bound by `S05-board-gate` | `scripts/check-s05-board-gate.py --self-test` |

## Enablers

- Execution: `scripts/check-s05-board-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_s05.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/S05.toml` (16 checks, 16 gate_checks).

- Live delivery contract `01a23cf8-f019-754c-8c33-d470ffab35cb` (version 2, status `live`).

- Phase-G compliance review `01a27fff-4a7e-7bb1-be36-1a961406dfa3` (level `compliant`), recorded under published delegation `01a2757e-5905-778d-bf46-25155d50a106`.

- Published record: 34 outputs for `S05` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/S05.json` and `docs/evidence/rework/S05/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 10 |
| Time criticality | 8 |
| Risk reduction / opportunity enablement | 10 |
| Job size | 5 |
| **WSJF** | **(10 + 8 + 10) / 5 = 5.6** |

The inputs are 1 accepted WBS deliverable(s): `01a223e8-99e0-73dc-8e5c-196b876e2c5e` — The board slice — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE.


## Dependencies

- needs `S03` Domain and schema — aggregates, state machines, baseline domain migration
- needs `S04` Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest


## Links

- Plan: `docs/plans/slices/S05-board.md`.

- Acceptance: `acceptance/programme/S05.toml`, `scripts/check-s05-board-gate.py`, `scripts/ci/tests/test_audit_s05.py`, evidence `docs/evidence/rework/S05.json`.

- Review and contract: review `01a27fff-4a7e-7bb1-be36-1a961406dfa3`, contract `01a23cf8-f019-754c-8c33-d470ffab35cb`.
