---
document: T16/architecture-design
version: 1
status: draft
project: T16
category: architecture-design
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
phase: G
plateau: HLD
---

# T16 — Architecture design

This is the ingestion half of `AS-28` (`docs/plans/architecture/services/AS-28-procedures-and-authoring.md`).
It records the design as built. `T16ARCH.1` (`crates/actions/tests/sop_ingestion.rs`) compares the
action table with the running registry and triggers every refusal in the second table.
`scripts/ci/tests/test_t16_requirements.py` also matches both tables against the source text, as a
guard against a refusal this page does not mention.

## Decisions

**D-T16-1 — One service, one database, one user (CON-07).** Ontologies belong to strata. The
conveyor sends the document to strata's API with the tenant's credential and stores the returned
reference, `knowledge_pack_ref`. The uploaded file stays in the conveyor's object store; no
database table carries its content. It runs no RDF store, parser or reasoner (owner decision
2026-11-19, #413).

**D-T16-2 — Knowledge and action are separate (D53).** Strata holds what the organisation knows.
Published procedures with PDDL steps hold what it does. No triple becomes an executable step.

**D-T16-3 — Everything ingested is a draft.** The source asset, the procedure, the process and the
capability, agent and job drafts are all unpublished. A source must be reviewed before anything
derived from it can bind, and the publication gate is a human decision.

**D-T16-4 — The source is recorded before a model reads it.** A prose SOP is converted by a run of
the published `procedure.author` process. If the converter fails, the source and a retryable job
remain. Diagrams are converted in the action itself, without a model.

**D-T16-5 — Refuse before sending (RQ-07).** An action makes every refusal it can know before it
sends a document to strata: missing endpoints and credentials, and its own state (source key,
board, lane, authoring process, open draft). Rows already written roll back with the refusal.

**D-T16-6 — Re-ingestion never edits a published row.** It creates the next draft version; the
published version keeps its source and pack.

## Actions

| Action | Input | Result |
|---|---|---|
| `procedures.ingest_sop` | prose SOP: PDF, text or URL | source asset and a queued conversion run |
| `procedures.ingest_batch` | several SOPs | one outcome per item; a refused item leaves nothing |
| `procedures.convert_source` | the run's job | procedure, process, capability, agent and job drafts |
| `procedures.ingest_process` | BPMN, draw.io or Visio | procedure draft; a process draft when a step is executable |
| `procedures.ingest_rdf` | RDF, OWL or Turtle | source asset and a strata knowledge pack |
| `procedures.validate` | a process draft | its problems: PDDL, unjudged steps, missing tools |
| `procedures.review_source` | a source asset and a gate | the reviewed source |

## Refusals

| Code | Status | Meaning |
|---|---|---|
| `source.strata_unavailable` | 503 | no usable strata endpoint |
| `source.strata_not_configured` | 422 | the tenant has no credential for the endpoint it chose |
| `source.strata_failed` | 502 | strata did not accept the document |
| `source.storage_unavailable` | 503 | no object store |
| `source.conflict` | 409 | the source key exists, or the source moved during conversion |
| `source.missing` | 422 | the source asset no longer exists |
| `source.not_sop` | 422 | the asset is not an SOP source |
| `source.review_gate_refused` | 403 | the gate does not admit this reviewer |
| `source.self_review_forbidden` | 403 | the author may not review their own source |
| `converter.invalid` | 422 | the document cannot be converted |

The converter's own readiness refusal is the platform code `503 unconfigured`.

## Contract and scope baseline

Read from the live record on 2026-12-30:

| Fact | Value |
|---|---|
| Delivery contract | `01a27fd3-003b-7c66-a707-6c896cc1abf8`, live, approved 2026-12-16 by someone other than the requester |
| Phase-G review of that contract | `01a27fd3-7b99-7932-9724-6093c5147f59`, level consistent |
| Scope baseline | `01a22212-4c27-7b38-bb6b-b49f6312ad9d`, approved, taken 2026-11-28 |

**The scope baseline is out of date.** It holds the six original deliverables. The four work
packages #4083–#4086 and one deliverable were added on 2026-12-29 and are not in it. A new scope
baseline has to be taken and approved on the live record; this page cannot do that.

The contract text names PostgreSQL 18 as the store. The estate runs PostgreSQL 19 since 2026-12-01.
