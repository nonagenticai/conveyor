---
document_id: "01a2757d-0833-766b-9a0e-df5c2abc3755"
version: 1
title: "Inception Analysis — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)"
project: "T16"
unit: "T16"
category: "inception-analysis"
published_at: "2026-12-14T17:03:24.699346+00:00"
---

# Inception Analysis — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)

## Current state

T16 is the tranche-4 project (project `01a1d039-0d38-76fb-9394-b75934d16fcd`, programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`) on the v2 track that turns a written procedure — a real SOP, an RDF/OWL ontology file and a BPMN diagram — into a governed, reviewable draft that a bound job can run. The live record stands closed at ADM phase G, plateau capability, delivered under issues #85 and #448. The SPEC_V2 §12 gate it was closed against: the three document kinds each ingest end to end; the draft is published behind a human gate; a re-ingest creates the next draft version while the published row keeps its source and pack; a bound job runs the PDDL steps; and an unreviewed source never binds.

As built, the delivery is `crates/actions/src/procedure/ingest.rs` carrying the actions `procedures.ingest_sop`, `ingest_process`, `ingest_rdf`, `validate`, `review_source` and `publish`, over `governed_asset` rows of kind `sop_source` (untrusted bytes with provenance and sha256), `process` plus `process_step` rows carrying the PDDL draft, and capability/organisation job drafts that land unpublished with `allowed_actions` empty. The 2026-11-28 lane work (commit `05450e279`) closed the review-decider gap: resolution follows SPEC §5.4/§5.6 — a tenant `approval_policy` row naming the decider kind, or a published P0-owned `category='decision'` delegation — recorded on the asset's `meta.review`; and `procedures.ingest_batch` takes 1..=200 sources with one savepoint per item, per-item results and no publication. `crates/actions/tests/sop_ingestion.rs` runs 20/20 and findings v1-p56-1/2 are resolved.

## Reuse sources

- The `governed_asset` aggregate, used unchanged as the untrusted-source store: provenance, sha256 and `meta` without a new table family.
- T13's tool platform: a PDDL step names a registry action; `procedures.validate` re-reads the tool bindings; a requested tool with no published toolkit opens a `tool_request` card (§11.6 item 3) rather than a bespoke binding path.
- The approval gate: `processes.publish` behind the existing approval machinery, with the review decider resolved per SPEC §5.4/§5.6.
- Strata: `knowledge_pack_ref` names a strata job — conveyor runs no RDF store, reasoner or parser (decision D53).
- The converter seam `crates/actions/src/integrations/convert.rs` with the `prose@1` and `bpmn@1` converters.
- The seven A–D artefacts in this pack and the T2 (governed assets) and P0 (standing delegation) dependencies.

## Build vs reuse

Onto the existing aggregates, never a second platform. Building an RDF store, parser or reasoner inside conveyor was rejected: D53 defers the semantic work to strata and keeps `knowledge_pack_ref` a reference, so conveyor never claims to understand an ontology. A second approval mechanism was rejected: review is `procedures.review_source` over the `sop_source` asset with the decider resolved from the tenant's `approval_policy` or a published P0 decision, not a new decision engine. Executing imported steps was rejected outright: steps are `computed` and name a registry action, and `action_text` is text, never an instruction; the only execution path is a bound job through T13's broker. A bespoke one-source-at-a-time queue was not built either — `procedures.ingest_batch` wraps the same single-source primitive with a savepoint per item and never publishes.

## Risks

T16-R1: an imported source is untrusted input; a review bypass would let an unreviewed source bind. Mitigated by draft -> in_review -> approved over the `sop_source` asset, the supplier being unable to review their own source, and the decider recorded on `meta.review`. T16-R2: semantic drift at the strata seam — an OWL file's meaning is only as good as the named strata job, so the gate accepts end-to-end ingest, not reasoning correctness. T16-R3: tool-binding drift — `procedures.validate` re-reads the bindings before a job binds, and a toolkit unpublished after ingest must refuse. T16-R4: the record gap — the 2026-11-23 closure claimed a delivery contract the live record does not carry; this retrospective exists to request it. T16-R5: issue #448's live-over-intake work on the `/procedures` destination and T17's generalisation to every tenant asset mean a local fix must stay portable.
