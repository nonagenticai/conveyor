---
document_id: "01a275ad-e6d3-71f9-b8e5-33a0ec3a5d73"
version: 1
title: "Project Registers — Native benchmark harness"
project: "S17"
unit: "artefact:S17:project-registers:080b3d04ddd101e3"
category: "project-registers"
published_at: "2026-12-14T17:55:29.266488+00:00"
---

# Project Registers — Native benchmark harness

## Risks

The Risks register for Project Registers — Native benchmark harness holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

S17-R1 is recorded as "The conveyor arm is refused until S18, so the comparison the programme ultimately wants is not yet measurable" with status `open` (severity medium, probability high, impact 3, version 1). The recorded description states: The slice plan puts the conveyor arm out of scope: it measures a capability-agent/procedure version and belongs to S18, which waits for S13 and S15. S17 ships the columns and refuses the arm with 409 arm_not_ready. The benchmark can therefore measure the gold, empty and baseline arms now, but the product-vs-baseline comparison the programme wants is not yet a runnable number. The recorded response is: Land S18's conveyor arm and its S13/S15 dependencies; then run the paired comparison and record the McNemar result. Do not read a gold/empty control as a product improvement. The recorded owner is the programme architect (conveyor-e2e). The review date is recorded as 2026-12-15. Links recorded on the row are decisions: D6 The conveyor arm is S18's. requirements: R4 Exact McNemar; R1 Banked parity. The row identifier is 01a22841-b298-7b0d-b751-68ea456b2d54, created at 2026-11-29T17:02:03.648504+00:00 and updated at 2026-11-29T17:02:03.648504+00:00.

S17-R2 is recorded as "The live sandbox proof depends on the compute-1 grading node and a digest-pinned image" with status `open` (severity medium, probability medium, impact 2, version 1). The recorded description states: The 2026-11-22 live run used SANDBOX_NODE_SELECTOR=conveyor.ai/grading=compute-1 and a digest-pinned swebench image, and took several minutes to pull. The proof is recorded, but a re-run on a missing or repointed node, an unpinned image or a cold image pull can fail for estate reasons that look like a product failure. The sandbox is fail-closed: a missing config is 503 benchmark_sandbox_not_configured, not a silent default. The recorded response is: Before any re-run, verify the grading node selector, the namespace and the digest-pinned image; treat a 503 as config, not as a benchmark result, and record the Job id with the run. The recorded owner is the programme architect (conveyor-e2e). The review date is recorded as 2026-12-15. Links recorded on the row are decisions: D5 The grading node is deployment config. requirements: R6 Fail-closed sandbox; R10 Live sandbox proof. The row identifier is 01a22841-be49-7a5a-87a2-b93c7a398797, created at 2026-11-29T17:02:06.629033+00:00 and updated at 2026-11-29T17:02:06.629033+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The slice plan puts the conveyor arm out of scope: it measures a capability-agent/procedure version and belongs to S18, which waits for S13 and S15. S17 ships the columns and refuses the arm with 409 arm_not_ready. The benchmark can therefore measure the gold, empty and baseline arms now, but the product-vs-baseline comparison the programme wants is not yet a runnable number.",
      "code": "S17-R1",
      "created_at": "2026-11-29T17:02:03.648504+00:00",
      "id": "01a22841-b298-7b0d-b751-68ea456b2d54",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [
          "D6 The conveyor arm is S18's"
        ],
        "requirements": [
          "R4 Exact McNemar",
          "R1 Banked parity"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "high",
      "programme_id": null,
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "response": "Land S18's conveyor arm and its S13/S15 dependencies; then run the paired comparison and record the McNemar result. Do not read a gold/empty control as a product improvement.",
      "review_at": "2026-12-15",
      "severity": "medium",
      "status": "open",
      "title": "The conveyor arm is refused until S18, so the comparison the programme ultimately wants is not yet measurable",
      "updated_at": "2026-11-29T17:02:03.648504+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The 2026-11-22 live run used SANDBOX_NODE_SELECTOR=conveyor.ai/grading=compute-1 and a digest-pinned swebench image, and took several minutes to pull. The proof is recorded, but a re-run on a missing or repointed node, an unpinned image or a cold image pull can fail for estate reasons that look like a product failure. The sandbox is fail-closed: a missing config is 503 benchmark_sandbox_not_configured, not a silent default.",
      "code": "S17-R2",
      "created_at": "2026-11-29T17:02:06.629033+00:00",
      "id": "01a22841-be49-7a5a-87a2-b93c7a398797",
      "impact": 2,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [
          "D5 The grading node is deployment config"
        ],
        "requirements": [
          "R6 Fail-closed sandbox",
          "R10 Live sandbox proof"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "response": "Before any re-run, verify the grading node selector, the namespace and the digest-pinned image; treat a 503 as config, not as a benchmark result, and record the Job id with the run.",
      "review_at": "2026-12-15",
      "severity": "medium",
      "status": "open",
      "title": "The live sandbox proof depends on the compute-1 grading node and a digest-pinned image",
      "updated_at": "2026-11-29T17:02:06.629033+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

The Issues register for Project Registers — Native benchmark harness holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

S17-I1 is recorded as "The record claimed built and closed but carried no lifecycle set or Phase-G review" with status `closed` (severity high, version 1). The recorded description states: At the 2026-11-27 rework snapshot the S17 project row is closed at version 10 with no baseline, charter, contract, Phase A–D artefact set, Phase-G review or gate receipt. The product is built and measured on 2026-11-09 and the live sandbox ran on 2026-11-22, but the record's closure rested on the build claim alone. This pack supplies the missing lifecycle set and the Phase-G review retrospectively; S17 stays active, and the receipt at a fresh snapshot is the acceptance the active state names. The recorded response is: Supplied by this rework: the seven artefacts, the charter, the Statement of Architecture Work, the delivery contract, the Phase-G review and the outputs; re-verified by verify-project.py --project S17 at a fresh snapshot. The row identifier is 01a22841-ca25-7e58-b3fd-754d6946605d, created at 2026-11-29T17:02:09.654244+00:00 and updated at 2026-11-29T17:02:09.654244+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "At the 2026-11-27 rework snapshot the S17 project row is closed at version 10 with no baseline, charter, contract, Phase A\u2013D artefact set, Phase-G review or gate receipt. The product is built and measured on 2026-11-09 and the live sandbox ran on 2026-11-22, but the record's closure rested on the build claim alone. This pack supplies the missing lifecycle set and the Phase-G review retrospectively; S17 stays active, and the receipt at a fresh snapshot is the acceptance the active state names.",
      "code": "S17-I1",
      "created_at": "2026-11-29T17:02:09.654244+00:00",
      "id": "01a22841-ca25-7e58-b3fd-754d6946605d",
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
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "response": "Supplied by this rework: the seven artefacts, the charter, the Statement of Architecture Work, the delivery contract, the Phase-G review and the outputs; re-verified by verify-project.py --project S17 at a fresh snapshot.",
      "review_at": null,
      "severity": "high",
      "status": "closed",
      "title": "The record claimed built and closed but carried no lifecycle set or Phase-G review",
      "updated_at": "2026-11-29T17:02:09.654244+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

The Assumptions register for Project Registers — Native benchmark harness holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

S17-A1 is recorded as "The 2026-11-27 rework snapshot is the authoritative record for S17" with status `open` (version 1). The recorded description states: The rework reads the project row, the plan, the S17-CORE receipt and the live-run record at the 2026-11-27 snapshot. It assumes that snapshot is the authoritative lifecycle state and that no contemporaneous S17 approval or publication exists outside it. The assumption is stated so a later reader can challenge it: if a contemporaneous record is found, the retrospective review must be re-read against it rather than silently overwritten. The row identifier is 01a22841-d5e6-71b4-92a8-989b7aa146c4, created at 2026-11-29T17:02:12.675282+00:00 and updated at 2026-11-29T17:02:12.675282+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The rework reads the project row, the plan, the S17-CORE receipt and the live-run record at the 2026-11-27 snapshot. It assumes that snapshot is the authoritative lifecycle state and that no contemporaneous S17 approval or publication exists outside it. The assumption is stated so a later reader can challenge it: if a contemporaneous record is found, the retrospective review must be re-read against it rather than silently overwritten.",
      "code": "S17-A1",
      "created_at": "2026-11-29T17:02:12.675282+00:00",
      "id": "01a22841-d5e6-71b4-92a8-989b7aa146c4",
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
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The 2026-11-27 rework snapshot is the authoritative record for S17",
      "updated_at": "2026-11-29T17:02:12.675282+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

The Dependencies register for Project Registers — Native benchmark harness holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

S17-D1 is recorded as "S17 depends on S02, S03, S04 and S09" with status `open` (version 1). The recorded description states: S17 builds on S02's job, event and audit_event tables for the poll chain and reaper; on S03's tenant RLS spine and document row; on S04's ActionSpec registry, scopes and parity projection; and on S09's document and object store for the eval log. The dependency is one-way: S17 consumes those surfaces and ships no duplicate of them. The row identifier is 01a22841-e1e1-7704-ab93-aa43ded3bc7c, created at 2026-11-29T17:02:15.747371+00:00 and updated at 2026-11-29T17:02:15.747371+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "S17 builds on S02's job, event and audit_event tables for the poll chain and reaper; on S03's tenant RLS spine and document row; on S04's ActionSpec registry, scopes and parity projection; and on S09's document and object store for the eval log. The dependency is one-way: S17 consumes those surfaces and ships no duplicate of them.",
      "code": "S17-D1",
      "created_at": "2026-11-29T17:02:15.747371+00:00",
      "id": "01a22841-e1e1-7704-ab93-aa43ded3bc7c",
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
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S17 depends on S02, S03, S04 and S09",
      "updated_at": "2026-11-29T17:02:15.747371+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

The Benefits register for Project Registers — Native benchmark harness holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

S17-B1 is recorded as "One measurement loop in Rust replaces the Python harness and makes a run's number publishable" with status `open` (version 1). The recorded description states: The charter's mandate and the Driver/Goal/Objective Catalog's D1/G1 and D2/G2 record the benefit: the conveyor becomes the whole measurement loop, the banked parity oracle proves the parser row for row (555/555), and the gold/empty controls (50/50, 0/50) make a run's number publishable. The benefit is declared in the record and carried by the benchmark_parity and benchmark_specgen tests; the conveyor arm that would measure the product is S18's. The row identifier is 01a22841-edd6-711c-862e-7ed0f350914a, created at 2026-11-29T17:02:18.804537+00:00 and updated at 2026-11-29T17:02:18.804537+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The charter's mandate and the Driver/Goal/Objective Catalog's D1/G1 and D2/G2 record the benefit: the conveyor becomes the whole measurement loop, the banked parity oracle proves the parser row for row (555/555), and the gold/empty controls (50/50, 0/50) make a run's number publishable. The benefit is declared in the record and carried by the benchmark_parity and benchmark_specgen tests; the conveyor arm that would measure the product is S18's.",
      "code": "S17-B1",
      "created_at": "2026-11-29T17:02:18.804537+00:00",
      "id": "01a22841-edd6-711c-862e-7ed0f350914a",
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
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "One measurement loop in Rust replaces the Python harness and makes a run's number publishable",
      "updated_at": "2026-11-29T17:02:18.804537+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

The Changes register for Project Registers — Native benchmark harness holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

CH-S17-0b88aa is recorded as "The retrospective rework of S17" with status `approved` (version 2). The recorded description states: The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline. The recorded approver identifier is 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The recorded impact metadata reads scope: the retrospective rework's record acts. The baseline reference is 01a22841-fc18-7876-b1bc-67b5de75c319. The row identifier is 01a22843-4f8e-734f-b4e2-becba50b88aa, created at 2026-11-29T17:03:49.106176+00:00 and updated at 2026-11-29T17:03:57.001442+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a22841-fc18-7876-b1bc-67b5de75c319",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-S17-0b88aa",
      "created_at": "2026-11-29T17:03:49.106176+00:00",
      "id": "01a22843-4f8e-734f-b4e2-becba50b88aa",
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
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of S17",
      "updated_at": "2026-11-29T17:03:57.001442+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Links

The recorded rows of the Project Registers — Native benchmark harness registers carry the following cross-references to cards, decisions and requirements, as stored on each item. These links are taken directly from the register rows and name only the references the record itself holds.

- S17-R1 (Risks): decisions: D6 The conveyor arm is S18's. requirements: R4 Exact McNemar; R1 Banked parity.
- S17-R2 (Risks): decisions: D5 The grading node is deployment config. requirements: R6 Fail-closed sandbox; R10 Live sandbox proof.
