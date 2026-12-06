---
document: merqi/M0-mandate
version: 1
status: draft
project: M0
category: mandate
owner: programme-manager
reviewer: SRO
review_date: 2027-01-15
---

# Mandate — merqi consolidation increment

## 1. Mandate statement

The owner commissions the delivery of **"pull-based marketing and agentic sales" inside the
conveyor application**, with carefully chosen dependencies on repositories outside conveyor. The
existing marketing, sales and growth applications are inputs to be audited, not a baseline to
preserve. The increment is defined and governed under the programme's MSP/TOGAF/SAFe/BDD
standard, and no delivery project starts before its definition set is accepted.

**Approval:** the owner approves this mandate with the M0 definition set at the tranche-14 review.
This session prepares the evidence; the owner signs.

## 2. Drivers

1. **Duplicated and drifting surfaces.** The capability is spread across separate sales, marketing
   and growth applications, plus a CRM. Cross-application contract mismatches have produced silent
   failures (recorded; to be re-measured by M1), and the same behaviour exists in more than one
   place.
2. **Distrust of the current code.** Many sessions touched these applications. Features were
   hallucinated, working behaviour was broken, and unwanted or duplicated features were added.
   Neither the code nor its tests can define acceptance.
3. **The w2v toolset is already being absorbed.** The production capabilities the marketing and
   sales flows depend on are partly in conveyor (`analyse.*`, `media.*`, `produce.script`,
   `decks.render`, `youtube.*`), and the remainder has a written disposition. Continuing to run a
   separate Studio control plane duplicates the conveyor's run, approval and document primitives.
4. **One application, one operating model.** Cards, runs, approvals, documents, procedures,
   knowledge, licensing and metering already exist in conveyor. A capability that uses them
   inherits audit, gates and tenancy instead of re-implementing them.
5. **Two permanent clients exist.** The Leptos operator app and the Gemba Walk game share one
   server contract. The walk names Marketing and Sales as role presets; campaign, lead and pipeline
   work rides the existing Portfolio & plan destinations, and no new rooms are built (D5).

## 3. Objectives

- O1. A marketing capability in conveyor that acquires, enriches, engages and qualifies leads, and
  hands them to sales with the evidence attached.
- O2. A sales capability in conveyor that carries a lead through demo, pricing, proposal, contract
  and onboarding.
- O3. The production toolset the two capabilities need, delivered as conveyor actions and
  blueprints; no resurrected Studio control plane.
- O4. The autonomy-governance surface measured against conveyor's own approvals, authority and RACI
  primitives; a confirmed gap closed in conveyor, or the project retired with the evidence.
- O5. The CRM facts carried by native typed cards and linked contact/company cards; no external CRM
  runtime.
- O6. The remaining w2v services retired with measured parity evidence; the old sales, marketing,
  growth and Twenty applications left untouched (D4).

## 4. Boundaries

**In scope:** the marketing application, the sales application, the growth application, the
open-source Twenty fork, the w2v production toolset, and the conveyor primitives they consume. The
four applications are read-only inputs (D4). The delivery includes analysis, architecture, delivery
and the w2v service retirement.

**Out of scope:** resurrecting the w2v orchestrator or the Studio SPA; any external CRM runtime or
Twenty/growth host; cutover, data migration or decommission of the old sales, marketing, growth or
Twenty applications; customer care; a new UI client (the two existing clients carry the capability);
behaviour parity with the current applications; any private host, credential or repository path in
published programme documents.

## 5. Success

The increment is successful when the owner's target capability runs in conveyor for real traffic,
the remaining w2v services are retired with parity evidence, the four old applications are still
untouched, and the measured benefits (M1 baselines vs post-transition) are reported at a tranche
review.

## 6. Constraints

- The delivery standard is the programme's own: issue → branch → one PR, BDD acceptance per unit,
  typed artefacts for architecture, no local Rust compilation.
- Tenancy, licensing and metering are conveyor's; a paid render is metered and gated, never
  automatic by accident.
- One service = one database = one database user; no shared service credentials.
- Evidence over code: no as-is claim without a source.
