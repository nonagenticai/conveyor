---
document: merqi/M0-reuse-and-dependency-map
version: 1
status: draft
project: M0
category: reuse-map
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
---

# Reuse and dependency map

Every candidate is recorded with the **analysis question** M1/M2 must answer before it is reused,
and the constraint that applies if it is. "Measured" means the path is on `main@251640e2`; anything
about the old applications is `unverified` until M1.

## 1. Conveyor surfaces already available

| Source | State | What it gives the capability | Analysis question |
|---|---|---|---|
| `analyse.*` — `analyse.app`, `analyse.brand`, `analyse.content`, `analyse.report`, `analyse.site`, `analyse.video` | measured (`docs/design/data/actions.json`) | brand/ICP extraction, content and site analysis, report and video analysis | which of these serve marketing/sales, and at what cost? |
| `media.*` — 14 actions incl. `media.generate_image`, `media.produce_video`, `media.compile_video`, `media.transcribe`, `media.ocr`, `media.render_html` | measured | the executor group for rendering, audio and analysis | which render paths move from the Studio stack? |
| `produce.script`, `produce.speech` | measured (`crates/actions/src/produce/mod.rs`, `integrations/audio.rs`) | script/storyline generation; speech synthesis | does the script path cover the Studio narrative flow? |
| `crates/produce` — `manifest.rs` + sixteen blueprints under `blueprints/` | measured | the blueprint vocabulary as data, validated against registered actions | which blueprints become the marketing/sales deliverable types? |
| `decks.render` | measured | slide decks | which sales collateral becomes a deck? |
| `youtube.*` — 8 actions | measured | upload, privacy, retract, status | which campaigns publish to YouTube? |
| `webscraper.*` — 2 actions | measured | site and bulk scraping | target discovery and enrichment |
| Cards, runs, procedures, approvals, documents, knowledge, memory | measured (action families) | the operating model the capability runs on | which domain objects are cards vs new aggregates? |
| `inference.*` + the inference router | measured | model access, usage reporting | which marketing/sales work is model-backed? |
| Licences, billing, usage | measured | per-tenant gates and metering | which actions are paid and must be gated? |

## 2. w2v Studio stack — dispositions

`docs/plans/05-W2V-ABSORPTION.md` disposes of every component. The measured tree is ahead of its
"missing" list:

| Component | Disposition | Evidence / remaining question |
|---|---|---|
| Media executor group | absorbed | `apps/media`, #139 |
| Analysis (site, video, brand, content) | absorbed | `analyse.*` registered |
| Slide deck | absorbed as `decks.render` | #161 |
| Content service / script | absorbed as `produce.script` | #163; `crates/produce/src/script.rs` |
| Blueprint manifest + sixteen blueprints | **present on main** | `crates/produce/src/manifest.rs`, `crates/produce/blueprints/`; 05's text predates it |
| Orchestrator (projects, deliverables, runs, SSE, admin) | **out** | `05` §dispositions; conveyor's runs/procedures replace it |
| Studio frontend (wizard, run viewer, admin, licence upgrade, invite) | **out** | the operator app and the walk carry the flows |
| `produce.still`, `produce.qc` | **absent** | the v1 creation and QC gap; M5A and M5B |
| `produce.render` | **absent** | deferred to M5V (#1749) under CR-M5T-004 (D10); the video blueprints' render phases are an honest gate until then |
| Six predecessor microservices, image/video fan-out, video-publish, app-inspection, website-redesign service | out/retired | `05` §dispositions; the website-review/redesign **blueprints** (`website_review`, `web_design`, `web_design_v2`, `cro_audit`, `seo_audit`) are present and M5C converts them |
| Per-tenant licensing and partner keys | measured in the old stack | must be re-expressed as conveyor licences and metering |

**Answered 2026-12-04 (D2).** The owner's "w2v fully in scope" is: the tools available as conveyor
actions (`produce.still/render/qc` plus the absorbed `analyse.*`, `media.*`, `decks.*` and
`produce.*` actions), and the `w2v_orchestrator`'s procedures converted into database-resident
conveyor procedures, knowledge and artefacts — nothing hardcoded. The orchestrator service and the
Studio SPA are not targets. M1 inventories the procedure set as the migration source.

**Scoped and split 2026-12-04 (D7, D8).** V1 covers text/documents, still images, audio/voice and
website review/redesign, with QC, campaign performance and market research; D10 (2026-12-06)
supersedes D7's video exclusion in part — video/render is in v1 through a tenant-registered
external provider, with `produce.render` deferred to M5V (#1749) under CR-M5T-004.
The delivery is M5A (creation), M5B (analysis) and M5C (website). D9 makes paid generation
autonomous with audit and a per-programme budget.

## 3. Applications

| Source | State | What it gives | Analysis question |
|---|---|---|---|
| Sales application | unverified | the sales pipeline: demo, pricing, proposal, contract, onboarding | which steps are real, used, and serve the objective? |
| Marketing application | unverified | targeting, enrichment, engagement, value propositions, lead scoring, handover | which capabilities are duplicated with the growth application? |
| Growth application | unverified | Twenty objects/views/logic functions; BFF over an autonomy control service | which governance surfaces are real and used, and which are already covered by conveyor's approvals/authority/RACI? |
| CRM (open-source Twenty fork) | measured checkout, private branch | CRM facts, layouts, roles, SSO | which CRM facts are actually used, and can native typed cards carry them? |

**Disposition (D4, 2026-12-04).** All four are **read-only inputs** to M1. Conveyor takes no runtime
dependency on any of them; the old applications are left untouched operationally and are not
decommissioned by this programme. Twenty and growth default to no and reopen only on a measured M1
case; the CRM facts are rebuilt as native typed cards with linked contact/company cards (D5), and
the growth governance surface is measured against conveyor's existing primitives in
`M0/autonomy-governance-coverage.md`.

The old applications are **evidence, not contracts**: no behaviour parity, and every surface is
classified keep/refactor/drop/reuse by M1 with a source. Their shared history includes silent
cross-application failures and duplicated features, which is why the audit precedes the build.

## 4. Constraints

- **Licensing:** usage is per-tenant; paid work is gated and metered. The old policy that made
  video requests automatic is a recorded risk, not a default to carry. Paid generation is autonomous
  with audit and metered against the campaign programme's budget; crossing it needs a person (D9).
- **Identity:** Keycloak principals; external components get a conveyor-issued credential.
- **Data:** one service = one database = one database user; no shared credential across services.
- **Privacy:** no private host, credential or repository path in published programme documents.
