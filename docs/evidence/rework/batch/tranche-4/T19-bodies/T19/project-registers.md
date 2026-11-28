# Project Registers — Decision forums (meetings)

## Risks

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The charter, the delivery contract's compliance clause and the evidence gap all state that the 2026-11-24 snapshot holds no rework-time execution of acceptance/programme/T19.toml, the eight meetings suites meetings_policy, meetings_agenda, meetings_attendance, meetings_decision, meetings_outcomes, meetings_human_seat, meetings_metering and meetings_console, or apps/web/e2e/meetings.spec.ts. meta.measured_status says built and the row says closed, but a built status is a record claim, not a gate pass; until the gate runs at a rework head the built claim rests on the snapshot, the CLOSED issues #605 and #606 and the two conformant contract reviews.",
      "code": "T19-R1",
      "created_at": "2026-11-28T20:31:58.507789+00:00",
      "id": "01a223db-842f-78d4-bf73-456a6b122492",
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
      "updated_at": "2026-11-28T20:31:58.507789+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The data entity catalog and the solution concept both fix that meeting_position is rationale, conditions and commitment, never a decision: the only decision rows are approval_decision records on the linked approval, written once per qualifying seat with via='meeting'. The risk is that the web room, the asynchronous queue, the Telegram surface or the MCP front end answers an item from positions, so a meeting appears to decide without close_item and without the stricter-wins arithmetic over quorum, required departments, dual control, evidence and the P4 conflict exclusion.",
      "code": "T19-R2",
      "created_at": "2026-11-28T20:31:58.659754+00:00",
      "id": "01a223db-84c7-7442-8eff-a5c928bb1256",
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
      "updated_at": "2026-11-28T20:31:58.659754+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The charter's limit, the delivery contract's compliance clause and the evidence output's gap section all record that the snapshot holds no rework-time execution of the gate, the eight meetings suites or the web room spec, so the record cannot show a fresh pass. The close rests on the project row status closed with measured_status built, the CLOSED issues #605 and #606, the seven approved artefacts, the two live contracts and the two conformant contract reviews dated 2026-11-24T09:37-09:38Z.",
      "code": "T19-I1",
      "created_at": "2026-11-28T20:31:58.809027+00:00",
      "id": "01a223db-855c-76db-b9da-af4136b864c6",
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
      "updated_at": "2026-11-28T20:31:58.809027+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The delivery contract records tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce as authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb, while the two contract reviews are dated 2026-11-24T09:37-09:38Z. This retrospective records the order truthfully and claims nothing about it; a future reviewer should read the contracts and reviews as authored before the tranche opened.",
      "code": "T19-I2",
      "created_at": "2026-11-28T20:31:58.992572+00:00",
      "id": "01a223db-8613-7aea-8a5d-69e63b56c8ec",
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
      "updated_at": "2026-11-28T20:31:58.992572+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The charter states the retrospective does not re-verify the live owner-seat gate and the evidence gap repeats it: no record shows the owner deciding one item live in the web room and one asynchronously over MCP with both rows written via='meeting', which objective O4 and requirement R-09 declare. The Telegram and MCP surfaces therefore remain declared checks, not measured ones.",
      "code": "T19-I3",
      "created_at": "2026-11-28T20:31:59.139161+00:00",
      "id": "01a223db-86a6-7ce8-ae79-165e2b913dde",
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
      "updated_at": "2026-11-28T20:31:59.139161+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The charter states the retrospective is authored from the snapshot's rows under the standing delegation and records the gap truthfully; the evidence output's verification section says an independent reader can repeat the check against the same snapshot and that every cited id is gated against it. Every judgement in this pack is read from the snapshot, and an id that appears nowhere in it is refused.",
      "code": "T19-A1",
      "created_at": "2026-11-28T20:31:59.287087+00:00",
      "id": "01a223db-873a-7a45-a14f-0788b70fd915",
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
      "updated_at": "2026-11-28T20:31:59.287087+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The Phase-G review reasons that the record supports consistent \u2014 seven approved artefacts, two live contracts, two conformant reviews, the authorised tranche and the CLOSED issues #605 and #606 \u2014 and does not support non_conformant because nothing in the record is non_conformant; the missing acceptance run is stated as a limit, not waived. The re-close rests on that distinction staying true, so it is recorded as an assumption rather than a proven fact.",
      "code": "T19-A2",
      "created_at": "2026-11-28T20:31:59.439481+00:00",
      "id": "01a223db-87d2-7926-b080-154c6dee811b",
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
      "updated_at": "2026-11-28T20:31:59.439481+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The project brief records that T19 depends on T1, T2 and T3 for the typed primitives a meeting references \u2014 the approval and its approval_decision rows, the card, the governed asset and the dependency edge \u2014 and the project row's meta names depends_on T1, T2, T3 and P0. The data entity catalog marks approval, approval_decision, card, project_dependency and governed_asset as referenced primitives rather than tables of this slice.",
      "code": "T19-D1",
      "created_at": "2026-11-28T20:31:59.587197+00:00",
      "id": "01a223db-8866-76e9-a535-30f342d11c97",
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
      "updated_at": "2026-11-28T20:31:59.587197+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "meta.depends_on names P0, and the project brief records P0 as the source of the acceptance and ledger discipline. The delivery contract assesses T19 clause by clause against acceptance/programme/T19.toml and is authored under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, the authority the retrospective runs under.",
      "code": "T19-D2",
      "created_at": "2026-11-28T20:31:59.735248+00:00",
      "id": "01a223db-88fa-7a13-8156-85a14a75b286",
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
      "updated_at": "2026-11-28T20:31:59.735248+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Goal G2 and objective O1 make the decision arithmetic the slice's first outcome: close_item writes one approval_decision per qualifying seat with via='meeting' and the stricter of the meeting type's rule and the approval's policy wins, including quorum, required departments, dual control, evidence and the P4 conflict exclusion. Auditors read the same rows the approval primitive always owned, and the data entity catalog keeps meeting_position as rationale rather than a second decision store.",
      "code": "T19-B1",
      "created_at": "2026-11-28T20:31:59.888087+00:00",
      "id": "01a223db-8993-778b-ba77-e43cba540fe1",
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
      "updated_at": "2026-11-28T20:31:59.888087+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The solution concept and the data entity catalog make the meeting a card with the card_id and the uq_meeting_live constraint, owned by its chair under WIP limits and DoD. The slice adds no fifth unit and no chat: it reuses the approval, card, governed-asset and dependency primitives, so every meeting is visible and governed on the same board as the work it decides.",
      "code": "T19-B2",
      "created_at": "2026-11-28T20:32:00.038063+00:00",
      "id": "01a223db-8a29-726a-bacb-bf8d658a1dd0",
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
      "updated_at": "2026-11-28T20:32:00.038063+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Requirements R-07, R-08 and R-10 and the solution concept record minutes as a chaired governed_asset(kind='minutes') drafted from the typed rows and published behind the chair's gate with dissent kept verbatim; actions become cards and commitments become project dependencies or cards. Participant-hours and the never-decided forum flag then let the programme manager see meeting load and retire a forum that produces no decision.",
      "code": "T19-B3",
      "created_at": "2026-11-28T20:32:00.191515+00:00",
      "id": "01a223db-8ac3-7806-b912-55042c14f678",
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
      "updated_at": "2026-11-28T20:32:00.191515+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a223db-8b65-7329-840a-25ba70410348",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-T19-177fb9",
      "created_at": "2026-11-28T20:32:11.710222+00:00",
      "id": "01a223db-b7c4-789e-8c1c-cac74b177fb9",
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
      "updated_at": "2026-11-28T20:32:12.095438+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```
