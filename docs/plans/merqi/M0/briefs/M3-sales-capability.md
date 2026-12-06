---
document: merqi/briefs/M3-sales-capability
version: 1
status: draft
project: M3
category: project-brief
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
---

# M3 — Sales capability in conveyor (Rust)

## Outcome

A tenant's sales pipeline runs inside conveyor: a qualified lead becomes a typed card with linked
contact/company cards, the demo, pricing, proposal, contract and onboarding steps are governed
procedures with documents and approvals, and every step is the same auditable record the rest of the
programme uses. The pipeline is a project board; the work rides the existing Portfolio & plan
destinations (D5).

## Boundary

**In:** the sales domain actions and procedures, their tables and RLS, the documents and templates,
the approval gates, the metering of paid steps, and the destinations in the operator app and the
Gemba Walk.

**Out:** the marketing acquisition path (M4); any external CRM system of record (D4: none); the
production actions (M5A); a second board, approval store or document store; new walk rooms (D5).

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| M2's contract and artefacts | the aggregates, actions and destinations this project builds |
| Cards, runs, procedures, approvals, documents | which sales step is a card, a run, a gate, a document? |
| `analyse.*`, `produce.*`, `decks.*` | which sales assets are generated, and at what cost? |
| The old sales application (M1 disposition) | which pipeline capabilities are kept or refactored |
| The typed card, custom-field and link model (M2) | which lead fields and links the card carries, and which gap M2 closed |

## Inception units

`analysis` (the pipeline's current state and reuse) and `architecture` (the delivery design against
M2's contract).

## Dependencies

| Relation | Issue | Why |
|---|---|---|
| blocked-by | M2 | a live architecture contract |
| acceptance-blocked-by | M5A | paid asset generation must be gated and metered |
| relation | M6 | only if M1 confirms an autonomy-governance gap |

## Acceptance

```gherkin
Feature: a lead can be sold through conveyor without leaving the record

  @verify=M3.1
  Scenario: a qualified lead becomes a governed typed sales card
    Given an accepted lead from the marketing handover
    When the sales procedure starts
    Then the card carries the typed fields, the linked contact/company cards and the owner
    And the run is visible in the manifest and both clients

  @verify=M3.2
  Scenario: proposal and contract steps produce documents behind approvals
    Given a card at the proposal step
    When the proposal is generated and sent for approval
    Then the document is stored and versioned in conveyor
    And the approval is the gate, never a client rule

  @verify=M3.3
  Scenario: paid generation is gated and metered
    Given a step that generates a paid asset
    When the step runs
    Then the licence gate allows or refuses before the spend
    And the usage is recorded against the tenant

  @verify=M3.4
  Scenario: the sales work is reachable on the existing destinations
    Given M2's client-surface reuse map
    When the capability is delivered
    Then the operator app renders it on the existing Portfolio & plan routes
    And no new walk room is required
```

Verify: `docs/plans/merqi/M3/architecture-design.md` (to create) — M3.1
Verify: `docs/plans/merqi/M3/acceptance/proposal-contract.md` (to create) — M3.2
Verify: `docs/plans/merqi/M3/acceptance/paid-gate.md` (to create) — M3.3
Verify: `docs/plans/merqi/M3/acceptance/destinations.md` (to create) — M3.4

## Capabilities

Solution architecture, Rust delivery, BDD, release operations.

## Plan

Registers when its first unit is opened, after the tranche-14 review.

Session starter: `docs/plans/merqi/M0/session-playbook.md` §M3 — the first unit, skills and
registration.
