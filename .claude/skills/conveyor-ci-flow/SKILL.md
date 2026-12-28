---
name: conveyor-ci-flow
description: Use when deciding what CI runs for a conveyor change, reading the tiered checks, budgeting the 2 full runs, explaining a proven-push skip, or deciding whether work belongs on main or a tranche branch. States the live tiered CI, merge_queue batching and the no-local-compile rule.
---

# conveyor-ci-flow — the live CI flow

The authority is `docs/plans/03-DELIVERY.md` § "CI budget" and § "Work and gate";
`.github/workflows/ci-public.yml` and `.github/workflows/preflight.yml` are the live triggers.
**Project PR lineage — owner direction 2026-12-28 (supersedes ADR 0043's work-package PR rule).**
A project is **one PR** (owner direction 2026-12-28): its work packages are commits (or nested
issues) inside that one PR, never their own PR (anchor issue `work-package` + `wp:<uuid>`; tasks
as commits pushed before the PR opens); the CI budget is per project PR. The superseded
work-package PR lineage (owner direction 2026-12-27, ADR 0043: one branch
`wp/<project-key>-<wp8>-<slug>` and one PR, CI budget per work-package PR) is retained for the
hooks that still read a `wp/` head until they are re-wired. Legacy in-flight
pre-2026-12-27 lanes keep the per-issue budget. This card describes what is live on 2026-12-27: U1–U6 are landed, the #3281 latency fast paths
are live, the #2917 superseded-generation sweep is restored (`queue-alarm.yml` `sweep` job on
`arc-small` running `scripts/ci/queue_sweep.py --apply`), and ruleset 27178695's live tuple is
**HEADGREEN**/`max_entries_to_build: 1` (moved 2026-12-27 by owner decision ADR-0043-5) with
ALLGREEN / `max_entries_to_build: 3` the recorded rollback.

## Tiered CI (`ci-public.yml`)

`ci-public.yml` runs on `pull_request`, `merge_group` and `push: main` only.

| Job | Trigger | What it is |
|---|---|---|
| `classify` | every run | path classifier on `ubuntu-latest` with the pinned toolchain and a visible fail-closed fallback: `docs_only`, `generated_only`, `design_needed`, `surfaces_needed`, `lean_needed`, `image_needed`, `game_touch`, `service_matrix`, the fail-closed shard plan (`shard_plan`, `shard_of`, `shard_matrix`, `shard_plan_matrix`, `shard_packages`), and on push to `main` `merge_proven`. On `merge_group` it classifies `docs_only` from the real queued diff (base-branch merge-base..`MQ_HEAD`, adding `docs/evidence/*` to the docs-only/generated-only paths); a docs-only queue entry emits the `shard-plan (docs-only)` plan (`shard_plan=docs-only`, `shard_of=4`) and skips `shard-plan`; an unreadable diff, unowned path or CI path keeps the full plan |
| `shard-plan` | every non-push run except a docs-only `merge_group` | emits the `shard-plan (<full\|affected:N\|docs-only>)` marker and validates the plan; a docs-only queue entry still reports the skipped marker from its matrix |
| `checks-early` | same events as `checks-fast` (`pull_request`, `merge_group`, unproven `push`; skipped on the docs-only/generated-only paths and on a proven push to `main`) | cheap fast-fail gate (#2804, U1): `cargo fmt` and the six offline shard/gate fixtures (including #2805 U4 affected selection) on `ubuntu-latest` with the pinned toolchain; gates `checks-shard` and `checks-merge` |
| `checks-fast` | `pull_request` and `merge_group` (skipped on the docs-only/generated-only paths and on a proven push to `main`) | always-on static gate: clippy, audit, contract fixtures, `check-skills.py`, the guard tests |
| `checks-shard` | `pull_request` and `merge_group` (skipped on docs-only/generated-only runs) | runtime-balanced package/target shards via `scripts/ci/shard_packages.py` (measured nextest weights from run 50806429469, measured max/min 1.02), sized by classify's fail-closed affected plan (`affected:N` legs or `full` four); each builds and runs only its assigned package/target group; needs `checks-early` and the validated plan marker |
| `checks-doc` | `pull_request` and `merge_group` (skipped on docs-only/generated-only runs) | workspace doctests `cargo test --doc --locked` in their own job, taking doctests out of the shard legs; required by `checks-merge` and `checks` |
| `checks-merge` | `merge_group` only | thin aggregate over the planned `checks-shard` legs and `checks-doc` for the queued tree; accepts a docs-only skip only with the valid `shard-plan (docs-only)` marker, and names a failed `checks-early` and a bad/missing/unowned/CI-path plan marker |
| `checks` | `pull_request`, `merge_group` and `push: main` (with `always()`) | the required aggregate naming the verdict of the early/fast gates, shards/doctests/merge aggregate, policy, contract and attestation; a docs-only `merge_group` reports without shards only with the valid docs-only marker |
| `policy` | all events (skipped by design on a proven push to `main`) | one job carrying lint, `dco` (step `id: dco`), evidence-ratchet and delivery-governance; `dco` reaches the required `checks` context through `policy`, not as a standalone required context |
| `design-precheck`, `design-data`, `design-surfaces`, `design-pack` | path-gated on `design_needed`; `design-surfaces` also requires `surfaces_needed` | fast subset; then parallel `design-data (1..3)` partitions of the DATA list (73/73/73) and the independently path-gated browser `design-surfaces`; the required `design-pack` context is the aggregator needing all four, and fails if a needed sub-job is not green |
| `web` (`web-gate`), `walk` (`walk-gate`) | path-gated sibling workflows | one always-reporting gate job per workflow now folds classify (and walk census) with the suite; the gate outputs (`ui`/`walk`, `merge_proven`) and required context names are preserved; both suites skip on a proven push to `main` and the gate cites the same-SHA proof (#2852, U5) |
| `board.yml`, `delivery.yml`, `queue-alarm.yml` | non-required workflows | their `pull_request` triggers carry `paths:` filters; required-context workflows are never path-filtered so a required job always reports |
| `lean-model` | path-gated on `lean_needed` | advisory |
| `pr-contract`, `scenario-attest` | `pull_request` | body contract and per-scenario execution proof; skipped on `merge_group` |
| `image`, `service-image` | built on `main` and (path-gated) on a PR | **skipped at job level on `merge_group` by design**; their required contexts report skipped. The proof accepts the designed skip since #2844/#2846 (#2844 closed); the service-image PR path gate (#2803, U3) is live |

**Landed units U1–U6 (all live):** #2804 U1 `checks-early`; #2844/#2846 U2 designed merge-group
skip accepted by `merge_proven.py` (#2844 closed); #2803 U3 service-image PR path gate; #2805 U4
affected-package shard selection; #2852 U5 web/walk proven-push skip and whole-stack web queue
classify; #2917 U6 ruleset reconcile. U3–U6 landed via PR #2919 (`dc12a5d7ec`), U1 and U2
earlier. `checks-early`, the affected shard plan and the #2803 gate are live.

## Hosted slots and rust-cache (#3281)

`web-gate` and `walk-gate` each run classification, census and the conditional suite inside the
one required job (outputs and artifacts preserved). `board.yml`, `delivery.yml` and
`queue-alarm.yml` filter their `pull_request` triggers with `paths:`; no workflow owning a
required context carries a `paths:` filter under `pull_request` or `merge_group`.

The checks jobs keep the main/merge-group cache on `shared-key: checks` (saved on `main` or
`merge_group`) and add a same-repo-only PR-scoped step on `shared-key: checks-pr-<n>`
(`save-if` requires `github.event.pull_request.head.repo.full_name == github.repository`). Forks
never save; a PR save writes its own key and can never overwrite or evict the main `checks` entry;
PR shards restore it from the shared `checks` key.

## The CI budget

**2 full pipeline runs per project** (owner direction 2026-12-28; legacy in-flight lanes:
**per issue**) — the PR run and the merge run — plus **at most one fix run** after a red.
One project = one PR; its work packages are commits (or nested issues) inside it; task commits
are pushed before the PR opens and pay only the free `preflight.yml` loop. A `preflight` dispatch is the
compile loop and is **not counted**. Never push to probe.

**No local Rust compilation.** The compile/lint verdict is `preflight.yml`: it runs
automatically on a push to `issue/**`, `lane/**`, `slice/**`, `wp/**` (the free GitHub-hosted compile
loop; it writes no required status and runs fmt + clippy only, no tests and no service images
— docs/scripts-only diffs exit 0 without compiling; #3332), or `gh workflow run preflight.yml
--ref <branch>`. `wp/**` is the target trigger for work-package branches (owner direction
2026-12-27, ADR 0043) and lands with the CI-budget lane (#3832/#3837); until then push the `wp/`
branch and `gh workflow run preflight.yml --ref <branch>` for the compile loop. Read one
bounded conclusion (≤10 min). `~/.claude/scripts/cargo-guard.py` is
interactive-only on m4 and never a gate route. `scripts/ci/gate-affected.sh` stays the repo's
diff-scoped pre-PR gate. Install the checked-in hooks once per clone with
`bash scripts/install-hooks.sh` (`.githooks/pre-commit` -> `scripts/ci/early-gate.sh`, offline
static checks that take several seconds; the wall time varies with machine load).

**Work-package PR budget (ADR 0043): 1 `ci-public` `pull_request` run + 1 `merge_group`
validation per work-package PR, plus at most one fix run after a red.** The work-package branch
convention is `wp/<project-key>-<wp8>-<slug>`; task commits go to that branch before the PR opens
and run only the free `preflight.yml` compile/lint loop (`wp/**`, alongside `issue/**`, `lane/**`,
`slice/**`), never `ci-public`. A newer push to the same PR/branch supersedes the in-progress
`pull_request` run via the per-PR-ref concurrency group (`cancel-in-progress: true`); `push` to
`main` and `merge_group` keep per-run groups with `cancel-in-progress: false` and are never
cancelled. A `pull_request` `edited` body-edit run keeps its own per-run group (never cancels the
code suite) and skips its `pr-contract` steps when an in-flight code run for the same head has
not started `pr-contract` (that run reads the live body). A superseded `web` pull_request run
skips the Playwright suite via the head-freshness guard. A `preflight` dispatch is the compile
loop and is **not counted**. Never push to probe. The `wp/**` preflight trigger is live with
this lane (#3832). The merge-queue ruleset change (HEADGREEN/build 1) remains an owner/ops
decision.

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

Ruleset **27178695** (`main`, live-verified 2026-12-27) carries only the `merge_queue` rule:
merge method `SQUASH`, grouping strategy **HEADGREEN**, `max_entries_to_build: 1`,
`min_entries_to_merge: 3`, `min_entries_to_merge_wait_minutes: 10`,
`max_entries_to_merge: 5`, `check_response_timeout_minutes: 300`. The ruleset was moved from
ALLGREEN / `max_entries_to_build: 3` to HEADGREEN / `max_entries_to_build: 1` on 2026-12-27
(owner decision ADR-0043-5), so a group of N entries completes **one validation** at the group
head instead of N cumulative full suites; ALLGREEN with `max_entries_to_build: 3` is the
recorded rollback (the value #2964 reverted the ruleset to on 2026-12-16). The live required
contexts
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

## CI follow-ups landed (#2964) and sweep restored (#2917)

The superseded-generation sweep is restored behind a ruleset gate: `queue-alarm.yml`'s `sweep`
job (trusted `arc-small` default-branch code, job-scoped `actions: write`, `workflow_run`
`merge_group` events for `ci`/`web`/`walk`, one global `queue-sweep` concurrency group with
`cancel-in-progress: false`) runs `scripts/ci/queue_sweep.py --apply`. It cancels an older active
`merge_group` generation only when GitHub `compare(H_old...H_new)` proves H_old is contained in
the newest head (`merge_base_commit.sha == H_old` or status `ahead`/`identical`), the newest
generation's runs are all active or successful (a failed/cancelled newer head blocks superseding),
and an already-completed/already-cancelling cancel is non-fatal. Before any cancel the ruleset
gate reads live ruleset 27178695 and refuses unless `HEADGREEN`/`max_entries_to_build: 1`; the
live HEADGREEN/build 1 ruleset opens the sweep, and rolling back to ALLGREEN/build 3 gates it
inert; an unreadable payload **fails closed**. An unreadable, missing or ambiguous compare also
**fails closed** (no cancel); it never
cancels the newest head, the triggering run id, a terminal run, any non-`merge_group` run, or any
`push` run. Combined with the **HEADGREEN**/`max_entries_to_build: 1` live tuple it gives one
validation per group. #2964 had
removed the first sweep after it cancelled `merge_group` run 49980004085 (PR #2946), whose
required contexts were green but whose run concluded cancelled, so `merge_proven.py` rejected it
and main paid a full push rerun; the restored sweep keeps the fail-closed selection. `ci-public.yml`
still carries a `merge_group` concurrency guard, `queue-alarm.yml` keeps `pull_request`
synchronize and `workflow_dispatch`, `classify` runs on `ubuntu-latest`, and the Dockerfile `web`
stage compiles third-party Rust dependencies in a cacheable layer before `COPY . .`.

## Integration branch policy — the ADR 0044 hierarchy

From 2026-12-27 (`docs/decisions/0044-hierarchical-branch-merge-ci.md`,
`docs/plans/hierarchical-branch-merge-ci.md`) the integration tree is:

```
main  <-  tranche/<n>-<slug>  <-  project/<KEY>  <-  wp/<project-key>-<wp8>-<slug>  <-  task commits
```

- **One PR per project (owner direction 2026-12-28):** a work package branch merges into
  `project/<KEY>` (fetch, merge, push — no PR of its own) and the project's one PR
  (`project/<KEY>` → `tranche/<n>-<slug>`) carries its work packages as commits (or nested
  `task` issues). The existing hooks still read a `wp/<project-key>-<wp8>-<slug>` head as a
  work-package PR into `project/<KEY>` until they are re-wired; a task is a commit or nested
  sub-issue, never a branch or PR.
- `project/<KEY>` rolls up into `tranche/<n>-<slug>` with `Rolls-up: project <KEY>`; a tranche
  branch rolls up into `main` with `Rolls-up: tranche <n>`. A wrong base is refused `wrong_base`,
  a missing marker `rollup_marker_missing`, a task branch `task_branch_forbidden`.
- Roll-up ladder: a project rolls up only when every scoped work package is `accepted`; a tranche
  rolls up only when every project and every `depends_on_tranches` prerequisite is complete.
  Order comes from the record's `needs` edges (`branch_model.py:order_verdict`).
- Per-level CI: task commits push `wp/**` (free `preflight.yml` only); the project PR
  (`project/<KEY>` → `tranche/<n>-<slug>`) runs one `ci-public` `pull_request` suite +
  `branch-model` with no merge queue and squash (owner direction 2026-12-28: one project = one
  PR — each work package is a commit in the project PR); a tranche→main PR runs one
  `pull_request` suite + the
  main merge queue (HEADGREEN/build-1) + one push-to-main validation. `project/**` and
  `tranche/**` have no push CI — they move only by merged roll-up PRs. `--squash` is allowed only
  when the PR base is not `main`.
- Roll-up branch creation (`project/<KEY>`, `tranche/<n>-<slug>`) is a roll-up action, not a unit
  claim: admitted when the record says the project/tranche is active or the branch exists, and
  excluded from the WIP lane count.
- Legacy in-flight pre-2026-12-27 lanes keep one issue = one `issue/<n>-<slug>` branch = one PR
  targeting `main`.

## Never

- Push or open a draft PR to probe CI; budget the 2 full runs.
- Compile Rust locally; `preflight.yml` is the compile/lint verdict (`cargo-guard.py` is
  interactive-only on m4, never a gate).
- Merge a `main`-based PR with `--squash` or any PR with `--delete-branch`; on `main` enqueue
  with `gh pr merge <n> --auto`. A project/tranche roll-up (base not `main`) may use `--squash`.
- Open a second PR for a project (one project = one PR), a work-package PR against `main`, or a
  project/tranche roll-up without its `Rolls-up:` marker.
