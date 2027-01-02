---
name: queue-operations
description: Diagnose a conveyor PR that will not enter or leave the merge queue, and repair its generated-file conflicts. Use whenever a PR shows green visible checks but sits unmerged, `--auto` did not produce a queue entry, a push is rejected on an enqueued branch, or a conflict is in a generated artefact. The one command is `python3 scripts/ci/pr_state.py <pr>`; this skill explains what it prints and what to do about each class.
---

# queue-operations

One command, then the measured rules. `gh` hides failures below: a required context that never
reported, and — when a ruleset declares a `code_scanning` rule — an analysis missing on the head.
Live on 2026-12-27 ruleset **27178695** carries only the `merge_queue` rule, so the required
contexts come from classic branch protection on `main` (eight contexts); `pr_state.py` reads
classic protection and the ruleset together and prints any `code_scanning` rule when present.

## The reporter

```bash
python3 scripts/ci/pr_state.py <pr>                 # human report
python3 scripts/ci/pr_state.py <pr> --json          # machine output
python3 scripts/ci/pr_state.py <pr> --gate          # exit 1 when a blocker is named
python3 scripts/ci/pr_state.py <pr> --wait 600      # one bounded wait: 0 clean, 1 terminal, 124 deadline
```

`--wait` is the whole of a session's CI supervision: it re-checks while every blocker is
`PENDING`/`ABSENT`, prints one report, and stops at the 10-minute cap. Never wrap it in a shell
loop; never add `gh run watch` beside it. When the wait and the triage together would flood this
context, dispatch `conveyor-ship` with the PR number; it runs the single `--wait` and returns
CLEAN, FAILED, BLOCKED or DEADLINE plus the first error.

It is read-only (GET calls only) and fetches classic protection plus the ruleset — never
hard-code the required set. Live `gh api repos/nonagenticai/conveyor/rulesets/27178695`
(live-verified 2026-12-30) has **only** the `merge_queue` rule (`SQUASH`, `HEADGREEN`,
`max_entries_to_build: 1`, `min_entries_to_merge: 3`, `min_entries_to_merge_wait_minutes: 10`,
`max_entries_to_merge: 1`, `check_response_timeout_minutes: 300`); the eight required contexts
come from classic protection on `main`. The ruleset was moved to **HEADGREEN** with
`max_entries_to_build: 1` on 2026-12-27 (owner decision ADR-0043-5) and puts one PR on
`main` per push, after **one validation** each; ALLGREEN with `max_entries_to_build: 3` is the recorded rollback. It prints state,
`mergeStateStatus`, `mergeable`,
auto-merge, the GraphQL `mergeQueueEntry`, every required context's latest conclusion on the head
with `ABSENT` marked, any `code_scanning` tool state a ruleset declares, and
`compare/main...<branch>` divergence. Fixtures: `bash scripts/ci/tests/pr_state.sh`.

Landed CI units U1–U6 are live: #2804 U1 `checks-early`, #2844/#2846 U2 designed merge-group skip
accepted by `merge_proven.py` (#2844 closed), #2803 U3 service-image PR path gate, #2805 U4
affected-package shard selection, #2852 U5 web/walk proven-push skip and whole-stack web queue
classify, #2917 U6 ruleset reconcile (U3–U6 via PR #2919, `dc12a5d7ec`). The superseded-generation
sweep is restored behind a ruleset gate: `queue-alarm.yml`'s `sweep` job (trusted `arc-small`
default-branch code, job-scoped `actions: write`, `workflow_run` `merge_group` events for
`ci`/`web`/`walk`, one global `queue-sweep` concurrency group with `cancel-in-progress: false`)
runs `scripts/ci/queue_sweep.py --apply`. It cancels an older active `merge_group` generation
only when GitHub `compare(H_old...H_new)` proves H_old is contained in the newest head
(`merge_base_commit.sha == H_old` or status `ahead`/`identical`), the newest generation's runs
are all active or successful (a failed/cancelled newer head blocks superseding), and an
already-completed/already-cancelling cancel is non-fatal. Before any cancel the ruleset gate
reads live ruleset 27178695 and refuses unless `HEADGREEN`/`max_entries_to_build: 1`; the live
HEADGREEN/build 1 ruleset opens the sweep and rolling back to ALLGREEN/build 3 gates it inert; an
unreadable payload **fails closed**.
An unreadable, missing or ambiguous compare also **fails closed** (no cancel); it
never cancels the newest head, the triggering run id, a terminal run, any non-`merge_group` run,
or any `push` run. #2964 had removed the
first sweep after it cancelled `merge_group` run 49980004085 (PR #2946), whose required contexts
were green but whose run concluded cancelled, so `merge_proven.py` rejected it and main paid a
full push rerun. `queue-alarm.yml` keeps `pull_request` synchronize and `workflow_dispatch`,
`ci-public.yml` guards `merge_group` with a concurrency guard, `classify` runs on `ubuntu-latest`,
and the Dockerfile `web` stage caches third-party Rust dependencies in a layer before `COPY . .`.

## Enqueue refusal classes

| Symptom in the report | Cause | Fix |
|---|---|---|
| `ABSENT <context>` | no check run of that name on the head. The `checks` job in `.github/workflows/ci-public.yml` runs on `pull_request`, `merge_group` and `push: main` (with `always()`), so a failed job reports red rather than a missing context; its comment records that an absent required context leaves “every queued PR in AWAITING_CHECKS forever” | make the workflow that owns the context run on `pull_request` (or `always()`, as `checks` does), then push a head that produces it |
| `code scanning (CodeQL) is pending` / `missing` | only when a ruleset declares a `code_scanning` rule (`alerts_threshold=errors`, `security_alerts_threshold=high_or_higher`); live ruleset 27178695 carries only `merge_queue`, so this is not live today — a paths-filtered or failed CodeQL run would leave no analysis | there is no `codeql.yml` in this repo to re-run or fix — CodeQL runs through the repository's GitHub default setup (verified 2026-12-22: `configured`, weekly; languages actions, javascript, javascript-typescript, python, typescript; rust CodeQL retired 2026-12-02, #1222), so a pending or missing analysis is a default-setup matter (`gh api repos/nonagenticai/conveyor/code-scanning/default-setup`), not a branch file; a green `gh pr checks` list is not this answer |
| `required context ... is PENDING/FAIL` | ordinary red/pending | fix, push the same branch |

Event shapes: `checks` runs on `pull_request`, `merge_group` and `push: main`; `checks-fast` runs
on `pull_request` and `merge_group`; `checks-merge` is the `merge_group`-only aggregate and never
appears on a PR head. Read the queue entry for `merge_group`-only verdicts, not the PR head.
`checks-doc` holds workspace doctests outside the shards and is required by `checks-merge` and
`checks`; the PR-path design-pack data jobs (`design-precheck`, `design-data`, `design-pack`)
were removed in conveyor#4578. A docs-only `merge_group` entry reports the required contexts without
shards only through the skipped `shard-plan (docs-only)` marker; `checks-merge` and `checks`
accept that marker only for a real docs-only queued diff. The folded `web-gate` and `walk-gate`
jobs own their classification and suite, and non-required workflows (`board.yml`, `delivery.yml`,
`queue-alarm.yml`) may carry `pull_request` path filters — required-context workflows never do.

## `--auto` without a queue entry

Armed is not queued. `gh pr view <n> --json autoMergeRequest` truthy only means GitHub will enqueue
when it can; it can arm and produce no entry (measured). Verify with:

```bash
python3 scripts/ci/pr_state.py <n> --json | jq '.auto_merge, .merge_queue'
```

`merge_queue.queued=false` after arming → not in the queue. Clear the blocker first (the report's
`blockers`), then re-arm/enqueue: `gh pr merge <n> --auto` (or the GraphQL `enqueuePullRequest`
mutation). Never assume `--auto` succeeded because the PR page shows “auto-merge enabled”.

## Pushing to an enqueued branch

A branch with a queue entry rejects pushes. Order is dequeue → push → re-enqueue:

```bash
# 1. dequeue (the PR node id comes from the reporter's GraphQL call or `gh api graphql`)
gh api graphql -f query='mutation($id:ID!){dequeuePullRequest(input:{id:$id}){pullRequest{number}}}' -F id=<PR_node_id>
# 2. push the fixed commit on the lane branch
git push origin HEAD:<branch>   # work package `wp/<project-key>-<wp8>-<slug>` (from 2026-12-27)
                                # or legacy `issue/<n>-<slug>`
# 3. re-enqueue only when pr_state.py shows no blockers
gh pr merge <n> --auto
```

## Batched queue entries and red attribution

The queue puts one PR on `main` per push (`max_entries_to_merge: 1` in ruleset 27178695), but the commit
under test can still contain earlier entries. The queue ref
`gh-readonly-queue/<base>/pr-<n>-<sha>` names only the **last** PR of the group and `<sha>` is the
group's base commit — never assume the named PR is the culprit. `scripts/ci/queue_alarm.py`
resolves all entries from the merge-group squash chain (`compare(base...head)`; each squash subject
ends `(#<pr>)`), comments a blame table on every entry, and applies `queue-red` only when exactly
one PR's diff touches the failing package and its current head carries the queued blob shas. An
ambiguous or unresolvable group gets comments and no label. `scripts/ci/queue_heal.py --run`
pushes only when exactly one entry is implicated and verified; otherwise it refuses and keeps
`queue-red` for a session. A skipped `image`/`service-image` context on `merge_group` is by design.

## `UNMERGEABLE` queue entries

A queue entry is built on a queue commit for one head. A new head leaves the old entry
`UNMERGEABLE` — the report prints it as a blocker. The entry never heals: dequeue it, push (or
rebase onto `origin/main`), and re-enqueue. Never leave a stale entry sitting while you push again.

## Generated-pin conflicts — regenerate, never hand-merge

A conflict in a generated artefact (coverage JSON, the walk census, the design pack / served
standards set) is resolved by regeneration on top of current `origin/main`, in the order fixed by
`scripts/ci/build-design-pack.sh` (its header: coverage fixpoint first, pages, standards manifest
last):

```bash
git fetch origin && git merge origin/main          # or rebase; resolve only NON-generated files
python3 scripts/build-coverage.py                  # to the --check fixpoint (loop x3, as the script does)
python3 scripts/build-v2-coverage.py
python3 docs/design/scripts/build-docs.py
bash scripts/ci/build-design-pack.sh               # full order, incl. the standards manifest last
python3 scripts/check-registry-invariants.py       # static registry invariants, no Rust compile
python3 scripts/check-standards-served.py          # served-spec set == standards record
bash scripts/ci/tests/walk_coverage.sh             # walk census gate
```

Then commit the regenerated bytes. Hand-merging a generated file defeats the pin and fails the
gate again.

## Editing the PR body — read live on rerun (#1434, #3561)

`pr-contract` and `scenario-attest` read the **live PR body** at run time (`gh api
repos/<repo>/pulls/<n> --jq .body`, and `gh pr view <n> --json body --jq .body`), not the
`pull_request` event payload captured when the event fired.

Since #3561 a body edit starts a lightweight `edited` run of `ci-public.yml` on its own
concurrency group (never cancel-in-progress): only `classify`, `pr-contract` and `checks` run,
`pr-contract` re-reads the live body, and `checks` is green only when the real suite already
passed on the same commit (`scripts/ci/pr_checks_verdict.py`, #4353). While the suite runs, the
edited run's `checks` is red and the suite's own `checks` replaces it at the end, judged on the
newest body verdict; after a green suite, a good edit is green in minutes and a bad one is red.
If an edited red is still the newest `checks` after the suite passed: `gh run rerun <edited-run-id>
--failed`. The in-flight code suite is neither cancelled nor superseded. Re-running the failed job still
works, and a fresh event (an empty signed commit on the branch) is not needed.

```bash
gh run rerun <run-id> --failed
scripts/ci/pr_body_check.sh <pr>      # same checker, same flags, locally from the PR's live body
```

Validate the body locally first: `python3 scripts/ci/pr_contract.py --pr-body <body> --issue-body
<issue> --issue-number <n> --issue-created YYYY-MM-DD`.

## A conflicted PR, or a required-green PR — the merge-flow sweep (#3549)

`scripts/ci/merge_flow.py` (`.github/workflows/merge-flow.yml`: `push: [main]`, a 15-minute cron
and `workflow_dispatch`, whose `dry_run` input defaults to true) sweeps every open non-draft
same-repo PR:

- **Conflict**: `git merge-tree --write-tree --name-only refs/remotes/origin/<base>
  refs/remotes/pull/<n>` exits 1 — the sweep posts ONE comment on the head naming the conflicted
  paths (marker `<!-- merge-flow-conflict:<sha> -->`) and records the non-required `merge-conflict`
  check run as failure naming the conflict. A second sweep for the same head posts nothing new;
  a later clean head records the check run as success.
- **Ready**: the sweep reads `python3 scripts/ci/pr_state.py <n> --repo <repo> --json`; when the
  verdict is `ready` (required contexts only — classic protection plus the ruleset) and mergeable
  is `MERGEABLE`, it calls `enqueuePullRequest` and verifies a non-null `mergeQueueEntry`. A PR
  with a blocker or a conflict is never enqueued; the sweep never merges, approves, pushes or
  labels.

Limits: it is a report + enqueue helper, not a merge authority — the queue still gates the merge.
The `merge-conflict` check run is non-required. Run it locally (read-only) with:

```bash
python3 scripts/ci/merge_flow.py --repo nonagenticai/conveyor --dir .            # dry-run plan
```

Tests: `bash scripts/ci/tests/merge_flow.sh MQFLOW.1|MQFLOW.2|MQFLOW.3|all` (offline).
