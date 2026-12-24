---
document_id: "01a2758e-4ee1-748d-9992-d65bf2fc2f28"
version: 1
title: "Closure review — S11 (retrospective, 2026-11-29)"
project: "S11"
unit: ""
category: "closure-review"
published_at: "2026-12-14T17:36:02.607792+00:00"
---

# Closure Review — S11 Processes, Steps and SOPs (retrospective, 2026-11-27)

## Outcome vs acceptance

Against the plan's §7 gate, the tree covers the local path: an SOP and a process are created and published, a card starts the run, a step parks on an approval, the approval resumes it, and the run finishes with three succeeded run_step rows. The suites assert the same path in-process, plus the refusal cases (unresolved template, unknown action at publish) and the retry attempt rows. The live two-process §7 block is not executed in this pack and is recorded as S11-R1 rather than met. The level is compliant for the record set because the pack supplies the lifecycle and the suite tree carries the assertions.

## Evidence

crates/actions/tests/procedures.rs (create, update, publish, retire, one published version per key, list pages), process_start.rs (materialisation, idempotency, one live root run per card, card-type mismatch, published-only start), process_step.rs (claim and record, replay, chaining, unresolved template, continue, retry, gate park, approve, reject and expire), process_cancel.rs (skip queued steps, void a pending gate), process_maps.rs (map authoring and tenant isolation); the resolver and SOP unit tests in crates/domain/src/template.rs and crates/domain/src/procedure.rs; migrations 0015, 0016, 0017, 0021, 0022 and 0035. The receipt docs/evidence/rework/S11.json records the pre-pack state: red on 14 of 19 checks.

## Open items

The default procedure seed is zero under George's 2026-11-09 decision (S11-R2). The plan's §7 two-process gate is not executed here (S11-R1). The S15 executor-scoping arm is unresolved by design (S11-R3). The plan's §7 refusal-code names and its migration reference drift from the tree (S11-I2). Tranche 6's authorisation is carried by the standing delegation and the tranche review, not by a tranche approval in the record (S11-I3).

## Decision

The project is closed. The closure is taken by an approver other than the requester under the standing delegation, the closure review is recorded in the same pack, and the tranche-6 review is the forum that accepts it. No waiver is claimed, no manifest check is weakened, and the open items above are carried into the project registers rather than closed by prose.
