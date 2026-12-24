---
document_id: "01a275af-7d4d-774a-bb44-7f862eb28651"
version: 1
title: "Project Registers — Eval hillclimb"
project: "S20"
unit: "artefact:S20:project-registers:6798ccf9942619f0"
category: "project-registers"
published_at: "2026-12-14T17:58:58.890287+00:00"
---

# Project Registers — Eval hillclimb

## Risks

The Risks register for Project Registers — Eval hillclimb holds 4 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A risk row is a register item of kind `risk`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S20-R1** — A split redrawn by score destroys the held-out signal. severity medium, probability low, impact 4, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). Hand-picking the worst cases for train guarantees regression to the mean and a flat test set. S19 draws the split and locks it with a digest; a climb that could redraw it would have no held-out signal at all. The plan's §8 trap 1 is the statement of this risk, and the gate suite's a_climb_cannot_redraw_the_split is the check. Response: Attempt a redraw in the gate suite before any change to the climb's read path; a climb that can move the split is a defect of the action, never a convenience. Links recorded on the row are requirements: docs/plans/slices/S20-eval-hillclimb.md#8. The row identifier is 01a22b2e-d75a-7335-87f6-6f14d5d26d83, created at 2026-11-30T06:40:19.600378+00:00 and updated at 2026-11-30T06:40:19.600378+00:00.

- **S20-R2** — The analyzer reads test transcripts and the round overfits the number it reports. severity medium, probability medium, impact 4, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). The wall is data access, not an instruction: a round whose proposal cites a test transcript is void. If the transcript ids the analyzer was handed are not recorded, a round can quietly read the held-out set and the climb reports a number it trained on. The plan's §8 trap 2 names this and requires the ids to be recorded. Response: Record the handed transcript ids on every round and refuse a round whose proposal cites one that belongs to the test side; read the record after any round whose gain is surprising. Links recorded on the row are requirements: docs/plans/slices/S20-eval-hillclimb.md#8. The row identifier is 01a22b2e-e61a-7991-bb79-1d97620ac686, created at 2026-11-30T06:40:23.256568+00:00 and updated at 2026-11-30T06:40:23.256568+00:00.

- **S20-R3** — A change smaller than the noise floor makes keep or revert a coin flip. severity medium, probability medium, impact 3, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). If the best case for a change sits inside the measured noise floor, the keep or revert decision is decided by chance and a full pass is spent learning nothing. The plan's §8 trap 3 requires delta to be set from the measured floor and a proposed change predicting a smaller gain to be refused with the number. Response: Read the climb's delta against S19's noise floor before round 1 and refuse a round whose prediction is inside the band; treat a kept round inside the band as a measurement defect. Links recorded on the row are requirements: docs/plans/slices/S20-eval-hillclimb.md#8. The row identifier is 01a22b2e-f3fd-7a77-82bc-3511fb611740, created at 2026-11-30T06:40:26.918617+00:00 and updated at 2026-11-30T06:40:26.918617+00:00.

- **S20-R4** — A maintained spend counter would drift from the rows it counts. severity low, probability low, impact 2, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). Spend is deliberately not a column on eval_climb: it is a sum over the climb's eval_case_result.usage at read time, because a maintained counter is the one thing that can drift from the rows it counts. A future refactor that adds a spend column would reintroduce that drift, and the schema suite's no_climb_spend_column is the guard. Response: Read the schema suite before any change to the climb's read model; a spend column is refused as a defect of the table, not accepted as a convenience. Links recorded on the row are requirements: docs/plans/slices/S20-eval-hillclimb.md#8. The row identifier is 01a22b2f-0323-7352-afb9-565a738ea474, created at 2026-11-30T06:40:30.572496+00:00 and updated at 2026-11-30T06:40:30.572496+00:00.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Hand-picking the worst cases for train guarantees regression to the mean and a flat test set. S19 draws the split and locks it with a digest; a climb that could redraw it would have no held-out signal at all. The plan's \u00a78 trap 1 is the statement of this risk, and the gate suite's a_climb_cannot_redraw_the_split is the check.",
      "code": "S20-R1",
      "created_at": "2026-11-30T06:40:19.600378+00:00",
      "id": "01a22b2e-d75a-7335-87f6-6f14d5d26d83",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S20-eval-hillclimb.md#8"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "low",
      "programme_id": null,
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "response": "Attempt a redraw in the gate suite before any change to the climb's read path; a climb that can move the split is a defect of the action, never a convenience.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "open",
      "title": "A split redrawn by score destroys the held-out signal",
      "updated_at": "2026-11-30T06:40:19.600378+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The wall is data access, not an instruction: a round whose proposal cites a test transcript is void. If the transcript ids the analyzer was handed are not recorded, a round can quietly read the held-out set and the climb reports a number it trained on. The plan's \u00a78 trap 2 names this and requires the ids to be recorded.",
      "code": "S20-R2",
      "created_at": "2026-11-30T06:40:23.256568+00:00",
      "id": "01a22b2e-e61a-7991-bb79-1d97620ac686",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S20-eval-hillclimb.md#8"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "response": "Record the handed transcript ids on every round and refuse a round whose proposal cites one that belongs to the test side; read the record after any round whose gain is surprising.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "open",
      "title": "The analyzer reads test transcripts and the round overfits the number it reports",
      "updated_at": "2026-11-30T06:40:23.256568+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "If the best case for a change sits inside the measured noise floor, the keep or revert decision is decided by chance and a full pass is spent learning nothing. The plan's \u00a78 trap 3 requires delta to be set from the measured floor and a proposed change predicting a smaller gain to be refused with the number.",
      "code": "S20-R3",
      "created_at": "2026-11-30T06:40:26.918617+00:00",
      "id": "01a22b2e-f3fd-7a77-82bc-3511fb611740",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S20-eval-hillclimb.md#8"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "response": "Read the climb's delta against S19's noise floor before round 1 and refuse a round whose prediction is inside the band; treat a kept round inside the band as a measurement defect.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "open",
      "title": "A change smaller than the noise floor makes keep or revert a coin flip",
      "updated_at": "2026-11-30T06:40:26.918617+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Spend is deliberately not a column on eval_climb: it is a sum over the climb's eval_case_result.usage at read time, because a maintained counter is the one thing that can drift from the rows it counts. A future refactor that adds a spend column would reintroduce that drift, and the schema suite's no_climb_spend_column is the guard.",
      "code": "S20-R4",
      "created_at": "2026-11-30T06:40:30.572496+00:00",
      "id": "01a22b2f-0323-7352-afb9-565a738ea474",
      "impact": 2,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S20-eval-hillclimb.md#8"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "low",
      "programme_id": null,
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "response": "Read the schema suite before any change to the climb's read model; a spend column is refused as a defect of the table, not accepted as a convenience.",
      "review_at": "2026-12-12",
      "severity": "low",
      "status": "open",
      "title": "A maintained spend counter would drift from the rows it counts",
      "updated_at": "2026-11-30T06:40:30.572496+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

The Issues register for Project Registers — Eval hillclimb holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A issue row is a register item of kind `issue`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S20-I1** — The row is closed with no closure review and an empty closure-outputs declaration. status open. At the 2026-11-28 snapshot the project row records status closed and measured built while meta.closure_outputs is empty and no closure review exists for S20. The audit carries this as closed_without_closure_review:S20 and closure_outputs_undeclared:S20. The migration, the modules and the suites exist; the closure record did not until this pack. Response: This pack supplies the closure review and the project-brief and evidence outputs the close gate declares; the factory declares the closure outputs and the project is re-closed through the gate with a receipt. The row identifier is 01a22b2f-1287-7b0e-b6be-62cafeeb355f, created at 2026-11-30T06:40:34.744224+00:00 and updated at 2026-11-30T06:40:34.744224+00:00.

- **S20-I2** — The plan's §7 gate text still names rbuild --gate, retired by the owner on 2026-11-20. status open. The slice plan's §7 is written as a sequence of rbuild invocations ending in rbuild --gate, and its own banner records that rbuild was retired on 2026-11-20 (CONTRACT §16). The compile and lint verdict's route is now the repository's GitHub-hosted preflight workflow, with cargo-guard on m4 for interactive work. No record in this pack claims a retired command ran for this slice. Response: Read the plan's §7 as history; when the slice is re-verified, run the named suites and the preflight workflow and record the exit codes against this issue rather than re-enacting the retired command. The row identifier is 01a22b2f-257b-75ab-b48b-03ee5bafdcf1, created at 2026-11-30T06:40:39.594348+00:00 and updated at 2026-11-30T06:40:39.594348+00:00.

- **S20-I3** — The plan's §6 step 1 cites migration 0027 while its §5 records the build-time correction to 0029. status open. The plan's §6 step 1 still says 0027_s20_eval_climb.sql and ledger version 27, while the §5 deliverable records the build-time correction: eval_climb shipped in S19's 0026, so S20's only new DDL is eval_climb.narrative_md in 0029. The tree carries migrations/0029_s20_eval_climb_report.sql on 2026-11-28. The drift is a citation defect in the plan, not a missing migration. Response: Read 0029 as the delivered migration and treat §6 step 1's number as pre-build text; correct the plan's step 1 when the lane next touches it. The row identifier is 01a22b2f-34f7-74a1-be7c-2f4c2ec909b4, created at 2026-11-30T06:40:43.55533+00:00 and updated at 2026-11-30T06:40:43.55533+00:00.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "At the 2026-11-28 snapshot the project row records status closed and measured built while meta.closure_outputs is empty and no closure review exists for S20. The audit carries this as closed_without_closure_review:S20 and closure_outputs_undeclared:S20. The migration, the modules and the suites exist; the closure record did not until this pack.",
      "code": "S20-I1",
      "created_at": "2026-11-30T06:40:34.744224+00:00",
      "id": "01a22b2f-1287-7b0e-b6be-62cafeeb355f",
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
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "response": "This pack supplies the closure review and the project-brief and evidence outputs the close gate declares; the factory declares the closure outputs and the project is re-closed through the gate with a receipt.",
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The row is closed with no closure review and an empty closure-outputs declaration",
      "updated_at": "2026-11-30T06:40:34.744224+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The slice plan's \u00a77 is written as a sequence of rbuild invocations ending in rbuild --gate, and its own banner records that rbuild was retired on 2026-11-20 (CONTRACT \u00a716). The compile and lint verdict's route is now the repository's GitHub-hosted preflight workflow, with cargo-guard on m4 for interactive work. No record in this pack claims a retired command ran for this slice.",
      "code": "S20-I2",
      "created_at": "2026-11-30T06:40:39.594348+00:00",
      "id": "01a22b2f-257b-75ab-b48b-03ee5bafdcf1",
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
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "response": "Read the plan's \u00a77 as history; when the slice is re-verified, run the named suites and the preflight workflow and record the exit codes against this issue rather than re-enacting the retired command.",
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The plan's \u00a77 gate text still names rbuild --gate, retired by the owner on 2026-11-20",
      "updated_at": "2026-11-30T06:40:39.594348+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan's \u00a76 step 1 still says 0027_s20_eval_climb.sql and ledger version 27, while the \u00a75 deliverable records the build-time correction: eval_climb shipped in S19's 0026, so S20's only new DDL is eval_climb.narrative_md in 0029. The tree carries migrations/0029_s20_eval_climb_report.sql on 2026-11-28. The drift is a citation defect in the plan, not a missing migration.",
      "code": "S20-I3",
      "created_at": "2026-11-30T06:40:43.55533+00:00",
      "id": "01a22b2f-34f7-74a1-be7c-2f4c2ec909b4",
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
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "response": "Read 0029 as the delivered migration and treat \u00a76 step 1's number as pre-build text; correct the plan's step 1 when the lane next touches it.",
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The plan's \u00a76 step 1 cites migration 0027 while its \u00a75 records the build-time correction to 0029",
      "updated_at": "2026-11-30T06:40:43.55533+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

The Assumptions register for Project Registers — Eval hillclimb holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A assumption row is a register item of kind `assumption`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S20-A1** — The 2026-11-28 rework snapshot is the authoritative record for S20. status held. The delivery contract judges acceptance against the record at the pinned rework snapshot, and the content checker refuses any id that appears nowhere in it. Every judgement in this pack is read from that snapshot, so if it is incomplete or stale for S20 the pack's facts and the re-close move with it. The row identifier is 01a22b2f-4510-7c82-885b-c902b814a950, created at 2026-11-30T06:40:47.679844+00:00 and updated at 2026-11-30T06:40:47.679844+00:00.

- **S20-A2** — The record's measured built is the build state the tree still carries. status held. The record marks S20 closed and measured built, and on 2026-11-28 the tree carries the migration 0029, the three modules and every suite the plan's §7 names. The assumption is that the tree has not drifted since the measurement; if it has, the pack's acceptance claims move with the drift rather than being re-asserted. The row identifier is 01a22b2f-538d-709b-8533-32150e47a8f3, created at 2026-11-30T06:40:51.394093+00:00 and updated at 2026-11-30T06:40:51.394093+00:00.

- **S20-A3** — The GitHub-hosted preflight, not a local command, is the compile and lint verdict. status held. Since the owner retired rbuild on 2026-11-20, the compile and lint answer comes from the repository's preflight.yml workflow and never from a local compiling gate. The assumption is that the workflow remains the sanctioned route at the pinned revision; if it changes, the evidence document's verification step changes with it. The row identifier is 01a22b2f-6286-7d6d-af5c-ec7bfb433e45, created at 2026-11-30T06:40:55.218104+00:00 and updated at 2026-11-30T06:40:55.218104+00:00.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The delivery contract judges acceptance against the record at the pinned rework snapshot, and the content checker refuses any id that appears nowhere in it. Every judgement in this pack is read from that snapshot, so if it is incomplete or stale for S20 the pack's facts and the re-close move with it.",
      "code": "S20-A1",
      "created_at": "2026-11-30T06:40:47.679844+00:00",
      "id": "01a22b2f-4510-7c82-885b-c902b814a950",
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
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The 2026-11-28 rework snapshot is the authoritative record for S20",
      "updated_at": "2026-11-30T06:40:47.679844+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The record marks S20 closed and measured built, and on 2026-11-28 the tree carries the migration 0029, the three modules and every suite the plan's \u00a77 names. The assumption is that the tree has not drifted since the measurement; if it has, the pack's acceptance claims move with the drift rather than being re-asserted.",
      "code": "S20-A2",
      "created_at": "2026-11-30T06:40:51.394093+00:00",
      "id": "01a22b2f-538d-709b-8533-32150e47a8f3",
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
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The record's measured built is the build state the tree still carries",
      "updated_at": "2026-11-30T06:40:51.394093+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Since the owner retired rbuild on 2026-11-20, the compile and lint answer comes from the repository's preflight.yml workflow and never from a local compiling gate. The assumption is that the workflow remains the sanctioned route at the pinned revision; if it changes, the evidence document's verification step changes with it.",
      "code": "S20-A3",
      "created_at": "2026-11-30T06:40:55.218104+00:00",
      "id": "01a22b2f-6286-7d6d-af5c-ec7bfb433e45",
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
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The GitHub-hosted preflight, not a local command, is the compile and lint verdict",
      "updated_at": "2026-11-30T06:40:55.218104+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

The Dependencies register for Project Registers — Eval hillclimb holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A dependencie row is a register item of kind `dependencie`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S20-D1** — S20 depends on S19's eval surface and its fixed split. status met. The project row records a needs edge to S19. S19 supplies eval, eval_version, eval_case and eval_metric, the case runner, the four grader kinds, eval_runs with variant, round, change_md, change_patch, summary and narrative_md, the report with mean, CI, noise floor and cost, and the split with its digest drawn once. The surface is consumed as recorded; S20 adds no second runner. The row identifier is 01a22b2f-723c-7e4e-b36a-25bb7491e5d6, created at 2026-11-30T06:40:59.245733+00:00 and updated at 2026-11-30T06:40:59.245733+00:00.

- **S20-D2** — S20 calls S17's exact McNemar rather than porting it. status met. The comparison reuses crates/domain/src/benchmark/mcnemar.rs from S17: one implementation of the exact test in the estate, because a second would be a silent divergence in a published number. The dependency is a code seam inside the workspace, and the compare suite exercises it through eval_climbs.compare. The row identifier is 01a22b2f-8063-7ee5-af88-cca30e391eb9, created at 2026-11-30T06:41:02.872755+00:00 and updated at 2026-11-30T06:41:02.872755+00:00.

- **S20-D3** — S12 consumes screen 21's declared read model; the UI is out of S20. status open. Screen 21 Eval hillclimb is declared in this slice for S12, together with the actions it reads and the two events. The dependency runs outward: S12 renders the screen and S20 ships no UI, so the screen's state is declared here and built there. Until S12 lands the screen, the climb is reached through the actions and the events only. The row identifier is 01a22b2f-904a-7301-b5e6-9e78203c2f27, created at 2026-11-30T06:41:06.939992+00:00 and updated at 2026-11-30T06:41:06.939992+00:00.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The project row records a needs edge to S19. S19 supplies eval, eval_version, eval_case and eval_metric, the case runner, the four grader kinds, eval_runs with variant, round, change_md, change_patch, summary and narrative_md, the report with mean, CI, noise floor and cost, and the split with its digest drawn once. The surface is consumed as recorded; S20 adds no second runner.",
      "code": "S20-D1",
      "created_at": "2026-11-30T06:40:59.245733+00:00",
      "id": "01a22b2f-723c-7e4e-b36a-25bb7491e5d6",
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
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "met",
      "title": "S20 depends on S19's eval surface and its fixed split",
      "updated_at": "2026-11-30T06:40:59.245733+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The comparison reuses crates/domain/src/benchmark/mcnemar.rs from S17: one implementation of the exact test in the estate, because a second would be a silent divergence in a published number. The dependency is a code seam inside the workspace, and the compare suite exercises it through eval_climbs.compare.",
      "code": "S20-D2",
      "created_at": "2026-11-30T06:41:02.872755+00:00",
      "id": "01a22b2f-8063-7ee5-af88-cca30e391eb9",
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
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "met",
      "title": "S20 calls S17's exact McNemar rather than porting it",
      "updated_at": "2026-11-30T06:41:02.872755+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Screen 21 Eval hillclimb is declared in this slice for S12, together with the actions it reads and the two events. The dependency runs outward: S12 renders the screen and S20 ships no UI, so the screen's state is declared here and built there. Until S12 lands the screen, the climb is reached through the actions and the events only.",
      "code": "S20-D3",
      "created_at": "2026-11-30T06:41:06.939992+00:00",
      "id": "01a22b2f-904a-7301-b5e6-9e78203c2f27",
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
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S12 consumes screen 21's declared read model; the UI is out of S20",
      "updated_at": "2026-11-30T06:41:06.939992+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

The Benefits register for Project Registers — Eval hillclimb holds 4 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A benefit row is a register item of kind `benefit`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S20-B1** — A hillclimb ends on a held-out verdict, not on a claim. status open. Each round is kept or reverted on the test side, the climb carries a per-round table with train and test side by side, the delta comes from S17's exact McNemar, and the report adds two before/after transcript pairs. The benefit is that a winner is named with its evidence attached, rather than by whoever remembers the best run. The row identifier is 01a22b2f-a067-7449-b2d2-ce762e314e03, created at 2026-11-30T06:41:11.064108+00:00 and updated at 2026-11-30T06:41:11.064108+00:00.

- **S20-B2** — Failures are classified by cause before more content is ground. status open. After two consecutive flat test deltas the next round must carry a buckets payload — artifact_gap, grader_disagreement, harness, structural or variance — and a fourth content round against the same wall is refused. The benefit is that a stall produces a diagnosis instead of another pass over the same failure. The row identifier is 01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e, created at 2026-11-30T06:41:15.008048+00:00 and updated at 2026-11-30T06:41:15.008048+00:00.

- **S20-B3** — Cost search reuses the same rounds and comparison, with its gates registered first. status open. goal.target='cost_usd' with a quality hold turns the same round protocol and comparison toward price, and the guide's search order is stored as state on eval_climb.goal so a resumed session does not restart at the top. The benefit is that cost work inherits the eval work's discipline rather than growing a parallel process. The row identifier is 01a22b2f-bf59-7d19-926f-90a755b5dc79, created at 2026-11-30T06:41:18.983974+00:00 and updated at 2026-11-30T06:41:18.983974+00:00.

- **S20-B4** — One McNemar implementation, so a published number cannot diverge. status open. S20 calls S17's exact two-sided McNemar rather than porting a second copy. The benefit is structural: every paired comparison in the estate speaks through one function, so a fix to the test or its refusal rule reaches every caller instead of one of two implementations drifting quietly. The row identifier is 01a22b2f-ce7f-7ba3-824c-f66d42876088, created at 2026-11-30T06:41:22.869327+00:00 and updated at 2026-11-30T06:41:22.869327+00:00.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Each round is kept or reverted on the test side, the climb carries a per-round table with train and test side by side, the delta comes from S17's exact McNemar, and the report adds two before/after transcript pairs. The benefit is that a winner is named with its evidence attached, rather than by whoever remembers the best run.",
      "code": "S20-B1",
      "created_at": "2026-11-30T06:41:11.064108+00:00",
      "id": "01a22b2f-a067-7449-b2d2-ce762e314e03",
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
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "A hillclimb ends on a held-out verdict, not on a claim",
      "updated_at": "2026-11-30T06:41:11.064108+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "After two consecutive flat test deltas the next round must carry a buckets payload \u2014 artifact_gap, grader_disagreement, harness, structural or variance \u2014 and a fourth content round against the same wall is refused. The benefit is that a stall produces a diagnosis instead of another pass over the same failure.",
      "code": "S20-B2",
      "created_at": "2026-11-30T06:41:15.008048+00:00",
      "id": "01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e",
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
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Failures are classified by cause before more content is ground",
      "updated_at": "2026-11-30T06:41:15.008048+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "goal.target='cost_usd' with a quality hold turns the same round protocol and comparison toward price, and the guide's search order is stored as state on eval_climb.goal so a resumed session does not restart at the top. The benefit is that cost work inherits the eval work's discipline rather than growing a parallel process.",
      "code": "S20-B3",
      "created_at": "2026-11-30T06:41:18.983974+00:00",
      "id": "01a22b2f-bf59-7d19-926f-90a755b5dc79",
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
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Cost search reuses the same rounds and comparison, with its gates registered first",
      "updated_at": "2026-11-30T06:41:18.983974+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "S20 calls S17's exact two-sided McNemar rather than porting a second copy. The benefit is structural: every paired comparison in the estate speaks through one function, so a fix to the test or its refusal rule reaches every caller instead of one of two implementations drifting quietly.",
      "code": "S20-B4",
      "created_at": "2026-11-30T06:41:22.869327+00:00",
      "id": "01a22b2f-ce7f-7ba3-824c-f66d42876088",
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
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "One McNemar implementation, so a published number cannot diverge",
      "updated_at": "2026-11-30T06:41:22.869327+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

The Changes register for Project Registers — Eval hillclimb holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A change row is a register item of kind `change`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **CH-S20-387769** — The retrospective rework of S20. status approved. The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline. The recorded approver identifier is 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The recorded impact metadata reads scope: the retrospective rework's record acts. The baseline reference is 01a22b2f-df80-715d-b913-f8736d10eec0. The row identifier is 01a22b31-45a7-7652-a4c2-ae47ef387769, created at 2026-11-30T06:42:58.711268+00:00 and updated at 2026-11-30T06:43:08.362227+00:00.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a22b2f-df80-715d-b913-f8736d10eec0",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-S20-387769",
      "created_at": "2026-11-30T06:42:58.711268+00:00",
      "id": "01a22b31-45a7-7652-a4c2-ae47ef387769",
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
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of S20",
      "updated_at": "2026-11-30T06:43:08.362227+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Links

The recorded rows of the Project Registers — Eval hillclimb registers carry the following cross-references to cards, decisions and requirements, as stored on each item. These links are taken directly from the register rows and name only the references the record itself holds.

- S20-R1 (Risks): requirements: docs/plans/slices/S20-eval-hillclimb.md#8.
- S20-R2 (Risks): requirements: docs/plans/slices/S20-eval-hillclimb.md#8.
- S20-R3 (Risks): requirements: docs/plans/slices/S20-eval-hillclimb.md#8.
- S20-R4 (Risks): requirements: docs/plans/slices/S20-eval-hillclimb.md#8.
