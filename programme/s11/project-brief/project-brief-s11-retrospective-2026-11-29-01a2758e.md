---
document_id: "01a2758e-42a7-72b6-ba33-7cdb7dd3976f"
version: 1
title: "Project Brief — S11 (retrospective, 2026-11-29)"
project: "S11"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:35:57.444275+00:00"
---

# Project Brief — S11 Processes, Steps and SOPs (retrospective, 2026-11-27)

## Outcome

A published process drives one card: ordered steps, each a registry action with a resolved input template and an optional approval gate, execute as a run with one immutable run_step per attempt, and a published SOP supplies the criteria the step is judged against. The outcome is true in the tree today on the loopback harness and is exercised by the suites named under Acceptance; the plan's §7 two-process rehearsal is the live gate and is deferred.

## Boundary

S11 owns the process, process_step, procedure (SOP), process_map and run_step tables; the process, SOP and map actions; publish validation; one template resolver; the process.step job and its executor. It does not own matrix legality (S03), approval transport (S06), sub-processes, the run tree, engine and editor (S13), screens (S12) or PDL (never). The default 280-flow seed is deferred by the owner's 2026-11-09 decision and is not carried as delivered.

## Reuse sources

The plan's source table names what S11 reads: S03's run, approval, card_type, catalogue_entry and revision rows with run::transition; S04's registry, GET /api/actions and JSON-Schema validation; S06's runs.*, approvals.decide|list, job runner and SSE run:{id}; and S07's migrate --seed for the card_type and gate catalogue. The resolver reuses the action schema validation rather than a second input grammar, and the executor reuses the action engine's invocation and idempotency path.

## Inception units

The plan's build order is the inception sequence: migration 0015 and the run_step shape; the domain types and publish checks; the template resolver with its case table; the store create, fork, materialise, claim and record; the six SOP actions and problem+json codes; publish with the manifest, gate and revision freeze; start with card checks and materialisation; the executor and process.step job; gate, retry, continue and cancel; the served lock; the seed decision; and the gate rehearsal. Each step has a named test binary in the plan.

## Dependencies

S03 supplies run, approval, card_type, catalogue_entry and revision plus run::transition; S04 the registry and schema validation; S06 runs, approvals, the job runner and SSE; S07 the seed that writes card types and the gate catalogue the publish check reads. S11 in turn blocks S12's declared read models and S13's sub-processes and run tree. S15 fills the executor-scoping arm and S16 adds the prompt-audit member to procedures.publish. The project row records the first four edges, and all four upstream members are green at the same snapshot.

## Acceptance

The plan's §7 block is the acceptance: create and publish an SOP, create a three-step process with a gated second step, start it on a card, observe waiting_approval, decide as a second admin, and finish with three succeeded run_step rows with non-empty input and output and one approval. The negatives are an unresolved variable (422 with a problem+json type, not an empty string), an unknown action refused at publish, and a retry that leaves two rows at the failed position. The local proof is crates/actions/tests/procedures.rs, process_start.rs, process_step.rs and process_cancel.rs plus the domain unit tests; the §7 live block is recorded as not executed.

## Capabilities

Process and SOP authoring with version families; an executable ordered step sequence; a checked SOP carrying definition of ready, definition of done, acceptance criteria, inspection and outputs; approval-gated execution over the S06 state machine; and an append-only run trace. Each capability is delivered by a named module in the Phase C catalog and asserted by a named suite; none depends on a second gate machine or a second run state machine.

## Plan

The plan is docs/plans/slices/S11-procedures.md, amended 2026-11-09 for the process/step/SOP split. Its build order is complete in the tree through step 12 except the seed, which the owner deferred. This brief is the retrospective reading of that plan at the 2026-11-27 snapshot, and the tranche-6 review is the project's closure forum.
