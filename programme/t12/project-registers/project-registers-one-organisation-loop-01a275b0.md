---
document_id: "01a275b0-93a7-70a7-9bd5-2e3a31f6ab9d"
version: 1
title: "Project Registers — One organisation loop"
project: "T12"
unit: "artefact:T12:project-registers:2ff3de9cd10e4dbd"
category: "project-registers"
published_at: "2026-12-14T17:59:20.485661+00:00"
---

# Project Registers — One organisation loop

## Risks

This section records the 5 risk row(s) held in the project registers, each with its code, title, severity rating, owner and stated response. A risk row is a register item of kind risk; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **T12-R1** — A blocker unmerged stops the harness compiling. severity medium probability low impact 3 status mitigated review_at 2026-12-12 owner: the programme architect (conveyor-e2e). If any T slice the harness drives is unmerged, the harness cannot compile and no green suite may be claimed. The analysis names the check: the expected action names and the loop-test listing must resolve before each part is written, and the design states no test is claimed to pass from a grep. Response: Check each driven action and the test listing before claiming a part; the harness landed only after its blockers merged.

- **T12-R2** — The audit primitive is mistaken for coverage. severity high probability medium impact 4 status mitigated review_at 2026-12-12 owner: the programme architect (conveyor-e2e). The one audit writer exists, but coverage is a property of the transitions, not of the primitive. P9 must count `audit_event` per transition and fail on a missing row, or a green suite says nothing about the audit clause. Response: every_loop_transition_audited asserts one row per transition with tenant, actor kind and evidence ref.

- **T12-R3** — No conveyor-side budget refusal. severity high probability high impact 4 status open review_at 2026-12-12 owner: the programme architect (conveyor-e2e). The observed refusal is the inference router's `429 budget_exceeded`; `git grep -n budget_exceeded -- crates apps/server` found no conveyor-side run gate at analysis time. P10 therefore fails rather than passes until a spend gate exists, and the closure review records it as an open item. Response: Carried as an open acceptance item; the loop's budget sum is still derived from `inference_call` at call grain.

- **T12-R4** — The live halves wait on the deployment slice. severity medium probability medium impact 3 status open review_at 2026-12-12 owner: the programme architect (conveyor-e2e). P6's and P7's live halves wait on #8 (S14), not #18, which is closed. A test that silently skips them would overstate the acceptance; the design instead keeps them as separate, visibly blocked tests that are not-run with #8. Response: D4: visibly blocked, never skipped. The closure review names P7's live half as unexercised.

- **T12-R5** — Benefit attribution degrades to prose. severity high probability medium impact 4 status open review_at 2026-12-12 owner: the programme architect (conveyor-e2e). If 'operational area' is not a field of the benefit profile, the delta cannot be attributed and the benefit clause becomes a narrative. The check is that the operational area is a `benefit_profile` field and that `benefits.transition_upsert` stores both measurements. Response: The BCM owns the field; no live delta is claimed until both measurements exist in one row.

```json
{
  "category": "project-registers",
  "count": 5,
  "rows": [
    {
      "baseline_ref": null,
      "body": "If any T slice the harness drives is unmerged, the harness cannot compile and no green suite may be claimed. The analysis names the check: the expected action names and the loop-test listing must resolve before each part is written, and the design states no test is claimed to pass from a grep.",
      "code": "T12-R1",
      "created_at": "2026-11-30T15:54:30.987317+00:00",
      "id": "01a22d2a-37e4-78e8-a997-c11677dd13c8",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/inception/T12/02-architecture-design.md#acceptance"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "low",
      "programme_id": null,
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": "Check each driven action and the test listing before claiming a part; the harness landed only after its blockers merged.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "mitigated",
      "title": "A blocker unmerged stops the harness compiling",
      "updated_at": "2026-11-30T15:54:30.987317+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The one audit writer exists, but coverage is a property of the transitions, not of the primitive. P9 must count `audit_event` per transition and fail on a missing row, or a green suite says nothing about the audit clause.",
      "code": "T12-R2",
      "created_at": "2026-11-30T15:54:34.217645+00:00",
      "id": "01a22d2a-4481-7928-96d4-41a9e9818b4e",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/inception/T12/02-architecture-design.md#acceptance"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": "every_loop_transition_audited asserts one row per transition with tenant, actor kind and evidence ref.",
      "review_at": "2026-12-12",
      "severity": "high",
      "status": "mitigated",
      "title": "The audit primitive is mistaken for coverage",
      "updated_at": "2026-11-30T15:54:34.217645+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The observed refusal is the inference router's `429 budget_exceeded`; `git grep -n budget_exceeded -- crates apps/server` found no conveyor-side run gate at analysis time. P10 therefore fails rather than passes until a spend gate exists, and the closure review records it as an open item.",
      "code": "T12-R3",
      "created_at": "2026-11-30T15:54:37.344381+00:00",
      "id": "01a22d2a-50bc-77e0-8cef-d4380481e4bf",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/inception/T12/02-architecture-design.md#acceptance"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "high",
      "programme_id": null,
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": "Carried as an open acceptance item; the loop's budget sum is still derived from `inference_call` at call grain.",
      "review_at": "2026-12-12",
      "severity": "high",
      "status": "open",
      "title": "No conveyor-side budget refusal",
      "updated_at": "2026-11-30T15:54:37.344381+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "P6's and P7's live halves wait on #8 (S14), not #18, which is closed. A test that silently skips them would overstate the acceptance; the design instead keeps them as separate, visibly blocked tests that are not-run with #8.",
      "code": "T12-R4",
      "created_at": "2026-11-30T15:54:40.404829+00:00",
      "id": "01a22d2a-5cb5-7a98-b750-c8eb24840aa1",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/inception/T12/02-architecture-design.md#acceptance"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": "D4: visibly blocked, never skipped. The closure review names P7's live half as unexercised.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "open",
      "title": "The live halves wait on the deployment slice",
      "updated_at": "2026-11-30T15:54:40.404829+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "If 'operational area' is not a field of the benefit profile, the delta cannot be attributed and the benefit clause becomes a narrative. The check is that the operational area is a `benefit_profile` field and that `benefits.transition_upsert` stores both measurements.",
      "code": "T12-R5",
      "created_at": "2026-11-30T15:54:43.656056+00:00",
      "id": "01a22d2a-6962-7096-a41f-ff0b1c496656",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/inception/T12/02-architecture-design.md#acceptance"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": "The BCM owns the field; no live delta is claimed until both measurements exist in one row.",
      "review_at": "2026-12-12",
      "severity": "high",
      "status": "open",
      "title": "Benefit attribution degrades to prose",
      "updated_at": "2026-11-30T15:54:43.656056+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

This section records the 4 issue row(s) held in the project registers, each with its code, title, severity, status and narrated body. An issue row is a register item of kind issue recording a gap or finding carried against the project; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **T12-I1** — The closure review was never published. status open. The record declares closure-review as T12's closure output while no closure-review document existed for it. The published snapshot says the project is closed, so the audit carries `closed_without_closure_review:T12`; this pack authors the review with its four open items and carries it as the `closure_review` a closing pack supplies, so the factory publishes it when it runs.

- **T12-I2** — The manifest's gate text contradicted the record. status open. `acceptance/programme/T12.toml` said 'T12 is NOT built' while the record carries `meta.measured_status: built` and the evidence records the merged harness. The pack reconciles the text to the delivered-acceptance statement and moves the `T12-project` pin to `closed`, the state the replay row carries.

- **T12-I3** — P7's live half is unexercised by owner ruling. status open. The owner ruled on 2026-11-24 that P7's live half would not be exercised in this acceptance. The harness therefore proves the card path but not the live effect; the closure review carries it as an open item rather than a pass.

- **T12-I4** — The published snapshot and the replay record disagree on the status. status open. The published snapshot `docs/design/data/programme.json` records T12 as closed at version 12 while the pre-reset replay read `active`; the record was then replaced by a copy of the promoted production state and both now read `closed` at version 12. This pack edits neither record's status.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The record declares closure-review as T12's closure output while no closure-review document existed for it. The published snapshot says the project is closed, so the audit carries `closed_without_closure_review:T12`; this pack authors the review with its four open items and carries it as the `closure_review` a closing pack supplies, so the factory publishes it when it runs.",
      "code": "T12-I1",
      "created_at": "2026-11-30T15:54:46.705773+00:00",
      "id": "01a22d2a-754b-72e3-9c6a-9be00b37a44b",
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
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The closure review was never published",
      "updated_at": "2026-11-30T15:54:46.705773+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "`acceptance/programme/T12.toml` said 'T12 is NOT built' while the record carries `meta.measured_status: built` and the evidence records the merged harness. The pack reconciles the text to the delivered-acceptance statement and moves the `T12-project` pin to `closed`, the state the replay row carries.",
      "code": "T12-I2",
      "created_at": "2026-11-30T15:54:49.799903+00:00",
      "id": "01a22d2a-816d-762e-b3ca-7bc2bd00cf43",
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
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The manifest's gate text contradicted the record",
      "updated_at": "2026-11-30T15:54:49.799903+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The owner ruled on 2026-11-24 that P7's live half would not be exercised in this acceptance. The harness therefore proves the card path but not the live effect; the closure review carries it as an open item rather than a pass.",
      "code": "T12-I3",
      "created_at": "2026-11-30T15:54:52.926531+00:00",
      "id": "01a22d2a-8da1-7226-9a00-ec77728bd566",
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
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "P7's live half is unexercised by owner ruling",
      "updated_at": "2026-11-30T15:54:52.926531+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The published snapshot `docs/design/data/programme.json` records T12 as closed at version 12 while the pre-reset replay read `active`; the record was then replaced by a copy of the promoted production state and both now read `closed` at version 12. This pack edits neither record's status.",
      "code": "T12-I4",
      "created_at": "2026-11-30T15:54:55.938327+00:00",
      "id": "01a22d2a-9961-724e-b37a-ffb93b170d8a",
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
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The published snapshot and the replay record disagree on the status",
      "updated_at": "2026-11-30T15:54:55.938327+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

This section records the 3 assumption row(s) held in the project registers, each with its code, title, status and stated rationale. An assumption row is a register item of kind assumption recording a proposition the project depends on without having proven it; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **T12-A1** — Fixtures are test-only. status met. Where a refusal needs a row, the harness uses test-only fixtures through the existing helper, never a new seed entry. The analysis records the default and the design's boundary forbids a production seed change.

- **T12-A2** — The operational area is a benefit-profile field. status open. The benefit clause's attribution assumes the operational area is a field of `benefit_profile`, owned by the BCM, and that `benefits.transition_upsert` stores both the baseline and the measured value. If either is false, the benefit clause cannot be accepted.

- **T12-A3** — The organisation-gate fixture pattern is reusable unchanged. status met. The harness reuses `apps/server/tests/organisation_gate.rs`'s fixture pattern and `conveyor_actions::invoke` rather than standing up a second database harness. PR #670 landed on that assumption.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Where a refusal needs a row, the harness uses test-only fixtures through the existing helper, never a new seed entry. The analysis records the default and the design's boundary forbids a production seed change.",
      "code": "T12-A1",
      "created_at": "2026-11-30T15:54:58.975021+00:00",
      "id": "01a22d2a-a538-7cc0-82de-05bb599aa51a",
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
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "met",
      "title": "Fixtures are test-only",
      "updated_at": "2026-11-30T15:54:58.975021+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The benefit clause's attribution assumes the operational area is a field of `benefit_profile`, owned by the BCM, and that `benefits.transition_upsert` stores both the baseline and the measured value. If either is false, the benefit clause cannot be accepted.",
      "code": "T12-A2",
      "created_at": "2026-11-30T15:55:02.023663+00:00",
      "id": "01a22d2a-b124-7f89-bb24-e047c7f52390",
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
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The operational area is a benefit-profile field",
      "updated_at": "2026-11-30T15:55:02.023663+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The harness reuses `apps/server/tests/organisation_gate.rs`'s fixture pattern and `conveyor_actions::invoke` rather than standing up a second database harness. PR #670 landed on that assumption.",
      "code": "T12-A3",
      "created_at": "2026-11-30T15:55:05.048541+00:00",
      "id": "01a22d2a-bcf5-7f5b-bdc9-cd01467023af",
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
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "met",
      "title": "The organisation-gate fixture pattern is reusable unchanged",
      "updated_at": "2026-11-30T15:55:05.048541+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

This section records the 4 dependency row(s) held in the project registers, each with its code, title, status and described dependency. A dependency row is a register item of kind dependency naming another project, primitive or instrument the project relies on; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **T12-D1** — T12 depends on every T slice and P0. status met. The project row records needs edges to T0–T11, T13–T17 and P0. All are closed, so no construction ordering remains; the harness drives their actions in one process.

- **T12-D2** — The live halves depend on the deployment slice #8. status open. P6's and P7's live halves wait on #8 (S14), the deployment slice, and never on #18, which is closed. The dependency is recorded rather than resolved: the live halves remain visibly not-run.

- **T12-D3** — The tranche-13 authorisation depends on #755. status open. Tranche 13 is planned; only the tranche-12 review that #755 records may authorise it. The factory refuses a planned tranche, so this pack's execution waits on that act, not on any file.

- **T12-D4** — Promotion depends on #852. status closed. This pack writes the replay copy only. Production promotion belongs to #852; no write in this lane reaches production.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The project row records needs edges to T0\u2013T11, T13\u2013T17 and P0. All are closed, so no construction ordering remains; the harness drives their actions in one process.",
      "code": "T12-D1",
      "created_at": "2026-11-30T15:55:08.03975+00:00",
      "id": "01a22d2a-c8a1-7951-9c52-d88ec1942dad",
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
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "met",
      "title": "T12 depends on every T slice and P0",
      "updated_at": "2026-11-30T15:55:08.03975+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "P6's and P7's live halves wait on #8 (S14), the deployment slice, and never on #18, which is closed. The dependency is recorded rather than resolved: the live halves remain visibly not-run.",
      "code": "T12-D2",
      "created_at": "2026-11-30T15:55:11.034813+00:00",
      "id": "01a22d2a-d456-7753-9c31-f4c4e46c8962",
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
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The live halves depend on the deployment slice #8",
      "updated_at": "2026-11-30T15:55:11.034813+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Tranche 13 is planned; only the tranche-12 review that #755 records may authorise it. The factory refuses a planned tranche, so this pack's execution waits on that act, not on any file.",
      "code": "T12-D3",
      "created_at": "2026-11-30T15:55:14.126857+00:00",
      "id": "01a22d2a-e06e-7cfe-9b2a-42ff4b01cf6f",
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
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The tranche-13 authorisation depends on #755",
      "updated_at": "2026-11-30T15:55:14.126857+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "This pack writes the replay copy only. Production promotion belongs to #852; no write in this lane reaches production.",
      "code": "T12-D4",
      "created_at": "2026-11-30T15:55:17.208468+00:00",
      "id": "01a22d2a-ec6d-7bf7-b48e-758ce59b276d",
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
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "closed",
      "title": "Promotion depends on #852",
      "updated_at": "2026-11-30T15:55:17.208468+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

This section records the 2 benefit row(s) held in the project registers, each with its code, title, status and described outcome. A benefit row is a register item of kind benefit naming a value the delivered work is expected to realise; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **T12-B1** — Auditable decisions — B1, enabling. status open. Every loop transition lands one `audit_event` with tenant, actor kind and evidence ref, so the organisation's decisions are auditable end to end. T12 is enabling: it proves the audit property the other slices implement, and B1 is realised through it rather than by it.

- **T12-B2** — Predictable delivery — B6, enabling. status open. The acceptance harness makes the whole delivery loop's status measurable at one sha: a missing stage fails its scenario and a missing join is a finding. T12 is enabling here too; the benefit accrues to the programme that runs the loop, and no live delta is claimed.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Every loop transition lands one `audit_event` with tenant, actor kind and evidence ref, so the organisation's decisions are auditable end to end. T12 is enabling: it proves the audit property the other slices implement, and B1 is realised through it rather than by it.",
      "code": "T12-B1",
      "created_at": "2026-11-30T15:55:20.233228+00:00",
      "id": "01a22d2a-f84a-7f29-9b82-94e270faa590",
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
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Auditable decisions \u2014 B1, enabling",
      "updated_at": "2026-11-30T15:55:20.233228+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The acceptance harness makes the whole delivery loop's status measurable at one sha: a missing stage fails its scenario and a missing join is a finding. T12 is enabling here too; the benefit accrues to the programme that runs the loop, and no live delta is claimed.",
      "code": "T12-B2",
      "created_at": "2026-11-30T15:55:23.424737+00:00",
      "id": "01a22d2b-04c0-73e7-9773-a12af5b178ec",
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
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Predictable delivery \u2014 B6, enabling",
      "updated_at": "2026-11-30T15:55:23.424737+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

This section records the 1 change row(s) held in the project registers, each with its code, title, status, baseline reference and described change. A change row is a register item of kind change recording an approved alteration to the project record; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **CH-T12-1b2141** — The retrospective rework of T12. status approved baseline_ref 01a22d2b-1364-79f5-95b7-a043a8499d31 approved_by 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a22d2b-1364-79f5-95b7-a043a8499d31",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-T12-1b2141",
      "created_at": "2026-11-30T15:57:07.131964+00:00",
      "id": "01a22d2c-9ae0-7f0a-a9e4-48d5e21b2141",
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
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of T12",
      "updated_at": "2026-11-30T15:57:15.138217+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```
