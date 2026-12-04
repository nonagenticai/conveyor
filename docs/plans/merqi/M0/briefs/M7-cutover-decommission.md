---
document: merqi/briefs/M7-cutover-decommission
version: 1
status: draft
project: M7
category: project-brief
owner: release-manager
reviewer: SRO
review_date: 2027-01-15
---

# M7 — Cutover and decommission

## Outcome

The old marketing and sales applications and the remaining w2v services are retired: data is
migrated and reconciled, traffic is switched to conveyor, the drop register is signed, and live
probes prove the capability runs without the old surfaces.

## Boundary

**In:** data migration and reconciliation; traffic switch; service retirement; the drop register
sign-off; live probes and release receipts.

**Out:** any new capability; any behaviour-parity claim; a big-bang cutover without a measured
reconciliation.

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| M3/M4 acceptance evidence | which capability is live in conveyor? |
| M1's disposition register and signed drop list | what must not be migrated, and who signed it? |
| M5's retirement parity records | which w2v services are safe to stop? |
| Release receipts and live probes | what proves the deployed identity? |

## Inception units

`analysis` (the migration inventory and reconciliation plan) and `architecture` (the cutover
design). The cutover is a change-controlled event, not a build.

## Dependencies

| Relation | Issue | Why |
|---|---|---|
| blocked-by | M3 | sales capability live |
| blocked-by | M4 | marketing capability live |
| blocked-by | M5 | production capability complete |
| blocked-by | M6 | growth and CRM settled |

## Acceptance

```gherkin
Feature: the old capability is retired with evidence, not a parity claim

  @verify=M7.1
  Scenario: migrated data reconciles against the source
    Given the data selected for migration
    When the migration runs
    Then every migrated record reconciles to its source
    And the reconciliation report is published

  @verify=M7.2
  Scenario: traffic is switched and the live probe passes
    Given the conveyor capability is live
    When the traffic is switched
    Then the live probe exercises the critical flows
    And the release receipt names the deployed revision

  @verify=M7.3
  Scenario: the old applications are stopped with the drop register signed
    Given the migration and switch are complete
    When the applications are retired
    Then every dropped surface is named and signed
    And every kept surface is reachable in conveyor

  @verify=M7.4
  Scenario: the remaining w2v services are retired with parity evidence
    Given M5's retirement parity records
    When the services are stopped
    Then no used capability is lost
    And the evidence is published
```

Verify: `docs/plans/merqi/M7/reconciliation.md` (to create) — M7.1
Verify: `docs/plans/merqi/M7/release-receipt.md` (to create) — M7.2
Verify: `docs/plans/merqi/M7/drop-register-signed.md` (to create) — M7.3
Verify: `docs/plans/merqi/M5/retirement-parity.md` — M7.4

## Capabilities

Release management, operations, data migration.

## Plan

Registers when its first unit is opened, after the tranche-15 review.
