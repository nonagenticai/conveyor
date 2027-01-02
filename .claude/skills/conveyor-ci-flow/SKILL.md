---
name: conveyor-ci-flow
description: Use when deciding what CI runs for a conveyor change, reading the tiered checks, budgeting the 2 full runs, explaining a proven-push skip, or deciding whether work belongs on main or a tranche branch. States the live tiered CI, merge_queue batching and the no-local-compile rule.
---

# conveyor-ci-flow — the live CI flow

The authority is `docs/plans/03-DELIVERY.md` § "CI budget" and § "Work and gate";
`.github/workflows/ci-public.yml` and `.github/workflows/preflight.yml` are the live triggers.
**Project PR lineage (ADR 0044, amended 2026-12-31).**
A project is **one PR** into its tranche, and its work packages have none (anchor issue `work-package` +
`wp:<uuid>`; tasks as commits pushed before the PR opens); the CI budget is per PR. Legacy in-flight
pre-2026-12-27 lanes keep the per-issue budget. This card describes what is live on 2026-12-22: U1–U6 are landed, the #3281 latency fast paths
are live, and the #2917 superseded-generation sweep is restored (`queue-alarm.yml` `sweep` job on
`arc-small` running `scripts/ci/queue_sweep.py --apply`; ruleset 27178695 live tuple is
**HEADGREEN**/`max_entries_to_build: 1`, with ALLGREEN/build 3 the recorded rollback).

## Tiered CI (`ci-public.yml`)

`ci-public.yml` runs on `pull_request`, `merge_group` and `push: main` only.

| Job | Trigger | What it is |
|---|---|---|
| `classify` | every run | path classifier on `ubuntu-latest` with the pinned toolchain and a visible fail-closed fallback: `docs_only`, `generated_only`, `lean_needed`, `image_needed`, `service_matrix`, the fail-closed shard plan (`shard_plan`, `shard_of`, `shard_matrix`, `shard_plan_matrix`, `shard_packages`), and on push to `main` `merge_proven`. On `merge_group` it classifies `docs_only` from the real queued diff (base-branch merge-base..`MQ_HEAD`, adding `docs/evidence/*` to the docs-only/generated-only paths); a docs-only queue entry emits the `shard-plan (docs-only)` plan (`shard_plan=docs-only`, `shard_of=4`) and skips `shard-plan`; an unreadable diff, unowned path or CI path keeps the full plan |
| `shard-plan` | every non-push run except a docs-only `merge_group` | emits the `shard-plan (<full\|affected:N\|docs-only>)` marker and validates the plan; a docs-only queue entry still reports the skipped marker from its matrix |
| `checks-early` | same events as `checks-fast` (`pull_request`, `merge_group`, unproven `push`; skipped on the docs-only/generated-only paths and on a proven push to `main`) | cheap fast-fail gate (#2804, U1): `cargo fmt` and the six offline shard/gate fixtures (including #2805 U4 affected selection) on `ubuntu-latest` with the pinned toolchain; gates `checks-shard` and `checks-merge` |
| `checks-fast` | `pull_request` and `merge_group` (skipped on the docs-only/generated-only paths and on a proven push to `main`) | always-on static gate: audit, contract fixtures, `check-skills.py`, the guard tests; compiles nothing |
| `checks-lint` | same events as `checks-fast`, in parallel | clippy `-D warnings` and the served-spec lock (#4584); not a required context of its own: `checks` is red unless it succeeded or classify designed the skip, and `merge_proven.py` requires it |
| `checks-shard` | `pull_request`, `merge_group` and an unproven push to `main` (#4845) (skipped on docs-only/generated-only runs) | runtime-balanced package/target shards via `scripts/ci/shard_packages.py` (measured nextest weights from run 50806429469, measured max/min 1.02), sized by classify's fail-closed affected plan (`affected:N` legs or `full` four); each builds and runs only its assigned package/target group; needs `checks-early` and the validated plan marker |
| `checks-doc` | `pull_request`, `merge_group` and an unproven push to `main` (#4845) (skipped on docs-only/generated-only runs) | workspace doctests `cargo test --doc --locked` in their own job, taking doctests out of the shard legs; required by `checks-merge` and `checks` |
| `checks-merge` | `merge_group` only | thin aggregate over the planned `checks-shard` legs and `checks-doc` for the queued tree; accepts a docs-only skip only with the valid `shard-plan (docs-only)` marker, and names a failed `checks-early` and a bad/missing/unowned/CI-path plan marker |
| `checks` | `pull_request`, `merge_group` and `push: main` (with `always()`) | the required aggregate naming the verdict of the early/fast gates, shards/doctests/merge aggregate, policy, contract and attestation; a docs-only `merge_group` reports without shards only with the valid docs-only marker |
| `policy` | all events (skipped by design on a proven push to `main`) | one job carrying lint, `dco` (step `id: dco`), evidence-ratchet and delivery-governance; `dco` reaches the required `checks` context through `policy`, not as a standalone required context |
| design-pack core invariants | `bash scripts/ci/design-pack.sh --core` | the PR-path design-pack data jobs were removed in conveyor#4578; the offline core invariants (coverage schema, standards generation, action registry consistency) stay runnable with `--core`, and `build_pack` still materialises the pack for the image/release path |
| `web` (`web-gate`), `walk` (`walk-gate`) | `push: main` and `merge_group` when their source changed, and dispatch; on a pull request the required context only reports that the suite is not run (#4848) | one gate job per workflow holds classify (and walk census) with the suite; the gate outputs (`ui`/`walk`, `merge_proven`) and required context names are preserved; both suites skip on a proven push to `main` and the gate cites the same-SHA proof (#2852, U5) |
| `bevy`, `proof`, `parity` | `push: main` when their source changed, and dispatch; no pull request | not required. `scripts/ci/suite_scope.py` names the source of all five suites and compares a push and a queue entry with the last green push run of the workflow |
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

**1 full pipeline run per project PR and per tranche PR** (legacy in-flight lanes: 2 per issue,
the PR run and the merge run), plus **at most one fix run** after a red. Only a PR into `main` also
has a merge run. One project = one PR; its packages and tasks are commits (or nested issues); branch
pushes start no compile CI (`preflight.yml` is manual `workflow_dispatch` only). A manual
`preflight` dispatch is the compile loop and is **not counted**. Never push to probe.

**Project PR budget** (ADR 0044, #3832): ordinary PRs (base `project/**` or a small `issue/**`/`wp/**`
PR) run the static-only `pr-static.yml`; a project integration PR runs one `ci-public`
`pull_request` run and at most one fix run, no `merge_group` validation; branch pushes start no
compile CI (`preflight.yml` is manual `workflow_dispatch` only), and a same-head `edited` run skips
`pr-contract` only when an in-flight code run will read the live body.

**No local Rust compilation.** `preflight.yml` is manual `workflow_dispatch` only (no branch push
trigger, owner direction 2027-01-02): `gh workflow run preflight.yml --ref <branch>` when you
explicitly need the GitHub-hosted compile/lint answer, and read one bounded conclusion (≤10 min).
It writes no required status and runs fmt + clippy only, no tests and no service images (#3332).
Full compile/lint/tests run in `ci-public.yml` at project/tranche integration, `merge_group` and
`push: main`. `~/.claude/scripts/cargo-guard.py` is
interactive-only on m4 and never a gate route. `scripts/ci/gate-affected.sh` stays the repo's
diff-scoped static pre-PR gate (it requires no hosted preflight verdict). Install the checked-in
hooks once per clone with `bash scripts/install-hooks.sh` (`.githooks/pre-commit` ->
`scripts/ci/early-gate.sh`, offline static checks that take several seconds; the wall time varies
with machine load).

## Work-package PR budget

Per work-package PR the budget is **1 static `pr-static` run** for ordinary work and **1
`ci-public` `pull_request` run + 1 `merge_group` validation** for integration/roll-up, plus **at
most one fix run** after a red (ADR 0043, #3832). The work-package branch convention is
`wp/<project-key>-<wp8>-<slug>`; task commits push to that branch before the PR opens and start
no compile CI (`preflight.yml` is manual `workflow_dispatch` only), never `ci-public` on a branch
push. A newer push to the same PR branch supersedes the
in-flight `pull_request` run through the per-PR concurrency group (`cancel-in-progress: true`);
`push` to `main` and `merge_group` runs keep per-run groups with `cancel-in-progress: false` and
are never cancelled. A `pull_request` `edited` body-edit run keeps its own per-run group (never
cancels the code suite) and skips its `pr-contract` steps only when an in-flight non-edited code
run at the same head has not started its `pr-contract` job. No pull
request runs the `web`, `walk`, `bevy`, `proof` or `parity` suite (#4848). Offline proof:
`bash scripts/ci/tests/work_package_ci_budget.sh all` (WPCB.1–WPCB.6), invoked by
`scripts/ci/tests/ci_wiring.sh`.

## Proven-push skip (#2684)

On a push to `main`, `classify` asks `scripts/ci/merge_proven.py --repo <owner/name> --sha
<sha>` whether the same SHA was proven green in a `merge_group` run (fail-closed: every classic
required context, the plan marker's planned shards exactly — full four or `affected:N`, plus the
sibling `web`/`walk` merge_group runs). When
`merge_proven=true`, `checks-fast`, `checks-lint`, `policy`, `secret-scan`
and `no-private-refs` are skipped, and the heavy `web` and `walk` suites (and the walk `census`)
are skipped too — their `web-gate`/`walk-gate` gates pass citing the same-SHA merge-group
proof (#2852, U5); `merge-verdict` remains the independent second opinion and `checks` names it.
`lean-model` is never skipped by `merge_proven`, and `checks-fast` also runs on `merge_group`
so the queue proves the static gate once. An unproven push runs the whole suite (shard plan,
`checks-build`, eight shards, `checks-doc`), and `checks` and `merge-verdict` judge it there
(#4845). Pushes take turns: a newer push replaces one whose tests still wait, and the replaced
commit is red because it was not tested. The proof accepts the designed
`image`/`service-image` `merge_group` skip since #2844/#2846 (#2844 closed), and remains strict:
a cancelled merge_group run or cancelled required context is not proven.

## Merge queue batching and attribution

Ruleset **27178695** (`main`, live-verified 2026-12-30) carries only the `merge_queue` rule:
merge method `SQUASH`, grouping strategy **HEADGREEN**, `max_entries_to_build: 1`,
`min_entries_to_merge: 3`, `min_entries_to_merge_wait_minutes: 10`,
`max_entries_to_merge: 1`, `check_response_timeout_minutes: 300`. The queue builds one entry at a time and puts one PR on
`main` per push, so each PR gets **one validation** in the queue. ALLGREEN with
`max_entries_to_build: 3` is the recorded rollback. The live required contexts
come from classic branch protection on
`main` (eight contexts: `checks`, `checks-fast`, `no-private-refs`, `secret-scan`, `image`,
`service-image`, `web-gate` and `walk-gate`).

Required-check topology (2026-12 audit finding 7; owner decision 5 — document it, change no
protection and no workflow): "required" must not be read as "the queue enforces each one".
On `merge_group` refs `image` and `service-image` are designed skips (`merge_proven.py`
`DESIGNED_SKIP`; job-level `github.event_name != 'merge_group'`) and GitHub counts a skip as a
pass, so the queue-effective set on the ci run is four: `no-private-refs`, `secret-scan`,
`checks-fast` and `checks`. `web-gate` and `walk-gate` are enforced in their sibling `web`/`walk`
`merge_group` runs at the same SHA. Image builds still gate on `pull_request` refs (when classify says `image_needed`) and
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
gate reads live ruleset 27178695 and refuses unless `HEADGREEN`/`max_entries_to_build: 1`; under
the live ALLGREEN/build 3 rollback the sweep is gated inert and an unreadable payload **fails
closed**. An unreadable, missing or ambiguous compare also **fails closed** (no cancel); it never
cancels the newest head, the triggering run id, a terminal run, any non-`merge_group` run, or any
`push` run. Combined with the **HEADGREEN**/`max_entries_to_build: 1` target it gives one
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

- **One PR per project (ADR 0044, amended 2026-12-31):** `project/<KEY>` → `tranche/<n>-<slug>`,
  squash-merged. Its body lists every work package by its full live `wp:<uuid>` with its scenarios.
  A `wp/<project-key>-<wp8>-<slug>` branch is merged into `project/<KEY>`, the project's single integration branch, without a PR (`package_pr_retired`). A task is a commit
  or nested sub-issue, never a branch or PR.
- `project/<KEY>` rolls up into `tranche/<n>-<slug>` with `Rolls-up: project <KEY>`; a tranche
  branch rolls up into `main` with `Rolls-up: tranche <n>`. A wrong base is refused `wrong_base`,
  a missing marker `rollup_marker_missing`, a task branch `task_branch_forbidden`.
- Main reaches a tranche through `sync/<n>-main` → `tranche/<n>-<slug>`, merged with a **merge commit**
  (`gh pr merge <n> --merge`), never squashed. It may carry only commits of `main`: `sync_main.py` refuses
  any other commit or change, and prints the files that were merged by hand. Every other PR is squashed.
- Roll-up ladder: a project rolls up only when its PR lists every scoped work package and every
  listed scenario passed at the head. Each package is accepted on that merge commit. A tranche
  rolls up only when every package is `accepted`, every project and every `depends_on_tranches` prerequisite is complete.
  Order comes from the record's `needs` edges (`branch_model.py:order_verdict`).
- Per-level CI: branch pushes run no compile CI (all levels; `preflight.yml` is manual
  `workflow_dispatch` only); an ordinary work-package PR runs the static-only `pr-static.yml`; a
  project integration PR runs one `ci-public` `pull_request` suite + `branch-model` with no merge
  queue and squash; a tranche→main PR runs one
  `pull_request` suite + the
  main merge queue (HEADGREEN/build-1) + one push-to-main validation. `project/**` and
  `tranche/**` have no push CI. `--squash` is allowed only
  when the PR base is not `main`.
- Roll-up branch creation (`project/<KEY>`, `tranche/<n>-<slug>`) is a roll-up action, not a unit
  claim: admitted when the record says the project/tranche is active or the branch exists, and
  excluded from the WIP lane count.
- Legacy in-flight pre-2026-12-27 lanes keep one issue = one `issue/<n>-<slug>` branch = one PR
  targeting `main`.

## Never

- Push or open a draft PR to probe CI; budget the 2 full runs.
- Compile Rust locally; `preflight.yml` is the manual-dispatch compile/lint verdict
  (`cargo-guard.py` is interactive-only on m4, never a gate).
- Merge a `main`-based PR with `--squash` or any PR with `--delete-branch`; on `main` enqueue
  with `gh pr merge <n> --auto`. A project/tranche roll-up (base not `main`) may use `--squash`.
- Open a second PR for a project while one is open, any PR from a `wp/` branch, or a
  project/tranche roll-up without its `Rolls-up:` marker.
