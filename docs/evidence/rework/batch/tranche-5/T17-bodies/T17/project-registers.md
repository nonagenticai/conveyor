# Project Registers — Tenant asset authoring

## Risks

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The inception brief and the closure review both record the scoped refusal: a draft that references an unpublished asset is refused when it is attempted, but no publish-time check is claimed. A caller that creates a legal draft and later publishes it against a dependency that has since been withdrawn is not blocked by a publish-time check. The gap is named in the evidence document and is not presented as a publish guarantee.",
      "code": "T17-R1",
      "created_at": "2026-11-29T17:10:54.593731+00:00",
      "id": "01a22849-cca5-7e81-bfc5-9dc0f433f634",
      "impact": 2,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [
          "D4 The dependency order is refused at the draft attempt"
        ],
        "requirements": [
          "R3 Unpublished dependency refused",
          "R4 Reviewed catalogue publishes"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "response": "If a publish-time dependency check is required, add it to the target publish action with a named test; do not claim the guarantee before the check exists.",
      "review_at": "2026-12-15",
      "severity": "medium",
      "status": "open",
      "title": "The dependency order is refused at the draft attempt, not at publish",
      "updated_at": "2026-11-29T17:10:54.593731+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "T17 proves the linked drafts, the review gate and the refusals; the live ingestion of procedures and policies is T16's capability. A reader who sees a published catalogue could mistake the authored rows for ingested ones, or expect T17 to ingest a document it only drafts. The evidence document names the boundary; the risk is misreading the capability, not a missing implementation.",
      "code": "T17-R2",
      "created_at": "2026-11-29T17:10:57.726219+00:00",
      "id": "01a22849-d8e5-7b85-baa1-ef8fa5f1668e",
      "impact": 2,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [
          "D6 Live ingestion is T16's"
        ],
        "requirements": [
          "R2 Linked procedure/policy drafts",
          "R10 Coverage"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "low",
      "programme_id": null,
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "response": "Keep the boundary in the Authoring screen's copy and the evidence document; if live ingestion is claimed, cite T16's tests and receipt, not T17's drafts.",
      "review_at": "2026-12-15",
      "severity": "low",
      "status": "open",
      "title": "The live procedure/policy ingestion is T16's capability, not T17's",
      "updated_at": "2026-11-29T17:10:57.726219+00:00",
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
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "At the 2026-11-27 rework snapshot the T17 project row is closed at version 12 with no baseline, charter, contract, Phase A\u2013D artefact set, Phase-G compliance review or gate receipt; its published evidence and closure-review documents exist, but the lifecycle rows do not. This pack supplies the missing lifecycle set and the Phase-G review retrospectively; the project stays active, and the receipt at a fresh snapshot is the acceptance the active state names.",
      "code": "T17-I1",
      "created_at": "2026-11-29T17:11:00.826686+00:00",
      "id": "01a22849-e4f8-7d48-a2aa-0f6291717b97",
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
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "response": "Supplied by this rework: the seven artefacts, the charter, the Statement of Architecture Work, the delivery contract, the Phase-G review and the outputs; re-verified by verify-project.py --project T17 at a fresh snapshot.",
      "review_at": null,
      "severity": "high",
      "status": "closed",
      "title": "The record claimed built and closed but carried no lifecycle set",
      "updated_at": "2026-11-29T17:11:00.826686+00:00",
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
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The rework reads the project row, the inception set, the evidence and closure-review documents at the 2026-11-27 snapshot. It assumes that snapshot is the authoritative lifecycle state and that no contemporaneous T17 approval or publication exists outside it. The assumption is stated so a later reader can challenge it: if a contemporaneous record is found, the retrospective review must be re-read against it rather than silently overwritten.",
      "code": "T17-A1",
      "created_at": "2026-11-29T17:11:03.949317+00:00",
      "id": "01a22849-f12b-721b-8b7f-b0ecfd832495",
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
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The 2026-11-27 rework snapshot is the authoritative record for T17",
      "updated_at": "2026-11-29T17:11:03.949317+00:00",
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
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "T17 depends on T16 for the live procedure/policy ingestion and the SOP human gate, on T3 for the decision ladder and the approval primitives, and on P0 for the programme definition. All three are closed; the dependency is one-way and T17 ships no duplicate of those surfaces.",
      "code": "T17-D1",
      "created_at": "2026-11-29T17:11:07.020073+00:00",
      "id": "01a22849-fd29-7e3e-9ea8-36db9705937e",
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
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "T17 depends on T16, T3 and P0",
      "updated_at": "2026-11-29T17:11:07.020073+00:00",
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
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The charter's mandate and the Driver/Goal/Objective Catalog's D1/G1, D2/G2 and D3/G3 record the benefit: one owning table per kind, a human review gate that an authoring job cannot complete itself, and a published catalogue that can request a tool grant but never widen one. The benefit is declared in the record and carried by the authoring, asset_review and authoring_standard tests; live ingestion remains T16's.",
      "code": "T17-B1",
      "created_at": "2026-11-29T17:11:10.073461+00:00",
      "id": "01a2284a-0922-73af-8fd1-6962e9fbb031",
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
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "One reviewed catalogue per tenant with no self-publication and no tool-grant widening",
      "updated_at": "2026-11-29T17:11:10.073461+00:00",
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
      "baseline_ref": "01a2284a-1761-72a8-b337-e2df06a3722f",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-T17-dbd571",
      "created_at": "2026-11-29T17:12:42.915721+00:00",
      "id": "01a2284b-74c8-7f23-af45-463debdbd571",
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
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of T17",
      "updated_at": "2026-11-29T17:12:51.037015+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```
