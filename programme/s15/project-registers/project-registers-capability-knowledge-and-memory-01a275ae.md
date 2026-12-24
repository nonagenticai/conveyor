---
document_id: "01a275ae-ec88-76cb-bdaa-524cd16f4268"
version: 1
title: "Project Registers — Capability, knowledge and memory"
project: "S15"
unit: "artefact:S15:project-registers:0bee58ff414723de"
category: "project-registers"
published_at: "2026-12-14T17:57:52.727052+00:00"
---

# Project Registers — Capability, knowledge and memory

## Risks

This section records the 3 risk row(s) held in the project registers, each with its code, title, severity rating, owner and stated response. A risk row is a register item of kind risk; the authored entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S15-R1** — Cross-source dedupe on prune can delete a document two cards share. severity high probability medium impact 4 status open review_at 2026-12-12 owner: the programme architect (conveyor-e2e). The consolidation store prunes document versions, and a document ingested by two cards is one document by content. A prune driven by one card's source can therefore remove a version another card's run cited. The card-id header on ingested documents is the defence: it makes the ingest attributable, so the prune can be scoped to the sources this card actually introduced. Response: Keep the card-id header on every ingest and refuse a consolidation change that prunes by content without it.

- **S15-R2** — Seven actions of step 5 are still open, so the surface the gate names is partly unbuilt. severity high probability high impact 4 status open review_at 2026-12-12 owner: the programme architect (conveyor-e2e). The slice plan's build record closes steps 1–4 and leaves step 5's seven actions open. The model, the tables and the seed exist; the action surface that exposes them does not yet. A pack that claimed completion would be describing a product the tree does not hold, so the risk is recorded at the level the plan states. Response: Drive step 5 to completion on the slice's own lane (#9) and re-read the receipt before any tranche review treats S15 as green on its live scenarios.

- **S15-R3** — Pack-bound retrieval and the run-transactional memory write are unproved. severity medium probability medium impact 3 status open review_at 2026-12-12 owner: the programme architect (conveyor-e2e). Two properties the gate depends on are not demonstrated: that a retrieval is bound to a pinned pack rather than to whatever the store currently holds, and that `memory.remember` joins the run's own transaction. Both are named as unproved in the build record, and an unproved property in a gate is a hypothesis. Response: Prove both on the live strata path, which the `strata_live` suite carries as an ignored test, and record the output before the tranche review.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The consolidation store prunes document versions, and a document ingested by two cards is one document by content. A prune driven by one card's source can therefore remove a version another card's run cited. The card-id header on ingested documents is the defence: it makes the ingest attributable, so the prune can be scoped to the sources this card actually introduced.",
      "code": "S15-R1",
      "created_at": "2026-11-29T20:49:26.547542+00:00",
      "id": "01a22911-de1c-7121-99c0-606e3b97dd5c",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S15-capability-knowledge-memory.md#8"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "response": "Keep the card-id header on every ingest and refuse a consolidation change that prunes by content without it.",
      "review_at": "2026-12-12",
      "severity": "high",
      "status": "open",
      "title": "Cross-source dedupe on prune can delete a document two cards share",
      "updated_at": "2026-11-29T20:49:26.547542+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The slice plan's build record closes steps 1\u20134 and leaves step 5's seven actions open. The model, the tables and the seed exist; the action surface that exposes them does not yet. A pack that claimed completion would be describing a product the tree does not hold, so the risk is recorded at the level the plan states.",
      "code": "S15-R2",
      "created_at": "2026-11-29T20:49:28.15536+00:00",
      "id": "01a22911-e465-7299-9f7b-eed7b8137261",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S15-capability-knowledge-memory.md#11"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "high",
      "programme_id": null,
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "response": "Drive step 5 to completion on the slice's own lane (#9) and re-read the receipt before any tranche review treats S15 as green on its live scenarios.",
      "review_at": "2026-12-12",
      "severity": "high",
      "status": "open",
      "title": "Seven actions of step 5 are still open, so the surface the gate names is partly unbuilt",
      "updated_at": "2026-11-29T20:49:28.15536+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Two properties the gate depends on are not demonstrated: that a retrieval is bound to a pinned pack rather than to whatever the store currently holds, and that `memory.remember` joins the run's own transaction. Both are named as unproved in the build record, and an unproved property in a gate is a hypothesis.",
      "code": "S15-R3",
      "created_at": "2026-11-29T20:49:29.933793+00:00",
      "id": "01a22911-eb58-7de3-9e93-6252ad391e21",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S15-capability-knowledge-memory.md#7"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "response": "Prove both on the live strata path, which the `strata_live` suite carries as an ignored test, and record the output before the tranche review.",
      "review_at": "2026-12-12",
      "severity": "medium",
      "status": "open",
      "title": "Pack-bound retrieval and the run-transactional memory write are unproved",
      "updated_at": "2026-11-29T20:49:29.933793+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

This section records the 3 issue row(s) held in the project registers, each with its code, title, severity, status and narrated body. An issue row is a register item of kind issue recording a gap or finding carried against the project; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S15-I1** — The record carried no charter, baseline, contract or Phase-G review. severity P1 status open. At the 2026-11-28 snapshot the project row is active and its model is in the tree, but the snapshot carries no charter asset, no approved baseline, no delivery contract, no Phase A–D set and no compliance review. The gap is a record gap rather than a product gap; this pack supplies the set. Response: Supplied by this pack and proved by the project's receipt at the pinned snapshot.

- **S15-I2** — A declared output was unpublished, so the pack surface and the record disagreed. severity P1 status open. The project declares outputs it had not published, which is why the audit reports an unpublished declared output against S15 and not against its two siblings. The pack authors and publishes the declared outputs; the finding clears on the receipt rather than on an allowlist edit. Response: Author and publish the declared outputs in this pack and read the finding off the receipt.

- **S15-I3** — The build record's grep exclusion was wrong and hid capability files. severity P2 status open. Step 4's check excluded `capability.rs` by name, which is the very file the step creates, so the exclusion removed the evidence rather than the noise. The build record names it; the corrected check is what the manifest runs. Response: Record the exclusion's correction in the evidence output so a later session does not restore the wider pattern.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "At the 2026-11-28 snapshot the project row is active and its model is in the tree, but the snapshot carries no charter asset, no approved baseline, no delivery contract, no Phase A\u2013D set and no compliance review. The gap is a record gap rather than a product gap; this pack supplies the set.",
      "code": "S15-I1",
      "created_at": "2026-11-29T20:49:31.742172+00:00",
      "id": "01a22911-f266-7a8e-99e0-5b2f1976a8e5",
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
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "response": "Supplied by this pack and proved by the project's receipt at the pinned snapshot.",
      "review_at": null,
      "severity": "P1",
      "status": "open",
      "title": "The record carried no charter, baseline, contract or Phase-G review",
      "updated_at": "2026-11-29T20:49:31.742172+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The project declares outputs it had not published, which is why the audit reports an unpublished declared output against S15 and not against its two siblings. The pack authors and publishes the declared outputs; the finding clears on the receipt rather than on an allowlist edit.",
      "code": "S15-I2",
      "created_at": "2026-11-29T20:49:33.683478+00:00",
      "id": "01a22911-fa03-7321-b662-f2b6ccefbc78",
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
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "response": "Author and publish the declared outputs in this pack and read the finding off the receipt.",
      "review_at": null,
      "severity": "P1",
      "status": "open",
      "title": "A declared output was unpublished, so the pack surface and the record disagreed",
      "updated_at": "2026-11-29T20:49:33.683478+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Step 4's check excluded `capability.rs` by name, which is the very file the step creates, so the exclusion removed the evidence rather than the noise. The build record names it; the corrected check is what the manifest runs.",
      "code": "S15-I3",
      "created_at": "2026-11-29T20:49:35.735361+00:00",
      "id": "01a22912-01ff-7b5f-b318-145a8943da80",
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
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "response": "Record the exclusion's correction in the evidence output so a later session does not restore the wider pattern.",
      "review_at": null,
      "severity": "P2",
      "status": "open",
      "title": "The build record's grep exclusion was wrong and hid capability files",
      "updated_at": "2026-11-29T20:49:35.735361+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

This section records the 4 assumption row(s) held in the project registers, each with its code, title, status and stated rationale. An assumption row is a register item of kind assumption recording a proposition the project depends on without having proven it; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S15-A1** — The 2026-11-28 rework snapshot is the authoritative record for S15. status open. Every judgement in this pack is read from the pinned snapshot, and the content checker refuses any identifier that appears nowhere in it. A row that changes when the slice lane merges is out of scope until the pack is re-preflighted.

- **S15-A2** — A capability is tenant-scoped and versioned immutably. status open. The model assumes one capability pack per tenant with immutable versions, so a run's binding names a version rather than a mutable row. The assumption is what makes the cited passage reproducible after the capability is edited.

- **S15-A3** — Strata is the only retrieval store and the conveyor owns only the binding. status open. The conveyor writes the binding and strata answers the query. If a second store ever appeared, the pinned-pack guarantee would be per-store and the requirement would need restating rather than extending.

- **S15-A4** — Hot rows are the record and the digests are derived. status open. Consolidation derives digests from the hot rows, so a failed consolidation loses a digest rather than the memory itself. The assumption is that a rebuild is always possible, which is why the hot rows are never pruned by consolidation.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Every judgement in this pack is read from the pinned snapshot, and the content checker refuses any identifier that appears nowhere in it. A row that changes when the slice lane merges is out of scope until the pack is re-preflighted.",
      "code": "S15-A1",
      "created_at": "2026-11-29T20:49:37.718771+00:00",
      "id": "01a22912-09c6-72ae-99a6-6f9a2fb67731",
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
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The 2026-11-28 rework snapshot is the authoritative record for S15",
      "updated_at": "2026-11-29T20:49:37.718771+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The model assumes one capability pack per tenant with immutable versions, so a run's binding names a version rather than a mutable row. The assumption is what makes the cited passage reproducible after the capability is edited.",
      "code": "S15-A2",
      "created_at": "2026-11-29T20:49:39.440553+00:00",
      "id": "01a22912-107a-7564-bdfb-0aaa9a60b1f9",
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
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "A capability is tenant-scoped and versioned immutably",
      "updated_at": "2026-11-29T20:49:39.440553+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The conveyor writes the binding and strata answers the query. If a second store ever appeared, the pinned-pack guarantee would be per-store and the requirement would need restating rather than extending.",
      "code": "S15-A3",
      "created_at": "2026-11-29T20:49:41.390938+00:00",
      "id": "01a22912-1818-7ff1-b505-9e1dade4f4fb",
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
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Strata is the only retrieval store and the conveyor owns only the binding",
      "updated_at": "2026-11-29T20:49:41.390938+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Consolidation derives digests from the hot rows, so a failed consolidation loses a digest rather than the memory itself. The assumption is that a rebuild is always possible, which is why the hot rows are never pruned by consolidation.",
      "code": "S15-A4",
      "created_at": "2026-11-29T20:49:43.204906+00:00",
      "id": "01a22912-1f2d-7df0-abeb-b5500bd9d89e",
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
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Hot rows are the record and the digests are derived",
      "updated_at": "2026-11-29T20:49:43.204906+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

This section records the 3 dependency row(s) held in the project registers, each with its code, title, status and described dependency. A dependency row is a register item of kind dependency naming another project, primitive or instrument the project relies on; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S15-D1** — S15 depends on S13, S10, S09 and S11. status open. S13 supplies `agent.run`, which is the loop a capability merely configures; S10 the copilot surface that reads it; S09 the strata ingest and retrieval actions; and S11 the start seam whose `ensure_start_ready` is where readiness is decided.

- **S15-D2** — S16 supplies the prompt-audit provenance the binding cites. status open. A capability's prompt reference is audited by S16's procedure, so the binding's provenance depends on the ledger and the audit existing. S16 is in this tranche, which is why the two packs are authored together rather than a tranche apart.

- **S15-D3** — S19-B's lease and S20's reserved migration number constrain the lane. status open. The parity suite takes its lease from S19-B, and S20's reserved migration number moves to 0028 because this project's 0020 and 0027 land first. Both are ordering facts rather than build dependencies.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "S13 supplies `agent.run`, which is the loop a capability merely configures; S10 the copilot surface that reads it; S09 the strata ingest and retrieval actions; and S11 the start seam whose `ensure_start_ready` is where readiness is decided.",
      "code": "S15-D1",
      "created_at": "2026-11-29T20:49:45.123125+00:00",
      "id": "01a22912-26ac-71a5-8ebb-9a270543785a",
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
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S15 depends on S13, S10, S09 and S11",
      "updated_at": "2026-11-29T20:49:45.123125+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "A capability's prompt reference is audited by S16's procedure, so the binding's provenance depends on the ledger and the audit existing. S16 is in this tranche, which is why the two packs are authored together rather than a tranche apart.",
      "code": "S15-D2",
      "created_at": "2026-11-29T20:49:47.115832+00:00",
      "id": "01a22912-2e76-7fd1-8125-9ae3b0667936",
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
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S16 supplies the prompt-audit provenance the binding cites",
      "updated_at": "2026-11-29T20:49:47.115832+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The parity suite takes its lease from S19-B, and S20's reserved migration number moves to 0028 because this project's 0020 and 0027 land first. Both are ordering facts rather than build dependencies.",
      "code": "S15-D3",
      "created_at": "2026-11-29T20:49:49.406681+00:00",
      "id": "01a22912-3769-7915-90b8-109021ae3401",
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
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S19-B's lease and S20's reserved migration number constrain the lane",
      "updated_at": "2026-11-29T20:49:49.406681+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

This section records the 4 benefit row(s) held in the project registers, each with its code, title, status and described outcome. A benefit row is a register item of kind benefit naming a value the delivered work is expected to realise; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **S15-B1** — A capability is a record rather than a catalogue word. status open. Before the aggregate, a capability was a vocabulary row that a run could name but not resolve. After it, the run reads an executor spec and a versioned binding, so what a run is about to do is a fact in the record rather than a convention in code.

- **S15-B2** — Readiness fails before the run rather than during it. status open. A pre-run readiness check turns a broken capability into a refusal the caller can act on, instead of a half-built run whose error names the wrong cause. The benefit is measured by the two distinct refusals the gate keeps apart.

- **S15-B3** — A cited passage is reproducible from a pinned pack. status open. The binding names a pack version and documents are immutable, so the passage a run cited can be re-read after the pack is edited. The benefit is a provenance property, and it is the reason the pack-bound retrieval is recorded as unproved rather than assumed.

- **S15-B4** — Work-package memory outlives the card. status open. Hot rows hold the working memory and consolidation derives digests into the retrieval store, so a card's notes are recallable by `source_id` after the card is done. The benefit is what makes a later run on the same work cheaper.

```json
{
  "category": "project-registers",
  "count": 4,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Before the aggregate, a capability was a vocabulary row that a run could name but not resolve. After it, the run reads an executor spec and a versioned binding, so what a run is about to do is a fact in the record rather than a convention in code.",
      "code": "S15-B1",
      "created_at": "2026-11-29T20:49:51.356922+00:00",
      "id": "01a22912-3f06-7c43-ae4d-da2167d556a9",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S15-capability-knowledge-memory.md#1"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "A capability is a record rather than a catalogue word",
      "updated_at": "2026-11-29T20:49:51.356922+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "A pre-run readiness check turns a broken capability into a refusal the caller can act on, instead of a half-built run whose error names the wrong cause. The benefit is measured by the two distinct refusals the gate keeps apart.",
      "code": "S15-B2",
      "created_at": "2026-11-29T20:49:53.240104+00:00",
      "id": "01a22912-4660-76cb-ab7f-b99c2e928fa8",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S15-capability-knowledge-memory.md#7"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Readiness fails before the run rather than during it",
      "updated_at": "2026-11-29T20:49:53.240104+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The binding names a pack version and documents are immutable, so the passage a run cited can be re-read after the pack is edited. The benefit is a provenance property, and it is the reason the pack-bound retrieval is recorded as unproved rather than assumed.",
      "code": "S15-B3",
      "created_at": "2026-11-29T20:49:55.212963+00:00",
      "id": "01a22912-4e1e-72ec-9f2e-14ca3ea04593",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S15-capability-knowledge-memory.md#7"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "A cited passage is reproducible from a pinned pack",
      "updated_at": "2026-11-29T20:49:55.212963+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "Hot rows hold the working memory and consolidation derives digests into the retrieval store, so a card's notes are recallable by `source_id` after the card is done. The benefit is what makes a later run on the same work cheaper.",
      "code": "S15-B4",
      "created_at": "2026-11-29T20:49:57.043596+00:00",
      "id": "01a22912-553c-741d-b96a-814d2b8f3df3",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "docs/plans/slices/S15-capability-knowledge-memory.md#1"
        ]
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Work-package memory outlives the card",
      "updated_at": "2026-11-29T20:49:57.043596+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

This section records the 1 change row(s) held in the project registers, each with its code, title, status, baseline reference and described change. A change row is a register item of kind change recording an approved alteration to the project record; the entries below restate the recorded fields and the full record block that follows preserves every field and identifier verbatim.

- **CH-S15-3e339f** — The retrospective rework of S15. status approved baseline_ref 01a22912-5d90-7a53-b1e6-00b91a31bd70 approved_by 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a22912-5d90-7a53-b1e6-00b91a31bd70",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-S15-3e339f",
      "created_at": "2026-11-29T20:51:00.801905+00:00",
      "id": "01a22913-4e56-772a-8b18-cf89bf3e339f",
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
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of S15",
      "updated_at": "2026-11-29T20:51:05.824493+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```
