---
document: merqi/briefs/M5-w2v-toolset
version: 1
status: draft
project: M5
category: project-brief
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
---

# M5 — w2v production toolset completion

## Outcome

The production layer the marketing and sales flows need is complete in conveyor: `produce.still`,
`produce.render` and `produce.qc` are registered actions over the existing blueprint manifest, a
blueprint runs end to end as a governed procedure that produces documents, and the remaining w2v
services are retired when their capability parity is measured.

## Boundary

**In:** the three missing production actions and their schemas; the blueprint-to-action wiring and
its validation; the render/QC path; the retirement plan for the remaining w2v services; the licence
and metering gates on paid work.

**Out:** resurrecting the w2v orchestrator or the Studio SPA; new blueprint vocabulary beyond the
sixteen; the marketing/sales domain actions (M3/M4); the CRM (M6).

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| `crates/produce/src/manifest.rs` + `crates/produce/blueprints/` | which blueprint phases name actions that do not exist? |
| `produce.script`, `produce.speech`, `media.*`, `decks.render` | which phases already have their action? |
| `docs/plans/05-W2V-ABSORPTION.md` §dispositions | what is out and what remains owed? |
| The old Studio flows (M1) | which flows must the operator app and the walk carry? |
| Per-tenant licensing in the old stack | how are paid renders gated and metered now? |

## Inception units

`analysis` (the produce gap and the remaining services) and `architecture` (the production design
against M2's contract).

## Dependencies

| Relation | Issue | Why |
|---|---|---|
| blocked-by | M2 | the contract that owns the action families |
| blocks | M3, M4 | paid generation must be gated and metered |
| related | M7 | the remaining w2v services retire here |

## Acceptance

```gherkin
Feature: the production layer completes in conveyor

  @verify=M5.1
  Scenario: the three missing actions are registered
    Given the blueprint manifest and its unresolved phases
    When the production actions are added
    Then produce.still, produce.render and produce.qc are in the registry
    And each has an input schema and a declared effect

  @verify=M5.2
  Scenario: a blueprint runs end to end as a procedure
    Given a published blueprint
    When its procedure runs
    Then every phase resolves to a registered action
    And the run produces its stored documents

  @verify=M5.3
  Scenario: paid production is gated and metered
    Given a render that costs money
    When a tenant invokes it without entitlement
    Then the gate refuses before the spend
    And an entitled render records its usage

  @verify=M5.4
  Scenario: a retired w2v service has measured capability parity
    Given a service proposed for retirement
    When the parity check runs
    Then every used capability it served is reachable in conveyor
    And the retirement is recorded with its evidence
```

Verify: `crates/actions/tests/registry.rs` (to update) — M5.1
Verify: `crates/produce/tests/` (to create) — M5.2
Verify: `docs/plans/merqi/M5/acceptance/metering.md` (to create) — M5.3
Verify: `docs/plans/merqi/M5/retirement-parity.md` (to create) — M5.4

## Capabilities

Solution architecture, Rust delivery, media pipelines, licensing/metering.

## Plan

Registers when its first unit is opened, after the tranche-14 review.
