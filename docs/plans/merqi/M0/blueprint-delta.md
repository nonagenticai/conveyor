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
| Lead qualification and handover | cards, runs, approvals, eval instruments | lead records and the handover procedure |
| Demo, pricing, proposal, contract | cards, documents, approvals, templates | sales procedure and document templates |
| Creative production | `produce.*`, `media.*`, `decks.*`, `youtube.*` | blueprint-driven render procedures |
| Metering and licensing | licences, billing, inference usage | per-tenant gates on paid actions |

The action names, the tables and the RLS policies are M2's architecture output, produced as typed
artefacts. This pack deliberately does not invent them; it fixes the **primitives to reuse** so M2
does not build a second board, a second approval store or a second document store.

## 2. The two clients

- **`apps/web` (Leptos) is the operator UI and the accessible product path.** Every new capability
  is reachable there.
- **The Gemba Walk is the game client.** `docs/design/GEMBA-WALK-SPEC.md` §3 names Marketing and
  Sales as fixed core staff roles; §4.1 places the Go-To-Market room on Strategic 2 and the
  staff-groups room on Tactical 1. Neither department has a room, route or destination today; the
  GTM room renders the honest gate. M2 designs the **Marketing** and **Sales** rooms and their
  routes; M3/M4 deliver the destinations behind them.
- The walk's contract rules apply unchanged: manifest-driven actions, `actions.describe` schemas,
  route parity with `apps/web`, and the §13 completeness gate — every destination and action
  reachable and renderable, the Leptos app remains the screen-reader path, the Bevy game renders
  the work surfaces. The walk spec is **Proposed**; this pack treats it as design input.
- No new client, no third destination, no capability that exists only in the world.

## 3. External dependency principles

1. **A dependency must earn its place.** Each external component is retained only for a capability
   whose rebuild is not justified by the benefit; the analysis question and the decision are in
   `M0/reuse-and-dependency-map.md`.
2. **One system of record per fact.** The CRM holds CRM facts; conveyor holds work, decisions,
   documents and licences. No bidirectional copy of the same fact.
3. **Identity and tenancy are conveyor's.** Keycloak principals and the tenant header; an external
   component receives a conveyor-issued credential, never the user's session.
4. **Paid work is gated and metered.** A render is an action with a licence gate and a usage
   record; "automatic" is a policy decision recorded as one.
5. **A retiring service is a transition, not a target.** The w2v services may run during migration;
   the target is their capabilities as conveyor actions, with the orchestrator and Studio SPA
   retired per `05-W2V-ABSORPTION.md`.

## 4. Data and operating model

- One service = one database = one database user. The new capability uses conveyor's schema and
  RLS; it does not share the old applications' databases.
- Long-running marketing work is a conveyor run with a procedure; a card holds the unit of work;
  an approval holds the gate; a document holds the artefact; memory holds the step context.
- Events and the audit trail come from the action registry; no second ledger.
- The capability's destinations are listed in the manifest; a client renders only what the
  manifest carries.

## 5. What this delta does not decide

- The CRM (Twenty) fork depth and integration shape — M6's inception, informed by M2.
- The exact action families and tables — M2.
- The Gemba room placement and route names — M2 proposes, the owner decides.
- The w2v service retirement sequence — M5/M7, per project parity.
