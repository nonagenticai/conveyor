---
document_id: "01a2758f-61c1-70aa-9ee6-eefba6e83b9b"
version: 1
title: "Architecture Design — S11 Processes, Steps and SOPs (retrospective, 2026-11-29)"
project: "S11"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:36:52.689536+00:00"
---

# Architecture Design — S11 Processes, Steps and SOPs (retrospective, 2026-11-29)
## Context and boundary

In scope are migrations 0015 (procedure, procedure_step, run_step), 0016 (the draft index), 0017 (lock_version), 0021 (the run capability seam), 0022 (the kata_executor role) and 0035 (the rename to process/process_step, the SOP table and process_map); the process, procedure (SOP) and process_map actions; publish validation and the frozen revision; the resolver in crates/domain/src/template.rs; and the executor in crates/actions/src/process/step.rs dispatched as the process.step job. Out of scop…

The boundary is the member's own product surface and the record rows this rework writes; no other project's files are touched.

## Aggregates, tables and actions

The design is the delivered one: the member's product surfaces named in the SoAW, the register and WBS rows the factory writes, and the actions the acceptance manifest exercises. The WBS deliverable is "Executable documentation — a published process of steps, a versioned SOP per step, and an immutable run trace".

## Decisions

S11 delivers executable documentation on a card: a versioned process of ordered steps, each naming a registry action and a resolved input template, each judged against a versioned SOP, executed as a run with one immutable run_step per attempt, with gates, retry, continue and cancel. The project also records what it does not deliver — the default procedure seed, the plan's §7 live two-process rehearsal and the S15 executor-scoping arm — as deferred or open items.

The Phase-G review level is `compliant`: This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The 2026-11-09 build was measured and re-read at the 2026-11-27 snapshot: the process and SOP tables exist with their partial unique indexes; publish validates the manifest, the gate catalogue, the SOP and the template rules in one transaction and freezes a revision; process_runs.start materialises a run and one queued run_step per step;…

## Acceptance

The gate is author → publish → execute a process run: an SOP and a three-step process are created and published, a card starts the run, the second step parks on an approval, the approval resumes it, and the run finishes with three succeeded run_step rows, non-empty input and output, and one approval. The negative proofs are an unresolved template (422 refusal, never an empty string), an unknown action refused at publish, and a retry that appends a second attempt row. The local proof is the suite set in crates/actions/tests plus the domain unit tests; the plan's §7 two-process rehearsal is the…

## Architecture artefacts

- Stakeholder Map — S11 Processes, Steps and SOPs (Phase A)
- Driver/Goal/Objective Catalog — S11 Processes, Steps and SOPs (Phase A)
- Requirements Catalog — S11 Processes, Steps and SOPs (Phase A)
- Solution Concept Diagram — S11 Processes, Steps and SOPs (Phase A)
- Business Capability Map — S11 Processes, Steps and SOPs (Phase B)
- Data Entity/Data Component Catalog — S11 Processes, Steps and SOPs (Phase C)
- Technology Standards Catalog — S11 Processes, Steps and SOPs (Phase D)
