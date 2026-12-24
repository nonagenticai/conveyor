---
document_id: "01a275ac-e724-7094-b023-0caec92a433e"
version: 1
title: "Delivery Contract — SOP, RDF/OWL and process-document ingestion"
project: "T16"
unit: "artefact:T16:delivery-contract:652999a1d7196672"
category: "delivery-contract"
published_at: "2026-12-14T17:53:32.022123+00:00"
---

# Delivery Contract — SOP, RDF/OWL and process-document ingestion

## Commitments

This document is the governed delivery contract `artefact:T16:delivery-contract:652999a1d7196672` in category `delivery-contract`, recorded under unit `artefact:T16:delivery-contract:652999a1d7196672`. Its contract of record is `01a22400-a233-7256-8fbc-b80fe3eca76c`, titled “Delivery contract — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-24)”, at version 2 with status `live` and phase code `f`, held for project `01a1d039-0d38-76fb-9394-b75934d16fcd`. The record attributes the request to `01a1e607-17d9-77d3-98d3-a43a87c4633d` and the approval to `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-28T21:12:34.209178+00:00`, with creation at `2026-11-28T21:12:31.024899+00:00` and last update at `2026-11-28T21:12:34.209178+00:00`.

| Record field | Value |
|---|---|
| Category | `delivery-contract` |
| Natural key | `artefact:T16:delivery-contract:652999a1d7196672` |
| Unit | `artefact:T16:delivery-contract:652999a1d7196672` |
| Contract id | `01a22400-a233-7256-8fbc-b80fe3eca76c` |
| Contract title | Delivery contract — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-24) |
| Status | `live` |
| Version | 2 |
| Phase code | `f` |
| Project id | `01a1d039-0d38-76fb-9394-b75934d16fcd` |
| Requested by | `01a1e607-17d9-77d3-98d3-a43a87c4633d` |
| Approved by | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` |
| Approved at | `2026-11-28T21:12:34.209178+00:00` |
| Created at | `2026-11-28T21:12:31.024899+00:00` |
| Updated at | `2026-11-28T21:12:34.209178+00:00` |

**Commitments.** T16 commits to the procedure-ingestion slice: a real SOP, an RDF/OWL/Turtle knowledge pack and a BPMN diagram ingested end to end through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact published only as a draft behind a human decision; a re-ingest creating the next draft version while the published row retains source and pack; and a bound job running the PDDL steps, with no runtime RDF store, graph store or reasoner.

**Retrospective basis.** This contract is authored on 2026-11-24 by the retrospective rework under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. At the snapshot the SoAW and delivery contract were both missing from the project's contract set; this pack supplies them retrospectively and does not attest that they existed when the work was delivered. The tranche-4 refinement cadence 01a202a2-2705-7392-a2d1-03ca2b3a174e records T16's WSJF inputs 10/8/7/8 and the re-estimate of 14 open packages (0 P0, 1 P1, 13 P2).

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22400-a233-7256-8fbc-b80fe3eca76c",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: T16 commits to the procedure-ingestion slice: a real SOP, an RDF/OWL/Turtle knowledge pack and a BPMN diagram ingested end to end through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact published only as a draft behind a human decision; a re-ingest creating the next draft version while the published row retains source and pack; and a bound job running the PDDL steps, with no runtime RDF store, graph store or reasoner.",
      "value": "T16 commits to the procedure-ingestion slice: a real SOP, an RDF/OWL/Turtle knowledge pack and a BPMN diagram ingested end to end through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact published only as a draft behind a human decision; a re-ingest creating the next draft version while the published row retains source and pack; and a bound job running the PDDL steps, with no runtime RDF store, graph store or reasoner."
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
      "approval_id": "01a22400-a80e-7032-a697-e7fef0dcf4e0",
      "approved_at": "2026-11-28T21:12:34.209178+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance": "Acceptance is the T16 gate in acceptance/programme/T16.toml: a real SOP, an OWL file and a BPMN diagram ingested end to end; the draft published only behind a human decision; a re-ingest creating the next draft version while the published row retains source and pack; a bound job running the PDDL steps; an unreviewed source never binding. The retrospective records the claimed built state and the manifest checks; it does not substitute for a live re-run of the gate.",
        "approval": "The record's charter gate 01a22212-3b9c-75a6-900b-8abcac2d1b27 and scope baseline gate 01a22212-4c2d-7679-be39-79b23ce064f9 are approved on the live record. The live record carries no closure approval for the earlier 2026-11-21 close; this retrospective records its own Phase-G review and closure gate under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and the re-close must still pass the manifest and a distinct approver.",
        "commitments": "T16 commits to the procedure-ingestion slice: a real SOP, an RDF/OWL/Turtle knowledge pack and a BPMN diagram ingested end to end through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact published only as a draft behind a human decision; a re-ingest creating the next draft version while the published row retains source and pack; and a bound job running the PDDL steps, with no runtime RDF store, graph store or reasoner.",
        "compliance": "T16 complies by realising decision D53: RDF/OWL/Turtle becomes a strata knowledge-pack import bound to the procedure by knowledge_pack_ref, with no runtime RDF store, graph store or reasoner; SOP, BPMN, Visio and draw.io sources enter through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact is a draft behind a human publication gate (owner 2026-11-11, amended 2026-11-19). HTTP routes stay unversioned (/api/actions/procedures.*), PostgreSQL 18 is the one store, and the stable Rust action registry carries the capability.",
        "manifest": "acceptance/programme/T16.toml \u2014 P0 checks T16-project, T16-baseline, T16-charter, T16-closure-outputs, T16-contract, T16-review, T16-closure-gate, T16-waivers, T16-pi-cadence, T16-pi-plan, T16-pi-objectives, T16-wsjf, T16-demo-credits, T16-product and T16-rework; P1 checks T16-lessons and T16-artefact-standard.",
        "retrospective": "This contract is authored on 2026-11-24 by the retrospective rework under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. At the snapshot the SoAW and delivery contract were both missing from the project's contract set; this pack supplies them retrospectively and does not attest that they existed when the work was delivered. The tranche-4 refinement cadence 01a202a2-2705-7392-a2d1-03ca2b3a174e records T16's WSJF inputs 10/8/7/8 and the re-estimate of 14 open packages (0 P0, 1 P1, 13 P2)."
      },
      "created_at": "2026-11-28T21:12:31.024899+00:00",
      "id": "01a22400-a233-7256-8fbc-b80fe3eca76c",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d38-76fb-9394-b75934d16fcd",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-24)",
      "updated_at": "2026-11-28T21:12:34.209178+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

Compliance is recorded for contract `01a22400-a233-7256-8fbc-b80fe3eca76c` (version 2, status `live`, phase code `f`). The contract's compliance field and its supporting acceptance, manifest and instrument statements are set out below exactly as the live record holds them for the project `01a1d039-0d38-76fb-9394-b75934d16fcd`.

**Compliance.** T16 complies by realising decision D53: RDF/OWL/Turtle becomes a strata knowledge-pack import bound to the procedure by knowledge_pack_ref, with no runtime RDF store, graph store or reasoner; SOP, BPMN, Visio and draw.io sources enter through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact is a draft behind a human publication gate (owner 2026-11-11, amended 2026-11-19). HTTP routes stay unversioned (/api/actions/procedures.*), PostgreSQL 18 is the one store, and the stable Rust action registry carries the capability.

**Acceptance.** Acceptance is the T16 gate in acceptance/programme/T16.toml: a real SOP, an OWL file and a BPMN diagram ingested end to end; the draft published only behind a human decision; a re-ingest creating the next draft version while the published row retains source and pack; a bound job running the PDDL steps; an unreviewed source never binding. The retrospective records the claimed built state and the manifest checks; it does not substitute for a live re-run of the gate.

**Manifest.** acceptance/programme/T16.toml — P0 checks T16-project, T16-baseline, T16-charter, T16-closure-outputs, T16-contract, T16-review, T16-closure-gate, T16-waivers, T16-pi-cadence, T16-pi-plan, T16-pi-objectives, T16-wsjf, T16-demo-credits, T16-product and T16-rework; P1 checks T16-lessons and T16-artefact-standard.

The contract carries the category `delivery-contract` with natural key `artefact:T16:delivery-contract:652999a1d7196672`; the compliance evidence above is the clause-by-clause record named by the contract, and any limitation stated inside it is reproduced verbatim rather than upgraded.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22400-a233-7256-8fbc-b80fe3eca76c",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: T16 complies by realising decision D53: RDF/OWL/Turtle becomes a strata knowledge-pack import bound to the procedure by knowledge_pack_ref, with no runtime RDF store, graph store or reasoner; SOP, BPMN, Visio and draw.io sources enter through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact is a draft behind a human publication gate (owner 2026-11-11, amended 2026-11-19). HTTP routes stay unversioned (/api/actions/procedures.*), PostgreSQL 18 is the one store, and the stable Rust action registry carries the capability.",
      "value": "T16 complies by realising decision D53: RDF/OWL/Turtle becomes a strata knowledge-pack import bound to the procedure by knowledge_pack_ref, with no runtime RDF store, graph store or reasoner; SOP, BPMN, Visio and draw.io sources enter through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact is a draft behind a human publication gate (owner 2026-11-11, amended 2026-11-19). HTTP routes stay unversioned (/api/actions/procedures.*), PostgreSQL 18 is the one store, and the stable Rust action registry carries the capability."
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
      "approval_id": "01a22400-a80e-7032-a697-e7fef0dcf4e0",
      "approved_at": "2026-11-28T21:12:34.209178+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance": "Acceptance is the T16 gate in acceptance/programme/T16.toml: a real SOP, an OWL file and a BPMN diagram ingested end to end; the draft published only behind a human decision; a re-ingest creating the next draft version while the published row retains source and pack; a bound job running the PDDL steps; an unreviewed source never binding. The retrospective records the claimed built state and the manifest checks; it does not substitute for a live re-run of the gate.",
        "approval": "The record's charter gate 01a22212-3b9c-75a6-900b-8abcac2d1b27 and scope baseline gate 01a22212-4c2d-7679-be39-79b23ce064f9 are approved on the live record. The live record carries no closure approval for the earlier 2026-11-21 close; this retrospective records its own Phase-G review and closure gate under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and the re-close must still pass the manifest and a distinct approver.",
        "commitments": "T16 commits to the procedure-ingestion slice: a real SOP, an RDF/OWL/Turtle knowledge pack and a BPMN diagram ingested end to end through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact published only as a draft behind a human decision; a re-ingest creating the next draft version while the published row retains source and pack; and a bound job running the PDDL steps, with no runtime RDF store, graph store or reasoner.",
        "compliance": "T16 complies by realising decision D53: RDF/OWL/Turtle becomes a strata knowledge-pack import bound to the procedure by knowledge_pack_ref, with no runtime RDF store, graph store or reasoner; SOP, BPMN, Visio and draw.io sources enter through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact is a draft behind a human publication gate (owner 2026-11-11, amended 2026-11-19). HTTP routes stay unversioned (/api/actions/procedures.*), PostgreSQL 18 is the one store, and the stable Rust action registry carries the capability.",
        "manifest": "acceptance/programme/T16.toml \u2014 P0 checks T16-project, T16-baseline, T16-charter, T16-closure-outputs, T16-contract, T16-review, T16-closure-gate, T16-waivers, T16-pi-cadence, T16-pi-plan, T16-pi-objectives, T16-wsjf, T16-demo-credits, T16-product and T16-rework; P1 checks T16-lessons and T16-artefact-standard.",
        "retrospective": "This contract is authored on 2026-11-24 by the retrospective rework under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. At the snapshot the SoAW and delivery contract were both missing from the project's contract set; this pack supplies them retrospectively and does not attest that they existed when the work was delivered. The tranche-4 refinement cadence 01a202a2-2705-7392-a2d1-03ca2b3a174e records T16's WSJF inputs 10/8/7/8 and the re-estimate of 14 open packages (0 P0, 1 P1, 13 P2)."
      },
      "created_at": "2026-11-28T21:12:31.024899+00:00",
      "id": "01a22400-a233-7256-8fbc-b80fe3eca76c",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d38-76fb-9394-b75934d16fcd",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-24)",
      "updated_at": "2026-11-28T21:12:34.209178+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval of contract `01a22400-a233-7256-8fbc-b80fe3eca76c` is recorded in the contract's approval field and in its linked `contract_approval` row. The contract row shows `requested_by` `01a1e607-17d9-77d3-98d3-a43a87c4633d`, `approved_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, `approved_at` `2026-11-28T21:12:34.209178+00:00`, `status` `live` and `version` 2.

**Approval.** The record's charter gate 01a22212-3b9c-75a6-900b-8abcac2d1b27 and scope baseline gate 01a22212-4c2d-7679-be39-79b23ce064f9 are approved on the live record. The live record carries no closure approval for the earlier 2026-11-21 close; this retrospective records its own Phase-G review and closure gate under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and the re-close must still pass the manifest and a distinct approver.

The contract body has no `delegation_ref` field; the standing delegation is named directly in the approval text above.

The `contract_approval` record linked to this contract is `01a22400-a80e-7032-a697-e7fef0dcf4e0` — “approval 01a22400-a80e-7032-a697-e7fef0dcf4e0 — approved” — of kind `contract_approval` with status `approved`. It was requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-28T21:12:34.209178+00:00`.

The live contract row `01a22400-a233-7256-8fbc-b80fe3eca76c` retains status `live` at version 2 under phase code `f` for project `01a1d039-0d38-76fb-9394-b75934d16fcd`; the approval record above is reproduced from the governance record without alteration.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-28T21:12:34.209178+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22400-a80e-7032-a697-e7fef0dcf4e0",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a22400-a80e-7032-a697-e7fef0dcf4e0 \u2014 approved"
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
      "approval_id": "01a22400-a80e-7032-a697-e7fef0dcf4e0",
      "approved_at": "2026-11-28T21:12:34.209178+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance": "Acceptance is the T16 gate in acceptance/programme/T16.toml: a real SOP, an OWL file and a BPMN diagram ingested end to end; the draft published only behind a human decision; a re-ingest creating the next draft version while the published row retains source and pack; a bound job running the PDDL steps; an unreviewed source never binding. The retrospective records the claimed built state and the manifest checks; it does not substitute for a live re-run of the gate.",
        "approval": "The record's charter gate 01a22212-3b9c-75a6-900b-8abcac2d1b27 and scope baseline gate 01a22212-4c2d-7679-be39-79b23ce064f9 are approved on the live record. The live record carries no closure approval for the earlier 2026-11-21 close; this retrospective records its own Phase-G review and closure gate under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and the re-close must still pass the manifest and a distinct approver.",
        "commitments": "T16 commits to the procedure-ingestion slice: a real SOP, an RDF/OWL/Turtle knowledge pack and a BPMN diagram ingested end to end through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact published only as a draft behind a human decision; a re-ingest creating the next draft version while the published row retains source and pack; and a bound job running the PDDL steps, with no runtime RDF store, graph store or reasoner.",
        "compliance": "T16 complies by realising decision D53: RDF/OWL/Turtle becomes a strata knowledge-pack import bound to the procedure by knowledge_pack_ref, with no runtime RDF store, graph store or reasoner; SOP, BPMN, Visio and draw.io sources enter through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact is a draft behind a human publication gate (owner 2026-11-11, amended 2026-11-19). HTTP routes stay unversioned (/api/actions/procedures.*), PostgreSQL 18 is the one store, and the stable Rust action registry carries the capability.",
        "manifest": "acceptance/programme/T16.toml \u2014 P0 checks T16-project, T16-baseline, T16-charter, T16-closure-outputs, T16-contract, T16-review, T16-closure-gate, T16-waivers, T16-pi-cadence, T16-pi-plan, T16-pi-objectives, T16-wsjf, T16-demo-credits, T16-product and T16-rework; P1 checks T16-lessons and T16-artefact-standard.",
        "retrospective": "This contract is authored on 2026-11-24 by the retrospective rework under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. At the snapshot the SoAW and delivery contract were both missing from the project's contract set; this pack supplies them retrospectively and does not attest that they existed when the work was delivered. The tranche-4 refinement cadence 01a202a2-2705-7392-a2d1-03ca2b3a174e records T16's WSJF inputs 10/8/7/8 and the re-estimate of 14 open packages (0 P0, 1 P1, 13 P2)."
      },
      "created_at": "2026-11-28T21:12:31.024899+00:00",
      "id": "01a22400-a233-7256-8fbc-b80fe3eca76c",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d38-76fb-9394-b75934d16fcd",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-24)",
      "updated_at": "2026-11-28T21:12:34.209178+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
