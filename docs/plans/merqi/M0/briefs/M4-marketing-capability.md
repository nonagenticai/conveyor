---
document: merqi/briefs/M4-marketing-capability
version: 1
status: draft
project: M4
category: project-brief
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
---

# M4 — Marketing capability in conveyor (Rust)

## Outcome

A tenant's pull-based marketing runs inside conveyor: targets are discovered and enriched, campaigns
and sequences engage them through governed runs, leads are scored and handed to sales with the
evidence attached, and every step is metered and auditable.

## Boundary

**In:** the marketing domain actions and procedures, their tables and RLS, the campaign/sequence
state, the lead-scoring and handover procedure, the destinations in both clients, the metering of
paid analysis and generation.

**Out:** the sales pipeline after handover (M3); the CRM system of record (M6); the production
actions themselves (M5); a second scheduler, queue or document store.

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| `analyse.*` (brand, content, site, app) | which marketing analysis is already an action? |
| `webscraper.*` | target discovery and enrichment |
| `inference.*` | model-backed qualification and content |
| Cards, runs, procedures, schedules | campaign and sequence execution |
| The old marketing application (M1 disposition) | which capabilities are kept, refactored or dropped |
| The growth application (M6) | the handover and CRM boundary |

## Inception units

`analysis` (the marketing current state and reuse) and `architecture` (the delivery design against
M2's contract).

## Dependencies

| Relation | Issue | Why |
|---|---|---|
| blocked-by | M2 | a live architecture contract |
| acceptance-blocked-by | M5 | paid content generation must be gated and metered |
| related | M3 | the lead handover contract |
| related | M6 | CRM facts and the growth boundary |

## Acceptance

```gherkin
Feature: pull-based marketing runs on conveyor's governed primitives

  @verify=M4.1
  Scenario: a target is discovered, enriched and recorded
    Given a target profile
    When the discovery procedure runs
    Then the company and contacts are recorded with their sources
    And the run and its evidence are visible in both clients

  @verify=M4.2
  Scenario: a campaign engages through governed runs
    Given a campaign and its target set
    When the sequence runs
    Then each engagement step is a recorded action with its outcome
    And a refusal or suppression is recorded, not silently skipped

  @verify=M4.3
  Scenario: a qualified lead is handed to sales with evidence
    Given a lead that meets the qualification rule
    When the handover runs
    Then the lead card carries the score, the evidence and the source
    And the sales procedure can start from it

  @verify=M4.4
  Scenario: marketing destinations are reachable in both clients
    Given the M2 destination map
    When the destinations are delivered
    Then the operator app renders each one
    And the walk routes pass the completeness gate
```

Verify: `docs/plans/merqi/M4/architecture-design.md` (to create) — M4.1
Verify: `docs/plans/merqi/M4/acceptance/campaign-run.md` (to create) — M4.2
Verify: `docs/plans/merqi/M4/acceptance/handover.md` (to create) — M4.3
Verify: `docs/plans/merqi/M4/acceptance/destinations.md` (to create) — M4.4

## Capabilities

Solution architecture, Rust delivery, BDD, data protection (outreach compliance).

## Plan

Registers when its first unit is opened, after the tranche-14 review.
