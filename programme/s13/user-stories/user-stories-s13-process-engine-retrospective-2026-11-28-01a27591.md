---
document_id: "01a27591-ad5d-75b4-990b-3fe7a58c925e"
version: 1
title: "User Stories — S13 Process Engine (retrospective, 2026-11-28)"
project: "S13"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:38:31.654797+00:00"
---

# User Stories — S13 Process Engine (retrospective, 2026-11-28)

## Personas

The tenant process author designs or overrides a process and its SOPs; D29 makes that a row, not a code constant. The platform engineer operates the worker, the catalogue loader and the care-bus. The coach receives a card whose judged output exhausted its reject budget. The SRO is accountable for the tranche outcome, and the Architecture Board approves the artefact set. The programme office reads the dispositions ledger to reconcile the 348 old flows.

## Stories

- As a tenant process author, I want to publish a versioned process of agent, computed, gate and call steps, each with its SOP, so that a card's work has a reviewed definition of ready and done. @verify=S13-process-author
- As a platform engineer, I want one executor that dispatches on the step's kind and is idempotent on (run_id, position, attempt), so that a retry cannot duplicate a side effect. @verify=S13-step-executor
- As the coach, I want a rejected step to rerun with the judge's reason at most twice and then block to me, so that a bad output escalates instead of looping. @verify=S13-judge-ladder
- As a workflow owner, I want a call step to resolve its target process-first and workflow-second, so that the retained tool sequences stay executable without becoming a second process engine. @verify=S13-call-step
- As the programme office, I want every old n8n node mapped to a process, an absorbed handler or a retirement row with no delta, so that the 348 flows are dispositioned rather than silently dropped. @verify=S13-dispositions

## Scenarios

- Given a published process with a gate step, when the step executes, then the approval opens and the run parks until a decision resumes it. @verify=S13-gate-resume
- Given a step whose judge rejects the output, when the reject budget is not exhausted, then the same position reruns with the reason; when the budget is exhausted, then the run fails and the card goes BLOCKED to the coach. @verify=S13-reject-ladder
- Given a laya outage during judging, when the step is re-enqueued, then the outage parks the step and is never counted as a reject. @verify=S13-outage-wait
- Given a live root run on a card, when a coach child starts, then the child is accepted at depth one while a second live root is refused. @verify=S13-run-tree
- Given Redis is flushed mid-run, when the relay replays the unpublished event rows, then the run state is reproduced with one outcome per step. @verify=S13-bus-replay
- Given the seed catalogue, when the loader applies it twice on a fresh database, then 280 type processes and 350 SOPs publish idempotently. @verify=S13-catalogue

## Verify

Each story's scenario is carried by the gate commands in `docs/plans/slices/S13-n8n-engine.md` §7: `process_step`, `project_start`, `computed_set`, `judge`, `process_tree`, `bus_delivery`, `n8n_migration`, `agent_run_resolved`, `call_step`, `process_catalogue` and `upstream_tokens`, plus the 280-entry manifest and the 348-line ledger. The project's 17-check manifest `acceptance/programme/S13.toml` is the record-side verification. A scenario whose proof is CI-only or stub-backed says so in the acceptance-criteria document rather than being counted as locally green.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #7 — S13 — the stage editor and the retirement-gate cleanup (W4/W5 done)
  - #136 — bus_delivery: the Redis-loss test wipes its siblings' streams (flaky checks)
  - #179 — engine: err.card must not coach a coach — cap the recursion and skip closed projects
  - #198 — engine: the laya judge request does not match the service contract (422)
  - #620 — fix: completions.create accepts the null replay content an OpenAI client sends
  - … and 2 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22937-aac8-7338-8497-832c772a78b2.html`.

## Notes

- Scope: the stories of S13 — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
