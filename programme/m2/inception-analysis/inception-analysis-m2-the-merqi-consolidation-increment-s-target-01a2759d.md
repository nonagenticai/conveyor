---
document_id: "01a2759d-38e6-7443-b809-b9dc6b58d98e"
version: 1
title: "Inception analysis — M2 the merqi consolidation increment's target architecture"
project: "M2"
unit: "M2"
category: "inception-analysis"
published_at: "2026-12-14T17:48:42.406203+00:00"
---

# Inception analysis — M2 the merqi consolidation increment's target architecture

Project M2 (`01a260f9-567f-7bf9-a803-d62df315f434`), ADM phase A, tranche 14. The inception
question is whether the merqi content capability can be delivered entirely on the existing
conveyor primitives before any implementation unit is claimed (D6).

## Current state

- The conveyor code that exists today: `crates/actions` (action registry and engine,
  `service_endpoint` and content action families); `crates/produce` (BLUEPRINT_JSON, 16
  blueprints and 70 phases binding 27 distinct actions, unresolved `[]`); `apps/media` (ffmpeg
  executor kind, 21 compile refusals); `crates/store` (runs, processes, procedures, documents,
  knowledge, tenant_service_endpoint); `crates/render` (deterministic SVG/PNG/PDF for typed
  artefacts); `apps/web` (Portfolio & plan, run, studio, document and service screens);
  `apps/walk` (Studio panes, #2064 P3); and the agent layer (#1921).
- The live record already holds the M2 contract and eleven artefact rows (four approved v2,
  three draft, four superseded v1) plus the set document `01a26f72-4526-7471-9cbc-bc4944b823bb`.
- M1's measured inventory and disposition register exist as the current-state evidence by
  reference under `docs/plans/merqi/M1/`.
- The design pack `docs/plans/merqi/M2/` is empty in this worktree; the analysis therefore
  relies on the record and the brief, not on authored design files.

## Reuse sources

| Source | What the inception takes from it |
|---|---|
| M1 inventory and disposition register | what the design must carry and what is dropped |
| Conveyor primitives (typed cards, custom fields, trace links, boards, programmes, WBS, approvals, documents) | which aggregates are genuinely new and which gaps must close (`M0/autonomy-governance-coverage.md`) |
| `analyse.*`, `media.*`, `produce.*`, `decks.*`, `youtube.*`, `webscraper.*` | capability that rides unchanged |
| `docs/design/GEMBA-WALK-SPEC.md` §3, §4.1, §13 | existing destinations, role presets and the completeness gate |
| `docs/plans/T9-architecture-capability.md` | the artefact standard and Phase-G compliance |
| M0 decisions D4–D10 and the coverage note | the fixed posture, operating model, delivery gate, content split, budget and tool estate |

## Build vs reuse

- **Reuse** the existing aggregates, action families, run lifecycle and document/knowledge
  stores. No new aggregate may duplicate projects, work packages, processes, procedures, runs,
  documents or knowledge; a needed field is a contract change, not a new store.
- **Build only the named gaps**: fabric procedures/processes/knowledge (#2105), BYO
  vlm/ocr/video dialect/owner URLs (#2106), analysis actions (#2107), executor fidelity
  (#2108), browser capture (#2109), stills/SVG/generated video (#2110), decks (#2111),
  storyboard/annotation/review (#2112), app-review family proof (#2121), artifact review
  (#2122), the fabric-run lifecycle gaps and the M5V studio (#1749).
- **Do not build** a second scheduler, run store, provider store, secret store or event bus; do
  not take a runtime dependency on sales, marketing, growth or Twenty (D4); do not add walk
  rooms or org units (D5).
- **Buy/adopt** nothing new for Twenty or growth; they default to no and reopen only on a
  measured M1 case. Video/render uses the tenant-registered external provider.

## Risks

- The input-only posture is only as strong as its enforcement; a convenience call to a source
  repository would breach D4 and needs a recorded decision, not a silent integration.
- The video live leg is NOT-RUN until a provider is designated; the design must preserve a
  typed unconfigured refusal rather than a fabricated success.
- The capability map (183 entries) and the two HLD diagrams are still draft, so coverage and
  client-surface reuse are asserted rather than approved.
- The absence of the design pack and the fresh-agent validation means the inception is not yet
  complete; M2 is `paused`, and the owner implementation decision has not been made.
