---
document_id: "01a2662c-3d23-748c-ac4a-8c5b8c50ed9d"
version: 2
title: "S19 — Closure review (record completed, 2026-12-04)"
project: "S19"
unit: ""
category: "closure-review"
published_at: "2026-12-13T16:01:46.577175+00:00"
---

# Closure Review — S19 Eval builder

## Outcome vs acceptance

| Acceptance gate | Outcome | Evidence |
|---|---|---|
| Ten tables RLS-forced and migration 0026 in the ledger | Met in the delivered head's CI | `crates/store/tests/eval_schema.rs` |
| A second pending sign-off is refused | Met in the delivered head's CI | `crates/store/tests/eval_signoff_idx.rs` |
| No run without both sign-offs; an edit voids the sign-off | Met in the delivered head's CI | `crates/actions/tests/eval_signoff_gate.rs` |
| The answer key never reaches the subject | Met in the delivered head's CI | `crates/domain/tests/eval_isolation.rs` |
| The held-out wall is access, not a prompt | Met in the delivered head's CI | `crates/api/tests/eval_heldout.rs` |
| A failed attempt cannot occupy the `(case, rep)` slot | Met in the delivered head's CI | `crates/store/tests/eval_slot.rs` |
| Cost is derived, never stored | Met in the delivered head's CI | `crates/store/tests/eval_constraints.rs` |
| Oracle and null controls, classified errors, judge negatives | Met in the delivered head's CI | `apps/server/tests/eval_controls.rs` |
| Variant grammar, grade shape and label length | Met in the delivered head's CI | `crates/store/tests/eval_constraints.rs` |
| No machine-reachable sign-off or answer-key action | Met in the delivered head's CI | `crates/actions/tests/registry.rs` |
| Served surface and lock agree | Met in the delivered head's CI | `--print-openapi --check-lock` in `ci-public.yml` |
| fmt, clippy and the whole suite | Met in the delivered head's CI | the CI equivalents of the plan's `rbuild --gate` |

The eval builder is present at the head: the ten tables, the `approval.eval_id` column and its
index, the 33 actions, the three scopes, the seven events, the four jobs and the three built-in
prompts. The live register carries no open rework package for S19.

## Evidence

- `migrations/0026_s19_eval.sql`; `crates/domain/src/eval/*`; `crates/store/src/eval/*`;
  `crates/actions/src/eval/*`; `crates/actions/src/prompts/*`; `crates/api/src/eval.rs`;
  the worker arms and `served-spec.lock.json` — present at the head.
- The checked-in test targets above, all non-ignored and reachable from the workspace suite.
- Statement of Architecture Work and Delivery Contract — live, board-approved; Phase-G compliance
  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework
  packages.

- `docs/plans/slices/S19-eval-builder.md` — frontmatter now reads `status: unproven`; the gate section and §7 name the GitHub-hosted
  `.github/workflows/preflight.yml` route.
- `scripts/ci/tests/gate_text.sh` §2 — refuses the retired `rbuild` in the S19 gate text and
  requires `.github/workflows/preflight.yml`, so the replacement cannot regress.
- #2207 merged — the plan status and the gate text corrections landed at the merged head.

## Open items

None.

## Decision

Close the S19 rework project. Every gate item is a checked-in test that runs in CI or a CI-resident
lock check; the architecture contracts and Phase-G review are live; the rework register is zero.
The stale frontmatter and the retired `rbuild` wrapper are recorded as open items, not as a failure
of the functional closure.

Decision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.
