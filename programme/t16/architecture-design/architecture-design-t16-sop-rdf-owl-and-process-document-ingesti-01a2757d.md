---
document_id: "01a2757d-07ff-70d3-bef2-ab2503806ee9"
version: 1
title: "Architecture Design — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)"
project: "T16"
unit: "T16"
category: "architecture-design"
published_at: "2026-12-14T17:03:24.045464+00:00"
---

# Architecture Design — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)

## Context and boundary

T16 sits between the operator's written procedure and the bound job: the boundary is the approval gate. In scope: the `sop_source` ingest of the untrusted bytes, the converter seam, the PDDL draft, the draft capability and organisation jobs, the review chain, the publication gate, the binding validation and the batch intake. Out of scope: the strata knowledge job (no RDF store, reasoner or parser in conveyor — decision D53), the T13 broker internals (T16 names registry actions and requests a missing toolkit through the `tool_request` card), the `/procedures` destination's UI work (issue #448), the generalisation to every tenant asset (T17) and meetings (T19). The live record is closed at ADM phase G; this pack is the architecture of record for the delivered wave.

## Aggregates, tables and actions

`governed_asset` rows of kind `sop_source` carry the untrusted bytes with provenance and sha256 and the `meta.review` record. `process` and `process_step` carry the PDDL draft: a step is `computed` and names a registry action, and `action_text` is text, never an instruction. `capability`, `capability_agent` and `organisation` carry job drafts that land unpublished with `allowed_actions` empty. A `tool_request` card opens for every requested tool with no published toolkit (§11.6 item 3), and `knowledge_pack_ref` names a strata job. The actions are `procedures.ingest_sop`, `ingest_process`, `ingest_rdf`, `ingest_batch`, `validate` and `review_source` in `crates/actions/src/procedure/ingest.rs`, plus `processes.publish`; the converter seam is `crates/actions/src/integrations/convert.rs` (`prose@1`, `bpmn@1`).

## Decisions

D1 (D53): no RDF store, reasoner or parser in conveyor; `knowledge_pack_ref` names a strata job and the semantic engine stays outside the boundary. D2: imported text is data — steps are `computed` and name a registry action; `action_text` is never an instruction. D3: draft-only landing — capability/organisation drafts land unpublished with `allowed_actions` empty, and a requested tool without a published toolkit opens a `tool_request` card. D4: review is a chain over the `sop_source` asset, draft -> in_review -> approved, and the supplier cannot review their own source; the decider follows SPEC §5.4/§5.6 (tenant `approval_policy` naming the decider kind, or a published P0-owned `category='decision'` delegation) and is recorded on `meta.review` (commit `05450e279`). D5: publication is `processes.publish` behind an approval gate; a re-ingest creates the next draft version while the published row keeps its source and pack. D6: `procedures.validate` re-reads the tool bindings before a job binds. D7: batch is bounded — `procedures.ingest_batch` takes 1..=200 sources, one savepoint per item, per-item results, and never publishes.

## Acceptance

The SPEC_V2 §12 gate: a real SOP, an OWL file and a BPMN diagram each ingest end to end; the draft is published behind a human gate; a re-ingest creates the next draft version while the published row keeps its source and pack; a bound job runs the PDDL steps; an unreviewed source never binds. The evidence on the 2026-11-28 lane is `crates/actions/tests/sop_ingestion.rs` at 20/20, findings v1-p56-1/2 resolved at commit `05450e279`; the live record is closed at ADM phase G on issues #85 and #448.

## Architecture artefacts

The seven A–D rows published from this pack: Stakeholder map `01a22212-bfc8-7e03-9369-a979b5db3947` (Phase A, matrix); Driver, goal and objective catalogue `01a22212-dc6e-7ddc-a3da-56bddcbdbcd1` (Phase A, catalog); Requirements catalogue `01a22212-f6ff-7b22-b2da-39fce0615573` (Phase A, catalog); Solution concept `01a22213-11cf-7d68-bd9f-5f63486541e8` (Phase A, diagram); Business capability map `01a22213-2d11-7a71-abe8-aa099196cb1c` (Phase B, diagram); Data entity catalogue `01a22213-4746-783f-8ad7-a4e2f6fc0bd1` (Phase C, catalog); Technology standards `01a22213-6220-7dd4-971c-18664a9bbe89` (Phase D, catalog). Each carries its document and the links declared in the pack; the index document is the Architecture Artefact Index — T16.
