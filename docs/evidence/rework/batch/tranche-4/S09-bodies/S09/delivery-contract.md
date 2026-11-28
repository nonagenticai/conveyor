# Delivery Contract — Documents, repositories, secrets, workers UI, reports/metrics, billing display

## Commitments

The record the section derives from, or an explicit absence.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a223d7-50ad-74c4-9e84-5191d02f0c57",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: S09 commits to the document, repository, secret and read-only display boundary of the delivery track: four tables, the integrations module, 26 of the front matter's 27 actions, nine event types, document bytes in MinIO behind an authorized stream, write-only secrets, repositories as references, reports and metrics that match their SQL counts, and the nine adjacent displays, with a 1 MiB upload round-tripping to an equal sha256.",
      "value": "S09 commits to the document, repository, secret and read-only display boundary of the delivery track: four tables, the integrations module, 26 of the front matter's 27 actions, nine event types, document bytes in MinIO behind an authorized stream, write-only secrets, repositories as references, reports and metrics that match their SQL counts, and the nine adjacent displays, with a 1 MiB upload round-tripping to an equal sha256."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a223d7-5144-7610-8eba-ab6250f532cc",
      "approved_at": "2026-11-28T20:27:23.477443+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance": "The live record at the 2026-11-24 rework snapshot: project 01a1d039-0d2d-71f1-a403-c9abe52c1888, key S09, status closed, version 10, updated 2026-11-24T07:41:22Z; meta adm_phase G, plateau delivery, track v1, tranche 4, viability rework, measured_status built, plan_status planned; nine linked issues recorded closed; the evidence page 01a1e687-7682-753d-b60e-1f00243b13a3 published 2026-11-16T22:43:22Z; tranche 4 authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb. The project brief was missing before this rework and is published with it.",
        "approval": "The Phase A\u2013D artefacts and this contract are approved by the Architecture Board (conveyor-architecture-board); the Phase-G level is decided by the approver (conveyor-approver) under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This retrospective re-closes the project because all nine linked issues are recorded closed: the closure and closure review are dated 2026-11-24, and the close is decided by an approver other than the requester against the P0 checks of the acceptance manifest.",
        "commitments": "S09 commits to the document, repository, secret and read-only display boundary of the delivery track: four tables, the integrations module, 26 of the front matter's 27 actions, nine event types, document bytes in MinIO behind an authorized stream, write-only secrets, repositories as references, reports and metrics that match their SQL counts, and the nine adjacent displays, with a 1 MiB upload round-tripping to an equal sha256.",
        "compliance": "S09 is assessed clause by clause against acceptance/programme/S09.toml and the plan section 7 gate. The seven properties are: (a) round-trip \u2014 a 1 MiB upload, list and download with sha256 equal to content_hash, delete yielding 404 and object_store::head NotFound; (b) cap \u2014 10,485,760 bytes accepted and 10,485,761 refused 413; (c) secret \u2014 rotation to version 2 with no plaintext, value key or ciphertext in the response; (d) workers \u2014 live rows plus a stopped-service banner and the breaker open after five failures; (e) reports \u2014 every number equal to its SQL count on the same snapshot; (f) externals \u2014 timeout_ms on every external and zero reqwest:: outside the executor; (g) billing \u2014 no write action and no metering event. The instrument also requires migration 0013 twice, FORCE RLS on the four tables, 26 of 27 actions registered and the nine event types. The snapshot records no run of these properties; this rework supplies the lifecycle record and records the gap.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "instrument": "acceptance/programme/S09.toml is the manifest; docs/evidence/rework/S09.json is the pre-rework audit pack and records verdict red on the missing baseline, charter, delivery contract, Phase-G review and closure outputs; docs/plans/slices/S09-documents-integrations.md is the plan of record.",
        "retrospective": true
      },
      "created_at": "2026-11-28T20:27:23.178962+00:00",
      "id": "01a223d7-50ad-74c4-9e84-5191d02f0c57",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 S09 Documents and integrations (retrospective, 2026-11-24)",
      "updated_at": "2026-11-28T20:27:23.477443+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

The record the section derives from, or an explicit absence.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a223d7-50ad-74c4-9e84-5191d02f0c57",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: S09 is assessed clause by clause against acceptance/programme/S09.toml and the plan section 7 gate. The seven properties are: (a) round-trip \u2014 a 1 MiB upload, list and download with sha256 equal to content_hash, delete yielding 404 and object_store::head NotFound; (b) cap \u2014 10,485,760 bytes accepted and 10,485,761 refused 413; (c) secret \u2014 rotation to version 2 with no plaintext, value key or ciphertext in the response; (d) workers \u2014 live rows plus a stopped-service banner and the breaker open after five failures; (e) reports \u2014 every number equal to its SQL count on the same snapshot; (f) externals \u2014 timeout_ms on every external and zero reqwest:: outside the executor; (g) billing \u2014 no write action and no metering event. The instrument also requires migration 0013 twice, FORCE RLS on the four tables, 26 of 27 actions registered and the nine event types. The snapshot records no run of these properties; this rework supplies the lifecycle record and records the gap.",
      "value": "S09 is assessed clause by clause against acceptance/programme/S09.toml and the plan section 7 gate. The seven properties are: (a) round-trip \u2014 a 1 MiB upload, list and download with sha256 equal to content_hash, delete yielding 404 and object_store::head NotFound; (b) cap \u2014 10,485,760 bytes accepted and 10,485,761 refused 413; (c) secret \u2014 rotation to version 2 with no plaintext, value key or ciphertext in the response; (d) workers \u2014 live rows plus a stopped-service banner and the breaker open after five failures; (e) reports \u2014 every number equal to its SQL count on the same snapshot; (f) externals \u2014 timeout_ms on every external and zero reqwest:: outside the executor; (g) billing \u2014 no write action and no metering event. The instrument also requires migration 0013 twice, FORCE RLS on the four tables, 26 of 27 actions registered and the nine event types. The snapshot records no run of these properties; this rework supplies the lifecycle record and records the gap."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a223d7-5144-7610-8eba-ab6250f532cc",
      "approved_at": "2026-11-28T20:27:23.477443+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance": "The live record at the 2026-11-24 rework snapshot: project 01a1d039-0d2d-71f1-a403-c9abe52c1888, key S09, status closed, version 10, updated 2026-11-24T07:41:22Z; meta adm_phase G, plateau delivery, track v1, tranche 4, viability rework, measured_status built, plan_status planned; nine linked issues recorded closed; the evidence page 01a1e687-7682-753d-b60e-1f00243b13a3 published 2026-11-16T22:43:22Z; tranche 4 authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb. The project brief was missing before this rework and is published with it.",
        "approval": "The Phase A\u2013D artefacts and this contract are approved by the Architecture Board (conveyor-architecture-board); the Phase-G level is decided by the approver (conveyor-approver) under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This retrospective re-closes the project because all nine linked issues are recorded closed: the closure and closure review are dated 2026-11-24, and the close is decided by an approver other than the requester against the P0 checks of the acceptance manifest.",
        "commitments": "S09 commits to the document, repository, secret and read-only display boundary of the delivery track: four tables, the integrations module, 26 of the front matter's 27 actions, nine event types, document bytes in MinIO behind an authorized stream, write-only secrets, repositories as references, reports and metrics that match their SQL counts, and the nine adjacent displays, with a 1 MiB upload round-tripping to an equal sha256.",
        "compliance": "S09 is assessed clause by clause against acceptance/programme/S09.toml and the plan section 7 gate. The seven properties are: (a) round-trip \u2014 a 1 MiB upload, list and download with sha256 equal to content_hash, delete yielding 404 and object_store::head NotFound; (b) cap \u2014 10,485,760 bytes accepted and 10,485,761 refused 413; (c) secret \u2014 rotation to version 2 with no plaintext, value key or ciphertext in the response; (d) workers \u2014 live rows plus a stopped-service banner and the breaker open after five failures; (e) reports \u2014 every number equal to its SQL count on the same snapshot; (f) externals \u2014 timeout_ms on every external and zero reqwest:: outside the executor; (g) billing \u2014 no write action and no metering event. The instrument also requires migration 0013 twice, FORCE RLS on the four tables, 26 of 27 actions registered and the nine event types. The snapshot records no run of these properties; this rework supplies the lifecycle record and records the gap.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "instrument": "acceptance/programme/S09.toml is the manifest; docs/evidence/rework/S09.json is the pre-rework audit pack and records verdict red on the missing baseline, charter, delivery contract, Phase-G review and closure outputs; docs/plans/slices/S09-documents-integrations.md is the plan of record.",
        "retrospective": true
      },
      "created_at": "2026-11-28T20:27:23.178962+00:00",
      "id": "01a223d7-50ad-74c4-9e84-5191d02f0c57",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 S09 Documents and integrations (retrospective, 2026-11-24)",
      "updated_at": "2026-11-28T20:27:23.477443+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The record the section derives from, or an explicit absence.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-28T20:27:23.477443+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a223d7-5144-7610-8eba-ab6250f532cc",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a223d7-5144-7610-8eba-ab6250f532cc \u2014 approved"
    }
  ],
  "source": "computed:contract_approval"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a223d7-5144-7610-8eba-ab6250f532cc",
      "approved_at": "2026-11-28T20:27:23.477443+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance": "The live record at the 2026-11-24 rework snapshot: project 01a1d039-0d2d-71f1-a403-c9abe52c1888, key S09, status closed, version 10, updated 2026-11-24T07:41:22Z; meta adm_phase G, plateau delivery, track v1, tranche 4, viability rework, measured_status built, plan_status planned; nine linked issues recorded closed; the evidence page 01a1e687-7682-753d-b60e-1f00243b13a3 published 2026-11-16T22:43:22Z; tranche 4 authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb. The project brief was missing before this rework and is published with it.",
        "approval": "The Phase A\u2013D artefacts and this contract are approved by the Architecture Board (conveyor-architecture-board); the Phase-G level is decided by the approver (conveyor-approver) under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This retrospective re-closes the project because all nine linked issues are recorded closed: the closure and closure review are dated 2026-11-24, and the close is decided by an approver other than the requester against the P0 checks of the acceptance manifest.",
        "commitments": "S09 commits to the document, repository, secret and read-only display boundary of the delivery track: four tables, the integrations module, 26 of the front matter's 27 actions, nine event types, document bytes in MinIO behind an authorized stream, write-only secrets, repositories as references, reports and metrics that match their SQL counts, and the nine adjacent displays, with a 1 MiB upload round-tripping to an equal sha256.",
        "compliance": "S09 is assessed clause by clause against acceptance/programme/S09.toml and the plan section 7 gate. The seven properties are: (a) round-trip \u2014 a 1 MiB upload, list and download with sha256 equal to content_hash, delete yielding 404 and object_store::head NotFound; (b) cap \u2014 10,485,760 bytes accepted and 10,485,761 refused 413; (c) secret \u2014 rotation to version 2 with no plaintext, value key or ciphertext in the response; (d) workers \u2014 live rows plus a stopped-service banner and the breaker open after five failures; (e) reports \u2014 every number equal to its SQL count on the same snapshot; (f) externals \u2014 timeout_ms on every external and zero reqwest:: outside the executor; (g) billing \u2014 no write action and no metering event. The instrument also requires migration 0013 twice, FORCE RLS on the four tables, 26 of 27 actions registered and the nine event types. The snapshot records no run of these properties; this rework supplies the lifecycle record and records the gap.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "instrument": "acceptance/programme/S09.toml is the manifest; docs/evidence/rework/S09.json is the pre-rework audit pack and records verdict red on the missing baseline, charter, delivery contract, Phase-G review and closure outputs; docs/plans/slices/S09-documents-integrations.md is the plan of record.",
        "retrospective": true
      },
      "created_at": "2026-11-28T20:27:23.178962+00:00",
      "id": "01a223d7-50ad-74c4-9e84-5191d02f0c57",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 S09 Documents and integrations (retrospective, 2026-11-24)",
      "updated_at": "2026-11-28T20:27:23.477443+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
