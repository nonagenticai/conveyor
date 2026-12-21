---
name: conveyor-ci-flow
description: Use when deciding what CI runs for a conveyor change, reading the tiered checks, budgeting the 2 full runs, explaining a proven-push skip, or deciding whether work belongs on main or a tranche branch. States the live tiered CI, merge_queue batching and the no-local-compile rule.
---

# conveyor-ci-flow — the live CI flow

The authority is `docs/plans/03-DELIVERY.md` § "CI budget" and § "Work and gate";
`.github/workflows/ci-public.yml` and `.github/workflows/preflight.yml` are the live triggers.
This card describes what is live on 2026-12-17: U1–U6 are landed and there is no live sweep.

## Tiered CI (`ci-public.yml`)

`ci-public.yml` runs on `pull_request`, `merge_group` and `push: main` only.

| Job | Trigger | What it is |
|---|---|---|
| `classify` | every run | path classifier on `ubuntu-latest` with the pinned toolchain and a visible fail-closed fallback: `docs_only`, `generated_only`, `design_needed`, `lean_needed`, `image_needed`, `game_touch`, `service_matrix`, the fail-closed shard plan (`shard_plan`, `shard_of`, `shard_matrix`, `shard_plan_matrix`, `shard_packages`), and on push to `main` `merge_proven` |
| `checks-early` | same events as `checks-fast` (`pull_request`, `merge_group`, unproven `push`; skipped on the docs-only/generated-only paths and on a proven push to `main`) | cheap fast-fail gate (#2804, U1): `cargo fmt` and the six offline shard/gate fixtures (including #2805 U4 affected selection) on `ubuntu-latest` with the pinned toolchain; gates `checks-shard` and `checks-merge` |
| `checks-fast` | `pull_request` and `merge_group` (skipped on the generated-only path and on a proven push to `main`) | always-on static gate: clippy, doctests, audit, contract fixtures, `check-skills.py`, the guard tests |
| `checks-shard` | `pull_request` and `merge_group` | package-partitioned shard legs via `scripts/ci/shard_packages.py`, sized by classify's fail-closed affected plan (`affected:N` legs or `full` four); each builds and runs only its assigned package/target group; needs `checks-early` and the `shard-plan (<full\|affected:N>)` marker job |
| `checks-merge` | `merge_group` only | thin aggregate over the planned `checks-shard` legs for the queued tree; names a failed `checks-early` and a bad/missing plan marker |
| `checks` | `pull_request`, `merge_group` and `push: main` (with `always()`) | the required aggregate naming the verdict of the early/fast gates, shards/merge aggregate, policy, contract and attestation |
| `policy` | all events (skipped by design on a proven push to `main`) | one job carrying lint, `dco` (step `id: dco`), evidence-ratchet and delivery-governance; `dco` reaches the required `checks` context through `policy`, not as a standalone required context |
| `design-precheck`, `design-pack` | path-gated on `design_needed` | fast subset and full design data/pack checks |
| `web` (`web-gate`), `walk` (`walk-gate`) | path-gated sibling workflows | separate merge_group/PR verdicts; `web-gate` and `walk-gate` are required contexts; both suites are skipped on a proven push to `main` and the gate cites the same-SHA proof (#2852, U5) |
| `lean-model` | path-gated on `lean_needed` | advisory |
| `pr-contract`, `scenario-attest` | `pull_request` | body contract and per-scenario execution proof; skipped on `merge_group` |
| `image`, `service-image` | built on `main` and (path-gated) on a PR | **skipped at job level on `merge_group` by design**; their required contexts report skipped. The proof accepts the designed skip since #2844/#2846 (#2844 closed); the service-image PR path gate (#2803, U3) is live |

**Landed units U1–U6 (all live):** #2804 U1 `checks-early`; #2844/#2846 U2 designed merge-group
skip accepted by `merge_proven.py` (#2844 closed); #2803 U3 service-image PR path gate; #2805 U4
affected-package shard selection; #2852 U5 web/walk proven-push skip and whole-stack web queue
classify; #2917 U6 ruleset reconcile. U3–U6 landed via PR #2919 (`dc12a5d7ec`), U1 and U2
earlier. `checks-early`, the affected shard plan and the #2803 gate are live.

## The CI budget

**2 full pipeline runs per issue** — the PR run and the merge run — plus **at most one fix run**
after a red. A `preflight` dispatch is the compile loop and is **not counted**. Never push to
probe.

**No local Rust compilation.** The compile/lint verdict is `preflight.yml`: it runs
automatically on a push to `issue/**`, `lane/**`, `slice/**` (the free GitHub-hosted compile
loop; it writes no required status and runs no tests), or `gh workflow run preflight.yml --ref
<branch>`. Read one bounded conclusion (≤10 min). `~/.claude/scripts/cargo-guard.py` is
interactive-only on m4 and never a gate route. `scripts/ci/gate-affected.sh` stays the repo's
diff-scoped pre-PR gate. Install the checked-in hooks once per clone with
`bash scripts/install-hooks.sh` (`.githooks/pre-commit` -> `scripts/ci/early-gate.sh`, offline
static checks that take several seconds; the wall time varies with machine load).

## Proven-push skip (#2684)

On a push to `main`, `classify` asks `scripts/ci/merge_proven.py --repo <owner/name> --sha
<sha>` whether the same SHA was proven green in a `merge_group` run (fail-closed: every classic
required context, the plan marker's planned shards exactly — full four or `affected:N`, plus the
sibling `web`/`walk` merge_group runs). When
`merge_proven=true`, `checks-fast`, `policy`, `design-pack`, `design-precheck`, `secret-scan`
and `no-private-refs` are skipped, and the heavy `web` and `walk` suites (and the walk `census`)
are skipped too — their `web-gate`/`walk-gate` gates pass citing the same-SHA merge-group
proof (#2852, U5); `merge-verdict` remains the independent second opinion and `checks` names it.
`lean-model` is never skipped by `merge_proven`, and `checks-fast` also runs on `merge_group`
so the queue proves the static gate once. The proof accepts the designed
`image`/`service-image` `merge_group` skip since #2844/#2846 (#2844 closed), and remains strict:
a cancelled merge_group run or cancelled required context is not proven.

## Merge queue batching and attribution

Ruleset **27178695** (`main`, verified 2026-12-17) carries only the `merge_queue` rule:
merge method `SQUASH`, grouping strategy **ALLGREEN**, `max_entries_to_build: 3`,
`min_entries_to_merge: 3`, `min_entries_to_merge_wait_minutes: 10`,
`max_entries_to_merge: 5`, `check_response_timeout_minutes: 300`. The live required contexts
come from classic branch protection on
`main` (nine contexts: `no-private-refs`, `image`, `secret-scan`, `service-image`, `walk-gate`,
`web-gate`, `design-pack`, `checks-fast` and `checks`).

Required-check topology (2026-12 audit finding 7; owner decision 5 — document it, change no
protection and no workflow): "nine required" must not be read as "the queue enforces nine".
On `merge_group` refs `image` and `service-image` are designed skips (`merge_proven.py`
`DESIGNED_SKIP`; job-level `github.event_name != 'merge_group'`) and GitHub counts a skip as a
pass, so the queue-effective set on the ci run is five: `no-private-refs`, `secret-scan`,
`design-pack` (only when classify says `design_needed`), `checks-fast` and `checks`.
`web-gate` and `walk-gate` are enforced in their sibling `web`/`walk` `merge_group` runs at the
same SHA. Image builds still gate on `pull_request` refs (when classify says `image_needed`) and
on push-to-`main` — that is where the image verdict is really produced.

The queue grows one cumulative `merge_group` tree per entry. The queue ref
`gh-readonly-queue/<base>/pr-<n>-<sha>` names only the **last** partner and `<sha>` is the
previous entry's commit, so `compare(<base branch>...head)` is the whole group and `classify`
must diff from the base-branch merge-base, never `base_sha..head`. `scripts/ci/queue_alarm.py`
resolves every entry from the squash chain (subjects end `(#<pr>)`), comments the blame table
and labels `queue-red` only when exactly one PR is implicated and its head matches the queued
blobs; ambiguous groups get comments and no label. `scripts/ci/queue_heal.py --run` pushes only
when exactly one entry is implicated and verified. Enqueue and leave: `gh pr merge <n> --auto`
(no `--squash`, no `--delete-branch`); confirm state with `python3 scripts/ci/pr_state.py <pr>
--wait 600` once.

## CI follow-ups landed (#2964)

There is no live sweep and no workflow cancels a `merge_group` run: the sweep script
(`queue_sweep.py`), its tests and the `queue-alarm.yml` `sweep` job are removed. The sweep cancelled `merge_group`
run 49980004085 (PR #2946) after a newer cumulative head descended from it, so the required
contexts were green yet the run concluded cancelled and `merge_proven.py` rejected it, causing a
full push rerun. `queue-alarm.yml` triggers `workflow_run` only on completed `ci` runs (plus
`pull_request` synchronize and `workflow_dispatch`), `ci-public.yml` carries a `merge_group`
concurrency guard, `classify` runs on `ubuntu-latest`, and the Dockerfile `web` stage compiles
third-party Rust dependencies in a cacheable layer before `COPY . .`.

## Integration branch policy

**`main` is the single integration branch.** Long-lived tranche or project branches are not the
default; integrate through work-package PRs and the merge queue's batching instead. One issue
(or one work package of 2–10 absorbed units) is one lane and exactly one PR.

## Never

- Push or open a draft PR to probe CI; budget the 2 full runs.
- Compile Rust locally; `preflight.yml` is the compile/lint verdict (`cargo-guard.py` is
  interactive-only on m4, never a gate).
- Merge with `--squash` or `--delete-branch`; enqueue with `gh pr merge <n> --auto`.
- Create a long-lived tranche or project branch as the default integration path.
