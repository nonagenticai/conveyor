---
document_id: "01a2759a-8b72-7506-b887-7edb91e1813c"
version: 1
title: "T18 — Evidence (record completed, 2026-12-04)"
project: "T18"
unit: ""
category: "evidence"
published_at: "2026-12-14T17:45:54.534260+00:00"
---

# T18 — Evidence

## Claim

The real V2 UI exists at the delivered head: the ten destination routes, their browser specs, the
L1–L4 delivery view and the coverage instrument are present, and the coverage record reports every
destination as `exists`.

## Evidence

- The route registry and shell: `apps/web/src/app.rs` — the ten V2 destination routes, the sidebar
  and the top bar.
- The destination specs: `apps/web/e2e/{organisation,procedures,authoring,portfolio,programme,adm,plan,improve,operations,tools,execution}.spec.ts`,
  run by `web.yml`.
- The coverage instrument: `scripts/build-v2-coverage.py --check`; `docs/evidence/v2-coverage.json`
  carries 11 of 11 destination rows `exists` and the record is current at this head.
- The five delivered units: #562 (PR #603), #563 (PR #618), #564 (PR #631), #565 (PR #702), #566
  (PR #818) — all merged, and the T12 organisation loop has its UI acceptance spec.
- The contracts: the live Statement of Architecture Work and delivery contract are board-approved,
  and the Phase-G compliance review on the live contract is recorded at level `consistent`.

## Verification

- `python3 scripts/build-v2-coverage.py --check` exits zero and reports every destination `exists`.
- `web.yml` runs the destination specs on the delivered head; a red spec reds the web gate.
- The coverage instrument also runs in the design-pack job, so a stale coverage record fails CI.

## Links

- Closure review: `01a23fc7-92b6-72d5-89f8-b1e1b5f6909d` (published 2026-12-04).
- Live delivery contract: `01a23d06-cafb-746b-be63-93a037f8aeaf` (board-approved; approval
  `01a23d06-d3ab-78b8-ae98-3752eec94914`).
- Phase-G compliance review on the live contract: `01a23fc7-8728-738e-8f56-c4993ebcdd26`.

## Gap

The plan's four-state assertion (empty, error, happy, one refusal) is not uniform: the spec test
names carry no empty-state case for Organisation, Procedures, Authoring and Improve. The
no-production-fixture condition is asserted by the portfolio, programme and ADM specs, not by a
destination-generic check. Both are recorded as open items in the closure review, not claimed as
passes.
