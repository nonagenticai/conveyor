# Delivery Contract — SOP, RDF/OWL and process-document ingestion

## Commitments

The record the section derives from, or an explicit absence.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a223da-0fca-73e5-96a8-faeaff650564",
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
      "approval_id": "01a223da-1063-761e-a141-70f1cb7d2812",
      "approved_at": "2026-11-28T20:30:23.50217+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance": "Acceptance is the T16 gate in acceptance/programme/T16.toml: a real SOP, an OWL file and a BPMN diagram ingested end to end; the draft published only behind a human decision; a re-ingest creating the next draft version while the published row retains source and pack; a bound job running the PDDL steps; an unreviewed source never binding. The retrospective records the claimed built state and the manifest checks; it does not substitute for a live re-run of the gate.",
        "approval": "The record is approved through the charter and closure gates; at the snapshot the charter approval, baseline approval and closure approval are approved, and the close action is recorded. This retrospective review is the Phase-G decision; no closure is made by this pack, and a future close must still pass the manifest and a distinct approver.",
        "commitments": "T16 commits to the procedure-ingestion slice: a real SOP, an RDF/OWL/Turtle knowledge pack and a BPMN diagram ingested end to end through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact published only as a draft behind a human decision; a re-ingest creating the next draft version while the published row retains source and pack; and a bound job running the PDDL steps, with no runtime RDF store, graph store or reasoner.",
        "compliance": "T16 complies by realising decision D53: RDF/OWL/Turtle becomes a strata knowledge-pack import bound to the procedure by knowledge_pack_ref, with no runtime RDF store, graph store or reasoner; SOP, BPMN, Visio and draw.io sources enter through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact is a draft behind a human publication gate (owner 2026-11-11, amended 2026-11-19). HTTP routes stay unversioned (/api/actions/procedures.*), PostgreSQL 18 is the one store, and the stable Rust action registry carries the capability.",
        "manifest": "acceptance/programme/T16.toml \u2014 P0 checks T16-project, T16-baseline, T16-charter, T16-closure-outputs, T16-contract, T16-review, T16-closure-gate, T16-waivers, T16-pi-cadence, T16-pi-plan, T16-pi-objectives, T16-wsjf, T16-demo-credits, T16-product and T16-rework; P1 checks T16-lessons and T16-artefact-standard.",
        "retrospective": "This contract is authored on 2026-11-24 by the retrospective rework under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. At the snapshot the SoAW and delivery contract were both missing from the project's contract set; this pack supplies them retrospectively and does not attest that they existed when the work was delivered. The tranche-4 refinement cadence 01a202a2-2705-7392-a2d1-03ca2b3a174e records T16's WSJF inputs 10/8/7/8 and the re-estimate of 14 open packages (0 P0, 1 P1, 13 P2)."
      },
      "created_at": "2026-11-28T20:30:23.175771+00:00",
      "id": "01a223da-0fca-73e5-96a8-faeaff650564",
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
      "updated_at": "2026-11-28T20:30:23.50217+00:00",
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
      "contract_id": "01a223da-0fca-73e5-96a8-faeaff650564",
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
      "approval_id": "01a223da-1063-761e-a141-70f1cb7d2812",
      "approved_at": "2026-11-28T20:30:23.50217+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance": "Acceptance is the T16 gate in acceptance/programme/T16.toml: a real SOP, an OWL file and a BPMN diagram ingested end to end; the draft published only behind a human decision; a re-ingest creating the next draft version while the published row retains source and pack; a bound job running the PDDL steps; an unreviewed source never binding. The retrospective records the claimed built state and the manifest checks; it does not substitute for a live re-run of the gate.",
        "approval": "The record is approved through the charter and closure gates; at the snapshot the charter approval, baseline approval and closure approval are approved, and the close action is recorded. This retrospective review is the Phase-G decision; no closure is made by this pack, and a future close must still pass the manifest and a distinct approver.",
        "commitments": "T16 commits to the procedure-ingestion slice: a real SOP, an RDF/OWL/Turtle knowledge pack and a BPMN diagram ingested end to end through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact published only as a draft behind a human decision; a re-ingest creating the next draft version while the published row retains source and pack; and a bound job running the PDDL steps, with no runtime RDF store, graph store or reasoner.",
        "compliance": "T16 complies by realising decision D53: RDF/OWL/Turtle becomes a strata knowledge-pack import bound to the procedure by knowledge_pack_ref, with no runtime RDF store, graph store or reasoner; SOP, BPMN, Visio and draw.io sources enter through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact is a draft behind a human publication gate (owner 2026-11-11, amended 2026-11-19). HTTP routes stay unversioned (/api/actions/procedures.*), PostgreSQL 18 is the one store, and the stable Rust action registry carries the capability.",
        "manifest": "acceptance/programme/T16.toml \u2014 P0 checks T16-project, T16-baseline, T16-charter, T16-closure-outputs, T16-contract, T16-review, T16-closure-gate, T16-waivers, T16-pi-cadence, T16-pi-plan, T16-pi-objectives, T16-wsjf, T16-demo-credits, T16-product and T16-rework; P1 checks T16-lessons and T16-artefact-standard.",
        "retrospective": "This contract is authored on 2026-11-24 by the retrospective rework under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. At the snapshot the SoAW and delivery contract were both missing from the project's contract set; this pack supplies them retrospectively and does not attest that they existed when the work was delivered. The tranche-4 refinement cadence 01a202a2-2705-7392-a2d1-03ca2b3a174e records T16's WSJF inputs 10/8/7/8 and the re-estimate of 14 open packages (0 P0, 1 P1, 13 P2)."
      },
      "created_at": "2026-11-28T20:30:23.175771+00:00",
      "id": "01a223da-0fca-73e5-96a8-faeaff650564",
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
      "updated_at": "2026-11-28T20:30:23.50217+00:00",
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
      "approved_at": "2026-11-28T20:30:23.50217+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a223da-1063-761e-a141-70f1cb7d2812",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a223da-1063-761e-a141-70f1cb7d2812 \u2014 approved"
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
      "approval_id": "01a223da-1063-761e-a141-70f1cb7d2812",
      "approved_at": "2026-11-28T20:30:23.50217+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance": "Acceptance is the T16 gate in acceptance/programme/T16.toml: a real SOP, an OWL file and a BPMN diagram ingested end to end; the draft published only behind a human decision; a re-ingest creating the next draft version while the published row retains source and pack; a bound job running the PDDL steps; an unreviewed source never binding. The retrospective records the claimed built state and the manifest checks; it does not substitute for a live re-run of the gate.",
        "approval": "The record is approved through the charter and closure gates; at the snapshot the charter approval, baseline approval and closure approval are approved, and the close action is recorded. This retrospective review is the Phase-G decision; no closure is made by this pack, and a future close must still pass the manifest and a distinct approver.",
        "commitments": "T16 commits to the procedure-ingestion slice: a real SOP, an RDF/OWL/Turtle knowledge pack and a BPMN diagram ingested end to end through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact published only as a draft behind a human decision; a re-ingest creating the next draft version while the published row retains source and pack; and a bound job running the PDDL steps, with no runtime RDF store, graph store or reasoner.",
        "compliance": "T16 complies by realising decision D53: RDF/OWL/Turtle becomes a strata knowledge-pack import bound to the procedure by knowledge_pack_ref, with no runtime RDF store, graph store or reasoner; SOP, BPMN, Visio and draw.io sources enter through procedures.ingest_sop, procedures.ingest_rdf and procedures.ingest_process; every derived artefact is a draft behind a human publication gate (owner 2026-11-11, amended 2026-11-19). HTTP routes stay unversioned (/api/actions/procedures.*), PostgreSQL 18 is the one store, and the stable Rust action registry carries the capability.",
        "manifest": "acceptance/programme/T16.toml \u2014 P0 checks T16-project, T16-baseline, T16-charter, T16-closure-outputs, T16-contract, T16-review, T16-closure-gate, T16-waivers, T16-pi-cadence, T16-pi-plan, T16-pi-objectives, T16-wsjf, T16-demo-credits, T16-product and T16-rework; P1 checks T16-lessons and T16-artefact-standard.",
        "retrospective": "This contract is authored on 2026-11-24 by the retrospective rework under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. At the snapshot the SoAW and delivery contract were both missing from the project's contract set; this pack supplies them retrospectively and does not attest that they existed when the work was delivered. The tranche-4 refinement cadence 01a202a2-2705-7392-a2d1-03ca2b3a174e records T16's WSJF inputs 10/8/7/8 and the re-estimate of 14 open packages (0 P0, 1 P1, 13 P2)."
      },
      "created_at": "2026-11-28T20:30:23.175771+00:00",
      "id": "01a223da-0fca-73e5-96a8-faeaff650564",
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
      "updated_at": "2026-11-28T20:30:23.50217+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
