---
document_id: "01a2805f-9e91-776d-933d-fc58a9edc61d"
version: 1
title: "Epic — T19 Decision forums (meetings)"
project: "T19"
unit: "T19"
category: "epic"
published_at: "2026-12-16T19:41:35.583537+00:00"
---

# Epic — T19 Decision forums (meetings)

## Epic

the meeting is a card plus a typed record: an agenda item that decides names one approval, each qualifying seat records one position, close_item derives the item's outcome by arithmetic over the positions and the linked approval's stricter policy (quorum, required departments, dual control, evidence, conflict exclusion), an observer never counts, a human who requested the gate is always excluded (P4), a quorum miss defers with reason inquorate, an item with no outcome cannot close, and no transcript or chat is a decision; the eight meetings suites and the web room spec pass

The project row `01a20c80-b9b8-7214-abc6-f2c4f75a1fc1` is `active` at version 9 (tranche 4, phase G). SPEC_V2 slice T19 (docs/SPEC_V2.md §12)

Acceptance is discharged by `acceptance/programme/T19.toml` and its executable capability check `T19-meeting-gate` (`scripts/check-t19-meeting-gate.py --self-test`): the named tests and actions exercise the declared gate clause by clause: the meeting is a card plus a typed record; an agenda item that decides names one approval; each qualifying seat records one position; close_item derives the item's outcome by arithmetic over the positions and the linked approval's stricter policy (quorum, required departments, dual control, evidence, conflict exclusion); an observer never counts; a human who requested the gate is always excluded (P4); a quorum miss defers with reason inquorate; an item with no outcome cannot close; and no transcript or chat is a decision; the eight meetings suites and the web room spec pass.

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| the meeting is a card plus a typed record | proved by the named executable tests, bound by `T19-meeting-gate` | `crates/api/tests/meetings_policy.rs::a_meeting_is_a_card_with_its_dod`, `crates/api/tests/meetings_policy.rs::a_meeting_pins_its_type_version` |
| an agenda item that decides names one approval | proved by the named executable tests, bound by `T19-meeting-gate` | `crates/api/tests/meetings_agenda.rs::an_item_names_exactly_one_approval`, `crates/api/tests/meetings_agenda.rs::an_item_without_evidence_is_refused` |
| each qualifying seat records one position | proved by the named executable tests, bound by `T19-meeting-gate` | `crates/api/tests/meetings_attendance.rs::one_live_position_per_participant`, `crates/api/tests/meetings_decision.rs::majority_records_each_seat_and_keeps_dissent` |
| close_item derives the item's outcome by arithmetic over the positions and the linked approval's stricter policy (quorum, required departments, dual control, evidence, conflict exclusion) | proved by the named executable tests, bound by `T19-meeting-gate` | `crates/api/tests/meetings_decision.rs::majority_records_each_seat_and_keeps_dissent`, `crates/api/tests/meetings_decision.rs::a_meeting_never_lowers_dual_control`, `crates/api/tests/meetings_decision.rs::a_unanimous_reject_resolves_rejected`, `crates/api/tests/meetings_attendance.rs::a_missing_department_defers_inquorate`, `crates/api/tests/meetings_decision.rs::the_conflict_rule_excludes_the_judged_seat` |
| an observer never counts | proved by the named executable tests, bound by `T19-meeting-gate` | `crates/api/tests/meetings_decision.rs::a_tie_defers_and_observers_do_not_count` |
| a human who requested the gate is always excluded (P4) | proved by the named executable tests, bound by `T19-meeting-gate` | `crates/api/tests/approval_dual.rs::the_requester_cannot_decide_their_own_gate`, `crates/api/tests/meetings_binding.rs::board_sitting_uses_close_item` |
| a quorum miss defers with reason inquorate | proved by the named executable tests, bound by `T19-meeting-gate` | `crates/api/tests/meetings_attendance.rs::a_missing_department_defers_inquorate`, `crates/api/tests/meetings_binding.rs::a_quorum_miss_defers_inquorate` |
| an item with no outcome cannot close | proved by the named executable tests, bound by `T19-meeting-gate` | `crates/api/tests/meetings_outcomes.rs::close_refuses_an_open_item`, `crates/api/tests/meetings_outcomes.rs::minutes_need_the_chair_and_match_the_rows` |
| and no transcript or chat is a decision | proved by the named executable tests, bound by `T19-meeting-gate` | `crates/api/tests/meetings_decision.rs::majority_records_each_seat_and_keeps_dissent`, `crates/api/tests/meetings_policy.rs::a_job_seat_writes_a_participant_decision` |
| the eight meetings suites and the web room spec pass | proved by the named executable tests, bound by `T19-meeting-gate` | `crates/api/tests/meetings_policy.rs::a_meeting_is_a_card_with_its_dod`, `crates/api/tests/meetings_agenda.rs::the_item_set_is_l0_over_the_sources`, `crates/api/tests/meetings_attendance.rs::one_live_position_per_participant`, `crates/api/tests/meetings_decision.rs::majority_records_each_seat_and_keeps_dissent`, `crates/api/tests/meetings_outcomes.rs::an_action_becomes_a_card`, `crates/api/tests/meetings_human_seat.rs::the_owner_decides_on_web_and_mcp_via_meeting`, `crates/api/tests/meetings_metering.rs::participant_hours_enter_the_rollup`, `crates/api/tests/meetings_console.rs::a_governance_body_convenes_its_standing_meeting` |
| `T19-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |

## Enablers

- Execution: `scripts/check-t19-meeting-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_t19.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/T19.toml` (18 checks, 18 gate_checks).

- Live delivery contract `01a23d07-b22f-7b87-8622-80299c6f4c8c` (version 2, status `live`).

- Phase-G compliance review `01a27ff0-0626-75c1-8f65-ff0e4f7f2e81` (level `consistent`), recorded under published delegation `01a2757d-b30b-7256-990c-b6bed029befa`.

- Published record: 36 outputs for `T19` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/T19.json` and `docs/evidence/rework/T19/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 10 |
| Time criticality | 8 |
| Risk reduction / opportunity enablement | 10 |
| Job size | 13 |
| **WSJF** | **(10 + 8 + 10) / 13 = 2.2** |

The inputs are 1 accepted WBS deliverable(s): `01a22409-6da8-70d9-abd5-9d4681a008a4` — The decision-forums slice — meetings as the decision forum over cards, approvals, positions and governed minutes.


## Dependencies

- needs `T1` Plan spine
- needs `T2` Decision ladder
- needs `T3` PM job
- needs `P0` Programme definition — vision, blueprint, plan and project briefs


## Links

- Plan: `docs/SPEC_V2.md#12`.

- Acceptance: `acceptance/programme/T19.toml`, `scripts/check-t19-meeting-gate.py`, `scripts/ci/tests/test_audit_t19.py`, evidence `docs/evidence/rework/T19.json`.

- Issues: #605, #606, #650.

- Review and contract: review `01a27ff0-0626-75c1-8f65-ff0e4f7f2e81`, contract `01a23d07-b22f-7b87-8622-80299c6f4c8c`.
