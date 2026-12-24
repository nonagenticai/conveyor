---
document_id: "01a2661b-10ba-7753-92fc-1ae711797823"
version: 1
title: "Statement of Architecture Work — T4 Kanban coach (retrospective, 2026-11-28)"
project: "T4"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-11T18:00:47.067369+00:00"
---

# Statement of Architecture Work — T4 Kanban coach (retrospective, 2026-11-28)

## Assignment

Rework T4 by the reconstituted TOGAF/MSP lifecycle: author the charter, this Statement of Architecture Work, the seven mandatory Phase A–D artefacts, the delivery contract, the WBS deliverable and the Phase-G review, and publish the project-brief and evidence outputs that SPEC_V2 §12's kanban coach owes. The work records the non-conformant review inherited from the facts, leaves the project active, and claims no closure.

## Scope

The coach write path on the board and the action spine: `coach_interruption` and `coach_remedy`, the five-term triage set and six-term remedy set, the `coach.window` policy (default 24-hour window, 0.7 confidence floor, systemic classes), the human gates `coach.escalation`, `coach.ask` and `coach.kata`, the `kata.open` hand-off for systemic classes, and the executable gate `scripts/check-t4-coach-gate.py` over the twelve tests in `crates/actions/tests/coach.rs`. Out of scope: the kata lifecycle after open (T5, issue #77), the board UI (S12), card writes outside the action path, and any second board or comment store.

## Responsibilities

The programme architect (conveyor-e2e) authors the pack; the Architecture Board (conveyor-architecture-board) approves the Phase A–D set; conveyor-approver records the Phase-G review. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, distinct from the requester `01a1e607-17d9-77d3-98d3-a43a87c4633d`, approves the contracts and took the scope baseline `01a2028d-e17b-793d-9ea2-fe4f7f8e2b72` on 2026-11-22T09:19:40Z.

## Acceptance criteria

SPEC_V2 §12's four clauses, each bound to named tests by `scripts/check-t4-coach-gate.py`: (1) an injected failure yields exactly one coach card and one remedy — `an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, `the_seeded_coach_process_yields_one_card_one_triage_and_one_remedy`, `a_duplicate_remedy_is_refused`; (2) a repeat signature escalates — `a_repeat_signature_escalates_instead_of_a_second_card`, `an_escalated_signature_is_not_retried`; (3) no coach card about a coach card — `a_failed_coach_run_never_opens_a_coach_card`, `a_nested_coach_run_is_refused`, `a_coach_card_cannot_be_created_through_the_public_path`, `the_coach_chain_settles_at_one_card`; (4) a systemic class opens a kata — `a_systemic_class_opens_one_measured_kata`, `a_systemic_class_without_a_pinned_instrument_escalates`, `a_transient_class_opens_no_kata`. The acceptance instrument is `acceptance/programme/T4.toml`; the snapshot records no green run of these clauses, so this statement does not record acceptance.

## Contract

The delivery contract for T4 is the live row this rework requests and the Board approves (kind `delivery_contract`, phase F); its Phase-G review is recorded against that contract at level `consistent`. The live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634, and the contract review 01a2028e-a1be-779d-a762-8d118fc2ec0b was decided by conveyor-approver under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The review records non_conformant with no active waiver, and this retrospective contract records the approval route without claiming a compliant level o
