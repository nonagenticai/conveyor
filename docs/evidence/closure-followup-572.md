# Closure follow-up — #572 typed-evidence console acceptance and web workflow

Closure-followup evidence for closed issue **#572** ("v1-ui-1: typed evidence in the console's
destructive flow"), recorded by **#3363**. Facts were recovered read-only on 2026-12-22 from the
closed issue record, GitHub run history and the committed tree; no run id, head or result is
invented.

## Source issue and merge

| Fact | Value | Source |
|---|---|---|
| Issue | #572 "v1-ui-1: typed evidence in the console's destructive flow" (closed) | GitHub issue record |
| PR | #720 "#572 — the console attaches the gate's typed evidence" | PR #720 |
| PR head | `154e7fbb409cfcaf34ce3bed5420d57d231de1ad` | PR #720 `headRefOid` |
| Merged | 2026-11-25T09:01:16Z, merge commit `14061e61581dcb75e7846451fd890075823d1d6c` | PR #720 `mergedAt` / `mergeCommit` |
| PR #720 web check | `FAILURE` (all other checks `SUCCESS`) | PR #720 status check rollup |
| PR #720 local gate | `bash scripts/ci/gate.sh` → exit 0 (`gate: OK`) at `154e7fbb`; `npx playwright test operations.spec.ts destructive.spec.ts` → 9 passed | #572 handoff comment, 2026-11-25T08:25:56Z |
| Named spec | `apps/web/e2e/operations.spec.ts:89:1` — `a destructive gate records the evidence the operator attached` | committed spec at `main@fcc615abf6` |

## Green `web` workflow run

Run **50999130615** is a genuine `web` workflow success at a head carrying #572's changes
(`154e7fbb` merged as `14061e61`; GitHub compare `14061e61...fcc615abf6` is `ahead` by 1103,
`behind_by` 0). Its Playwright suite step actually ran; unlike the issue's cited run `51005964031`
at `feff3528` (a non-UI merge-group change whose `the whole Playwright suite` step is skipped), it
proves the named spec.

| Field | Value | Source |
|---|---|---|
| Workflow | `web` | `.github/workflows/web.yml` |
| Run id | `50999130615` | GitHub run history |
| Head sha | `fcc615abf6591f9a8b242b48d4b94cf2a16abc4d` (`main`, 2026-12-22T07:16:10Z) | run history; GitHub compare from #572 merge |
| Event / ref | `merge_group` · `gh-readonly-queue/main/pr-3347-e046987f4c22cd410ccdf73d13a770e2dbcc37ae` | run history |
| Window | 2026-12-22T07:20:30Z – 2026-12-22T08:00:39Z | run history |
| Conclusion | **success** | run history |
| Job | `web-gate` completed **success** | run history |
| Suite step | `the whole Playwright suite` completed **success** | run history |
| Named spec result | `✓ 281 e2e/operations.spec.ts:89:1 › a destructive gate records the evidence the operator attached (2.5s)` | run log, 2026-12-22T07:50:36Z |
| Suite result | `608 passed (18.7m)`, `1 skipped`, `the web suite passed` | run log, 2026-12-22T08:00:36–08:00:37Z |
| URL | https://github.com/nonagenticai/conveyor/actions/runs/50999130615 | run history |

## Local gate `scripts/ci/gate.sh`

The #572 delivery handoff records `bash scripts/ci/gate.sh` → exit 0 (`gate: OK`) at the PR head
`154e7fbb409cfcaf34ce3bed5420d57d231de1ad`, together with the focused Playwright run of
`operations.spec.ts` and `destructive.spec.ts` passing 9 tests. The PR's `web` check concluded
`FAILURE` at that head; the green `web` result above was then recorded at the later main head
`fcc615abf6591f9a8b242b48d4b94cf2a16abc4d` that carries the same #572 change (GitHub compare
`14061e61...fcc615abf6`: ahead 1103, behind_by 0). Both recorded heads predate or include the #572
merge `14061e61581dcb75e7846451fd890075823d1d6c`.

**Split heads, stated explicitly:** the `gate.sh` exit 0 record exists only at the PR head
`154e7fbb`; no `gate.sh` run is recorded at the follow-up head `fcc615abf6`. The `web` workflow is
green at `fcc615abf6` and not at `154e7fbb`. The delivery standard's INVEST **Negotiable** clause
(`docs/plans/03-DELIVERY.md`: "outcome fixed, implementation settled at delivery") permits the
follow-up head: #572's outcome (the console attaches the gate's typed evidence and the named
`operations.spec.ts` spec passes) is fixed, and both heads carry the merged #572 change
(`14061e61`), so the green `web` run at the follow-up head verifies the same named spec that the
PR-head `web` check did not.

## Missing facts

None. The web workflow run id, its head sha, the named Playwright spec and test result, and the
`gate.sh` exit 0 result are all recovered from recorded evidence.

## Status

`@verify=CF-572.1` — **met**: `docs/evidence/closure-followup-572.md` records the green `web`
workflow run `50999130615` at `fcc615abf6591f9a8b242b48d4b94cf2a16abc4d` with
`apps/web/e2e/operations.spec.ts` and the named test passing, and the recorded `bash
scripts/ci/gate.sh` exit 0 (`gate: OK`) result at the PR head `154e7fbb`. The evidence states the
split heads explicitly — `gate.sh` at `154e7fbb`, the green `web` run at the later follow-up head
`fcc615abf6` carrying the same merged change (compare ahead 1103, behind_by 0) — and why the
INVEST Negotiable clause (outcome fixed, implementation settled at delivery) permits the
follow-up head.
