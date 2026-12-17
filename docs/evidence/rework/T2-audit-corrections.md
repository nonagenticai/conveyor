# T2 audit acceptance — fresh measurements and corrections (2026-12-16)

The issue body's `Current state (measured)` was taken on a stale 2026-12-13 checkout. This
file records the fresh measurements for issue #2901.

## Evidence basis

- Design pack materialized from `design-pack-live` at
  `faccdddda4f3a718df37e2006ecf7cba912ddcc4` (manifest `git_sha`
  `393c8063bc9f2a1847b4eb5491250be94b6c1f92`, `generated_at` 2026-12-15T18:43:25Z) with
  `bash scripts/ci/fetch-design-pack.sh && python3 -I scripts/normalize-outputs-provenance.py
  && python3 docs/design/scripts/repin-manifest.py`.
- Fresh live record snapshot built 2026-12-16 from the primary through a read-only SSH
  tunnel (`conveyor snapshot --tenant nonagentic --issues docs/design/data/issues.json
  --git-sha d2427cfadfd09471e5fc1ba86c11361bb6c0cb8e`, migration version 200,
  `generated_at` 2026-12-16T14:38:59Z); copied over the worktree build output with tracked
  inputs preserved, then normalized and re-pinned.

## Corrections to the issue body

| Claim in issue body (2026-12-13 stale checkout) | Fresh measurement (2026-12-16) |
|---|---|
| P1: verifier `green;`; manifest capability checks present | Before repair the verifier was RED only on `T2-review` (live review cited unpublished delegation `01a1ff1f-...`); the manifest had no capability check for the declared gate. After the live repair and adding `T2-decision-ladder-gate`, `python3 scripts/verify-project.py --project T2` exits 0 (19 checks, 0 failures). |
| P2: 40 published outputs for T2 | 34 T2 outputs in `docs/design/docs/outputs.js` (the index has 2164 entries in the materialized pack, 2167 in the fresh snapshot). |
| P2: all 40 render `Gate unrecorded` | 0 outputs missing `provenance.gate` or `provenance.commit`; all 34 carry both (commit `393c8063...` on the materialized pack, `d2427cf...` on the refreshed snapshot). |
| P2: 2 thin/TODO placeholders | 0 TODO/placeholder bodies among the 34 outputs. The two short pages are rendered-SVG artefact instances (`img` with an embedded SVG), not placeholders. |
| P2: 14 retrospective bulk authoring | 14 titles carry `(retrospective, …)`; these are historical after the owner-ruled in-place re-authoring, and their bodies are complete. |
| P2: outputs provenance owner | Every T2 output's `provenance.owner` is `georgiedekker` (no `FR Test` / `conveyor-e2e` owner). |
| P3: live status closed without proof | The live row remains `closed` because both P1 (verifier green, 19/19 checks including the new capability check) and P2 (`node docs/design/scripts/check-outputs.cjs` exit 0) pass at the fresh snapshot; read-back recorded in `docs/evidence/rework/T2-status-readback.json` / `.txt`. |

## Checks

- `python3 scripts/check-t2-decision-ladder-gate.py --self-test` → exit 0 (4 clauses, 19 named tests mapped to defined tests in `crates/actions/tests/decision_ladder.rs`, `ladder_human_gate.rs`, `documents_compose_gate.rs` and `refinement_gate.rs`).
- `python3 scripts/verify-project.py --project T2` → exit 0, `green — 19 checks, 0 failures, 0 warnings` (evidence `docs/evidence/rework/T2.json`).
- `node docs/design/scripts/check-outputs.cjs` → exit 0, `2167 page(s) and the index agree` on the refreshed pack (`2164` on the materialized pack).
- `python3 scripts/ci/tests/test_audit_t2.py` → 3 tests pass (`@verify=T2.1`, `@verify=T2.2`, `@verify=T2.3`).
