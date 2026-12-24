---
document_id: "01a275b4-5373-75a6-b0a4-e179e0a88f50"
version: 1
title: "Statement Of Intent — SOP, RDF/OWL and process-document ingestion"
project: "T16"
unit: "artefact:T16:statement-of-intent:195e60ce6586c1d9"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:34.904727+00:00"
---

# Statement Of Intent — SOP, RDF/OWL and process-document ingestion

## Intended use

The statement of intent records the intended use of the work as follows: T16 builds SOP, RDF/OWL and process-document ingestion: SOP intake as a governed asset, RDF/OWL/Turtle imported as a strata knowledge pack, BPMN/Visio/draw.io converted into PDDL procedure drafts, and capability/agent/job design from an SOP, all behind source review and human publication gates with re-ingest versioning. The statement is recorded in `architecture.json#/contracts` as contract `01a23f95-df94-7641-941a-aa778a552fe8` (titled "Statement of Intent — T16", kind `statement_of_intent`, phase code `a`, status `live`, version 2) for project `01a1d039-0d38-76fb-9394-b75934d16fcd`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:45:20.39157+00:00`.

## Ownership

The statement records ownership as follows: T16 is the owning V2 delivery project; every SOP-derived artefact is a draft behind a review gate (default human), no SOP can grant a tool or widen an effect ceiling, and the conveyor runs no RDF store, graph store or reasoner. The contract record for this statement has `approval_id` `null`, `enacting_actions` `[]`, `links` `{}`, and `meta` `{}`. It was created at `2026-12-04T05:45:16.068501+00:00` and updated at `2026-12-04T05:45:20.39157+00:00`, with `superseded_by_id` `null`, `supersedes_id` `null` and `terminal_reason` `null`. The gate recorded for this statement in its metadata is `01a26900-f127-73ba-8d45-ad6f75a6c9b0`. The live record fields are reproduced verbatim below:

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:45:20.39157+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "T16 builds SOP, RDF/OWL and process-document ingestion: SOP intake as a governed asset, RDF/OWL/Turtle imported as a strata knowledge pack, BPMN/Visio/draw.io converted into PDDL procedure drafts, and capability/agent/job design from an SOP, all behind source review and human publication gates with re-ingest versioning.",
        "Measures of effectiveness": "`docs/SPEC_V2.md` \u00a712 T16 gate: a real SOP, an OWL file and a BPMN diagram are each ingested end to end; the procedure draft is published behind a human gate; a re-ingest creates the next draft version while the published row keeps its source and pack; a job bound to the procedure runs the PDDL steps; an unreviewed source never binds.",
        "Ownership": "T16 is the owning V2 delivery project; every SOP-derived artefact is a draft behind a review gate (default human), no SOP can grant a tool or widen an effect ceiling, and the conveyor runs no RDF store, graph store or reasoner."
      },
      "created_at": "2026-12-04T05:45:16.068501+00:00",
      "enacting_actions": [],
      "id": "01a23f95-df94-7641-941a-aa778a552fe8",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d38-76fb-9394-b75934d16fcd",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 T16",
      "updated_at": "2026-12-04T05:45:20.39157+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

The statement's measures of effectiveness are: `docs/SPEC_V2.md` §12 T16 gate: a real SOP, an OWL file and a BPMN diagram are each ingested end to end; the procedure draft is published behind a human gate; a re-ingest creates the next draft version while the published row keeps its source and pack; a job bound to the procedure runs the PDDL steps; an unreviewed source never binds. The statement is the Phase `a` contract `01a23f95-df94-7641-941a-aa778a552fe8` for project `01a1d039-0d38-76fb-9394-b75934d16fcd`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:45:20.39157+00:00`; it is `live` at version 2 and its source is `architecture.json#/contracts`.
