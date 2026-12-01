# Statement of Architecture Work — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)

## Assignment

Under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, the retrospective completes T16's governance record against acceptance/programme/T16.toml for the procedure-ingestion slice of SPEC_V2 §12. The assignment is record completion, not rework of the built capability: author the charter, the Phase A–D artefact set, this Statement of Architecture Work, the delivery contract, the Phase-G review and the published project brief and evidence, and leave the project active for a separate close decision.

## Scope

In scope: SOP intake; RDF/OWL/Turtle as a strata knowledge pack bound by knowledge_pack_ref; BPMN, Visio and draw.io into PDDL procedure drafts; capability, agent and job design from an SOP; the source-review and human publication gates; re-ingest versioning; bound PDDL execution; and the governance records named in the assignment. Out of scope: any runtime RDF store, graph store or reasoner (decision D53, owner 2026-11-19), T17's tenant-wide generalisation, T19's meetings records, the /procedures destination work of issue #448, and new ingestion scope.

## Responsibilities

The programme architect authors the record under the delegation; the Architecture Board reviews contract and Phase-G conformance; procedure owners and publishers own the sources and the publication decision; delivery teams consume the ingestion and PDDL surface; tenants own their rows and sources; the programme owner owns the outcome and any close decision. scripts/rework-project.py performs the live writes, and scripts/rework-content-check.py refuses this pack before any write if it is structurally wrong or cites an identifier absent from the snapshot.

## Acceptance criteria

The pack passes `python3 scripts/rework-content-check.py --project T16 --content docs/evidence/rework/tranche-4/rework-content-T16.json --snapshot /tmp/conv526-w1-snap/data --wsjf 10,8,7,8 --closes false` with exit 0; every cited identifier exists in the snapshot; the seven artefacts carry the existing titles, phase, plateau and kind in the required order; each artefact body carries Metadata, Entries, Links and Document as authored prose; the project brief and evidence carry their template sections with substance; and no closure key appears. The project's own gate remains acceptance/programme/T16.toml, and this review's verdict is consistent.

## Contract

The delivery contract for T16 is the live row this rework requests and the Board approves (kind `delivery_contract`, phase F); its Phase-G review is recorded against that contract at level `consistent`. The record is approved through the charter and closure gates; at the snapshot the charter approval, baseline approval and closure approval are approved, and the close action is recorded. This retrospective review is the Phase-G decision; no closure is made by this pack, and a future close must still pass the manifest and a distinct approver.
