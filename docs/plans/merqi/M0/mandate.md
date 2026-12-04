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
   server contract. The walk already names Marketing and Sales as staff roles; the departmental
   work surfaces are the gap this increment fills.

## 3. Objectives

- O1. A marketing capability in conveyor that acquires, enriches, engages and qualifies leads, and
  hands them to sales with the evidence attached.
- O2. A sales capability in conveyor that carries a lead through demo, pricing, proposal, contract
  and onboarding.
- O3. The production toolset the two capabilities need, delivered as conveyor actions and
  blueprints; no resurrected Studio control plane.
- O4. The growth application refactored in place to the programme's standards.
- O5. A decided, minimal, documented dependency on the open-source CRM (if any).
- O6. The old applications retired without a behaviour-parity claim: only capabilities that serve
  the stated objective are carried, and dropped surfaces are recorded and signed.

## 4. Boundaries

**In scope:** the marketing application, the sales application, the growth application, the
open-source Twenty fork, the w2v production toolset, and the conveyor primitives they consume. The
delivery includes analysis, architecture, delivery, cutover and decommission.

**Out of scope:** resurrecting the w2v orchestrator or the Studio SPA; a second CRM build inside
conveyor if Twenty is retained; customer care; a new UI client (the two existing clients carry the
capability); behaviour parity with the current applications; any private host, credential or
repository path in published programme documents.

## 5. Success

The increment is successful when the owner's target capability runs in conveyor for real traffic,
the old applications and the remaining w2v services are retired, the drop register is signed, and
the measured benefits (M1 baselines vs post-transition) are reported at a tranche review.

## 6. Constraints

- The delivery standard is the programme's own: issue → branch → one PR, BDD acceptance per unit,
  typed artefacts for architecture, no local Rust compilation.
- Tenancy, licensing and metering are conveyor's; a paid render is metered and gated, never
  automatic by accident.
- One service = one database = one database user; no shared service credentials.
- Evidence over code: no as-is claim without a source.
