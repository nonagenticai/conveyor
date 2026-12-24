---
document_id: "01a275ad-2271-70fd-9a1e-f36d6fc419ea"
version: 1
title: "Project Registers — Decision forums (meetings)"
project: "T19"
unit: "artefact:T19:project-registers:02db5fef1db6548f"
category: "project-registers"
published_at: "2026-12-14T17:54:06.262239+00:00"
---

# Project Registers — Decision forums (meetings)

## Risks

This section records the 2 risk row(s) held in the project registers, each with its code, title, severity rating, owner and stated response. A risk row is a register item of kind risk; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **T19-R1** — The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven. severity high probability high impact 4 status open review_at 2026-12-15 owner: the programme architect (conveyor-e2e). The charter, the delivery contract's compliance clause and the evidence gap all state that the 2026-11-24 snapshot holds no rework-time execution of acceptance/programme/T19.toml, the eight meetings suites meetings_policy, meetings_agenda, meetings_attendance, meetings_decision, meetings_outcomes, meetings_human_seat, meetings_metering and meetings_console, or apps/web/e2e/meetings.spec.ts. meta.measured_status says built and the row says closed, but a built status is a record claim, not a gate pass; until the gate runs at a rework head the built claim rests on the snapshot, the CLOSED issues #605 and #606 and the two conformant contract reviews. Response: Run acceptance/programme/T19.toml and the eight suites plus meetings.spec.ts at a rework head, keep one receipt per suite, and hold the verdict at consistent until those receipts exist rather than inferring a pass from the built status.

- **T19-R2** — A meeting_position row could be read as a decision, creating the second decision store R-12 forbids. severity high probability medium impact 4 status open review_at 2026-12-09 owner: the Architecture Board (conveyor-architecture-board). The data entity catalog and the solution concept both fix that meeting_position is rationale, conditions and commitment, never a decision: the only decision rows are approval_decision records on the linked approval, written once per qualifying seat with via='meeting'. The risk is that the web room, the asynchronous queue, the Telegram surface or the MCP front end answers an item from positions, so a meeting appears to decide without close_item and without the stricter-wins arithmetic over quorum, required departments, dual control, evidence and the P4 conflict exclusion. Response: Keep every decision read on approval_decision; have the review of the meetings.* actions and the /meetings console check that no surface resolves an item from meeting_position.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The charter, the delivery contract's compliance clause and the evidence gap all state that the 2026-11-24 snapshot holds no rework-time execution of acceptance/programme/T19.toml, the eight meetings suites meetings_policy, meetings_agenda, meetings_attendance, meetings_decision, meetings_outcomes, meetings_human_seat, meetings_metering and meetings_console, or apps/web/e2e/meetings.spec.ts. meta.measured_status says built and the row says closed, but a built status is a record claim, not a gate pass; until the gate runs at a rework head the built claim rests on the snapshot, the CLOSED issues #605 and #606 and the two conformant contract reviews.",
      "code": "T19-R1",
      "created_at": "2026-11-28T21:21:49.457205+00:00",
      "id": "01a22409-2795-74a9-803b-8f432d0a0b42",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "acceptance/programme/T19.toml",
          "R-06 close_item decision arithmetic (meetings_decision)"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "high",
      "programme_id": null,
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "response": "Run acceptance/programme/T19.toml and the eight suites plus meetings.spec.ts at a rework head, keep one receipt per suite, and hold the verdict at consistent until those receipts exist rather than inferring a pass from the built status.",
      "review_at": "2026-12-15",
      "severity": "high",
      "status": "open",
      "title": "The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven",
      "updated_at": "2026-11-28T21:21:49.457205+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The data entity catalog and the solution concept both fix that meeting_position is rationale, conditions and commitment, never a decision: the only decision rows are approval_decision records on the linked approval, written once per qualifying seat with via='meeting'. The risk is that the web room, the asynchronous queue, the Telegram surface or the MCP front end answers an item from positions, so a meeting appears to decide without close_item and without the stricter-wins arithmetic over quorum, required departments, dual control, evidence and the P4 conflict exclusion.",
      "code": "T19-R2",
      "created_at": "2026-11-28T21:21:50.989286+00:00",
      "id": "01a22409-2d90-7837-a72c-19ce7a88a95d",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "R-06 close_item decision arithmetic (meetings_decision)",
          "R-12 no second decision store"
        ]
      },
      "meta": {
        "owner": "the Architecture Board (conveyor-architecture-board)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "response": "Keep every decision read on approval_decision; have the review of the meetings.* actions and the /meetings console check that no surface resolves an item from meeting_position.",
      "review_at": "2026-12-09",
      "severity": "high",
      "status": "open",
      "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids",
      "updated_at": "2026-11-28T21:21:50.989286+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

This section records the 3 issue row(s) held in the project registers, each with its code, title, severity, status and narrated body. An issue row is a register item of kind issue recording a gap or finding carried against the project; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **T19-I1** — No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head. severity high status open. The charter's limit, the delivery contract's compliance clause and the evidence output's gap section all record that the snapshot holds no rework-time execution of the gate, the eight meetings suites or the web room spec, so the record cannot show a fresh pass. The close rests on the project row status closed with measured_status built, the CLOSED issues #605 and #606, the seven approved artefacts, the two live contracts and the two conformant contract reviews dated 2026-11-24T09:37-09:38Z.

- **T19-I2** — The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them. severity medium status open. The delivery contract records tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce as authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb, while the two contract reviews are dated 2026-11-24T09:37-09:38Z. This retrospective records the order truthfully and claims nothing about it; a future reviewer should read the contracts and reviews as authored before the tranche opened.

- **T19-I3** — The live owner-seat gate has no record at the rework head. severity medium status open. The charter states the retrospective does not re-verify the live owner-seat gate and the evidence gap repeats it: no record shows the owner deciding one item live in the web room and one asynchronously over MCP with both rows written via='meeting', which objective O4 and requirement R-09 declare. The Telegram and MCP surfaces therefore remain declared checks, not measured ones.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The charter's limit, the delivery contract's compliance clause and the evidence output's gap section all record that the snapshot holds no rework-time execution of the gate, the eight meetings suites or the web room spec, so the record cannot show a fresh pass. The close rests on the project row status closed with measured_status built, the CLOSED issues #605 and #606, the seven approved artefacts, the two live contracts and the two conformant contract reviews dated 2026-11-24T09:37-09:38Z.",
      "code": "T19-I1",
      "created_at": "2026-11-28T21:21:52.652071+00:00",
      "id": "01a22409-3415-7222-9caf-d2396b40cf98",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "response": null,
      "review_at": null,
      "severity": "high",
      "status": "open",
      "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head",
      "updated_at": "2026-11-28T21:21:52.652071+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The delivery contract records tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce as authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb, while the two contract reviews are dated 2026-11-24T09:37-09:38Z. This retrospective records the order truthfully and claims nothing about it; a future reviewer should read the contracts and reviews as authored before the tranche opened.",
      "code": "T19-I2",
      "created_at": "2026-11-28T21:21:54.064245+00:00",
      "id": "01a22409-3993-7021-b60a-f03d4c90f993",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "response": null,
      "review_at": null,
      "severity": "medium",
      "status": "open",
      "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them",
      "updated_at": "2026-11-28T21:21:54.064245+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The charter states the retrospective does not re-verify the live owner-seat gate and the evidence gap repeats it: no record shows the owner deciding one item live in the web room and one asynchronously over MCP with both rows written via='meeting', which objective O4 and requirement R-09 declare. The Telegram and MCP surfaces therefore remain declared checks, not measured ones.",
      "code": "T19-I3",
      "created_at": "2026-11-28T21:21:55.570557+00:00",
      "id": "01a22409-3f74-7e55-8cdd-8ad432f5fdc9",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "response": null,
      "review_at": null,
      "severity": "medium",
      "status": "open",
      "title": "The live owner-seat gate has no record at the rework head",
      "updated_at": "2026-11-28T21:21:55.570557+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

This section records the 2 assumption row(s) held in the project registers, each with its code, title, status and stated rationale. An assumption row is a register item of kind assumption recording a proposition the project depends on without having proven it; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **T19-A1** — The 2026-11-24 rework snapshot is the authoritative record for T19. status open. The charter states the retrospective is authored from the snapshot's rows under the standing delegation and records the gap truthfully; the evidence output's verification section says an independent reader can repeat the check against the same snapshot and that every cited id is gated against it. Every judgement in this pack is read from the snapshot, and an id that appears nowhere in it is refused.

- **T19-A2** — The consistent verdict stands without a waiver because the record shows no refused gate. status open. The Phase-G review reasons that the record supports consistent — seven approved artefacts, two live contracts, two conformant reviews, the authorised tranche and the CLOSED issues #605 and #606 — and does not support non_conformant because nothing in the record is non_conformant; the missing acceptance run is stated as a limit, not waived. The re-close rests on that distinction staying true, so it is recorded as an assumption rather than a proven fact.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The charter states the retrospective is authored from the snapshot's rows under the standing delegation and records the gap truthfully; the evidence output's verification section says an independent reader can repeat the check against the same snapshot and that every cited id is gated against it. Every judgement in this pack is read from the snapshot, and an id that appears nowhere in it is refused.",
      "code": "T19-A1",
      "created_at": "2026-11-28T21:21:57.014701+00:00",
      "id": "01a22409-4519-75e1-b0e9-b74554a0a68b",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The 2026-11-24 rework snapshot is the authoritative record for T19",
      "updated_at": "2026-11-28T21:21:57.014701+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The Phase-G review reasons that the record supports consistent \u2014 seven approved artefacts, two live contracts, two conformant reviews, the authorised tranche and the CLOSED issues #605 and #606 \u2014 and does not support non_conformant because nothing in the record is non_conformant; the missing acceptance run is stated as a limit, not waived. The re-close rests on that distinction staying true, so it is recorded as an assumption rather than a proven fact.",
      "code": "T19-A2",
      "created_at": "2026-11-28T21:21:58.54006+00:00",
      "id": "01a22409-4b10-7357-8b00-1a9ecad2d7b4",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The consistent verdict stands without a waiver because the record shows no refused gate",
      "updated_at": "2026-11-28T21:21:58.54006+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

This section records the 2 dependency row(s) held in the project registers, each with its code, title, status and described dependency. A dependency row is a register item of kind dependency naming another project, primitive or instrument the project relies on; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **T19-D1** — T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference. status satisfied. The project brief records that T19 depends on T1, T2 and T3 for the typed primitives a meeting references — the approval and its approval_decision rows, the card, the governed asset and the dependency edge — and the project row's meta names depends_on T1, T2, T3 and P0. The data entity catalog marks approval, approval_decision, card, project_dependency and governed_asset as referenced primitives rather than tables of this slice.

- **T19-D2** — P0 supplies the acceptance instrument and the ledger discipline the re-close stands on. status satisfied. meta.depends_on names P0, and the project brief records P0 as the source of the acceptance and ledger discipline. The delivery contract assesses T19 clause by clause against acceptance/programme/T19.toml and is authored under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, the authority the retrospective runs under.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The project brief records that T19 depends on T1, T2 and T3 for the typed primitives a meeting references \u2014 the approval and its approval_decision rows, the card, the governed asset and the dependency edge \u2014 and the project row's meta names depends_on T1, T2, T3 and P0. The data entity catalog marks approval, approval_decision, card, project_dependency and governed_asset as referenced primitives rather than tables of this slice.",
      "code": "T19-D1",
      "created_at": "2026-11-28T21:22:00.03719+00:00",
      "id": "01a22409-50e8-7f7e-9918-4c40826fc2bf",
      "impact": null,
      "kind": "dependency",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "satisfied",
      "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference",
      "updated_at": "2026-11-28T21:22:00.03719+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "meta.depends_on names P0, and the project brief records P0 as the source of the acceptance and ledger discipline. The delivery contract assesses T19 clause by clause against acceptance/programme/T19.toml and is authored under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, the authority the retrospective runs under.",
      "code": "T19-D2",
      "created_at": "2026-11-28T21:22:01.386878+00:00",
      "id": "01a22409-562c-7e3d-b555-d857b0f1ab7a",
      "impact": null,
      "kind": "dependency",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "satisfied",
      "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on",
      "updated_at": "2026-11-28T21:22:01.386878+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

This section records the 3 benefit row(s) held in the project registers, each with its code, title, status and described outcome. A benefit row is a register item of kind benefit naming a value the delivered work is expected to realise; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **T19-B1** — Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store. status baselined. Goal G2 and objective O1 make the decision arithmetic the slice's first outcome: close_item writes one approval_decision per qualifying seat with via='meeting' and the stricter of the meeting type's rule and the approval's policy wins, including quorum, required departments, dual control, evidence and the P4 conflict exclusion. Auditors read the same rows the approval primitive always owned, and the data entity catalog keeps meeting_position as rationale rather than a second decision store.

- **T19-B2** — A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free. status baselined. The solution concept and the data entity catalog make the meeting a card with the card_id and the uq_meeting_live constraint, owned by its chair under WIP limits and DoD. The slice adds no fifth unit and no chat: it reuses the approval, card, governed-asset and dependency primitives, so every meeting is visible and governed on the same board as the work it decides.

- **T19-B3** — Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room. status baselined. Requirements R-07, R-08 and R-10 and the solution concept record minutes as a chaired governed_asset(kind='minutes') drafted from the typed rows and published behind the chair's gate with dissent kept verbatim; actions become cards and commitments become project dependencies or cards. Participant-hours and the never-decided forum flag then let the programme manager see meeting load and retire a forum that produces no decision.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Goal G2 and objective O1 make the decision arithmetic the slice's first outcome: close_item writes one approval_decision per qualifying seat with via='meeting' and the stricter of the meeting type's rule and the approval's policy wins, including quorum, required departments, dual control, evidence and the P4 conflict exclusion. Auditors read the same rows the approval primitive always owned, and the data entity catalog keeps meeting_position as rationale rather than a second decision store.",
      "code": "T19-B1",
      "created_at": "2026-11-28T21:22:02.890929+00:00",
      "id": "01a22409-5c0e-7fad-b0ec-1a8bbb4c06e5",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "baselined",
      "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store",
      "updated_at": "2026-11-28T21:22:02.890929+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The solution concept and the data entity catalog make the meeting a card with the card_id and the uq_meeting_live constraint, owned by its chair under WIP limits and DoD. The slice adds no fifth unit and no chat: it reuses the approval, card, governed-asset and dependency primitives, so every meeting is visible and governed on the same board as the work it decides.",
      "code": "T19-B2",
      "created_at": "2026-11-28T21:22:04.285488+00:00",
      "id": "01a22409-617f-7a82-a588-3d3752d57f4a",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "baselined",
      "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free",
      "updated_at": "2026-11-28T21:22:04.285488+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Requirements R-07, R-08 and R-10 and the solution concept record minutes as a chaired governed_asset(kind='minutes') drafted from the typed rows and published behind the chair's gate with dissent kept verbatim; actions become cards and commitments become project dependencies or cards. Participant-hours and the never-decided forum flag then let the programme manager see meeting load and retire a forum that produces no decision.",
      "code": "T19-B3",
      "created_at": "2026-11-28T21:22:05.821806+00:00",
      "id": "01a22409-6786-703c-ae60-770276d432b1",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "baselined",
      "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room",
      "updated_at": "2026-11-28T21:22:05.821806+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

This section records the 1 change row(s) held in the project registers, each with its code, title, status, baseline reference and described change. A change row is a register item of kind change recording an approved alteration to the project record; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **CH-T19-745e14** — The retrospective rework of T19. status approved baseline_ref 01a22409-6dad-7538-a24b-d1fd6de54b87 approved_by 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a22409-6dad-7538-a24b-d1fd6de54b87",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-T19-745e14",
      "created_at": "2026-11-28T21:22:52.9367+00:00",
      "id": "01a2240a-1f8d-7b30-9329-8b01fd745e14",
      "impact": null,
      "kind": "change",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {
        "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "impact": {
          "scope": "the retrospective rework's record acts"
        }
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of T19",
      "updated_at": "2026-11-28T21:22:56.730837+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```
