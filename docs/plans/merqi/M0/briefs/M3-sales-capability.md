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

A tenant's sales pipeline runs inside conveyor: a qualified lead becomes a card, the demo, pricing,
proposal, contract and onboarding steps are governed procedures with documents and approvals, and
every step is the same auditable record the rest of the programme uses.

## Boundary

**In:** the sales domain actions and procedures, their tables and RLS, the documents and templates,
the approval gates, the metering of paid steps, and the destinations in the operator app and the
Gemba Walk.

**Out:** the marketing acquisition path (M4); the CRM system of record (M6); the production
actions (M5); a second board, approval store or document store.

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| M2's contract and artefacts | the aggregates, actions and destinations this project builds |
| Cards, runs, procedures, approvals, documents | which sales step is a card, a run, a gate, a document? |
| `analyse.*`, `produce.*`, `decks.*` | which sales assets are generated, and at what cost? |
| The old sales application (M1 disposition) | which pipeline capabilities are kept or refactored |
| The CRM facts (M6) | which customer/opportunity facts stay external |

## Inception units

`analysis` (the pipeline's current state and reuse) and `architecture` (the delivery design against
M2's contract).

## Dependencies

| Relation | Issue | Why |
|---|---|---|
| blocked-by | M2 | a live architecture contract |
| acceptance-blocked-by | M5 | paid asset generation must be gated and metered |
| related | M6 | CRM facts and handover boundary |

## Acceptance

```gherkin
Feature: a lead can be sold through conveyor without leaving the record

  @verify=M3.1
  Scenario: a qualified lead becomes a governed sales card
    Given an accepted lead from the marketing handover
    When the sales procedure starts
    Then the card carries the lead evidence and the owner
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
  Scenario: the sales destination is reachable in both clients
    Given the M2 destination map
    When the destination is delivered
    Then the operator app renders it
    And the walk route passes the completeness gate
```

Verify: `docs/plans/merqi/M3/architecture-design.md` (to create) — M3.1
Verify: `docs/plans/merqi/M3/acceptance/proposal-contract.md` (to create) — M3.2
Verify: `docs/plans/merqi/M3/acceptance/paid-gate.md` (to create) — M3.3
Verify: `docs/plans/merqi/M3/acceptance/destinations.md` (to create) — M3.4

## Capabilities

Solution architecture, Rust delivery, BDD, release operations.

## Plan

Registers when its first unit is opened, after the tranche-14 review.
