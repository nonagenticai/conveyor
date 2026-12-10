---
document: merqi/M0-blueprint-delta
version: 1
status: draft
project: M0
category: blueprint
owner: programme-architect
reviewer: SRO
review_date: 2027-01-15
---

# Blueprint delta — the merqi capability in conveyor

This document amends the programme blueprint (P0's to-be architecture) for the merqi increment. It
does not replace it: the aggregates, the action registry, the data model and the deployment estate
remain P0's. The delta is the capability and the two client surfaces.

## 1. The capability

The owner's target — **"pull-based marketing and agentic sales"** — is a set of governed conveyor
actions and procedures over the existing primitives:

| Capability | Rides on | New surface (M2 decides the names) |
|---|---|---|
| Target discovery and enrichment | `webscraper.*`, `analyse.*`, inference, runs | target/company/contact records and their runs |
| Multi-channel engagement | channels, messages, procedures, schedules | campaign and sequence state |
| Lead qualification and handover | typed cards and linked contact/company cards, runs, approvals, eval instruments | lead records and the handover procedure |
| Demo, pricing, proposal, contract | cards, documents, approvals, templates | sales procedure and document templates |
| Content creation (text, stills, audio, video) | the M5T tool estate: `produce.script`/`produce.speech`, `produce.still`, `media.*`, `decks.*`, documents; `produce.render` deferred to M5V (#1749) | blueprint-driven creation procedures; the documents hold the artefacts (M5A); M5V edits and renders video |
| Content analysis (QC, performance, research) | the M5T tool estate: `produce.qc`, `analyse.*`, `webscraper.*`, runs | analysis procedures; the documents hold findings and evidence (M5B) |
| Website review and redesign | the website-family blueprints, `analyse.site`, `analyse.app`, `media.render_html` | review report and redesign specification/mockup as documents; no live change (M5C) |
| Metering and licensing | licences, billing, inference usage | per-tenant gates on paid actions |

The action names, the tables and the RLS policies are M2's architecture output, produced as typed
artefacts. This pack deliberately does not invent them; it fixes the **primitives to reuse** so M2
does not build a second board, a second approval store or a second document store.

The M5T tool estate resolves every service through the **per-tenant service endpoint registry** —
tenant row → deployment environment → `unconfigured` — with credentials sealed per tenant per
service and write-only (D10). **Video is a tenant-registered external provider**: no local video
service is deployed or claimed; `media.generate_video` is the M5T video tool, and `produce.render`
is deferred to the M5V video-editing-studio project (#1749) under CR-M5T-004.

## 2. The two clients

- **`apps/web` (Leptos) is the operator UI and the accessible product path.** Every new capability
  is reachable there.
- **The Gemba Walk is the game client.** Marketing and Sales remain role presets; D5 withdraws the
  room plan. Campaign, lead and pipeline work rides the existing Portfolio & plan destinations
  (`/portfolio`, `/portfolio/:programme_id`, `/programme`, `/plan`, `/validation`, `/execution`,
  `/boards`, `/board/:board_id`, `/card/:card_id`). M2 publishes a client-surface reuse map, not new
  rooms, and proposes no GEMBA spec amendment. The Go-To-Market room stays the honest gate.
- The walk's contract rules apply unchanged: manifest-driven actions, `actions.describe` schemas,
  route parity with `apps/web`, and the §13 completeness gate — every destination and action
  reachable and renderable, the Leptos app remains the screen-reader path, the Bevy game renders
  the work surfaces. The walk spec is **Proposed**; this pack treats it as design input.
- No new client, no third destination, no capability that exists only in the world.

## 3. External dependency principles

1. **A dependency must earn its place.** Each external component is retained only for a capability
   whose rebuild is not justified by the benefit; the analysis question and the decision are in
   `M0/reuse-and-dependency-map.md`. The four source repositories — sales, marketing, growth and
   Twenty — are **inputs, not dependencies** (D4); conveyor takes no runtime dependency on them.
2. **One system of record per fact.** Conveyor holds the CRM facts as native typed cards and linked
   contact/company cards; no external CRM is a second system of record (D5). No bidirectional copy
   of the same fact.
3. **Identity and tenancy are conveyor's.** Keycloak principals and the tenant header; an external
   component receives a conveyor-issued credential, never the user's session.
4. **Paid work is gated and metered.** A render is an action with a licence gate and a usage
   record; "automatic" is a policy decision recorded as one. Content generation is autonomous with
   audit, and each campaign programme carries a spend budget: crossing it needs a person (D9).
5. **A retiring service is a transition, not a target.** The w2v services may run during migration;
   the target is their capabilities as conveyor actions and database-resident procedures and
   knowledge (D2), with the orchestrator and Studio SPA retired per `05-W2V-ABSORPTION.md`.

## 4. Data and operating model

- One service = one database = one database user. The new capability uses conveyor's schema and
  RLS; it does not share the old applications' databases.
- Long-running marketing work is a conveyor run with a procedure; a card holds the unit of work;
  an approval holds the gate; a document holds the artefact; memory holds the step context. A lead
  is a typed card with linked contact/company cards; a pipeline is a board; proposal, pricing and
  contract are documents on the card (D5).
- Events and the audit trail come from the action registry; no second ledger.
- The capability's destinations are listed in the manifest; a client renders only what the
  manifest carries.

## 5. What this delta does not decide

- The lead card's exact typed fields, links and board template, and the card-type authoring path —
  M2, under D5.
- The exact action families and tables — M2.
- The client-surface reuse map — M2 maps campaign, lead and pipeline work to existing destinations;
  no new walk rooms (D5).
- The w2v service retirement sequence — M5A–M5C and M7, per project parity (D2, D7, decided
  2026-12-04).
- The implementation decision — after the full design and its fresh-agent validation, the owner
  decides go/no-go and build order (D6).
