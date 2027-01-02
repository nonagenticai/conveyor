---
name: conveyor-acceptance
description: Use when the scheduled conveyor acceptance harness is red on main, when reading its run before blaming a PR, or when asked what the daily acceptance run proves. Carries only what the repo's harness adds over the estate CI rules.
---

# conveyor-acceptance

General CI state — where a failed run lives, `--commit` verification after a merge, the merge queue,
"a red PR: check `main` first" — is the `estate-ci` skill. Load it first. This skill carries only
the delta for `nonagenticai/conveyor`'s own scheduled harness.

## The harness

`.github/workflows/acceptance.yml`:

- **Triggers**: `schedule` at `20 6 * * *` (UTC) and `workflow_dispatch` with `skip_commands` and
  `project` inputs. `ubuntu-latest`, `timeout-minutes: 180`.
- The scheduled run passes `--skip-commands`: the toolchain/Postgres/Redis/nextest setup steps do
  not run, so a scheduled red is a **contexts or deployed-probe** failure, not a compile failure.
- The dispatch form runs the executable checks as well; use it when you need the whole harness.

## Reading a red

| Failing step | Run | What it measured | Documented response |
|---|---|---|---|
| `the release is reachable` | `python3 scripts/acceptance.py --sha <sha> [--skip-commands]` | the deployed release serves the commit and its contexts | read the probe output; a real gap is a `release-manager` unit, not an edit here |
| `the study figures are fresh` | `python3 scripts/ci/check-study-freshness.py --live` | the public record's §5 figures against the newest committed evidence (`docs/evidence/study-snapshot-<date>/figures.json`) | **a session re-measure, never an edited baseline.** Run the checker; its failure names the figure, both values, the evidence directory and the re-measure procedure |
| `the harness can refuse` | `python3 scripts/acceptance.py --self-test` | the harness's own refusal cases | the harness is broken; fix the harness, not the target |
| a setup step | the dispatch form only | toolchain / Postgres 19 / Redis / nextest pin | a red here on `schedule` is impossible: the step is skipped |

## Rules

- A red on `main` is **main's**, not your PR's. Record it, do not "fix" it from an unrelated lane.
- The scheduled run can be red for days: five of the last eight runs before 2026-12-10 failed, on
  `the release is reachable` and `the study figures are fresh`. Each is an owned unit; an
  unowned red is a `kanban-coach` card.
- `preflight.yml` is a different workflow: manual `workflow_dispatch` only (no branch push
  trigger), `cancel-in-progress` on `preflight-${{ github.ref }}`, so a **cancelled** manual
  preflight run is supersession, not a failure. `acceptance` exposes `workflow_dispatch`,
  `schedule` — no `pull_request` trigger.
- Never re-run the scheduled job to make the board green; the red is the measurement.

## Never

- Edit `figures.json` or the study page to clear `the study figures are fresh`.
- Read a cancelled preflight run as a red one.
- Report the acceptance run as proof of a PR's content — it runs on `main` and on dispatch.
