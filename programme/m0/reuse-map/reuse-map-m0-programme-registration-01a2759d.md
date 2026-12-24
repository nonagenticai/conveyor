---
document_id: "01a2759d-02bc-7196-aa2c-77e8020d9b96"
version: 1
title: "Reuse map — M0 Programme registration"
project: "M0"
unit: "M0"
category: "reuse-map"
published_at: "2026-12-14T17:48:29.813400+00:00"
---

# Reuse map — M0 Programme registration

Source: `docs/plans/merqi/M0/reuse-and-dependency-map.md`. "Measured" means the path exists on
`main@251640e2`; anything about the four old applications is `unverified` until M1.

## Reuse candidates

| Source | State | What to reuse | Boundary / analysis question |
|---|---|---|---|
| `analyse.*` — app, brand, content, report, site, video | measured (6 actions) | brand/ICP extraction, content and site analysis, report and video analysis | which serve marketing/sales, at what cost? |
| `media.*` — 14 actions incl. `generate_image`, `produce_video`, `compile_video`, `transcribe`, `ocr`, `render_html` | measured | the executor group for rendering, audio, analysis | which render paths move from the Studio stack? |
| `produce.script`, `produce.speech` | measured (`crates/actions/src/produce.rs`, `integrations/audio.rs`) | script/storyline generation; speech synthesis | does the script path cover the Studio narrative flow? |
| `crates/produce` — `manifest.rs` + 16 blueprints | measured | the blueprint vocabulary as data | which blueprints become deliverable types? |
| `decks.render` | measured | slide decks | which sales collateral becomes a deck? |
| `youtube.*` (8) | measured | upload, privacy, retract, status | which campaigns publish to YouTube? |
| `webscraper.*` (2) | measured | site and bulk scraping | target discovery and enrichment |
| Cards, runs, procedures, approvals, documents, knowledge, memory | measured | the operating model | which objects are cards vs new aggregates? |
| `inference.*` and the router | measured | model access, usage reporting | which work is model-backed? |
| Licences, billing, usage | measured | per-tenant gates and metering | which actions are paid and gated? |
| w2v media executor group | absorbed | `apps/media`, #139 | none outstanding |
| w2v analysis | absorbed | `analyse.*` registered | none outstanding |
| w2v slide deck | absorbed | `decks.render`, #161 | none outstanding |
| w2v content service/script | absorbed | `produce.script`, #163 | none outstanding |
| w2v website blueprints | present | `website_review`, `web_design`, `web_design_v2`, `cro_audit`, `seo_audit` | M5C converts them |
| Sales, marketing, growth applications, CRM fork | unverified | capability evidence only (D4) | which surfaces are real, used and serve the objective? |

The w2v dispositions are in `docs/plans/05-W2V-ABSORPTION.md`; the measured tree is ahead of that
document's "still missing" list (manifest and sixteen blueprints exist). The remaining production
gap is `produce.still`, `produce.qc` and `produce.render`.

## Boundary

**Not reused, and why:**

- The **w2v orchestrator** (projects, deliverables, runs, SSE, admin) — conveyor's runs and
  procedures replace it (`05-W2V-ABSORPTION.md` §dispositions).
- The **Studio frontend** (wizard, run viewer, admin, licence upgrade, invite) — `apps/web` and the
  walk carry the flows.
- The **six predecessor microservices, image/video fan-out, video-publish, app-inspection and
  website-redesign services** — out or retired per the absorption record.
- **Any external CRM runtime or Twenty/growth host** — CRM facts become native typed cards with
  linked contact/company cards (D5); no bidirectional copy of the same fact.
- **A new UI client, a third destination or new walk rooms** — the two existing clients carry the
  capability (D5).
- **The four source applications as a runtime dependency** — inputs, not dependencies (D4); no
  behaviour parity and no decommission.

## Licence and contract constraints

- **Per-tenant licensing and metering:** paid work is an action with a licence gate and a usage
  record; the old policy that made video requests automatic is a recorded risk, not a default to
  carry. Autonomous generation is audited and metered against the campaign programme's budget, and
  crossing it needs a person (D9).
- **Identity:** Keycloak principals and the tenant header; an external component receives a
  conveyor-issued credential, never the user's session.
- **Data:** one service = one database = one database user; no shared credential across services;
  the new capability uses conveyor's schema and RLS and does not share the old databases.
- **Video:** `media.generate_video` is the M5T video tool; `produce.render` is deferred to M5V
  (#1749) under CR-M5T-004; a tenant-registered external provider is the only video deployment.
- **Privacy/publication:** no private host, credential or repository path in published programme
  documents.
- **Counts to reconcile:** the M2 contract's `present_at_baseline` records `analyse.*: 9` and
  `media.*: 19` against M0's measured six and 14; M2 owns the live inventory.
