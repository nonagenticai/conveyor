---
document_id: "01a2759c-e42c-7277-b46d-66774b129547"
version: 1
title: "Blueprint — M0 Programme registration"
project: "M0"
unit: "M0"
category: "blueprint"
published_at: "2026-12-14T17:48:24.142185+00:00"
---

# Blueprint — M0 Programme registration

Source: `docs/plans/merqi/M0/blueprint-delta.md`. It **amends** the programme blueprint (P0's to-be
architecture); it does not replace it. The aggregates, action registry, data model and deployment
estate remain P0's.

## Aggregates and services

The delta decides no new aggregate name; M2 decides the tables and actions. It fixes the operating model each capability rides on:

| Capability | Rides on | New surface (M2 names it) |
|---|---|---|
| Target discovery and enrichment | `webscraper.*`, `analyse.*`, inference, runs | target/company/contact records and runs |
| Multi-channel engagement | channels, messages, procedures, schedules | campaign and sequence state |
| Lead qualification and handover | typed cards and linked contact/company cards, runs, approvals | lead records and handover procedure |
| Demo, pricing, proposal, contract | cards, documents, approvals, templates | sales procedure and document templates |
| Content creation | M5T: `produce.script`/`produce.speech`, `produce.still`, `media.*`, `decks.*`, documents | blueprint-driven creation procedures |
| Content analysis | M5T: `produce.qc`, `analyse.*`, `webscraper.*`, runs | analysis procedures and documents |
| Website review/redesign | website blueprints, `analyse.site`, `analyse.app`, `media.render_html` | review report and redesign specification |

## Action registry and data model

The primitives measured on `main@251640e2` (`M0/reuse-and-dependency-map.md` §1): `analyse.*` (six),
`media.*` (14), `produce.script`, `produce.speech`, `decks.render`, `youtube.*` (eight),
`webscraper.*` (two), cards/runs/procedures/approvals/documents/knowledge/memory, `inference.*`,
licences/billing/usage. The manifest type and sixteen blueprints exist in `crates/produce/`.

**Measured drift to reconcile in M2:** the M2 contract's `present_at_baseline` records `analyse.*: 9`
and `media.*: 19`; M0 measured six and 14. M2 owns the live counts, the action-family names, tables
and RLS (`blueprint-delta.md` §5).

## Deployment estate

**Determination: M0 changes no deployment estate and records none.** It remains P0's. The one
estate-shaped decision is M5T's per-tenant endpoint registry (tenant row → environment →
`unconfigured`, credentials sealed per tenant, D10). Video is a tenant-registered external provider;
no local video service is claimed. The four applications are not deployed, migrated or
decommissioned (D4), and no host, port or manifest is cited.

## The to-be the projects deliver

| Project | Delivers | Tranche |
|---|---|---|
| M3 | sales pipeline actions, procedures, typed lead cards, documents | 15 |
| M4 | pull-based marketing engine on analysis, scraping, inference, runs | 15 |
| M5A | `produce.still`, text/asset/audio path, converted procedures, budget | 15 |
| M5B | `produce.qc`, `analyse.*`/`webscraper.*` wiring, analysis procedures | 15 |
| M5C | website review report and redesign specification as documents | 15 |
| M5T | per-tenant endpoint registry, production/analysis tools, licences | 15 |
| M5V | multi-track video editing studio; `produce.render` under CR-M5T-004 | 15 |
| M6 | native cards for the used CRM facts; confirmed governance gap or retirement | 15 |
| M7 | remaining v1 w2v services retired with parity evidence | 16 |

## Organisation and skills

No positions are created; governance roles are in `governance.md` §1. Marketing and Sales are role
presets in the Gemba Walk, not new rooms (D5). Delivery capabilities are programme management,
project management, business analysis and architecture (M0 frontmatter), with Rust, SAFe and BDD in
the delivery tranche.

## Current, intermediate and target states

- **Current:** the sales application (Python/FastAPI, own PostgreSQL), marketing (FastAPI, pgvector,
  Redis, Celery, SvelteKit), growth (TypeScript Twenty BFF) and the Twenty CRM fork, plus the w2v
  Studio stack — all unverified inputs.
- **Intermediate:** M2's design and contract, the M5T tool estate and endpoint registry, M5A–M5C
  producing and analysing content, w2v services still running.
- **Target:** conveyor actions and database-resident procedures and knowledge (D2); CRM facts as
  native typed cards (D5); no external CRM runtime; w2v retired (M7); the old applications untouched
  (D4); the Leptos app remains the accessible path.
