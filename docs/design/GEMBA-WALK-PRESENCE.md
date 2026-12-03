# Presence, stop and nudge — the design record (U2, conveyor#1259)

Status: design, 2026-12-02. Owner requirement: `docs/SPEC_V2.md` D78. HUD context:
`docs/design/GEMBA-WALK-SPEC.md` §2 and §5. This record fixes the four decisions the build needs:
the presence store and stream, the stop, the nudge, and the agent-to-agent bound. It records
nothing as built; the parts land on the unit's own branch.

## 1. Presence — a computed read, never a stored heartbeat

Presence is what the live run and lease state already say, projected for the tenant. There is no
`presence` table and no heartbeat of its own: a row that has to be renewed is a second truth, and
a crashed writer leaves a ghost. The sources are the `run` row (`status`, `started_at`,
`job_binding_id`, `release_hash`, `executor_kind`) and the `job` lease (`lease_until`,
`lease_token`) that already proves liveness (`crates/store/src/run.rs:1328-1342`).

`presence.list` (scopes `runs:read`, tenancy `tenant`) returns one item per live run:

| field | source |
|---|---|
| `run_id`, `card_id`, `job_binding_id` | `run` |
| `agent` | the binding's job/agent display name |
| `executor_kind` | `run.executor_kind` |
| `started_at`, `status` | `run` |
| `lease_until` | `job` (the lease that makes the run live) |
| `working` | `status = running` and `lease_until > now()` |

The read reports `working: true` only for a running run with an unexpired lease; a queued or
waiting run is listed with `working: false` and its status, so the HUD can say *waiting*, not
*idle*. A long-running run is a live run whose `started_at` is older than the tenant's threshold
(default 600 s); the HUD badges it. The threshold is read from the tenant config, never hard-coded
in a client.

## 2. The stream — one new topic on the existing SSE surface

`GET /api/events` already serves per-aggregate topics with replay (`crates/api/src/routes/events.rs`
— `<aggregate>[:uuid]`). Presence adds one tenant-wide topic, `presence:<tenant>`, published on
every run transition (`run.queued`, `run.started`, `run.finished`, `run.cancelled`) in the same
transaction that appends the run's own `run:<id>` event. The event is a pointer
(`{run_id, status, working}`), never the whole projection; a client that missed transitions
re-reads `presence.list` and continues from the stream. The stream carries both the start and the
finish (P2.2); it replaces the walk's explicit presence gate (`GEMBA-WALK-SPEC.md:199-202`).

## 3. Stop — `runs.cancel`, observed at a boundary

Stop is the existing `runs.cancel` (`crates/actions/src/control/runs.rs:463-555`): the run moves
to `cancelled`, queued steps are skipped, approvals are voided and `run.cancelled` is emitted; the
presence read then reports it finished. The executor must observe the stop at its next boundary:
today `drive()` never re-reads the run status (`crates/actions/src/workflow/agent.rs:789-971`), so
a cancelled run can keep spending until its job ends. The boundary check below reads both the stop
and a pending nudge once per iteration.

## 4. Nudge — pause, inject, resume at the step boundary

`runs.nudge` (scopes `runs:write`, effect `write`, input `{run_id, message}`) is the steering
action. It is refused `409 run_not_live` when the run is not live, so a nudge to a finished run is
refused with its state named (P3.3). The message is bounded (2,000 characters, one message per
call) and is stored in a new `run_nudge` row, not in the `message` family: a nudge is executor
input, not a delivered conversation.

The executor applies it at the **pause** boundary — the top of the loop in
`crates/actions/src/workflow/agent.rs:789`, before the next `Plan::CallModel`/`Plan::CallTool`.
The loop reads the run's pending nudges (and the run status) through one store call; for each
pending nudge it does not take the next call until it has **injected** the message as a steering
user turn into the model context, marked the row `injected`, and then it **resumes** the loop. The
boundary is step/tool-granular: a nudge never interrupts an in-flight model call or tool
execution, and the executor never fabricates a partial step. A nudge that arrives after the run
finished is refused by the action, never delivered late.

Migration: `0127_run_nudge.sql` (0122 landed as #1169's collaboration tables; 0123/0124 landed as
#1257's portfolio hierarchy and default, 0125 as #1258's andon scope and 0126 as #1212's record
snapshot, so the nudge renumbered clear of all of them at the integration merge). Columns: `tenant_id, id, run_id, message, requested_by,
status (pending|injected), created_at, injected_at`; the tenant-scoped read is by `(tenant_id,
run_id, status)`.

## 5. Agent-to-agent — bound at a message, never a decision

An agent-to-agent message uses the collaboration layer: today `messages.send` with its
`correlation_id` (it appends `message` + `delivery` and emits `message.sent`, and creates no
decision row — `crates/actions/src/control/messages.rs:58-68,115-154`), and #1169's
`message_thread`/seat addressing when that lane lands. The **bound** is explicit and stays fixed
whichever seam is live:

- a message creates message/delivery rows and `message.sent`; it never creates an `approval` or
  `approval_decision` row and never moves a card, run or gate;
- the recipient is a seat (a position), never a generic "everyone"; a message with no resolvable
  seat is refused;
- a decision remains a person's act (`approvals.decide`); an agent can ask, answer and hand off,
  never decide.

P4.1's Given — the collaboration layer — is #1169's, still open at this design; the seam above is
what exists now, and the unit adopts the thread when #1169 lands. Until then P4.1 is
acceptance-blocked, and this record says so rather than pretending the layer is there.

## 6. Both clients

- **Walk** (`apps/walk/src/destinations/execution.js`): the Execution room gains the presence panel
  (who is working, the long-running badge) and, on a live run, Stop and Nudge, each naming the
  action and showing the server's verbatim refusal; the HUD's connection/stream state includes the
  `presence:<tenant>` subscription.
- **Web** (`apps/web/src/screens/run_detail.rs`): the existing Cancel keeps its gate; Nudge is
  added beside it with the same refusal-first presentation, and the run detail shows the presence
  item for its run.
- The HUD is keyboard-reachable and the controls are never optimistic: the state moves when the
  stream says so.

## 7. What this record refuses

- A presence heartbeat table or a client-side "who is online" fabrication.
- A nudge that interrupts an in-flight call, or one delivered to a finished run.
- An agent-to-agent message that becomes an approval, a decision, or a card move.
- A stop that only changes the row while the executor keeps spending: the boundary check reads it.
