# Closure follow-up — #916 walk job, deployed suite and shell-byte evidence

Closure-followup evidence for closed issue **#916** (the walk soak budget / render-generation
fix), recorded by **#3364**. Facts were recovered read-only on 2026-12-22 from the closed issue
records, GitHub run history and committed evidence. Missing facts are stated as missing; no run
id, head or measurement is invented.

## Source issue and merge

| Fact | Value | Source |
|---|---|---|
| Issue | #916 "fix(walk): the client retains ~7 KB/s on an idle stream session" (closed) | GitHub issue record |
| PR | #924 "measure the soak precisely, and stop a stale render orphan its subscription" | PR #924 |
| PR head | `880f001ee0873b1d624ccab74e831025466fcea2` | PR #924 `headRefOid` |
| Merged | 2026-11-28T09:30:04Z, merge commit `9e2ebbeac3d5a1612d298b67f7d7b4f07058e36e` | PR #924 `mergedAt` / `mergeCommit` |
| Fix content | `apps/walk/playwright.config.ts` precise-memory switch (`--enable-precise-memory-info`) and `apps/walk/src/shell/shell.js` render generation (`renderGeneration`), with `apps/walk/src/shell/render.test.js` | PR #924, git tree |

## Walk job — green runs recovered from GitHub run history

Both runs are workflow `walk`, conclusion `success`, with the `walk` job completed `success`:

| Event | Run id | Head sha | Run conclusion | `walk` job | URL |
|---|---|---|---|---|---|
| `pull_request` (PR #924) | `46126094746` | `880f001ee0873b1d624ccab74e831025466fcea2` | success | completed success 08:34:27Z–08:42:16Z | https://github.com/nonagenticai/conveyor/actions/runs/46126094746 |
| `push` to `main` (merge) | `46130749449` | `9e2ebbeac3d5a1612d298b67f7d7b4f07058e36e` | success | completed success 09:31:08Z–09:39:28Z | https://github.com/nonagenticai/conveyor/actions/runs/46130749449 |

The `census` job was also success in both runs (08:31:35Z–08:31:43Z and 09:30:13Z–09:30:19Z).
Run ids, shas, conclusions and job timestamps were read from GitHub run history on 2026-12-22.

## Deployed perf spec result — recorded in committed evidence

`docs/evidence/walk-perf.md` (measured 2026-11-28 for #817 against the deployed game host
`https://game.nonagentic.ai/` with a real `conveyor-e2e` sign-in; every number is printed by
`apps/walk/e2e/deployed/perf.spec.ts`) records:

| Budget | Budget value | Measured | Verdict |
|---|---|---|---|
| Shell + entrance, JS/HTML/CSS, gzip, excluding wasm | ≤ 250 KB (`SHELL_BUDGET_BYTES = 250 * 1024`) | **36.2 KB** (25 resources; document 810 B) | met (14.5 % of budget) |
| No frame over 50 ms after the first two | ≤ 50 ms | p95 **16.7 ms**, worst **16.8 ms** (300 frames) | met |
| Five-minute soak within 1.5× the first-load heap | ≤ 1.5× | **1.059×** (3,786,641 → 4,011,855 B over 702 visits, warm baseline after `history.length === 50`) | met |

The soak measurement was taken on branch `issue/817-walk-s4` at `ffd4d0cf9` (recorded in #916
comment `2026-11-28T12:09:43Z`) and committed in `docs/evidence/walk-perf.md` at
`9be99bc9c3` (PR #946, 2026-11-29). The record also keeps the earlier protocol readings: cold
baseline 1.89× (2,560,361 → 4,850,904 B over 726 visits) and cold precise-metric 1.555×
(2,795,646 → 4,347,762 B over 708 visits), and PR #924's pre-fix 1.58× / post-fix 1.34× pair
that #916's correction comment identified as baseline variance on a pre-fix deployed build.

## Missing facts — CF-916.1 is blocked

Two facts required by the acceptance scenario are **not recoverable** from committed evidence or
recorded GitHub run history (checked 2026-12-22):

1. **A green deployed suite run at a head carrying the #916 fix.** The only recorded deployed
   suite run is the manual `e2e/deployed/full-matrix.spec.ts` run reported on #817 at
   `2026-11-28T20:24:58Z` (`BASE_URL=https://game.nonagentic.ai E2E_USER=conveyor-e2e npx
   playwright test e2e/deployed/full-matrix.spec.ts`, no GitHub run id because CI skips
   `e2e/deployed/` via `testIgnore` when `DEV_AUTH_TOKEN` is set): **43 passed / 3 failed
   (43/46)** — `/boards` failed because the deployed build predated the branch, and
   `/operations` and `/platform` failed with nine `action-service-unconfigured` panels (filed as
   #981). That run is not green, and no later green deployed suite run is recorded. Missing: a
   green deployed suite run id, its head sha and its conclusion.
2. **The before/after gzipped shell-byte comparison.** Only one shell-byte measurement is
   recorded: 36.2 KB gzip (25 resources; document 810 B) in `docs/evidence/walk-perf.md`,
   measured 2026-11-28 at commit `109d3f9ac5`, which descends from the #916 merge. No pre-#916
   shell-byte measurement is recorded anywhere in the evidence tree or issue history, so
   "unchanged within noise" cannot be shown. Missing: the before-change gzipped shell-byte
   measurement and the resulting delta/noise comparison.

## Status

`@verify=CF-916.1` — **BLOCKED**. The walk-job runs and the deployed perf spec results are
recovered and recorded above; a green deployed suite run and a before/after shell-byte
comparison are missing, so the scenario cannot pass without inventing evidence.
