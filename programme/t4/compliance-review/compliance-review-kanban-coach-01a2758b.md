---
document_id: "01a2758b-983c-77a2-b323-420a98758539"
version: 1
title: "Compliance Review — Kanban coach"
project: "T4"
unit: "artefact:T4:compliance-review:5fe810e37a6a901c"
category: "compliance-review"
published_at: "2026-12-14T17:39:08.286780+00:00"
---

# Compliance Review — Kanban coach

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 3,
  "rows": [
    {
      "contract_id": "01a2028d-942b-759a-ad59-ab9c38629977",
      "created_at": "2026-11-22T09:20:30.699998+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T4.toml",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T4.toml",
        "sha": "fc4ed551b7ad1a1c062781d6b820d0d700633c86"
      },
      "findings": "This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.",
      "id": "01a2028e-a1be-779d-a762-8d118fc2ec0b",
      "level": "non_conformant",
      "outcome": null,
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "reviewed_at": "2026-11-22T09:20:30.699998+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-22T09:20:30.699998+00:00",
      "version": 1
    },
    {
      "contract_id": "01a21d2c-88df-7544-8271-da1ba078edf4",
      "created_at": "2026-11-27T13:23:23.353577+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "ref": "conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0"
      },
      "findings": [
        {
          "finding": "v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate"
        },
        {
          "finding": "v1-p6-3 (P1, open): the rework rate is not computed anywhere"
        },
        {
          "finding": "v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently"
        },
        {
          "finding": "v1-p6-5 (P1, open): the coach is wired only to failed runs"
        },
        {
          "finding": "v1-p6-6 (P2, open): orphan coach cards can be created by the public create path"
        }
      ],
      "id": "01a21d2c-c669-79fa-9fe8-4721bbca9f45",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "reviewed_at": "2026-11-27T13:23:23.353577+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-27T13:23:23.353577+00:00",
      "version": 1
    },
    {
      "contract_id": "01a2240f-ef84-7519-8ff8-7c74f8b90289",
      "created_at": "2026-11-28T21:29:56.516366+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T4.toml",
        "acceptance_record": "docs/evidence/rework/T4.json",
        "coach_gate_instrument": "scripts/check-t4-coach-gate.py",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "delivery_contract": "01a2028d-942b-759a-ad59-ab9c38629977",
        "live_review": "01a2028e-a1be-779d-a762-8d118fc2ec0b",
        "manifest": "acceptance/programme/T4.toml",
        "scope_baseline": "01a2028d-e17b-793d-9ea2-fe4f7f8e2b72",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3",
        "statement_of_architecture_work": "01a2028b-dde6-7ed4-9e47-6e582f2341d8"
      },
      "findings": "This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.",
      "id": "01a22410-962d-7019-a4d6-748e9823763b",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "reviewed_at": "2026-11-28T21:29:56.516366+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T21:29:56.516366+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

```json
{
  "category": "compliance-review",
  "count": 3,
  "rows": [
    {
      "contract_id": "01a2028d-942b-759a-ad59-ab9c38629977",
      "created_at": "2026-11-22T09:20:30.699998+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T4.toml",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T4.toml",
        "sha": "fc4ed551b7ad1a1c062781d6b820d0d700633c86"
      },
      "findings": "This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.",
      "id": "01a2028e-a1be-779d-a762-8d118fc2ec0b",
      "level": "non_conformant",
      "outcome": null,
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "reviewed_at": "2026-11-22T09:20:30.699998+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-22T09:20:30.699998+00:00",
      "version": 1
    },
    {
      "contract_id": "01a21d2c-88df-7544-8271-da1ba078edf4",
      "created_at": "2026-11-27T13:23:23.353577+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "ref": "conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0"
      },
      "findings": [
        {
          "finding": "v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate"
        },
        {
          "finding": "v1-p6-3 (P1, open): the rework rate is not computed anywhere"
        },
        {
          "finding": "v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently"
        },
        {
          "finding": "v1-p6-5 (P1, open): the coach is wired only to failed runs"
        },
        {
          "finding": "v1-p6-6 (P2, open): orphan coach cards can be created by the public create path"
        }
      ],
      "id": "01a21d2c-c669-79fa-9fe8-4721bbca9f45",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "reviewed_at": "2026-11-27T13:23:23.353577+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-27T13:23:23.353577+00:00",
      "version": 1
    },
    {
      "contract_id": "01a2240f-ef84-7519-8ff8-7c74f8b90289",
      "created_at": "2026-11-28T21:29:56.516366+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T4.toml",
        "acceptance_record": "docs/evidence/rework/T4.json",
        "coach_gate_instrument": "scripts/check-t4-coach-gate.py",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "delivery_contract": "01a2028d-942b-759a-ad59-ab9c38629977",
        "live_review": "01a2028e-a1be-779d-a762-8d118fc2ec0b",
        "manifest": "acceptance/programme/T4.toml",
        "scope_baseline": "01a2028d-e17b-793d-9ea2-fe4f7f8e2b72",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3",
        "statement_of_architecture_work": "01a2028b-dde6-7ed4-9e47-6e582f2341d8"
      },
      "findings": "This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.",
      "id": "01a22410-962d-7019-a4d6-748e9823763b",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "reviewed_at": "2026-11-28T21:29:56.516366+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T21:29:56.516366+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

## Findings

The evidence for each finding, against the contract.

```json
{
  "category": "compliance-review",
  "count": 3,
  "rows": [
    {
      "contract_id": "01a2028d-942b-759a-ad59-ab9c38629977",
      "created_at": "2026-11-22T09:20:30.699998+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T4.toml",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T4.toml",
        "sha": "fc4ed551b7ad1a1c062781d6b820d0d700633c86"
      },
      "findings": "This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.",
      "id": "01a2028e-a1be-779d-a762-8d118fc2ec0b",
      "level": "non_conformant",
      "outcome": null,
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "reviewed_at": "2026-11-22T09:20:30.699998+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-22T09:20:30.699998+00:00",
      "version": 1
    },
    {
      "contract_id": "01a21d2c-88df-7544-8271-da1ba078edf4",
      "created_at": "2026-11-27T13:23:23.353577+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "ref": "conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0"
      },
      "findings": [
        {
          "finding": "v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate"
        },
        {
          "finding": "v1-p6-3 (P1, open): the rework rate is not computed anywhere"
        },
        {
          "finding": "v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently"
        },
        {
          "finding": "v1-p6-5 (P1, open): the coach is wired only to failed runs"
        },
        {
          "finding": "v1-p6-6 (P2, open): orphan coach cards can be created by the public create path"
        }
      ],
      "id": "01a21d2c-c669-79fa-9fe8-4721bbca9f45",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "reviewed_at": "2026-11-27T13:23:23.353577+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-27T13:23:23.353577+00:00",
      "version": 1
    },
    {
      "contract_id": "01a2240f-ef84-7519-8ff8-7c74f8b90289",
      "created_at": "2026-11-28T21:29:56.516366+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T4.toml",
        "acceptance_record": "docs/evidence/rework/T4.json",
        "coach_gate_instrument": "scripts/check-t4-coach-gate.py",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "delivery_contract": "01a2028d-942b-759a-ad59-ab9c38629977",
        "live_review": "01a2028e-a1be-779d-a762-8d118fc2ec0b",
        "manifest": "acceptance/programme/T4.toml",
        "scope_baseline": "01a2028d-e17b-793d-9ea2-fe4f7f8e2b72",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3",
        "statement_of_architecture_work": "01a2028b-dde6-7ed4-9e47-6e582f2341d8"
      },
      "findings": "This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.",
      "id": "01a22410-962d-7019-a4d6-748e9823763b",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "reviewed_at": "2026-11-28T21:29:56.516366+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T21:29:56.516366+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

```json
{
  "category": "compliance-review",
  "count": 3,
  "rows": [
    {
      "contract_id": "01a2028d-942b-759a-ad59-ab9c38629977",
      "created_at": "2026-11-22T09:20:30.699998+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T4.toml",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T4.toml",
        "sha": "fc4ed551b7ad1a1c062781d6b820d0d700633c86"
      },
      "findings": "This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.",
      "id": "01a2028e-a1be-779d-a762-8d118fc2ec0b",
      "level": "non_conformant",
      "outcome": null,
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "reviewed_at": "2026-11-22T09:20:30.699998+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-22T09:20:30.699998+00:00",
      "version": 1
    },
    {
      "contract_id": "01a21d2c-88df-7544-8271-da1ba078edf4",
      "created_at": "2026-11-27T13:23:23.353577+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "ref": "conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0"
      },
      "findings": [
        {
          "finding": "v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate"
        },
        {
          "finding": "v1-p6-3 (P1, open): the rework rate is not computed anywhere"
        },
        {
          "finding": "v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently"
        },
        {
          "finding": "v1-p6-5 (P1, open): the coach is wired only to failed runs"
        },
        {
          "finding": "v1-p6-6 (P2, open): orphan coach cards can be created by the public create path"
        }
      ],
      "id": "01a21d2c-c669-79fa-9fe8-4721bbca9f45",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "reviewed_at": "2026-11-27T13:23:23.353577+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-27T13:23:23.353577+00:00",
      "version": 1
    },
    {
      "contract_id": "01a2240f-ef84-7519-8ff8-7c74f8b90289",
      "created_at": "2026-11-28T21:29:56.516366+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T4.toml",
        "acceptance_record": "docs/evidence/rework/T4.json",
        "coach_gate_instrument": "scripts/check-t4-coach-gate.py",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "delivery_contract": "01a2028d-942b-759a-ad59-ab9c38629977",
        "live_review": "01a2028e-a1be-779d-a762-8d118fc2ec0b",
        "manifest": "acceptance/programme/T4.toml",
        "scope_baseline": "01a2028d-e17b-793d-9ea2-fe4f7f8e2b72",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3",
        "statement_of_architecture_work": "01a2028b-dde6-7ed4-9e47-6e582f2341d8"
      },
      "findings": "This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.",
      "id": "01a22410-962d-7019-a4d6-748e9823763b",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "reviewed_at": "2026-11-28T21:29:56.516366+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T21:29:56.516366+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

## Waivers

Each accepted deviation with its owner, reason, cost, risk and reassessment date.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "kind": "waiver_status",
      "title": "None recorded \u2014 0 waivers for this project",
      "waivers": 0
    }
  ],
  "source": "computed:waiver_status"
}
```

## Decision

The outcome and the conditions that attach to it.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "conditions": "none recorded",
      "decision": "consistent",
      "findings": "This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.",
      "id": "01a22410-962d-7019-a4d6-748e9823763b",
      "kind": "governing_review",
      "level": "consistent",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-28T21:29:56.516366+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22410-962d-7019-a4d6-748e9823763b: consistent governs; phase-H outcome not recorded (a phase-G decision is its level)"
    }
  ],
  "source": "computed:governing_review"
}
```

```json
{
  "category": "compliance-review",
  "count": 3,
  "rows": [
    {
      "contract_id": "01a2028d-942b-759a-ad59-ab9c38629977",
      "created_at": "2026-11-22T09:20:30.699998+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T4.toml",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T4.toml",
        "sha": "fc4ed551b7ad1a1c062781d6b820d0d700633c86"
      },
      "findings": "This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.",
      "id": "01a2028e-a1be-779d-a762-8d118fc2ec0b",
      "level": "non_conformant",
      "outcome": null,
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "reviewed_at": "2026-11-22T09:20:30.699998+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-22T09:20:30.699998+00:00",
      "version": 1
    },
    {
      "contract_id": "01a21d2c-88df-7544-8271-da1ba078edf4",
      "created_at": "2026-11-27T13:23:23.353577+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "ref": "conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0"
      },
      "findings": [
        {
          "finding": "v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate"
        },
        {
          "finding": "v1-p6-3 (P1, open): the rework rate is not computed anywhere"
        },
        {
          "finding": "v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently"
        },
        {
          "finding": "v1-p6-5 (P1, open): the coach is wired only to failed runs"
        },
        {
          "finding": "v1-p6-6 (P2, open): orphan coach cards can be created by the public create path"
        }
      ],
      "id": "01a21d2c-c669-79fa-9fe8-4721bbca9f45",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "reviewed_at": "2026-11-27T13:23:23.353577+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-27T13:23:23.353577+00:00",
      "version": 1
    },
    {
      "contract_id": "01a2240f-ef84-7519-8ff8-7c74f8b90289",
      "created_at": "2026-11-28T21:29:56.516366+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T4.toml",
        "acceptance_record": "docs/evidence/rework/T4.json",
        "coach_gate_instrument": "scripts/check-t4-coach-gate.py",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "delivery_contract": "01a2028d-942b-759a-ad59-ab9c38629977",
        "live_review": "01a2028e-a1be-779d-a762-8d118fc2ec0b",
        "manifest": "acceptance/programme/T4.toml",
        "scope_baseline": "01a2028d-e17b-793d-9ea2-fe4f7f8e2b72",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3",
        "statement_of_architecture_work": "01a2028b-dde6-7ed4-9e47-6e582f2341d8"
      },
      "findings": "This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.",
      "id": "01a22410-962d-7019-a4d6-748e9823763b",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "reviewed_at": "2026-11-28T21:29:56.516366+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T21:29:56.516366+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
