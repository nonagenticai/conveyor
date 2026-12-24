---
document_id: "01a27591-e4fd-7228-8675-f017675d7922"
version: 1
title: "Project Brief — S13 (retrospective, 2026-11-29)"
project: "S13"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:38:43.396181+00:00"
---

# Project Brief — S13 Process Engine, Judge, Map and Care-Bus (retrospective, 2026-11-28)

## Outcome

The conveyor executes processes rather than n8n graphs: a card's work is an ordered list of agent, computed, gate and call steps, each with an SOP that states its definition of ready and done and the inspection that judges its output. A run is a tree rooted once per card, the coach can work under the same card's live root, and the 348 old flows are dispositioned node by node with no delta rows.

## Boundary

In scope are the three migrations, the process and SOP publish validation, the step executor, the judge, the run tree, `crates/bus` and its relay, the computed set, the 280-process default catalogue and the dispositions ledger. Out of scope are data migration D7, the map and stage editor beyond a read/author form (S12), the `cap.*` prompts (S15/S21), the benchmark and eval slices, w2v/media production, parallel fan-out, any Python, and old-flow retirement, which the 2026-11-10 scope correction removed from the launch gate.

## Reuse sources

The plan's §4 table is the source list: the v4 `model.md` and `capability-flows.md` vocabulary, the v4 `README.md` rules R348(2), R359(1-4) and R347(3) for the laya judge, `agent/crates/agent-api/src/runtime/bus.rs` from `care-bus-agents@96c608c` for the care-bus envelope and groups, the case and orchestrator shapes for a run that waits, S11's process and step storage, S15's capability readiness seam, and `docs/evidence/S13-ENGINE.md` for the DAG's measured history.

## Inception units

The build order is the inception sequence: schema and validation; the step executor and run tree; the judge; `projects.create` and the start card; the computed handlers; the bus; the catalogue; the session-2 executor defects W4, W5, D29 readiness, the catalogue end to end and the per-tenant upstream tokens; and the session-3 step, gate/call, lifecycle, lease, judge-record, map and install contracts. Item 13, the reusable workflow catalogue, is the one inception unit not shipped.

## Dependencies

The project row records needs-edges to S03, S04, S11 and S15. S12 owns screens 7 (processes) and 22 (process map), S19's `eval_runs` carries the eval inspection, and the retained workflow engine inside this repository supplies the tool-sequence limb. `v1-s13-1` is the open code finding whose route is a minimal workflow catalogue or a withdrawn built claim.

## Acceptance

The plan's §7 gate is the acceptance: the process limb with the gate parked and resumed and the coach child; the judge's accept, reject-rerun, two-reject BLOCK and outage wait; the bus's duplicate idempotency, `FLUSHALL` re-delivery and dead-letter; the 280-process catalogue; the absence of a `delta:` row in the 348-row ledger; and the Postgres-only limb with Redis stopped. The 17 checks in `acceptance/programme/S13.toml` are the record-side gate.

## Capabilities

Seven capabilities: process authoring and publish, process execution, judged acceptance, run-tree orchestration, durable bus delivery, map authoring and read, and flow-disposition parity. Each is delivered by a named module in the Phase B and C artefacts and proven by a named test or generated file; none is an aspiration without a target.

## Plan

The plan is `docs/plans/slices/S13-n8n-engine.md`. Its build order is complete except item 13, the reusable workflow catalogue; item 14's historical fixtures are in the repository and drive the workflow-side diff. The bus test is CI-only in this environment. The map's live-status source, the laya wire shape and the tenant map node remain the plan's open questions with defaults, and the tranche-8 rework is the project's re-closure forum.
