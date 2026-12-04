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
| `produce.script`, `produce.speech` | measured (`crates/actions/src/produce.rs`, `integrations/audio.rs`) | script/storyline generation; speech synthesis | does the script path cover the Studio narrative flow? |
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
| `produce.still`, `produce.render`, `produce.qc` | **absent** | the remaining production gap; M5 |
| Six predecessor microservices, image/video fan-out, video-publish, app-inspection, website-redesign | out/retired | `05` §dispositions |
| Per-tenant licensing and partner keys | measured in the old stack | must be re-expressed as conveyor licences and metering |

**Open boundary question.** The owner's "w2v functionality fully in scope" is read here as: the
production-layer toolset and the flows the Studio UI served, delivered in conveyor — not the
retired services. M1's inventory verifies that reading.

## 3. Applications

| Source | State | What it gives | Analysis question |
|---|---|---|---|
| Sales application | unverified | the sales pipeline: demo, pricing, proposal, contract, onboarding | which steps are real, used, and serve the objective? |
| Marketing application | unverified | targeting, enrichment, engagement, value propositions, lead scoring, handover | which capabilities are duplicated with the growth application? |
| Growth application | unverified | Twenty objects/views/logic functions; BFF over an autonomy control service | what is the control service's role after the refactor? |
| CRM (open-source Twenty fork) | measured checkout, private branch | CRM facts, layouts, roles, SSO | is a fork cheaper than a conveyor CRM surface for the facts actually used? |

The old applications are **evidence, not contracts**: no behaviour parity, and every surface is
classified keep/refactor/drop/reuse by M1 with a source. Their shared history includes silent
cross-application failures and duplicated features, which is why the audit precedes the build.

## 4. Constraints

- **Licensing:** usage is per-tenant; paid work is gated and metered. The old policy that made
  video requests automatic is a recorded risk, not a default to carry.
- **Identity:** Keycloak principals; external components get a conveyor-issued credential.
- **Data:** one service = one database = one database user; no shared credential across services.
- **Privacy:** no private host, credential or repository path in published programme documents.
