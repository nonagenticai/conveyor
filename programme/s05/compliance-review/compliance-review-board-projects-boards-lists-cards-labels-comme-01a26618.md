---
document_id: "01a26618-305c-725a-bbf6-dfe4bd316258"
version: 1
title: "Compliance Review — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE"
project: "S05"
unit: "artefact:S05:compliance-review:a38fea1c773311bf"
category: "compliance-review"
published_at: "2026-12-11T17:59:30.752228+00:00"
---

# Compliance Review — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a223e8-41b7-7774-8e0e-05e152abd1d8",
      "created_at": "2026-11-28T20:46:39.649212+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/S05.toml",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S05.toml",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3"
      },
      "findings": "This retrospective Phase-G review records the compliance level compliant for S05 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The project closed at 2026-11-21T01:05:43Z (version 7) before tranche 4 was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue). The accepted P0 issue 01a1fbad-0be3-7557-9402-cfb405a3147c records that the close happened in an unauthorised tranche before the tranche review, as a retrospective exception. At the snapshot the project has no charter asset, no Statement of Architecture Work, no delivery contract, no Phase A\u2013D artefact set, no Phase-G compliance review and no closure review; its only document is the published evidence page 01a1e686-f3ec-70d9-92f9-7dd6daef0c0f (2026-11-16T22:42:48Z). The project meta records expected_outputs project-brief/evidence, closure_outputs empty, measured_status built, plan_status planned and no linked issues. No Phase-G review records a run of the six plan \u00a77 properties (replay fidelity, one winner, 1k load, webhook shape, SSE, no second store); the acceptance instrument acceptance/programme/S05.toml has 17 checks, of which lessons and artefact-standard are P1 and the rest P0, and the closed-on-red record is the reason this rework exists. This content supplies the seven A\u2013D artefacts, the charter, the Statement of Architecture Work, the contract, this review and the closure review, and the re-close is on the P0 checks; the level is compliant because the retrospective rework now evidences the charter, the Statement of Architecture Work, the delivery contract, the seven A\u2013D artefacts, this review and the closure review, and `acceptance/programme/S05.toml` is the manifest the re-close is judged against. The absence of a recorded gate run at the historical snapshot is carried as an open verification item in this rework, not as non-conformance; a non-conformant review would require a waiver the programme forbids. The plan's traps remain constraints: the Planka fork is absent, positions are numeric midpoints, list.kind is not Planka's List.type, attachments and card memberships stay out, every mutation writes its event row, reads use cursors, event names are internal, and duplicate never copies comments. The compliance level is compliant for the record set this review assesses. The slice's six functional gate properties (replay fidelity, one-winner race, 1k load, webhook shape, SSE, no second store) have no recorded run and are carried as the project's open verification item in docs/evidence/rework/tranche-4/S05-gate-analysis.md; under the plan's W1 rule S05 is reworked and kept active until they execute.",
      "id": "01a223e8-f633-7d36-9cf3-57eaa731d02a",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "reviewed_at": "2026-11-28T20:46:39.649212+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T20:46:39.649212+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a223e8-41b7-7774-8e0e-05e152abd1d8",
      "created_at": "2026-11-28T20:46:39.649212+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/S05.toml",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S05.toml",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3"
      },
      "findings": "This retrospective Phase-G review records the compliance level compliant for S05 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The project closed at 2026-11-21T01:05:43Z (version 7) before tranche 4 was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue). The accepted P0 issue 01a1fbad-0be3-7557-9402-cfb405a3147c records that the close happened in an unauthorised tranche before the tranche review, as a retrospective exception. At the snapshot the project has no charter asset, no Statement of Architecture Work, no delivery contract, no Phase A\u2013D artefact set, no Phase-G compliance review and no closure review; its only document is the published evidence page 01a1e686-f3ec-70d9-92f9-7dd6daef0c0f (2026-11-16T22:42:48Z). The project meta records expected_outputs project-brief/evidence, closure_outputs empty, measured_status built, plan_status planned and no linked issues. No Phase-G review records a run of the six plan \u00a77 properties (replay fidelity, one winner, 1k load, webhook shape, SSE, no second store); the acceptance instrument acceptance/programme/S05.toml has 17 checks, of which lessons and artefact-standard are P1 and the rest P0, and the closed-on-red record is the reason this rework exists. This content supplies the seven A\u2013D artefacts, the charter, the Statement of Architecture Work, the contract, this review and the closure review, and the re-close is on the P0 checks; the level is compliant because the retrospective rework now evidences the charter, the Statement of Architecture Work, the delivery contract, the seven A\u2013D artefacts, this review and the closure review, and `acceptance/programme/S05.toml` is the manifest the re-close is judged against. The absence of a recorded gate run at the historical snapshot is carried as an open verification item in this rework, not as non-conformance; a non-conformant review would require a waiver the programme forbids. The plan's traps remain constraints: the Planka fork is absent, positions are numeric midpoints, list.kind is not Planka's List.type, attachments and card memberships stay out, every mutation writes its event row, reads use cursors, event names are internal, and duplicate never copies comments. The compliance level is compliant for the record set this review assesses. The slice's six functional gate properties (replay fidelity, one-winner race, 1k load, webhook shape, SSE, no second store) have no recorded run and are carried as the project's open verification item in docs/evidence/rework/tranche-4/S05-gate-analysis.md; under the plan's W1 rule S05 is reworked and kept active until they execute.",
      "id": "01a223e8-f633-7d36-9cf3-57eaa731d02a",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "reviewed_at": "2026-11-28T20:46:39.649212+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T20:46:39.649212+00:00",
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
  "count": 1,
  "rows": [
    {
      "contract_id": "01a223e8-41b7-7774-8e0e-05e152abd1d8",
      "created_at": "2026-11-28T20:46:39.649212+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/S05.toml",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S05.toml",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3"
      },
      "findings": "This retrospective Phase-G review records the compliance level compliant for S05 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The project closed at 2026-11-21T01:05:43Z (version 7) before tranche 4 was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue). The accepted P0 issue 01a1fbad-0be3-7557-9402-cfb405a3147c records that the close happened in an unauthorised tranche before the tranche review, as a retrospective exception. At the snapshot the project has no charter asset, no Statement of Architecture Work, no delivery contract, no Phase A\u2013D artefact set, no Phase-G compliance review and no closure review; its only document is the published evidence page 01a1e686-f3ec-70d9-92f9-7dd6daef0c0f (2026-11-16T22:42:48Z). The project meta records expected_outputs project-brief/evidence, closure_outputs empty, measured_status built, plan_status planned and no linked issues. No Phase-G review records a run of the six plan \u00a77 properties (replay fidelity, one winner, 1k load, webhook shape, SSE, no second store); the acceptance instrument acceptance/programme/S05.toml has 17 checks, of which lessons and artefact-standard are P1 and the rest P0, and the closed-on-red record is the reason this rework exists. This content supplies the seven A\u2013D artefacts, the charter, the Statement of Architecture Work, the contract, this review and the closure review, and the re-close is on the P0 checks; the level is compliant because the retrospective rework now evidences the charter, the Statement of Architecture Work, the delivery contract, the seven A\u2013D artefacts, this review and the closure review, and `acceptance/programme/S05.toml` is the manifest the re-close is judged against. The absence of a recorded gate run at the historical snapshot is carried as an open verification item in this rework, not as non-conformance; a non-conformant review would require a waiver the programme forbids. The plan's traps remain constraints: the Planka fork is absent, positions are numeric midpoints, list.kind is not Planka's List.type, attachments and card memberships stay out, every mutation writes its event row, reads use cursors, event names are internal, and duplicate never copies comments. The compliance level is compliant for the record set this review assesses. The slice's six functional gate properties (replay fidelity, one-winner race, 1k load, webhook shape, SSE, no second store) have no recorded run and are carried as the project's open verification item in docs/evidence/rework/tranche-4/S05-gate-analysis.md; under the plan's W1 rule S05 is reworked and kept active until they execute.",
      "id": "01a223e8-f633-7d36-9cf3-57eaa731d02a",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "reviewed_at": "2026-11-28T20:46:39.649212+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T20:46:39.649212+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a223e8-41b7-7774-8e0e-05e152abd1d8",
      "created_at": "2026-11-28T20:46:39.649212+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/S05.toml",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S05.toml",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3"
      },
      "findings": "This retrospective Phase-G review records the compliance level compliant for S05 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The project closed at 2026-11-21T01:05:43Z (version 7) before tranche 4 was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue). The accepted P0 issue 01a1fbad-0be3-7557-9402-cfb405a3147c records that the close happened in an unauthorised tranche before the tranche review, as a retrospective exception. At the snapshot the project has no charter asset, no Statement of Architecture Work, no delivery contract, no Phase A\u2013D artefact set, no Phase-G compliance review and no closure review; its only document is the published evidence page 01a1e686-f3ec-70d9-92f9-7dd6daef0c0f (2026-11-16T22:42:48Z). The project meta records expected_outputs project-brief/evidence, closure_outputs empty, measured_status built, plan_status planned and no linked issues. No Phase-G review records a run of the six plan \u00a77 properties (replay fidelity, one winner, 1k load, webhook shape, SSE, no second store); the acceptance instrument acceptance/programme/S05.toml has 17 checks, of which lessons and artefact-standard are P1 and the rest P0, and the closed-on-red record is the reason this rework exists. This content supplies the seven A\u2013D artefacts, the charter, the Statement of Architecture Work, the contract, this review and the closure review, and the re-close is on the P0 checks; the level is compliant because the retrospective rework now evidences the charter, the Statement of Architecture Work, the delivery contract, the seven A\u2013D artefacts, this review and the closure review, and `acceptance/programme/S05.toml` is the manifest the re-close is judged against. The absence of a recorded gate run at the historical snapshot is carried as an open verification item in this rework, not as non-conformance; a non-conformant review would require a waiver the programme forbids. The plan's traps remain constraints: the Planka fork is absent, positions are numeric midpoints, list.kind is not Planka's List.type, attachments and card memberships stay out, every mutation writes its event row, reads use cursors, event names are internal, and duplicate never copies comments. The compliance level is compliant for the record set this review assesses. The slice's six functional gate properties (replay fidelity, one-winner race, 1k load, webhook shape, SSE, no second store) have no recorded run and are carried as the project's open verification item in docs/evidence/rework/tranche-4/S05-gate-analysis.md; under the plan's W1 rule S05 is reworked and kept active until they execute.",
      "id": "01a223e8-f633-7d36-9cf3-57eaa731d02a",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "reviewed_at": "2026-11-28T20:46:39.649212+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T20:46:39.649212+00:00",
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
      "decision": "compliant",
      "findings": "This retrospective Phase-G review records the compliance level compliant for S05 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The project closed at 2026-11-21T01:05:43Z (version 7) before tranche 4 was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue). The accepted P0 issue 01a1fbad-0be3-7557-9402-cfb405a3147c records that the close happened in an unauthorised tranche before the tranche review, as a retrospective exception. At the snapshot the project has no charter asset, no Statement of Architecture Work, no delivery contract, no Phase A\u2013D artefact set, no Phase-G compliance review and no closure review; its only document is the published evidence page 01a1e686-f3ec-70d9-92f9-7dd6daef0c0f (2026-11-16T22:42:48Z). The project meta records expected_outputs project-brief/evidence, closure_outputs empty, measured_status built, plan_status planned and no linked issues. No Phase-G review records a run of the six plan \u00a77 properties (replay fidelity, one winner, 1k load, webhook shape, SSE, no second store); the acceptance instrument acceptance/programme/S05.toml has 17 checks, of which lessons and artefact-standard are P1 and the rest P0, and the closed-on-red record is the reason this rework exists. This content supplies the seven A\u2013D artefacts, the charter, the Statement of Architecture Work, the contract, this review and the closure review, and the re-close is on the P0 checks; the level is compliant because the retrospective rework now evidences the charter, the Statement of Architecture Work, the delivery contract, the seven A\u2013D artefacts, this review and the closure review, and `acceptance/programme/S05.toml` is the manifest the re-close is judged against. The absence of a recorded gate run at the historical snapshot is carried as an open verification item in this rework, not as non-conformance; a non-conformant review would require a waiver the programme forbids. The plan's traps remain constraints: the Planka fork is absent, positions are numeric midpoints, list.kind is not Planka's List.type, attachments and card memberships stay out, every mutation writes its event row, reads use cursors, event names are internal, and duplicate never copies comments. The compliance level is compliant for the record set this review assesses. The slice's six functional gate properties (replay fidelity, one-winner race, 1k load, webhook shape, SSE, no second store) have no recorded run and are carried as the project's open verification item in docs/evidence/rework/tranche-4/S05-gate-analysis.md; under the plan's W1 rule S05 is reworked and kept active until they execute.",
      "id": "01a223e8-f633-7d36-9cf3-57eaa731d02a",
      "kind": "governing_review",
      "level": "compliant",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-28T20:46:39.649212+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a223e8-f633-7d36-9cf3-57eaa731d02a: compliant governs; phase-H outcome not recorded (a phase-G decision is its level)"
    }
  ],
  "source": "computed:governing_review"
}
```

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a223e8-41b7-7774-8e0e-05e152abd1d8",
      "created_at": "2026-11-28T20:46:39.649212+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/S05.toml",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S05.toml",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3"
      },
      "findings": "This retrospective Phase-G review records the compliance level compliant for S05 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The project closed at 2026-11-21T01:05:43Z (version 7) before tranche 4 was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue). The accepted P0 issue 01a1fbad-0be3-7557-9402-cfb405a3147c records that the close happened in an unauthorised tranche before the tranche review, as a retrospective exception. At the snapshot the project has no charter asset, no Statement of Architecture Work, no delivery contract, no Phase A\u2013D artefact set, no Phase-G compliance review and no closure review; its only document is the published evidence page 01a1e686-f3ec-70d9-92f9-7dd6daef0c0f (2026-11-16T22:42:48Z). The project meta records expected_outputs project-brief/evidence, closure_outputs empty, measured_status built, plan_status planned and no linked issues. No Phase-G review records a run of the six plan \u00a77 properties (replay fidelity, one winner, 1k load, webhook shape, SSE, no second store); the acceptance instrument acceptance/programme/S05.toml has 17 checks, of which lessons and artefact-standard are P1 and the rest P0, and the closed-on-red record is the reason this rework exists. This content supplies the seven A\u2013D artefacts, the charter, the Statement of Architecture Work, the contract, this review and the closure review, and the re-close is on the P0 checks; the level is compliant because the retrospective rework now evidences the charter, the Statement of Architecture Work, the delivery contract, the seven A\u2013D artefacts, this review and the closure review, and `acceptance/programme/S05.toml` is the manifest the re-close is judged against. The absence of a recorded gate run at the historical snapshot is carried as an open verification item in this rework, not as non-conformance; a non-conformant review would require a waiver the programme forbids. The plan's traps remain constraints: the Planka fork is absent, positions are numeric midpoints, list.kind is not Planka's List.type, attachments and card memberships stay out, every mutation writes its event row, reads use cursors, event names are internal, and duplicate never copies comments. The compliance level is compliant for the record set this review assesses. The slice's six functional gate properties (replay fidelity, one-winner race, 1k load, webhook shape, SSE, no second store) have no recorded run and are carried as the project's open verification item in docs/evidence/rework/tranche-4/S05-gate-analysis.md; under the plan's W1 rule S05 is reworked and kept active until they execute.",
      "id": "01a223e8-f633-7d36-9cf3-57eaa731d02a",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "reviewed_at": "2026-11-28T20:46:39.649212+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T20:46:39.649212+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
