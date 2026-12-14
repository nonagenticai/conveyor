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
| pause | `approvals.decide` | gate | A pause is a gate the procedure declares; the run parks in `waiting_approval` before the step is claimed, so no action is invoked while paused. |
| resume | `approvals.decide` | gate | The recorded decision resumes the same attempt; a rejection or expiry applies the step's `on_error`. |
| regenerate | `process_runs.start` | child-run | A new child run on the same card carries the regenerated input; the same-position form is the step's recorded retry attempt. |
| regenerate-clip | `process_runs.start` | child-run | The same route, scoped by the clip's phase input. |
| renarrate-clip | `process_runs.start` | child-run | The same route, scoped by the narration phase input. |
| reorder | `procedures.publish` | published-version | A new version is published and the next run pins it; a running version is never edited in place. |
| apply-edits | `procedures.publish` | published-version | The same route: an edit is a version, and the run that consumes it is started with `process_runs.start`. |
| checkpoints | `runs.get` | attempt-rows | The checkpoint is the attempt rows on the run tree; `runs.get` reads the run with its steps. |
| restart-plan | `process_runs.start` | attempt-rows | A restart starts a run whose input is resolved from the recorded attempts; no second writer touches a run row. |
| SSE | `presence.list` | presence-pointer | The live read plus the tenant's `presence:<tenant>` pointer; a client that missed a transition re-reads and continues. |
