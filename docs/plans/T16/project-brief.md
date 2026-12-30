---
document: T16/project-brief
version: 1
status: draft
project: T16
category: project-brief
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
artifact_kind: project-brief
phase: G
plateau: HLD
---

# T16 — SOP, RDF/OWL and process-document ingestion: project brief

## Outcome

T16 delivers part of **C-16 Knowledge and memory**: an organisation's existing documents become
governed, executable procedures. A prose SOP, an RDF/OWL ontology and a BPMN, draw.io or Visio
diagram are each ingested through a typed action. The result is always a draft; a human decision
publishes it, and a job can then run its steps.

The live project row is `01a1d039-0d38-76fb-9394-b75934d16fcd`, tranche 4, status `active` (read
2026-12-30). It was reopened for the retrospective rework of tranche 4 (#526).

## Boundary

**In:** `procedures.ingest_sop`, `ingest_batch`, `ingest_process`, `ingest_rdf`, `convert_source`,
`validate`, `review_source`; the source asset, the drafts derived from it, and their versions.

**Out:** the ontology's own storage, parsing and reasoning, which are strata's (owner decision
2026-11-19, #413); the model gateway; publication of the derived drafts, which stays a human gate.

## Data ownership (CON-07)

*One service = one database = one database user.* Three services take part in an ingestion, and
each keeps its own data:

| Data | Owner | How the conveyor reaches it |
|---|---|---|
| Source asset, drafts, runs, the pack reference | conveyor database, user `conveyor_runtime` | its own connection pool |
| Ontology content and knowledge pack | strata's database | `POST /api/ingest/jobs` with the tenant's `strata_ingest.token` |
| Model call for a prose SOP | the tenant's registered `llm_medium` endpoint | the model gateway |

The conveyor stores `knowledge_pack_ref` (`<store id>/<job id>`) and no ontology content in its
database. The uploaded file itself is kept in the conveyor's object store, referenced by the
`document` row; that is the conveyor's copy of the source, not a read of strata's data.

`conveyor_migrate` is the schema owner used by migrations only. It belongs to the same service and
the same database, and no request runs as it.

## Requirements

| Id | Requirement | Work package |
|---|---|---|
| CON-07 | One service = one database = one database user | #4083, #4084 |
| CON-08 | No local Rust compilation | #4085 |
| RQ-07 | Fail closed on missing configuration | #4086 |

## Acceptance of CON-07

| `@verify` | What it proves | Where it runs |
|---|---|---|
| `T16CON07.1` | an ingested ontology reaches strata's API, and no conveyor table carries its content; the service user has no elevated right and the database has no link to another | `crates/actions/tests/sop_ingestion.rs::an_ontology_reaches_strata_by_its_api_and_never_a_conveyor_table` |

A supporting guard, `python3 -I scripts/ci/tests/test_t16_requirements.py -k CON07`, searches the
action code, the migrations and the configuration for a second database. It only matches text, so it
is not evidence for the requirement.

## Not covered here

The deployed database grants are provisioned outside this repository
(`gitops-production/scripts/host-configs/worker4/postgres/provision-service-db.sh`). These tests
prove the application and its schema, not the production server's `CONNECT` grants.
