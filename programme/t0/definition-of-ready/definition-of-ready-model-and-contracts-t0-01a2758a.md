---
document_id: "01a2758a-1dd0-714e-80e9-92ea0d3a7b50"
version: 1
title: "Definition of ready — Model and contracts (T0)"
project: "T0"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:33:41.278462+00:00"
---

# Definition of ready — Model and contracts (T0)

## Independent

T0 heads the dependency chain. Its only blocked-by, #57, merged `7919b8e`, and the T0 board, its card and the process catalogue were live before the claim; T1, T2 and T3 are blocked by T0 (SPEC §12). The six parts — schema, release hash and stale refusal, actions, seed, snapshot, decision types and the Executor seam — land in one branch and one PR. The deliberately shared seam, `insert_run_tx` and the domain `Run`, is where the pin recording and the stale refusal must sit; it is not a second concept.

## Negotiable

The outcome is fixed: the organisation spine as real rows, the immutable release pinned by a binding, the stale refusal, the decision-ladder types and the Executor seam. The shape was settled at delivery. The V1 `procedure` table was already `process`, and the new `procedure` is the SOP. The migration renumbered from the expected 39 to `0040_organisation.sql` because `0039_document_outputs.sql` took the slot. The planned `organisation_authz.rs` viewer test landed as the 403 arm of `a_binding_without_an_executor_is_422_and_a_viewer_is_403` instead.

## Valuable

T0 removes the named gap. Before it, no `industry`, `job_catalogue`, `job_release` or `job_binding` existed, `run` had no binding, and the snapshot's `organisation.json` published empty arrays. T0 installs the organisation spine the SPEC §12 sequence puts first, with D40's rule that no aggregate ships without a named procedure and a metric, and it lands the Executor seam D61 requires. It unblocks T1, T2 and T3.

## Estimable

Baseline `origin/main@5f584e3`, measured 2026-11-13. The issue names every file and test target: the five tables and the `run` columns, the canonical-snapshot rule, the action families with `organisation:read` and `organisation:write`, the three seed industries, the five ordered software departments and the five fully described jobs. The design source `docs/design/v2.js` F.industries/departments/jobs/releases/bindings is pinned to #32, closed.

## Small

One issue (#34), one branch and one PR (#65): 41 files across the store, domain, actions, server and design-data surfaces. Decision evaluation and behaviour are explicitly T2's; T0 ships the five decision tables as schema and contracts only. No second app or cluster surface is touched.

## Testable

Every part carries a Given/When/Then scenario with a named test: `crates/store/tests/organisation.rs`, `apps/server/tests/organisation_gate.rs`, `apps/server/tests/snapshot_deterministic.rs`, the actions registry and parity tests, and `docs/design/scripts/check-data.cjs`. The project-level test is the acceptance manifest `acceptance/programme/T0.toml`, run by `python3 scripts/verify-project.py --project T0`.

## Dependencies

- blocked-by: #57 — merged `7919b8e`; the T0 board, its card and the process catalogue were live.
- related: #33 — the live build surface whose snapshot section publishes `organisation.json`; #24 — SPEC V2 landed on `main`; #32 — the design source, closed.
- blocks: T1, T2 and T3 — the organisation spine is their prerequisite (SPEC §12).
- external: none — no third-party call is needed to satisfy T0.

## Notes

Reconstructed for standard v4 on 2026-11-28 from the issue's Definition of Ready and the merged record. All five boxes were checked at claim. The one residual is procedural: the 2026-11-14 closure's governance paperwork was reconstructed in the 2026-11-26 rework.
