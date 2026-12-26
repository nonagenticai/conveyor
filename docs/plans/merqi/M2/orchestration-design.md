---
document: merqi/M2-orchestration-design
version: 1
status: draft
project: M2
category: architecture-design
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M2 — orchestration in the conveyor fabric

## 1. Authority and posture

Owner decision 2026-12-10: the orchestrator's scheduling and run behaviour is implemented in the
conveyor fabric — **projects, work packages, processes, procedures, agents, tools** — with **no
second scheduler, run store or provider store** (D2 stands). The measured input is the w2v run
engine's behaviour (M1 §2 and the frontend/orchestrator inventories): a run executes an ordered DAG
per project type, persists stage outputs, pauses at review checkpoints, emits events, and supports
cancel, resume, regenerate and per-clip operations.

The fabric primitives that exist at `main@2d21f4d61a`:

| Primitive | Actions | What it gives the content run |
|---|---|---|
| project | `projects.create` + the `project_type` catalogue row | the governed container; the type selects the process |
| work package | `work_packages.*` (the planning family) + `runs.create` bound to a card/project | the unit of assigned work |
| process | `processes.*`, `process_runs.start` | the ordered step list; `process_runs.start` materialises the steps and starts the first |
| procedure | `procedures.*` | the judged step body (see `procedure-conversion-design.md`) |
| run | `runs.create|start|finish|cancel|nudge|list|get` | the ledger, transitions, failure class, events |
| agent | the agent-layer actions (`agents.*`, the role/tool wiring delivered by #1921) | the actor that executes a step |
| tool | the action registry + `service_endpoint.*` | the callable and its tenant destination |
| events | the run/process event append + the event topic match | the SSE/story feed the clients consume |

## 2. The lifecycle mapping (measured, one row per w2v operation)

| w2v operation | Conveyor primitive | State at baseline | Owning unit |
|---|---|---|---|
| create and start a run | `runs.create`/`runs.start`; `process_runs.start` for a process | **exists** | — |
| status, list, tree | `runs.get`/`runs.list`; the process run trace | **exists** | — |
| cancel | `runs.cancel` (status-guarded transition) | **exists** | — |
| nudge / re-queue | `runs.nudge` | **exists** | — |
| pause and resume | `runs.pause` / `runs.resume` for the free pause over the existing `run` row (`running ↔ waiting_approval`, no approval row); `approvals.decide` remains the gated resume | **locally built source** (WP-M6M2) — merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25; live-pending; the approval-gated path is unchanged | WP-M6M2 |
| checkpoints and restart plan | `runs.checkpoints_get`, `runs.checkpoints_edit` and `runs.restart_plan` over the `run_step` attempt rows of the run trace | **exists** — a checkpoint is the `run_step` attempt row; the restart plan is a read-only preview | — |
| regenerate a stage | `runs.regenerate` starts a new root process run on the same card from the source run's pinned process version through `process_runs.start`; never an in-place mutation | **locally built source** (WP-M6M2) — merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25; live-pending | WP-M6M2 |
| regenerate-clip / renarrate-clip / reorder / apply-edits | `studio.timeline.*` and the M5V proposal/timeline actions | **on the M5V lane (#1749), not on main** | #1749 |
| stage I/O and step results | the process run trace (`step`, `trace` internals) and the run step outputs | **exists** | — |
| events / SSE | the run and process events on the event bus; the clients' story feed | **exists** (events emitted); the content surface consumes them via #2064 | #2064 / fabric-run |

The remaining gap rows are closed locally by WP-M6M2 in `crates/actions/src/m6_reads.rs`
(`runs.pause`, `runs.resume`, `runs.regenerate`) and reuse the existing checkpoint/restart reads
(`runs.checkpoints_get`, `runs.checkpoints_edit`, `runs.restart_plan`) in
`crates/actions/src/control/runs.rs`. They add **actions over the existing run and process
tables**, not a scheduler: the worker and the run queue stay the only execution path. The local
build is merged in PR #3449 (`b9b96f9849`) and deployed 2026-12-25, live-pending; no live pause, resume or regeneration is claimed.
Checkpoint and restart-plan rows are now **exists** (not gaps): `run_step` attempt rows are the
checkpoint record and `runs.restart_plan` derives the restart preview without writing.

## 3. Project type → process → run

1. `projects.create` names a `project_type` code from the catalogue (the 16 content codes).
2. The published process row for that type carries the ordered steps (the M1 phase order).
3. `process_runs.start` materialises the steps, binds each to its procedure key and starts the
   first step's job.
4. Each step runs its action through the one engine (the run budget and licence gates apply), and
   its output is the next step's input.
5. The run finishes when the last step's output is stored; `produce.deliver`/the manifest records
   the deliverable (the existing delivery contract).

A step whose action is a long media job enqueues the executor kind behind the action (the existing
`media.*` pattern); the run waits on the job, never on a poll loop in the API request.

## 4. Agents and tools

An agent (the agent layer, #1921) is the optional actor for a step: a procedure's `inspection`
names a judge and a step may name an agent role. The agent calls tools through the action registry;
the tool's destination and credential resolve through the tenant's BYO registration
(`service_endpoint.*`), never a hardcoded host. A step with no agent runs the action directly.

## 5. The provider model (BYO, all GPU services)

Owner decision 2026-12-10: **every** GPU service is always stored in the BYO registration database;
the owner's own rows may be `https://api.nonagentic.ai/<service>`; `vlm` and `ocr` join the
vocabulary; video provider dialects are part of the video registration; no local video service, the
live leg blocked with evidence.

- Registrable set: `inference`, `tts`, `asr`, `image_gen`, `video_gen`, `vlm`, `ocr`, `laya`.
- Resolution: the tenant row first, then the deployment environment, then a typed `unconfigured`;
  the platform hint is a migration fallback and is never advertised for a service with no verified
  route (`video_gen`).
- Credentials: the run alias, then the tenant `<service>.token`, then the action secret; write-only,
  never returned or logged; the probe, closed settings and clear-credential semantics are #2039's.
- Video: the registration's closed settings carry the provider dialect (Kling/Runway/Veo/Sora/
  Seedance) and model; `media.generate_video` maps submit/poll/result per dialect; the live leg is
  NOT-RUN until a provider is designated.

## 6. What is not built here

No orchestrator service, no Celery/Redis scheduler beyond the existing worker, no second run table,
no second secret store, no second event bus. A w2v operation that cannot map to a fabric primitive
is either a fabric-run gap (Section 2) or is declared out with a reason in the build unit — never
absorbed silently.
