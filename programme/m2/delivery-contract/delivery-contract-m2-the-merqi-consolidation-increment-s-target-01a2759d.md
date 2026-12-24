---
document_id: "01a2759d-3340-7215-bb14-337d953943b7"
version: 1
title: "Delivery Contract — M2 the merqi consolidation increment's target architecture"
project: "M2"
unit: "M2"
category: "delivery-contract"
published_at: "2026-12-14T17:48:41.662578+00:00"
---

# Delivery Contract — M2 the merqi consolidation increment's target architecture

The live delivery contract is `01a26100-44bd-70f7-bd43-3d1701600ed8`, kind `delivery_contract`,
phase F, status `live`, titled "Delivery Contract — M2 content capability and fabric
orchestration". Project M2 (`01a260f9-567f-7bf9-a803-d62df315f434`) is `paused`; the contract
remains the governing design authority.

## Commitments

- **Flows.** Content creation (M5A): brief/script/storyboard → stills/decks/speech →
  compile/render → deliver/publish. Content analysis (M5B): capture/scan → assess/critique →
  report → QC. Website review/redesign (M5C): capture → assess → redesign → screenshot →
  deliver. App review: capture → inspect/assess → report (#1992 flow, #2121 family proof).
  Video studio (M5V): edit → preview → render/propose → collaborate → export (#1749).
- **One fabric.** No second scheduler, run store, provider store, secret store or event bus;
  the worker and run queue stay the only execution path. Primitives: projects → work packages →
  processes → procedures → agents → tools, with the run ledger and events.
- **Aggregates and actions.** Existing primitives only; baseline action families (analyse 9,
  media 19, produce 9, decks 1, youtube 10, runs 7, storyboards 11, service_endpoint 5 and
  others) plus the named gap units #2105–#2112, #2121, #2122 and the fabric-run unit.
- **Integrations.** Tenant BYO GPU services (inference, tts, asr, image_gen, video_gen, vlm,
  ocr, laya) as `service_endpoint` rows with tenant → environment → typed unconfigured
  resolution; video provider dialects (Kling/Runway/Veo/Sora/Seedance) with the live leg
  NOT-RUN until a provider is designated; YouTube publishing credential-gated; the probe
  bounded and SSRF-refusing (#2039).
- **Tools and knowledge.** Registered action families; `knowledge` rows for 5 presets and 21
  prompt templates; procedures/processes for the 157 inventory rows that are not blueprint
  phases (fabric-procedures unit).
- **Licence and budget.** Paid actions keep their sealed licence token or BYO credential
  resolution; every `captures_usage` action passes `enforce_run_budget` (D9/D45); an
  unconfigured destination is a typed refusal.
- **Modules.** `crates/actions`, `crates/produce` (16 blueprints, 70 phases, 27 distinct
  actions), `apps/media` (21 compile refusals), `crates/store`, `crates/render`, `apps/web`,
  `apps/walk`, and the agent layer (#1921).

## Compliance method

- Delivery is held to the contract through the typed artefacts: `architecture.artifacts_create`,
  `architecture.artifacts_link` and `architecture.reviews_record` are the enacting actions.
- The design must pass Phase G against this contract, with a fresh-agent validation recorded
  before the owner's implementation decision (D6). A deviation from D2/D4/D5/D6/D7/D9/D10 is a
  decision record, never a silent fork.
- The acceptance scenarios M2.1–M2.5 and their `Verify:` commands are the evidence route; an
  empty design-pack file fails.

## Approval

- Approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (the conveyor-approver seat) at
  2026-12-10T17:29:03.342818Z; approval row `01a26100-5124-79b6-92ca-b57568c73da5`;
  requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc`. The contract has no superseding row.
- No session writes the approval; the human/approver seat signs, and the SRO owns the later
  implementation decision. The live contract is the record of that approval, not a substitute
  for it.
