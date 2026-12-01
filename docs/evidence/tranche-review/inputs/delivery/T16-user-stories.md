# User stories — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)

## Personas

The slice's Stakeholder Map names: Architecture Board — Contract and Phase-G conformance (engagement: approve); Delivery teams — A stable ingestion and PDDL surface (engagement: consult); Operations / procedure owners — Their SOPs become runnable procedures (engagement: consult); Procedure publishers — They decide what is published (engagement: decide); Programme owner — Outcome: governed procedure knowledge (engagement: decide). The live row is `closed` at version 10; the instrument each story is proved through is `acceptance/programme/T16.toml`.

## Stories

- As the Architecture Board, I want ingested, typed procedure drafts, removing the driver: procedure knowledge is free text.
- As the Delivery teams, I want human publication gate, removing the driver: a drafting job could publish its own output.
- As the Operations / procedure owners, I want versioned re-ingest, removing the driver: re-ingest forked the published row.
- As the Procedure publishers, I want reviewed sources only, removing the driver: an unreviewed source could bind a job.

## Scenarios

S1 R1 SOP intake — acceptance: A PDF SOP becomes a PDDL procedure draft with capability and job drafts.
S2 R2 RDF/OWL intake — acceptance: An OWL/Turtle file becomes a knowledge pack bound by knowledge_pack_ref.
S3 R3 Process-document intake — acceptance: BPMN, Visio and draw.io become PDDL procedure drafts.
S4 R4 Publication gate — acceptance: Publication needs a human approval; the drafting job cannot publish.
S5 R5 Versioning — acceptance: A re-ingest creates a new draft version; the published row keeps its source and pack.
S6 R6 Bound execution — acceptance: A bound job runs the PDDL steps; an unreviewed source cannot bind.
 The plan of record is `docs/SPEC_V2.md#12`; the gate sentence is: a real SOP, an OWL file and a BPMN diagram are each ingested end to end; the procedure draft is published behind a human gate; a re-ingest creates the next draft version while the published row keeps its source and pack; a job bound to the procedure runs the PDDL steps; an unreviewed source never binds

## Verify

`python3 scripts/verify-project.py --project T16 --snapshot <snap>/data` runs the 17 gate checks; `docs/evidence/rework/T16.json` is the receipt it writes. The pack's facts are checked offline by `scripts/rework-content-check.py --project T16`; the live record is the snapshot the receipt cites.
