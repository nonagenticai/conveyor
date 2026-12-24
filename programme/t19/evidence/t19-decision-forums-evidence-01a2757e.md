---
document_id: "01a2757e-a50a-776d-bf55-628768efc0a1"
version: 1
title: "T19 — Decision forums: evidence"
project: "T19"
unit: "T19"
category: "evidence"
published_at: "2026-12-14T17:05:04.767804+00:00"
---

# Evidence — T19 Decision forums (meetings) (retrospective, 2026-11-24)

## Claim

T19 is the decision-forums slice of the conveyor — meetings as cards plus typed records over the existing approval primitive — and its governance record is reconstructed here: seven approved Phase A–D artefacts, a Statement of Architecture Work, a delivery contract, one WBS deliverable and a Phase-G review, with the `project-brief` and `evidence` outputs. The pack claims the record's state at the 2026-11-24 snapshot; it does not claim a rework-time acceptance run; it records the retrospective re-close dated 2026-11-24.

## Evidence

- **Project row:** 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, "Decision forums (meetings)", status closed; meta adm_phase G, plateau capability, track v2, tranche 4, measured_status built, depends_on T1/T2/T3/P0, plan docs/SPEC_V2.md#12 (draft), expected_outputs project-brief and evidence, issues 605 and 606.
- **Issues:** #605 "T19-0: plan and programme artefacts for decision forums (meetings)" and #606 "T19: decision forums — meetings as the decision forum", both CLOSED at the snapshot.
- **Artefacts:** seven approved — stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7.
- **Contracts and reviews:** SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e) and delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live; reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, decided by conveyor-approver on 2026-11-24.
- **Tranche:** tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb.
- **Outputs:** project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e.

## Verification

An independent reader can repeat the record check with `python3 scripts/rework-content-check.py --project T19 --content docs/evidence/rework/tranche-4/rework-content-T19.json --snapshot /tmp/conv526-w1-snap/data --wsjf 10,8,10,13 --closes false`, which validates the pack's shape, the seven-artefact set, the authored-prose gate, the WSJF inputs and every cited id against the snapshot. The row-level facts can be re-read with the programme record queries for project 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, its contracts and artefact rows, and `gh issue view 605` and `gh issue view 606`. The acceptance instrument is `acceptance/programme/T19.toml`; running it is the future verifier's job, not this pack's.

## Links

SPEC_V2 §6.8 and the T19 row at §12; the slice plan `docs/plans/T19-decision-forums.md`; the acceptance gate `acceptance/programme/T19.toml`; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e; the project-brief output 01a20ca7-d162-7674-a022-cf2dff7b6cbd and the evidence output 01a20ca8-1595-71e2-9398-21bbd70ed089.

## Gap

The snapshot holds no rework-time execution of `acceptance/programme/T19.toml`, the eight meetings suites or `meetings.spec.ts`, and no record of the live owner-seat gate; the closure claim rests on the project row, the CLOSED issues and the conformant contract reviews, not on measured output captured here. The pack records the retrospective re-close dated 2026-11-24 because the row reads `status: closed` and both captured issues are CLOSED. Until the acceptance instrument is run at a rework head, no verdict above consistent is evidenced.
