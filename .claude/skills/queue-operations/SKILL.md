---
name: queue-operations
description: Diagnose a conveyor PR that will not enter or leave the merge queue, and repair its generated-file conflicts. Use whenever a PR shows green visible checks but sits unmerged, `--auto` did not produce a queue entry, a push is rejected on an enqueued branch, or a conflict is in a generated artefact. The one command is `python3 scripts/ci/pr_state.py <pr>`; this skill explains what it prints and what to do about each class.
---

# queue-operations

One command, then the measured rules. `gh` hides two of the failures below: a required context that
never reported, and a `code_scanning` rule with no analysis on the head. Both look green on the PR.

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

It is read-only (GET calls only) and fetches the ruleset — never hard-code the required set:
`gh api repos/nonagenticai/conveyor/rulesets` (ruleset **27178695**, `main`). It prints state,
`mergeStateStatus`, `mergeable`, auto-merge, the GraphQL `mergeQueueEntry`, every required
context's latest conclusion on the head with `ABSENT` marked, the `code_scanning` tool's state,
and `compare/main...<branch>` divergence. Fixtures: `bash scripts/ci/tests/pr_state.sh`.

## Enqueue refusal classes

| Symptom in the report | Cause | Fix |
|---|---|---|
| `ABSENT <context>` | no check run of that name on the head. The `checks` job in `.github/workflows/ci-public.yml` exists precisely so a failed job reports red rather than a missing context; its comment records that an absent required context leaves “every queued PR in AWAITING_CHECKS forever” | make the workflow that owns the context run on `pull_request` (or `always()`, as `checks` does), then push a head that produces it |
| `code scanning (CodeQL) is pending` / `missing` | the ruleset's `code_scanning` rule requires CodeQL (`alerts_threshold=errors`, `security_alerts_threshold=high_or_higher`); a paths-filtered or failed CodeQL run leaves no analysis | re-run or fix `codeql.yml` on the branch; a green `gh pr checks` list is not this answer |
| `required context ... is PENDING/FAIL` | ordinary red/pending | fix, push the same branch |

An `ABSENT` context that the `merge_group` run produces (the `checks` aggregator) is absent on the
PR head by design — read the queue entry for those, not the head.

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
git push origin HEAD:issue/<n>-<slug>
# 3. re-enqueue only when pr_state.py shows no blockers
gh pr merge <n> --auto
```

## Batched queue entries and red attribution

The merge queue groups entries (`min_entries_to_merge` in ruleset 27178695). The queue ref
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

## The body-edit (`edited_only`) trap

`checks` / `pr-contract` read `PR_BODY` from `${{ github.event.pull_request.body }}` in
`.github/workflows/ci-public.yml` — the payload captured when the event fired. Default
`pull_request` types exclude `edited`, so editing the body triggers nothing, and
`gh run rerun --failed` replays the old payload forever. To make a body fix visible, fire a fresh
event with an empty signed commit on the branch:

```bash
git commit --allow-empty --signoff -m "ci: re-fire the PR body event"
git push origin HEAD:issue/<n>-<slug>
```

Validate the body locally first: `python3 scripts/ci/pr_contract.py --pr-body <body> --issue-body
<issue> --issue-number <n> --issue-created YYYY-MM-DD`.
