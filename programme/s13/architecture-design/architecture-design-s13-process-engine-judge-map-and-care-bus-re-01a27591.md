---
document_id: "01a27591-c977-754b-a9ba-762dab8373ba"
version: 1
title: "Architecture Design — S13 Process Engine, Judge, Map and Care-Bus (retrospective, 2026-11-29)"
project: "S13"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:38:41.676333+00:00"
---

# Architecture Design — S13 Process Engine, Judge, Map and Care-Bus (retrospective, 2026-11-29)
## Context and boundary

In scope are the three migrations, the process and SOP publish validation, the step executor with agent, computed, gate and call kinds, the judge with its reject and outage ladder, the run tree's root-only live index and depth bound, `crates/bus` with the relay and dead-letter stream, the computed set that absorbs `conveyor.start`, `wip.pull` and `err.card`, the 280-process default catalogue, and the 348-row dispositions ledger. Out of scope are data migration D7, the map and stage editor beyond…

The boundary is the member's own product surface and the record rows this rework writes; no other project's files are touched.

## Aggregates, tables and actions

The design is the delivered one: the member's product surfaces named in the SoAW, the register and WBS rows the factory writes, and the actions the acceptance manifest exercises. The acceptance checks are: S13-project; S13-baseline; S13-charter; S13-closure-outputs; S13-contract; S13-review; S13-closure-gate; S13-waivers; S13-pi-cadence; S13-pi-plan; S13-pi-objectives; S13-lessons; S13-wsjf; S13-demo-credits; S13-product; S13-artefact-standard; S13-rework.

## Decisions

S13 delivers the process executor: ordered steps of kind agent, computed, gate and call, each with its SOP and inspection; a judge that reruns a rejected output with the reason at most twice and then blocks, while an outage waits; a run tree with one live root per card, one live child per (parent, step) and depth at most 3; the care-bus with groups, a dead-letter stream and replay from Postgres; the 280-process default catalogue; and the 348-row dispositions ledger with no delta. It also commits the retained workflow engine as the tool-sequence executor and records the unshipped workflow catal…

The Phase-G review level is `compliant`: This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The packages it answers are named here. `closed_without_closure_review:S13` is resolved by the closure and closure-review outputs this pack publishes. `std-pmp-change-control-s13:S13`, `std-pmp-project-baseline-s13:S13`, `std-pmp-project-registers-s13:S13` and `std-pmp-project-wbs-s13:S13` resolve from the pack's baseline, registers, cha…

## Acceptance

The gate is the plan's §7 block: the process limb with the gate parked and resumed and a coach child on the parent's card; the judge's accept, reject with the reason, two-reject BLOCK and outage wait; the run tree's root refusal, child allowance, depth refusal and cascade cancel; the bus's duplicate idempotency, `FLUSHALL` re-delivery and dead-letter; the 280-process catalogue; the 348-row ledger with no `delta:` row; and the Postgres-only limb with Redis stopped. The record-side gate is the 17 checks in `acceptance/programme/S13.toml`.

## Architecture artefacts

- Stakeholder Map — S13 Process Engine (Phase A)
- Driver/Goal/Objective Catalog — S13 Process Engine (Phase A)
- Requirements Catalog — S13 Process Engine (Phase A)
- Solution Concept Diagram — S13 Process Engine (Phase A)
- Business Capability Map — S13 Process Engine (Phase B)
- Data Entity/Data Component Catalog — S13 Process Engine (Phase C)
- Technology Standards Catalog — S13 Process Engine (Phase D)
