---
document_id: "01a26611-29e7-720b-9930-24d58d4901f5"
version: 1
title: "Evidence — T12 One organisation loop"
project: "T12"
unit: "T12"
category: "evidence"
published_at: "2026-12-11T17:56:21.059642+00:00"
---

# Evidence — T12 One organisation loop (retrospective projection, 2026-11-28)

## Claim

T12's loop is constructed and proven in the server harness: request → PM → delivery jobs → coach interruption → kata → development project → deploy/live verify → operations incident → lesson, with every transition audited and the loop within budget, and one benefit baselined and read by the acceptance harness. The project's acceptance is open: the live half of P7 was not exercised (owner ruling 2026-11-24).

## Evidence

`apps/server/tests/organisation_loop.rs` (12 scenarios), including `request_to_pm`, `development_project_deploy_and_live_verify`, `deploy_failure_to_incident`, `incident_to_promoted_lesson`, `every_loop_transition_audited`, `loop_within_budget` and `architecture_and_benefits_acceptance`. PR #670, merge `64f3d6ec370da089cefa46b4d8b6b80092ac98ad` (head `e65552f0`). The deployed P6 service answered `GET /health` 200 at digest `sha256:84c75723…`, tag `sha-64f3d6e`, 2026-11-24T21:00:07Z.

## Verification

`cargo test -p conveyor-server --test organisation_loop` on a checked-out main; the deployment probe is `curl -fsS https://<deployed-host>/health` at the tag above. The compile verdict is the repository's GitHub-hosted preflight; no retired `rbuild` command is claimed.

## Links

`docs/plans/inception/T12/{00-project-brief,01-inception-analysis,02-architecture-design}.md`; `docs/plans/T12/evidence.md`; issue #88; PR #670; this pack's closure review and readiness gate.

## Gap

The acceptance is open and this document does not claim it: P7's live half is not exercised (owner ruling 2026-11-24); the rollback exercise was not run; the budget binding is an open question and the observed refusal is the inference router's `429 budget_exceeded`, not a conveyor-side spend gate; and no live benefit delta is claimed. The record read `active` at the 17:03:33Z snapshot and `closed` at the later one because the record was replaced at 17:04:57.486Z by a copy of the promoted production state; the closed row's `updated_at` is 2026-11-27T03:02:59Z, predating today's record, and this copy's audit holds no close action for T12; the closure review this pack authors is its declared closure output, and the closure is taken with the four items carried.
