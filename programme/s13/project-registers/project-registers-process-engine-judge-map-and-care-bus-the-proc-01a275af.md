---
document_id: "01a275af-2e9d-703f-b3ff-ea59b58bed40"
version: 1
title: "Project Registers — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored"
project: "S13"
unit: "artefact:S13:project-registers:c1f734f07270fad1"
category: "project-registers"
published_at: "2026-12-14T17:58:25.012938+00:00"
---

# Project Registers — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored

## Risks

The Risks register for Project Registers — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A risk row is a register item of kind `risk`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S13-R1** — The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path. severity high, probability high, impact 3, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). Build-order item 13 records `seed/processes/workflows/` as not blocked and not shipped. The call step's workflow limb is proved by `call_step.rs` for a hand-created row, but a tenant process that names a workflow key has no catalogue row to resolve, so the workflow-second limb is unusable outside tests. The package is `v1-s13-1` and is P1 CODE; the route is to ship a minimal catalogue with a test or to withdraw the built claim for that item, and the ledger entry resolves only when that commit, test and evidence lands. Response: Carry `v1-s13-1` to the build: either author the minimal reusable workflow catalogue under `seed/processes/workflows/` with a resolving test, or amend the plan's built claim for item 13; attach commit, test and evidence to the ledger entry before any package declares it resolved. Links recorded on the row are requirements: docs/plans/slices/S13-n8n-engine.md#6. The row identifier is 01a22938-85a4-75c6-a431-0217c4a6a434, created at 2026-11-29T21:31:39.802427+00:00 and updated at 2026-11-29T21:31:39.802427+00:00.

- **S13-R2** — The bus delivery proof is CI-only in this environment, so a local green cannot carry it. severity medium, probability medium, impact 2, status open, review_at 2026-12-12, owner: the operations lead (conveyor-e2e). The bus test needs a Redis reachable from the build host, which has neither Docker nor a reachable Redis. It fails closed and never skips, which is the right behaviour, but it means the duplicate, re-delivery and dead-letter properties are evidenced by the repository's CI rather than by a command run beside the build. A local session that reports the bus green without naming CI has overclaimed. Response: Read the bus proof from the CI run named on the unit, not from a local attempt; keep the fail-closed test in place, and do not add a skip path to make a local run green. Links recorded on the row are requirements: docs/plans/slices/S13-n8n-engine.md#7. The row identifier is 01a22938-8d03-72bf-8b6f-0ecce502751e, created at 2026-11-29T21:31:41.69109+00:00 and updated at 2026-11-29T21:31:41.69109+00:00.

- **S13-R3** — The laya request shape is unpinned until the first live call. severity medium, probability medium, impact 3, status open, review_at 2026-12-12, owner: the programme architect (conveyor-e2e). The TypeSafe AI node is installed but its wire schema is not in this repository, so the judge's local proof uses a stub and the response margin is not proved against the live service. The plan's second open question says the first live call pins the shape; until then the conveyor side is fixed by the stub and the acceptance property is the map from the SOP criteria to the judged record, not the provider's own field order. Response: Make the first live `laya.judge` call part of the deployed proof, record the request and response shape in the evidence, and re-read the stub against it before the judge is claimed to match the provider. Links recorded on the row are requirements: docs/plans/slices/S13-n8n-engine.md#10. The row identifier is 01a22938-9380-7a49-bf8a-e440175919ee, created at 2026-11-29T21:31:43.350928+00:00 and updated at 2026-11-29T21:31:43.350928+00:00.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Build-order item 13 records `seed/processes/workflows/` as not blocked and not shipped. The call step's workflow limb is proved by `call_step.rs` for a hand-created row, but a tenant process that names a workflow key has no catalogue row to resolve, so the workflow-second limb is unusable outside tests. The package is `v1-s13-1` and is P1 CODE; the route is to ship a minimal catalogue with a test or to withdraw the built claim for that item, and the ledger entry resolves only when that commit, test and evidence lands.",
      "code": "S13-R1",
      "created_at": "2026-11-29T21:31:39.802427+00:00",
      "id": "01a22938-85a4-75c6-a431-0217c4a6a434",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S13-n8n-engine.md#6"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "high",
      "programme_id": null,
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": "Carry `v1-s13-1` to the build: either author the minimal reusable workflow catalogue under `seed/processes/workflows/` with a resolving test, or amend the plan's built claim for item 13; attach commit, test and evidence to the ledger entry before any package declares it resolved.",
      "review_at": "2026-12-12",
      "severity": "high",
      "status": "open",
      "title": "The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path",
      "updated_at": "2026-11-29T21:31:39.802427+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The bus test needs a Redis reachable from the build host, which has neither Docker nor a reachable Redis. It fails closed and never skips, which is the right behaviour, but it means the duplicate, re-delivery and dead-letter properties are evidenced by the repository's CI rather than by a command run beside the build. A local session that reports the bus green without naming CI has overclaimed.",
      "code": "S13-R2",
      "created_at": "2026-11-29T21:31:41.69109+00:00",
      "id": "01a22938-8d03-72bf-8b6f-0ecce502751e",
      "impact": 2,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S13-n8n-engine.md#7"
        ]
      },
      "meta": {
        "owner": "the operations lead (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": "Read the bus proof from the CI run named on the unit, not from a local attempt; keep the fail-closed test in place, and do not add a skip path to make a local run green.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "open",
      "title": "The bus delivery proof is CI-only in this environment, so a local green cannot carry it",
      "updated_at": "2026-11-29T21:31:41.69109+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The TypeSafe AI node is installed but its wire schema is not in this repository, so the judge's local proof uses a stub and the response margin is not proved against the live service. The plan's second open question says the first live call pins the shape; until then the conveyor side is fixed by the stub and the acceptance property is the map from the SOP criteria to the judged record, not the provider's own field order.",
      "code": "S13-R3",
      "created_at": "2026-11-29T21:31:43.350928+00:00",
      "id": "01a22938-9380-7a49-bf8a-e440175919ee",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S13-n8n-engine.md#10"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": "Make the first live `laya.judge` call part of the deployed proof, record the request and response shape in the evidence, and re-read the stub against it before the judge is claimed to match the provider.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "open",
      "title": "The laya request shape is unpinned until the first live call",
      "updated_at": "2026-11-29T21:31:43.350928+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

The Issues register for Project Registers — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A issue row is a register item of kind `issue`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S13-I1** — The record closed the project without a closure review or the lifecycle set. severity P1, status open. At the 2026-11-28 snapshot the project row is closed and the engine is in the tree, but the record carries no published closure review and no authored charter, baseline, artefact set, registers or delivery contract for the close gate to read. The gap is a record gap rather than a product gap: this pack supplies the set and the project's receipt is the evidence that the record now exists. Response: Supplied by this pack: the closure and closure-review outputs, the charter, the artefact index, the five registers, the delivery contract and the Phase-G review, all read at the pinned snapshot. The row identifier is 01a22938-9b08-7f02-895e-f5edd03e74da, created at 2026-11-29T21:31:45.276461+00:00 and updated at 2026-11-29T21:31:45.276461+00:00.

- **S13-I2** — v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built. severity P1, status open. The plan's status line says built and build-order item 13 says the reusable tool sequences under `seed/processes/workflows/` are not blocked and not shipped. The call step's workflow limb works only for hand-created rows, so the retained tool-sequence executor has no catalogue path from a process. The finding's acceptance is to ship the catalogue or declare the limb out of scope and stop claiming it as built. Response: Take one of the two routes the finding names: ship a minimal catalogue with a resolving test, or withdraw the built claim for item 13; the ledger gains resolved_by only with the commit, test and evidence for the chosen route. The row identifier is 01a22938-a25c-7908-beaa-e3fda35ca06a, created at 2026-11-29T21:31:47.152873+00:00 and updated at 2026-11-29T21:31:47.152873+00:00.

- **S13-I3** — The judge's live call and the map's live-status source remain open questions. severity P2, status open. The judge's local proof is a stub, and the plan's second open question says the provider wire shape is pinned by the first live call. The first open question leaves the map node's live status to a per-card derivation with the process_maps.get plus run reads as the default. Both are recorded as defaults rather than settled facts, so a later session does not read the retrospective pack as deciding them. Response: Record the first live judge call's shape in the evidence, and keep the map's live position derived per card until a decision changes it; neither default blocks the record close. The row identifier is 01a22938-aa87-7369-8a06-f72b43a52de5, created at 2026-11-29T21:31:49.245085+00:00 and updated at 2026-11-29T21:31:49.245085+00:00.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "At the 2026-11-28 snapshot the project row is closed and the engine is in the tree, but the record carries no published closure review and no authored charter, baseline, artefact set, registers or delivery contract for the close gate to read. The gap is a record gap rather than a product gap: this pack supplies the set and the project's receipt is the evidence that the record now exists.",
      "code": "S13-I1",
      "created_at": "2026-11-29T21:31:45.276461+00:00",
      "id": "01a22938-9b08-7f02-895e-f5edd03e74da",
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
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": "Supplied by this pack: the closure and closure-review outputs, the charter, the artefact index, the five registers, the delivery contract and the Phase-G review, all read at the pinned snapshot.",
      "review_at": null,
      "severity": "P1",
      "status": "open",
      "title": "The record closed the project without a closure review or the lifecycle set",
      "updated_at": "2026-11-29T21:31:45.276461+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan's status line says built and build-order item 13 says the reusable tool sequences under `seed/processes/workflows/` are not blocked and not shipped. The call step's workflow limb works only for hand-created rows, so the retained tool-sequence executor has no catalogue path from a process. The finding's acceptance is to ship the catalogue or declare the limb out of scope and stop claiming it as built.",
      "code": "S13-I2",
      "created_at": "2026-11-29T21:31:47.152873+00:00",
      "id": "01a22938-a25c-7908-beaa-e3fda35ca06a",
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
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": "Take one of the two routes the finding names: ship a minimal catalogue with a resolving test, or withdraw the built claim for item 13; the ledger gains resolved_by only with the commit, test and evidence for the chosen route.",
      "review_at": null,
      "severity": "P1",
      "status": "open",
      "title": "v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built",
      "updated_at": "2026-11-29T21:31:47.152873+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The judge's local proof is a stub, and the plan's second open question says the provider wire shape is pinned by the first live call. The first open question leaves the map node's live status to a per-card derivation with the process_maps.get plus run reads as the default. Both are recorded as defaults rather than settled facts, so a later session does not read the retrospective pack as deciding them.",
      "code": "S13-I3",
      "created_at": "2026-11-29T21:31:49.245085+00:00",
      "id": "01a22938-aa87-7369-8a06-f72b43a52de5",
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
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": "Record the first live judge call's shape in the evidence, and keep the map's live position derived per card until a decision changes it; neither default blocks the record close.",
      "review_at": null,
      "severity": "P2",
      "status": "open",
      "title": "The judge's live call and the map's live-status source remain open questions",
      "updated_at": "2026-11-29T21:31:49.245085+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

The Assumptions register for Project Registers — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored holds 4 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A assumption row is a register item of kind `assumption`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S13-A1** — The 2026-11-28 rework snapshot is the authoritative record for S13. status held. Every judgement in this pack is read from the pinned snapshot, and the content checker refuses an identifier that appears nowhere in it. A row that changed after the snapshot is out of scope for this pack by construction, and a later session must re-read the live record before treating any statement here as current. The row identifier is 01a22938-b280-761a-b934-a1e62da5a3c8, created at 2026-11-29T21:31:51.284528+00:00 and updated at 2026-11-29T21:31:51.284528+00:00.

- **S13-A2** — Postgres remains the record and Redis is only a nudge. status held. The care-bus carries the envelope and the stream ids, but every outcome is a Postgres row written in the handler's transaction. The assumption is that no handler is allowed to keep Redis-only state, which is what makes a Redis loss recoverable and what the replay property proves; a handler that violates it would turn a transport outage into a lost outcome. The row identifier is 01a22938-ba80-782c-9c1d-7f0cbc93d7ef, created at 2026-11-29T21:31:53.333824+00:00 and updated at 2026-11-29T21:31:53.333824+00:00.

- **S13-A3** — The 280 processes are a default catalogue, not a fixed system set. status held. The seed ships 70 type files and 280 processes as defaults, and D29 lets a tenant instantiate, override or design its own. The assumption is that the loader's idempotency and the publish validation hold for tenant-authored rows exactly as they do for the seed, which the catalogue test exercises on a fresh database but not for an arbitrary tenant fork. The row identifier is 01a22938-c1a8-7d0c-8ab5-c475006fbddf, created at 2026-11-29T21:31:55.167246+00:00 and updated at 2026-11-29T21:31:55.167246+00:00.

- **S13-A4** — The judge's confidence margin is the signal, not the boolean label. status held. The plan reads the laya response as `{score, accepted, reason}` and treats the margin as the signal. The assumption is that the provider's score is comparable across the steps of one SOP; if it is not, the threshold and max_rejects remain per-SOP decisions and the judge record still carries the raw verdict for a later recalibration. The row identifier is 01a22938-c90c-7514-96d7-98c7600793a3, created at 2026-11-29T21:31:57.059747+00:00 and updated at 2026-11-29T21:31:57.059747+00:00.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Every judgement in this pack is read from the pinned snapshot, and the content checker refuses an identifier that appears nowhere in it. A row that changed after the snapshot is out of scope for this pack by construction, and a later session must re-read the live record before treating any statement here as current.",
      "code": "S13-A1",
      "created_at": "2026-11-29T21:31:51.284528+00:00",
      "id": "01a22938-b280-761a-b934-a1e62da5a3c8",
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
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The 2026-11-28 rework snapshot is the authoritative record for S13",
      "updated_at": "2026-11-29T21:31:51.284528+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The care-bus carries the envelope and the stream ids, but every outcome is a Postgres row written in the handler's transaction. The assumption is that no handler is allowed to keep Redis-only state, which is what makes a Redis loss recoverable and what the replay property proves; a handler that violates it would turn a transport outage into a lost outcome.",
      "code": "S13-A2",
      "created_at": "2026-11-29T21:31:53.333824+00:00",
      "id": "01a22938-ba80-782c-9c1d-7f0cbc93d7ef",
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
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "Postgres remains the record and Redis is only a nudge",
      "updated_at": "2026-11-29T21:31:53.333824+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The seed ships 70 type files and 280 processes as defaults, and D29 lets a tenant instantiate, override or design its own. The assumption is that the loader's idempotency and the publish validation hold for tenant-authored rows exactly as they do for the seed, which the catalogue test exercises on a fresh database but not for an arbitrary tenant fork.",
      "code": "S13-A3",
      "created_at": "2026-11-29T21:31:55.167246+00:00",
      "id": "01a22938-c1a8-7d0c-8ab5-c475006fbddf",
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
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The 280 processes are a default catalogue, not a fixed system set",
      "updated_at": "2026-11-29T21:31:55.167246+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan reads the laya response as `{score, accepted, reason}` and treats the margin as the signal. The assumption is that the provider's score is comparable across the steps of one SOP; if it is not, the threshold and max_rejects remain per-SOP decisions and the judge record still carries the raw verdict for a later recalibration.",
      "code": "S13-A4",
      "created_at": "2026-11-29T21:31:57.059747+00:00",
      "id": "01a22938-c90c-7514-96d7-98c7600793a3",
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
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The judge's confidence margin is the signal, not the boolean label",
      "updated_at": "2026-11-29T21:31:57.059747+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

The Dependencies register for Project Registers — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored holds 4 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A dependencie row is a register item of kind `dependencie`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S13-D1** — S13 depends on S03, S04, S11 and S15. status open. The project row records needs-edges to S03, S04, S11 and S15. S03 and S04 supply the run and executor surface, S11 the process and step tables that migration 0035 renames, and S15 the capability_agent row with its readiness seam. The pack records the edges as the record carries them and does not claim a status for any upstream member. The row identifier is 01a22938-d031-77f2-9ad7-5ace21d3fea6, created at 2026-11-29T21:31:58.888015+00:00 and updated at 2026-11-29T21:31:58.888015+00:00.

- **S13-D2** — S12 owns screens 7 and 22. status open. The plan declares the UI surface to S12: screen 7 for processes, steps, SOP, judge verdicts and user-facing outputs, and screen 22 for the process map with the live position. The dependency is a declaration, not a build in this project, so this pack records it to stop a later session reading the absent screens as an S13 gap. The row identifier is 01a22938-d6f6-7c9a-9aca-8cc0d20b5666, created at 2026-11-29T21:32:00.622312+00:00 and updated at 2026-11-29T21:32:00.622312+00:00.

- **S13-D3** — S19's eval_runs carries the eval inspection. status open. An `eval` inspection uses S19's eval_runs and records the same judge shape as the laya and checker kinds; migration 0036 is the S19 output-grade path that travels with the process tree. The interface is S19's, and this project consumes it rather than reimplementing an eval store. The row identifier is 01a22938-ddc6-7bea-a624-80a64fc8d2fe, created at 2026-11-29T21:32:02.362636+00:00 and updated at 2026-11-29T21:32:02.362636+00:00.

- **S13-D4** — The reusable workflow catalogue is the one build item with no dependency to wait on. status open. Build-order item 13 is not blocked: the actions it needs, including coding_jobs and the board, requirements, documents and artifacts families, are registered, and the call step's workflow limb is proved. What is missing is the authoring itself, so the route is a small catalogue with a test or a withdrawn built claim, not a dependency on another project. The row identifier is 01a22938-e45a-7b8d-bf9a-dbfc64d9c9fb, created at 2026-11-29T21:32:04.051128+00:00 and updated at 2026-11-29T21:32:04.051128+00:00.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The project row records needs-edges to S03, S04, S11 and S15. S03 and S04 supply the run and executor surface, S11 the process and step tables that migration 0035 renames, and S15 the capability_agent row with its readiness seam. The pack records the edges as the record carries them and does not claim a status for any upstream member.",
      "code": "S13-D1",
      "created_at": "2026-11-29T21:31:58.888015+00:00",
      "id": "01a22938-d031-77f2-9ad7-5ace21d3fea6",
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
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S13 depends on S03, S04, S11 and S15",
      "updated_at": "2026-11-29T21:31:58.888015+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The plan declares the UI surface to S12: screen 7 for processes, steps, SOP, judge verdicts and user-facing outputs, and screen 22 for the process map with the live position. The dependency is a declaration, not a build in this project, so this pack records it to stop a later session reading the absent screens as an S13 gap.",
      "code": "S13-D2",
      "created_at": "2026-11-29T21:32:00.622312+00:00",
      "id": "01a22938-d6f6-7c9a-9aca-8cc0d20b5666",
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
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S12 owns screens 7 and 22",
      "updated_at": "2026-11-29T21:32:00.622312+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "An `eval` inspection uses S19's eval_runs and records the same judge shape as the laya and checker kinds; migration 0036 is the S19 output-grade path that travels with the process tree. The interface is S19's, and this project consumes it rather than reimplementing an eval store.",
      "code": "S13-D3",
      "created_at": "2026-11-29T21:32:02.362636+00:00",
      "id": "01a22938-ddc6-7bea-a624-80a64fc8d2fe",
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
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S19's eval_runs carries the eval inspection",
      "updated_at": "2026-11-29T21:32:02.362636+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Build-order item 13 is not blocked: the actions it needs, including coding_jobs and the board, requirements, documents and artifacts families, are registered, and the call step's workflow limb is proved. What is missing is the authoring itself, so the route is a small catalogue with a test or a withdrawn built claim, not a dependency on another project.",
      "code": "S13-D4",
      "created_at": "2026-11-29T21:32:04.051128+00:00",
      "id": "01a22938-e45a-7b8d-bf9a-dbfc64d9c9fb",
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
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The reusable workflow catalogue is the one build item with no dependency to wait on",
      "updated_at": "2026-11-29T21:32:04.051128+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

The Benefits register for Project Registers — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored holds 4 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A benefit row is a register item of kind `benefit`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S13-B1** — The process model replaces the n8n graph as the executor. status open. R4's structural benefit is one execution model: a process of ordered steps with SOPs, judged outputs and a run tree, while the 348 old flows are re-authored or absorbed and mapped in a ledger with no delta row. The benefit is a reduction in models rather than a measured saving, and it is observable in the dispositions file and the catalogue manifest. Links recorded on the row are requirements: docs/plans/slices/S13-n8n-engine.md#1. The row identifier is 01a22938-eb6b-7098-a992-3c42c4f46ddc, created at 2026-11-29T21:32:05.856759+00:00 and updated at 2026-11-29T21:32:05.856759+00:00.

- **S13-B2** — Step acceptance becomes auditable. status open. The judge's verdict is written to `run_step.judge` with the decision, score or margin, reason, criteria names and output hash, so an acceptance can be replayed and challenged from the record rather than reconstructed from logs. The benefit is an audit property carried by the run_step row, not a claim that every judgement is correct. Links recorded on the row are requirements: docs/plans/slices/S13-n8n-engine.md#5.5. The row identifier is 01a22938-f36e-7593-a6c2-3b06249f5fe2, created at 2026-11-29T21:32:07.903796+00:00 and updated at 2026-11-29T21:32:07.903796+00:00.

- **S13-B3** — A Redis loss loses no outcome. status open. Because every outcome is a Postgres row and the relay publishes event rows by seq, a flush of the stream is recovered by replay and the run state is reproduced with one outcome per step. The benefit is availability without a second source of truth, and the `FLUSHALL` replay property is the evidence rather than an operational hope. Links recorded on the row are requirements: docs/plans/slices/S13-n8n-engine.md#5.7. The row identifier is 01a22938-f9d9-7102-9084-871eefd66dd7, created at 2026-11-29T21:32:09.552796+00:00 and updated at 2026-11-29T21:32:09.552796+00:00.

- **S13-B4** — The coach works under the same card's live root. status open. The run tree's root-only live index and one-live-child rule let the coach or a capability child start under a live parent on the same card, bounded at depth three with cascade cancel. The benefit is that escalation and capability work no longer compete for the single root slot, which was the concrete blocker the plan recorded against uq_run_live. Links recorded on the row are requirements: docs/plans/slices/S13-n8n-engine.md#5.3. The row identifier is 01a22939-008c-7945-a1f7-a6adc2540cd6, created at 2026-11-29T21:32:11.266255+00:00 and updated at 2026-11-29T21:32:11.266255+00:00.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "R4's structural benefit is one execution model: a process of ordered steps with SOPs, judged outputs and a run tree, while the 348 old flows are re-authored or absorbed and mapped in a ledger with no delta row. The benefit is a reduction in models rather than a measured saving, and it is observable in the dispositions file and the catalogue manifest.",
      "code": "S13-B1",
      "created_at": "2026-11-29T21:32:05.856759+00:00",
      "id": "01a22938-eb6b-7098-a992-3c42c4f46ddc",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S13-n8n-engine.md#1"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The process model replaces the n8n graph as the executor",
      "updated_at": "2026-11-29T21:32:05.856759+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The judge's verdict is written to `run_step.judge` with the decision, score or margin, reason, criteria names and output hash, so an acceptance can be replayed and challenged from the record rather than reconstructed from logs. The benefit is an audit property carried by the run_step row, not a claim that every judgement is correct.",
      "code": "S13-B2",
      "created_at": "2026-11-29T21:32:07.903796+00:00",
      "id": "01a22938-f36e-7593-a6c2-3b06249f5fe2",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S13-n8n-engine.md#5.5"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Step acceptance becomes auditable",
      "updated_at": "2026-11-29T21:32:07.903796+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Because every outcome is a Postgres row and the relay publishes event rows by seq, a flush of the stream is recovered by replay and the run state is reproduced with one outcome per step. The benefit is availability without a second source of truth, and the `FLUSHALL` replay property is the evidence rather than an operational hope.",
      "code": "S13-B3",
      "created_at": "2026-11-29T21:32:09.552796+00:00",
      "id": "01a22938-f9d9-7102-9084-871eefd66dd7",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S13-n8n-engine.md#5.7"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "A Redis loss loses no outcome",
      "updated_at": "2026-11-29T21:32:09.552796+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The run tree's root-only live index and one-live-child rule let the coach or a capability child start under a live parent on the same card, bounded at depth three with cascade cancel. The benefit is that escalation and capability work no longer compete for the single root slot, which was the concrete blocker the plan recorded against uq_run_live.",
      "code": "S13-B4",
      "created_at": "2026-11-29T21:32:11.266255+00:00",
      "id": "01a22939-008c-7945-a1f7-a6adc2540cd6",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S13-n8n-engine.md#5.3"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The coach works under the same card's live root",
      "updated_at": "2026-11-29T21:32:11.266255+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

The Changes register for Project Registers — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. A change row is a register item of kind `change`; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **CH-S13-fef968** — The retrospective rework of S13. status approved. The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline. The recorded approver identifier is 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The recorded impact metadata reads scope: the retrospective rework's record acts. The baseline reference is 01a22939-076b-7062-820c-eed3fd4e89dc. The row identifier is 01a2293a-1204-71a4-9ea4-374316fef968, created at 2026-11-29T21:33:21.260913+00:00 and updated at 2026-11-29T21:33:26.071435+00:00.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a22939-076b-7062-820c-eed3fd4e89dc",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-S13-fef968",
      "created_at": "2026-11-29T21:33:21.260913+00:00",
      "id": "01a2293a-1204-71a4-9ea4-374316fef968",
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
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of S13",
      "updated_at": "2026-11-29T21:33:26.071435+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Links

The recorded rows of the Project Registers — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored registers carry the following cross-references to cards, decisions and requirements, as stored on each item. These links are taken directly from the register rows and name only the references the record itself holds.

- S13-R1 (Risks): requirements: docs/plans/slices/S13-n8n-engine.md#6.
- S13-R2 (Risks): requirements: docs/plans/slices/S13-n8n-engine.md#7.
- S13-R3 (Risks): requirements: docs/plans/slices/S13-n8n-engine.md#10.
- S13-B1 (Benefits): requirements: docs/plans/slices/S13-n8n-engine.md#1.
- S13-B2 (Benefits): requirements: docs/plans/slices/S13-n8n-engine.md#5.5.
- S13-B3 (Benefits): requirements: docs/plans/slices/S13-n8n-engine.md#5.7.
- S13-B4 (Benefits): requirements: docs/plans/slices/S13-n8n-engine.md#5.3.
