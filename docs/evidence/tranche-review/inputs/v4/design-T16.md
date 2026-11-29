# Architecture Design — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)

## Context and boundary

In scope: SOP intake; RDF/OWL/Turtle as a strata knowledge pack bound by knowledge_pack_ref; BPMN, Visio and draw.io into PDDL procedure drafts; capability, agent and job design from an SOP; the source-review and human publication gates; re-ingest versioning; bound PDDL execution; and the governance records named in the assignment. Out of scope: any runtime RDF store, graph store or reasoner (decision D53, owner 2026-11-19), T17's tenant-wide generalisation, T19's meetings records, the /procedures destination work of issue #448, and new ingestion scope.

## Aggregates, tables and actions

The Data Entity/Data Component Catalog names the stores: the pack's data catalogue. The actions and read projections are the ones the Requirements Catalog scores (R1, R2, R3, R4, R5, R6), and every write is an action rather than a bespoke route.

## Decisions

- D1 Ingested, typed procedure drafts
- D2 Human publication gate
- D3 Versioned re-ingest
- D4 Reviewed sources only

T16 complies by realising decision D53: RDF/OWL/Turtle becomes a strata knowledge-pack import bound to the procedure by knowledge_pack_ref, with no runtime RDF store, graph store or reasoner; SOP, BPMN, Visio and draw.io sources enter through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact is a draft behind a human publication gate (owner 2026-11-11, amended 2026-11-19). HTTP routes stay unversioned (/api/actions/procedures.*), PostgreSQL 18 is the one store, and the stable Rust action registry carries the capability.

## Acceptance

A real SOP, an OWL file and a BPMN diagram are each ingested end to end; the procedure draft is published behind a human gate; a re-ingest creates the next draft version while the published row keeps its source and pack; a job bound to the procedure runs the PDDL steps; an unreviewed source never binds. The instrument is `acceptance/programme/T16.toml`; the expected state is `closed`.

## Architecture artefacts

Stakeholder map — T16 procedure ingestion (retrospective, 2026-11-23); Driver, goal and objective catalogue — T16 procedure ingestion (retrospective, 2026-11-23); Requirements catalogue — T16 procedure ingestion (retrospective, 2026-11-23); Solution concept — T16 procedure ingestion (retrospective, 2026-11-23); Business capability map — T16 procedure ingestion (retrospective, 2026-11-23); Data entity catalogue — T16 procedure ingestion (retrospective, 2026-11-23); Technology standards — T16 procedure ingestion (retrospective, 2026-11-23)
