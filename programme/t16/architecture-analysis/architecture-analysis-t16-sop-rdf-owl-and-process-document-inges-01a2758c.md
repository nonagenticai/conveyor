---
document_id: "01a2758c-90d2-718d-8652-4688067348c9"
version: 1
title: "Architecture Analysis — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)"
project: "T16"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:36:53.890785+00:00"
---

# Architecture Analysis — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)

## Current state

T16 owns no document platform: it is a thin ingestion and governance layer inside conveyor, and the boundary is the approval gate. Two record families carry it: `governed_asset` rows of kind `sop_source` hold the untrusted bytes with provenance and sha256, and `process` plus `process_step` hold the PDDL draft, with steps `computed` and naming a registry action; `action_text` is text, never an instruction. Capability/organisation job drafts land unpublished with `allowed_actions` empty, a `tool_request` card opens for every requested tool with no published toolkit (§11.6 item 3), and `knowledge_pack_ref` names a strata job — conveyor holds no RDF store, reasoner or parser (D53). The actions live in `crates/actions/src/procedure/ingest.rs`: `procedures.ingest_sop`, `ingest_process`, `ingest_rdf`, `validate`, `review_source` and `publish`; the converter seam is `crates/actions/src/integrations/convert.rs` (`prose@1`, `bpmn@1`). The 2026-11-28 lane work (commit `05450e279`) resolved the review decider by SPEC §5.4/§5.6 and added `procedures.ingest_batch`; `crates/actions/tests/sop_ingestion.rs` is 20/20. The seven A–D artefacts in this pack record the design the live gate executed.

## Options considered

(a) An in-conveyor RDF store, parser and reasoner: rejected — D53 keeps the semantic engine out of conveyor and `knowledge_pack_ref` names the strata job that does the work. (b) Executing imported text as instructions: rejected — a step is `computed`, must name a registry action, and `action_text` is data; binding is the only route to execution. (c) Binding a requested tool automatically: rejected — where no toolkit is published, a `tool_request` card opens (§11.6 item 3) and nothing binds silently. (d) Publishing on ingest or on review alone: rejected — publication is `processes.publish` behind an approval gate, and a re-ingest creates the next draft version while the published row keeps its source and pack. (e) Review by any approver: rejected — the decider is resolved from the tenant's `approval_policy` row naming the decider kind or a published P0-owned `category='decision'` delegation (SPEC §5.4/§5.6), recorded on `meta.review`; the supplier cannot review their own source. (f) A batch-only or a single-only intake: neither — `procedures.ingest_batch` (1..=200, savepoint per item, per-item results) wraps the same single-source primitive and never publishes.

## Risks

Untrusted input: the source bytes live in `governed_asset` with provenance and sha256, and the only route to execution runs review -> publish -> bind. Tool-binding drift: `procedures.validate` re-reads the bindings, so a toolkit unpublished after ingest must refuse rather than run. Semantic risk at the strata seam: `knowledge_pack_ref` is a reference, not a proof of reasoning correctness. Version races: re-ingest produces the next draft version while the published row keeps its source and pack, and the per-item savepoint contains a partial batch failure without publishing anything. Record risk: the live record carries no delivery contract though the 2026-11-23 closure claimed one — this rework is the remedy. Dependency risk: issue #448 (the `/procedures` destination's live-over-intake work) and T17 (generalisation to every tenant asset) mean fixes must land in the general pattern, not a local special case.

## Dependency map

T2 -> T16: the `governed_asset` aggregate that stores the `sop_source` bytes. T13 -> T16: the tool family, the broker and the tool bindings a computed step names, plus the `tool_request` route for an unpublished toolkit. P0 -> T16: the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` and the accepted exception. Strata -> T16: the knowledge job behind `knowledge_pack_ref`; conveyor holds only the reference (D53). T16 -> T17: the ingestion/review/publication pattern generalised to every tenant asset. T16 ~ T19: meetings share the governed-asset discipline and are related, not a blocker. Issue #448: the `/procedures` destination's live-over-intake work is related and carries the UI half.
