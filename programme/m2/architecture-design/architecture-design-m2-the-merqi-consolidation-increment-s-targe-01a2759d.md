---
document_id: "01a2759d-1f40-715f-afc6-3d2f55d5d2d1"
version: 1
title: "Architecture design — M2 the merqi consolidation increment's target architecture"
project: "M2"
unit: "M2"
category: "architecture-design"
published_at: "2026-12-14T17:48:38.731167+00:00"
---

# Architecture design — M2 the merqi consolidation increment's target architecture

The to-be design for the merqi content capability, held to the conveyor blueprint and the M0
blueprint delta. Project `01a260f9-567f-7bf9-a803-d62df315f434`; plan
`docs/plans/merqi/M0/briefs/M2-target-architecture.md`; live status `paused`.

## Context and boundary

- The design owns one architecture contract and typed artefacts for the whole capability: every
  marketing and sales flow; the typed lead/contact/company card model and pipeline board;
  content creation (M5A), analysis (M5B) and website review/redesign (M5C); the converted w2v
  procedures; the client-surface reuse map; action families, data model, procedures, licence
  gates and the per-programme budget.
- It must not duplicate an existing conveyor aggregate or store, introduce a runtime dependency
  on sales, marketing, growth or Twenty (D4), add a walk room or GEMBA amendment (D5), or adopt
  a Twenty/growth runtime (D4). Implementation, migrations, UI code and new org units are out.

## Aggregates, tables and actions

- Aggregates are the existing primitives: `projects.*` (the content project; its type row selects
  the process), `work_packages.*`, `processes.*`/`process_runs.*`, `procedures.*`, `runs.*`,
  `documents.*`, `knowledge.query`, `service_endpoint.*`, and the M5V `video_project` card plus
  timeline document. A needed field is a contract change, not a new store.
- Baseline action families: `analyse.*` 9, `annotations.*` 5, `decks.*` 1, `media.*` 19,
  `media_discovery.*` 5, `music.*` 3, `procedures.*` 6+7 ingest, `processes.*` 6, `produce.*` 9,
  `review.*` 6, `runs.*` 7, `service_endpoint.*` 5, `storyboards.*` 11, `webscraper.*` 2,
  `youtube.*` 10.
- Gaps: #2105 fabric procedures/processes/knowledge; #2106 BYO vlm/ocr, video dialect/URLs;
  #2107 analysis actions; #2108 executor fidelity; #2109 browser capture; #2110 stills/SVG/video;
  #2111 decks; #2112 storyboard/annotation/review; #2121 app-review proof; #2122 artifact review.
- Run lifecycle maps to `runs.*`/`process_runs.*`: create/start, status/list/tree, cancel and
  nudge exist; pause/resume rides `waiting_approval` plus the approvals gate; checkpoint,
  restart and regenerate are the fabric-run gap, never an in-place mutation.

## Decisions

- D2 (owner): w2v tools plus database-resident converted procedures and knowledge.
- D4 (owner 2026-12-04): the four repositories are read-only inputs; Twenty/growth default no.
- D5: Marketing/Sales are work plus role presets; a lead is a typed card with linked contact and
  company cards; campaigns ride existing Portfolio & plan destinations.
- D6: M1 first, then one full design, then fresh-agent validation and the owner's implementation
  decision.
- D7 as amended by D10 (2026-12-06): v1 text/documents, stills, audio, website review/redesign;
  video/render via `media.generate_video`; `produce.render` deferred to M5V (#1749), CR-M5T-004.
- D8: the three content projects M5A–M5C. D9: autonomous generation with audit and a
  per-programme budget enforced by `enforce_run_budget` (D45).
- A deviation from D2/D4/D5/D6/D7/D9/D10 is a decision record, never a silent fork.

## Acceptance

- M2.1 contract live and fitting the blueprint; M2.2 typed artefacts valid and
  `check-modelling-skills` green; M2.3 every capability screen reuses an `apps/web` or walk
  destination; M2.4 input-only posture confirmed; M2.5 fresh-agent verdict recorded before the
  owner's implementation decision.
- Current evidence: the contract is `live`; four artefact rows are approved v2 and three are
  draft; M2.3–M2.5 are paused or unevidenced, so the design is not an approved build authority.

## Architecture artefacts

- `01a26f72-4526-7471-9cbc-bc4944b823bb` — Architecture artifact, M2 set document, version 1,
  active, SHA-256 `a91cf0cd…37cee6`, rendered from `e490ddfe…`, published 2026-12-13T13:30:00Z.
- Approved v2: Stakeholder map `01a26f72-c696-71cb-8a67-f29d9525648b`; Drivers
  `01a26f72-9105-7b64-a365-a80b1f8fd16c`; Requirements `01a26f72-ac28-7d81-bf28-8490792491b0`;
  Solution concept `01a26186-9685-7403-97a9-3204ba512eae` (SVG
  `01a26186-8a18-70c6-913b-a4b1c0a5dd78`).
- Draft: Capability map `01a260fa-6e53-704a-96ce-2d3ef382b150` (183 entries, B/HLD); Client
  surfaces `01a260ff-f65e-77ad-a04d-a9a341eeb1d9` (SVG `01a260ff-cf3b-7450-ab0e-2c6e1953c2d0`,
  C/HLD); Content run orchestration `01a260fd-7e99-7e6a-972b-7f098c56d620` (SVG
  `01a260fd-582d-7168-bad5-525aaef11cfe`, C/HLD). The set document records A–B / PSA; the HLD
  rows are the recorded extension.
