---
document: merqi/M5A-lifecycle-mapping
version: 1
status: draft
project: M5A
category: delivery-design
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M5A — the w2v run lifecycle on the one fabric

The legacy w2v application exposed a run lifecycle and an event stream from its orchestrator
service. D2 and `CI-D27` retire that service: its procedures convert, its scheduler is not
carried. This table is the mapping of record for the replacement. `crates/actions/tests/fabric_run.rs`
reads it and refuses an operation whose primitive is not a registered action (or an explicit
refusal), or whose mechanism is not one the fabric already has — a second scheduler is never an
answer.

| w2v operation | conveyor primitive | mechanism | note |
|---|---|---|---|
| cancel | `runs.cancel` | cascade | The parent cancels its descendant runs and skips each remaining queued step; `run.cancelled` names the parent. |
| pause | `runs.pause` | gate | Free pause parks the run in `waiting_approval` with no approval row; a procedure-declared gate remains `approvals.decide`. Locally built source (WP-M6M2), merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending. |
| resume | `runs.resume` | gate | Resumes a free-paused run only when no pending approval gate exists; an approval-gated run resumes through `approvals.decide`. Locally built source (WP-M6M2), merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending. |
| regenerate | `runs.regenerate` | child-run | A new root process run on the same card carries the source run's inputs (optionally overridden) through `process_runs.start`; the source run is never mutated. Locally built source (WP-M6M2), merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending. |
| regenerate-clip | `process_runs.start` | child-run | The same route, scoped by the clip's phase input. |
| renarrate-clip | `process_runs.start` | child-run | The same route, scoped by the narration phase input. |
| reorder | `procedures.publish` | published-version | A new version is published and the next run pins it; a running version is never edited in place. |
| apply-edits | `procedures.publish` | published-version | The same route: an edit is a version, and the run that consumes it is started with `process_runs.start`. |
| checkpoints | `runs.checkpoints_get` | attempt-rows | The checkpoint is the `run_step` attempt row on the run trace; `runs.checkpoints_edit` edits its mapped `output` field under `If-Match`. |
| restart-plan | `runs.restart_plan` | attempt-rows | A read-only preview of what a restart would reuse and rerun from the recorded attempts; restart itself starts a new run, and no second writer touches a run row. |
| SSE | `presence.list` | presence-pointer | The live read plus the tenant's `presence:<tenant>` pointer; a client that missed a transition re-reads and continues. |
