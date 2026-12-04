---
document: merqi/briefs/M6-growth-and-twenty
version: 1
status: draft
project: M6
category: project-brief
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
---

# M6 — Growth refactor and Twenty dependency

## Outcome

The growth application is refactored in place to the programme's standards, and the CRM dependency
is decided and executed: the fork depth, the SSO path, the workspace provisioning and the
integration API are recorded, implemented and proven, or the CRM is replaced with the smallest
conveyor surface that carries the facts actually used.

## Boundary

**In:** the growth application's objects, views, logic functions and its boundary to the autonomy
control service; the CRM decision and its implementation; per-application credentials; contract
tests on both boundaries.

**Out:** rebuilding the CRM's full UI; a second identity provider; the marketing/sales domain
actions (M3/M4); production (M5).

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| M1's disposition of the growth application | which logic functions and views are real and used? |
| M2's dependency decisions | the boundary this project implements |
| The CRM fork and its SSO overlay | is the fork cheaper than the conveyor surface for the facts used? |
| The autonomy control service | what remains its job after the refactor? |
| Conveyor licences and metering | how does each application authenticate per tenant? |

## Inception units

`analysis` (growth and the CRM's current state) and `architecture` (the refactor and integration
design). The **CRM decision is made here**, at inception, informed by M2 — not in M0.

## Dependencies

| Relation | Issue | Why |
|---|---|---|
| blocked-by | M1 | the measured growth/CRM surfaces |
| blocked-by | M2 | the dependency decision frame and the contract |
| related | M3, M4 | the lead/handover data boundary |

## Acceptance

```gherkin
Feature: growth is standardised and the CRM dependency is decided

  @verify=M6.1
  Scenario: the CRM decision is recorded with its cost
    Given the measured fork patches and provisioning needs
    When the inception closes
    Then reuse or replace is recorded with the reason and the maintenance cost
    And the decision names who approved it

  @verify=M6.2
  Scenario: growth presents a per-application credential
    Given growth calls the marketing, sales and control hops
    When it authenticates per tenant
    Then each hop receives a credential scoped to that application
    And no single token is reused across hops

  @verify=M6.3
  Scenario: the growth application passes the programme's CI and contract tests
    Given the refactored application
    When its gate runs
    Then its CI is the programme archetype
    And its contract tests fail on a key mismatch

  @verify=M6.4
  Scenario: a provisioned tenant admin is admin from first login
    Given a tenant provisioned with its own workspace
    When the admin signs in for the first time
    Then the workspace already has that admin membership
    And no manual promotion is needed
```

Verify: `docs/plans/merqi/M6/architecture-design.md` (to create) — M6.1
Verify: `docs/plans/merqi/M6/acceptance/credentials.md` (to create) — M6.2
Verify: the growth application's CI (to create) — M6.3
Verify: `docs/plans/merqi/M6/acceptance/provisioning.md` (to create) — M6.4

## Capabilities

Solution architecture, TypeScript delivery, identity and licensing, integration testing.

## Plan

Registers when its first unit is opened, after the tranche-14 review.
