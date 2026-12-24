---
document_id: "01a27597-e97d-72be-9e66-cc413ab6be50"
version: 1
title: "Closure review — S12 (retrospective, 2026-11-30)"
project: "S12"
unit: ""
category: "closure-review"
published_at: "2026-12-14T17:42:03.997898+00:00"
---

# Closure Review — S12 UI Build-out (retrospective, 2026-11-28)

## Outcome vs acceptance

| Acceptance criterion | Evidence | Result |
|---|---|---|
| A1: the 22 declared screens exist as routes with their screen modules and spec files | 22 routes and modules; 52 spec files at `9ef678e0f`, 22 for the declared rows including `eval-run.spec.ts` | pass |
| A2: every screen spec asserts its empty, error and happy state | the per-spec read at `9ef678e0f`: the `ea03b188a` audit's three happy-path-only specs, six missing an empty state, two missing a rendered refusal and the unspecced eval-run screen are all repaired by #965 (PR #973) | pass |
| A3: the coverage table has no orphan | `check-parity.py --require-native`: `2d7b93c56a07` signed, 1300 rows, native map present | pass |
| A4: writes go through the action invocation path | `apps/web/src/api.rs` is the only write path; the specs assert the requests | pass |
| A5: the suite runs on the real binary; no test is skipped to make the gate green | `apps/web/playwright.config.ts`; the four empty-state tests that need a second principal are dev-auth-gated, and the gate command runs dev auth | pass |

The gate is measured at `9ef678e0f` on main, #965's merge; the pinned `5389ef2b6` snapshot branched before it, so its registry still shows the closure packages open — the factory's acts and the execution's re-snapshot carry the repair into the record.

## Evidence

`apps/web/e2e/` at `9ef678e0f`: the twelve specs #965 repaired or added (board, prompt-audit, eval-audit, shell-login, cockpit, benchmarks, improvement, eval-interop, process-map, copilot, inference-usage and the new `eval-run.spec.ts`); `scripts/check-parity.py --require-native`, re-run green on the branch tree and unchanged by the test-only merge; `acceptance/programme/S12.toml`; and this pack's nine documents and seven artefacts at the pinned snapshot.

## Open items

None in code. The record's two closure packages (`closed_without_closure_review`, `closure_outputs_undeclared`) clear at the factory's steps 3 (declare), 8 (publish) and 11 (decide by a distinct approver); the tranche authorisation (#755) is the programme review's separate act.

## Decision

Close the record on the met gate (A1–A5): the gate's state half, deferred while #965 was open, is repaired at `9ef678e0f` and the coverage half stands. The receipt is green only once the factory's closure acts are recorded and the closure gate is decided by a distinct approver; this review claims no tranche authority.
