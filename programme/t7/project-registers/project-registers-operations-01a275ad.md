---
document_id: "01a275ad-f91c-7554-b39e-24c93fd3cb8f"
version: 1
title: "Project Registers — Operations"
project: "T7"
unit: "artefact:T7:project-registers:bc43dd5ed8488c94"
category: "project-registers"
published_at: "2026-12-14T17:56:20.272613+00:00"
---

# Project Registers — Operations

## Risks

The Risks register for Project Registers — Operations holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

T7-R1 is recorded as "The live cluster proof is deploy-bound and was not run on this box" with status `open` (severity medium, probability medium, impact 2, version 1). The recorded description states: docs/evidence/record/evidence/T7-acceptance.md records the executed 31-test operations suite as the manifest's gate and states that scripts/ops-live-proof.sh did not run: the operator CLI it drives is absent on this box and the deployed conveyor was digest sha256:60898434 (rollout 2026-11-21), older than the lane. The live proof remains a deploy-bound item, not a green claim; the record must not present the suite as the live cluster proof. The recorded response is: After the deployed image carries the lane (at least ca155fada), run scripts/ops-live-proof.sh against the cluster and record the incident, the approved write, the postmortem and the resolution; cite the receipt, not this suite, for the live clause. The recorded owner is the programme architect (conveyor-e2e). The review date is recorded as 2026-12-15. Links recorded on the row are decisions: D2 Approval + dry run + dual control. requirements: R10 Executed suite; R4 Refused unapproved write. The row identifier is 01a22852-4452-711d-9a53-9953a698ace3, created at 2026-11-29T17:20:09.519175+00:00 and updated at 2026-11-29T17:20:09.519175+00:00.

T7-R2 is recorded as "The deployed image predates the dual-control and zero-write fixes" with status `open` (severity medium, probability medium, impact 2, version 1). The recorded description states: The §6.5 gate and the no-action mitigation are fixed at ca155fada. A deployed conveyor older than that commit still admits a one-decision ops gate and still refuses a zero-write mitigation. Until the image rolls, the live behaviour is the old behaviour; the tests and the receipt prove the lane, not the deployment. The recorded response is: Verify the deployed CONVEYOR_GIT_SHA is at least ca155fada before any live ops proof; if it is older, record the gap and do not claim the fix live. The recorded owner is the programme architect (conveyor-e2e). The review date is recorded as 2026-12-15. Links recorded on the row are decisions: D5 A no-action mitigation is a record, not a write. requirements: R5 Dual control and dry run; R7 Zero-write incident. The row identifier is 01a22852-5050-7ca7-8a94-ac5f529f0651, created at 2026-11-29T17:20:12.59123+00:00 and updated at 2026-11-29T17:20:12.59123+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "docs/evidence/record/evidence/T7-acceptance.md records the executed 31-test operations suite as the manifest's gate and states that scripts/ops-live-proof.sh did not run: the operator CLI it drives is absent on this box and the deployed conveyor was digest sha256:60898434 (rollout 2026-11-21), older than the lane. The live proof remains a deploy-bound item, not a green claim; the record must not present the suite as the live cluster proof.",
      "code": "T7-R1",
      "created_at": "2026-11-29T17:20:09.519175+00:00",
      "id": "01a22852-4452-711d-9a53-9953a698ace3",
      "impact": 2,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [
          "D2 Approval + dry run + dual control"
        ],
        "requirements": [
          "R10 Executed suite",
          "R4 Refused unapproved write"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "response": "After the deployed image carries the lane (at least ca155fada), run scripts/ops-live-proof.sh against the cluster and record the incident, the approved write, the postmortem and the resolution; cite the receipt, not this suite, for the live clause.",
      "review_at": "2026-12-15",
      "severity": "medium",
      "status": "open",
      "title": "The live cluster proof is deploy-bound and was not run on this box",
      "updated_at": "2026-11-29T17:20:09.519175+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The \u00a76.5 gate and the no-action mitigation are fixed at ca155fada. A deployed conveyor older than that commit still admits a one-decision ops gate and still refuses a zero-write mitigation. Until the image rolls, the live behaviour is the old behaviour; the tests and the receipt prove the lane, not the deployment.",
      "code": "T7-R2",
      "created_at": "2026-11-29T17:20:12.59123+00:00",
      "id": "01a22852-5050-7ca7-8a94-ac5f529f0651",
      "impact": 2,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [
          "D5 A no-action mitigation is a record, not a write"
        ],
        "requirements": [
          "R5 Dual control and dry run",
          "R7 Zero-write incident"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "response": "Verify the deployed CONVEYOR_GIT_SHA is at least ca155fada before any live ops proof; if it is older, record the gap and do not claim the fix live.",
      "review_at": "2026-12-15",
      "severity": "medium",
      "status": "open",
      "title": "The deployed image predates the dual-control and zero-write fixes",
      "updated_at": "2026-11-29T17:20:12.59123+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

The Issues register for Project Registers — Operations holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

T7-I1 is recorded as "The record claimed built without the lifecycle set the close gate reads" with status `closed` (severity high, version 1). The recorded description states: At the 2026-11-27 snapshot the T7 project row is active at version 12 with a scope baseline and a charter but no delivery contract, Phase A–D artefact set, Phase-G compliance review or closure evidence; the seed says closed, so the record also drifts. This pack supplies the lifecycle set, the contract and the review, closes the project through the one gate, and resolves the seed/live drift. The recorded response is: Supplied by this rework and re-verified by verify-project.py --project T7 at a fresh snapshot. The row identifier is 01a22852-5c67-7709-8c4c-72827e9a1763, created at 2026-11-29T17:20:15.691011+00:00 and updated at 2026-11-29T17:20:15.691011+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "At the 2026-11-27 snapshot the T7 project row is active at version 12 with a scope baseline and a charter but no delivery contract, Phase A\u2013D artefact set, Phase-G compliance review or closure evidence; the seed says closed, so the record also drifts. This pack supplies the lifecycle set, the contract and the review, closes the project through the one gate, and resolves the seed/live drift.",
      "code": "T7-I1",
      "created_at": "2026-11-29T17:20:15.691011+00:00",
      "id": "01a22852-5c67-7709-8c4c-72827e9a1763",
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
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "response": "Supplied by this rework and re-verified by verify-project.py --project T7 at a fresh snapshot.",
      "review_at": null,
      "severity": "high",
      "status": "closed",
      "title": "The record claimed built without the lifecycle set the close gate reads",
      "updated_at": "2026-11-29T17:20:15.691011+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

The Assumptions register for Project Registers — Operations holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

T7-A1 is recorded as "The 2026-11-27 rework snapshot is the authoritative record for T7" with status `open` (version 1). The recorded description states: The rework reads the project row, the SPEC row, the issue #78 delivery and the T7 acceptance evidence at the 2026-11-27 snapshot. It assumes that snapshot is the authoritative lifecycle state and that no contemporaneous T7 approval exists outside it. If one is found, the retrospective review must be re-read against it rather than silently overwritten. The row identifier is 01a22852-68be-76cf-8dee-acb74c9960f9, created at 2026-11-29T17:20:18.845934+00:00 and updated at 2026-11-29T17:20:18.845934+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The rework reads the project row, the SPEC row, the issue #78 delivery and the T7 acceptance evidence at the 2026-11-27 snapshot. It assumes that snapshot is the authoritative lifecycle state and that no contemporaneous T7 approval exists outside it. If one is found, the retrospective review must be re-read against it rather than silently overwritten.",
      "code": "T7-A1",
      "created_at": "2026-11-29T17:20:18.845934+00:00",
      "id": "01a22852-68be-76cf-8dee-acb74c9960f9",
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
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The 2026-11-27 rework snapshot is the authoritative record for T7",
      "updated_at": "2026-11-29T17:20:18.845934+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

The Dependencies register for Project Registers — Operations holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

T7-D1 is recorded as "T7 depends on T2, T4, T13 and P0" with status `open` (version 1). The recorded description states: T7 builds on T2's job, event and audit rows, T4's ActionSpec registry and destructive effect, T13's tools and bindings, and P0's programme definition. The dependency is one-way: T7 consumes those surfaces and ships no duplicate of them, and an ops asset may request a tool grant but never widen one. The row identifier is 01a22852-74f5-7228-bc28-738e7f37c8a6, created at 2026-11-29T17:20:21.964451+00:00 and updated at 2026-11-29T17:20:21.964451+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "T7 builds on T2's job, event and audit rows, T4's ActionSpec registry and destructive effect, T13's tools and bindings, and P0's programme definition. The dependency is one-way: T7 consumes those surfaces and ships no duplicate of them, and an ops asset may request a tool grant but never widen one.",
      "code": "T7-D1",
      "created_at": "2026-11-29T17:20:21.964451+00:00",
      "id": "01a22852-74f5-7228-bc28-738e7f37c8a6",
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
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "T7 depends on T2, T4, T13 and P0",
      "updated_at": "2026-11-29T17:20:21.964451+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

The Benefits register for Project Registers — Operations holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

T7-B1 is recorded as "One incident lifecycle makes every destructive ops write gated, dry-run and dual-controlled" with status `open` (version 1). The recorded description states: The charter's mandate and the Driver/Goal/Objective Catalog's D1/G1 and D2/G2 record the benefit: one incident card with one lifecycle, and every destructive ops write behind an approval, a recorded dry run and two distinct human approvers. The benefit is declared in the record and carried by the operations suite, the two fixes at ca155fada and the /operations console; the live proof remains deploy-bound. The row identifier is 01a22852-812b-7444-b418-558d401c1d51, created at 2026-11-29T17:20:25.095543+00:00 and updated at 2026-11-29T17:20:25.095543+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The charter's mandate and the Driver/Goal/Objective Catalog's D1/G1 and D2/G2 record the benefit: one incident card with one lifecycle, and every destructive ops write behind an approval, a recorded dry run and two distinct human approvers. The benefit is declared in the record and carried by the operations suite, the two fixes at ca155fada and the /operations console; the live proof remains deploy-bound.",
      "code": "T7-B1",
      "created_at": "2026-11-29T17:20:25.095543+00:00",
      "id": "01a22852-812b-7444-b418-558d401c1d51",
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
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "One incident lifecycle makes every destructive ops write gated, dry-run and dual-controlled",
      "updated_at": "2026-11-29T17:20:25.095543+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

The Changes register for Project Registers — Operations holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

CH-T7-24c8e7 is recorded as "Accept the T7 deliverables with their evidence" with status `approved` (version 2). The recorded description states: The six T7 deliverables are complete against the frozen scope baseline. This change authorises recording their acceptance and evidence on the WBS rows. The recorded approver identifier is 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The recorded impact metadata reads scope: WBS deliverables 1-6: status accepted, evidence refs, no scope change. The baseline reference is 01a22214-579a-7bc6-b16c-fd8a9d92ec81. The row identifier is 01a22214-6cea-7ad2-a018-33f9c524c8e7, created at 2026-11-28T12:14:53.658185+00:00 and updated at 2026-11-29T17:21:51.510599+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a22214-579a-7bc6-b16c-fd8a9d92ec81",
      "body": "The six T7 deliverables are complete against the frozen scope baseline. This change authorises recording their acceptance and evidence on the WBS rows.",
      "code": "CH-T7-24c8e7",
      "created_at": "2026-11-28T12:14:53.658185+00:00",
      "id": "01a22214-6cea-7ad2-a018-33f9c524c8e7",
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
          "scope": "WBS deliverables 1-6: status accepted, evidence refs, no scope change"
        }
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "Accept the T7 deliverables with their evidence",
      "updated_at": "2026-11-29T17:21:51.510599+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Links

The recorded rows of the Project Registers — Operations registers carry the following cross-references to cards, decisions and requirements, as stored on each item. These links are taken directly from the register rows and name only the references the record itself holds.

- T7-R1 (Risks): decisions: D2 Approval + dry run + dual control. requirements: R10 Executed suite; R4 Refused unapproved write.
- T7-R2 (Risks): decisions: D5 A no-action mitigation is a record, not a write. requirements: R5 Dual control and dry run; R7 Zero-write incident.
