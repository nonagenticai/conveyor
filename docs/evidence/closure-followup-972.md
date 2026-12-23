# Closure follow-up — #972 fresh arm's five cases at the 1200 s bound

Closure-followup evidence for closed issue **#972** ("inference: stream the model call past the
public edge's 100 s window, and lift the agent bound to 1200 s"), recorded by **#3366**. Facts
were recovered read-only on 2026-12-22 from the closed issue record, committed evidence and the
tree; the live fresh-arm receipt is missing and is recorded as missing, not invented.

## Source issue and merge

| Fact | Value | Source |
|---|---|---|
| Issue | #972 "inference: stream the model call past the public edge's 100 s window, and lift the agent bound to 1200 s" (closed) | GitHub issue record |
| PR | #995 | PR #995 |
| PR head | `b7371bf982e8c1a845211d33e141c604828fd2ed` | PR #995 `headRefOid` |
| Merged | 2026-11-29T12:10:11Z, merge commit `58d744f0ab018123f3254533989e70fd8354eb23` | PR #995 `mergedAt` / `mergeCommit` |
| Bound on main | `pub const MAX_TIMEOUT_SECS: i32 = 1200;` (`crates/domain/src/capability.rs:20`) | committed tree |
| Agent resolution | `crates/actions/src/capability/agents.rs` — create defaults to `input.timeout_secs.unwrap_or(300)`; update preserves `current.timeout_secs` unless overridden; both validate against `MAX_TIMEOUT_SECS` | committed tree |
| Unchecked DoD row | `#972` line 89: `- [ ] The benchmark capability agent's \`timeout_secs\` is 1200 live; the fresh arm's five cases are ok.` | closed #972 record |

## Latest recorded 12-case direct arm

Committed evidence `docs/evidence/2026-11-28-p31-yield.md` § "The post-#1151 run — the rolls are
survived, the gate is still not met (2026-12-01 15:33–16:24Z)" records the latest 12-case direct
arm:

| Item | Value |
|---|---|
| Run | `01a2323c-df47-788d-a9c0-8ff08a99c22d` · arm `baseline` · label `baseline-oracle-files-1151+failing-test` |
| Window | 15:33:01–16:24:39Z, 2026-12-01 |
| Revisions | `sha-1c2134f` at start → `sha-6ace066` at end (pods rolled twice inside the window) |
| Result | 2 resolved, 1 unresolved, 4 apply_failed, 5 no_attempt · **`n_graded = 3`** |

Per case on the five required cases:

| Instance | Produce status | Attempts | Verdict / note |
|---|---|---|---|
| `django__django-11149` | `ok` | 2 | `apply_failed` — no apply command succeeded |
| `django__django-11490` | `no_attempt` | 3 | detail `{}` |
| `django__django-13112` | `no_attempt` | 3 | detail `{}` |
| `django__django-13158` | `no_attempt` | 3 | detail `{}` |
| `django__django-13401` | `no_attempt` | 3 | detail `{}` |

No recorded arm in the committed evidence shows all five cases 11149, 11490, 13112, 13158 and
13401 at `produce_status ok`. The P2.1 section of the same evidence file also records that
`13112` and `13158` were answered by a 524 in both earlier arms and that "Their `produce_status`
is ok" was **not met**.

## Missing live evidence — CF-972.1 is blocked

Two facts required by the acceptance scenario are live-only and are **not recoverable** from the
static repository or read-only run history (checked 2026-12-22):

1. **The deployed benchmark capability agent's live `timeout_secs` is 1200.** `MAX_TIMEOUT_SECS =
   1200` is on main, but the live capability agent row for tenant `nonagentic` is database/service
   state; no live read of `timeout_secs` is recorded. Missing: the live capability-agent value
   showing `timeout_secs = 1200` and the deployed revision/digest carrying #972's change.
2. **A fresh 12-case direct arm against the live service with the five cases `produce_status ok`.**
   The latest recorded arm `01a2323c-df47-788d-a9c0-8ff08a99c22d` has four of the five cases
   `no_attempt` and only `11149` producing. Missing: a fresh arm run id, its `benchmark_runs.get`
   / `benchmark_cases.list` receipt, and per-case rows proving 11149, 11490, 13112, 13158 and 13401
   each carry `produce_status ok` with no case recording `inference answered 524` or
   `agent.timeout`.

The static-only validation mode forbids starting the service, database or Docker and performing a
live deployed arm; no receipt is fabricated here.

## Status

`@verify=CF-972.1` — **BLOCKED**: the code bound `MAX_TIMEOUT_SECS = 1200` and the latest recorded
arm are recovered, but the live `timeout_secs = 1200` configuration and a fresh 12-case direct arm
with the five cases at `produce_status ok` are missing and cannot be produced statically.
