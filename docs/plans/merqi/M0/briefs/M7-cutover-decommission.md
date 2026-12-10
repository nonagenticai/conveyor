---
document: merqi/briefs/M7-cutover-decommission
version: 2
status: draft
project: M7
category: project-brief
owner: release-manager
reviewer: SRO
review_date: 2027-01-15
---

# M7 — w2v service retirement

## Outcome

The remaining w2v services whose capability is live in conveyor are retired with measured parity
evidence. The old sales, marketing, growth and Twenty applications are **left untouched** (D4): no
data migration, no traffic switch, no decommission, no operational change. Video/render is in v1
(D10): `produce.render` is deferred to the M5V project (#1749) under CR-M5T-004, so a video/render
service is retired by this project only when the M5V render path measures parity; until then its
retirement is a separate decision.

## Boundary

**In:** the retirement parity check per service; the retirement sequence; release receipts and live
probes proving the conveyor path; the evidence record.

**Out:** migrating or decommissioning the sales, marketing, growth or Twenty applications; any
traffic switch of those applications; any behaviour-parity claim; a big-bang retirement without a
measured parity check.

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| M5A–M5C's retirement parity records | which v1 w2v services are safe to stop? |
| M1's disposition register and signed drop list | what must not be migrated, and who signed it? |
| M3/M4/M5A–M5C acceptance evidence | which capability is live in conveyor? |
| Release receipts and live probes | what proves the deployed identity? |

## Inception units

`analysis` (the retirement inventory and parity plan) and `architecture` (the retirement design).
The retirement is a change-controlled event, not a build.

## Dependencies

| Relation | Issue | Why |
|---|---|---|
| blocked-by | M5A, M5B, M5C | the v1 content capability must be complete in conveyor |
| related | M3, M4 | the flows that consume the retired production path |
| related | M2 | the contract that names the replacement actions |

## Acceptance

```gherkin
Feature: the remaining w2v services retire with evidence, not a parity claim

  @verify=M7.1
  Scenario: a retired w2v service has measured capability parity
    Given a service proposed for retirement
    When the parity check runs
    Then every used capability it served is reachable in conveyor
    And the retirement is recorded with its evidence

  @verify=M7.2
  Scenario: the old sales, marketing, growth and Twenty applications are untouched
    Given the programme's input-only posture (D4)
    When the retirement completes
    Then no deployment, repository or traffic of the four applications is changed
    And the evidence records the unchanged state

  @verify=M7.3
  Scenario: a retired service has a release receipt and a live probe
    Given a service approved for retirement
    When it is stopped
    Then the live probe exercises the conveyor replacement
    And the release receipt names the deployed revision
```

Verify: `docs/plans/merqi/M7/retirement-parity.md` (to create) — M7.1
Verify: `docs/plans/merqi/M7/untouched-evidence.md` (to create) — M7.2
Verify: `docs/plans/merqi/M7/release-receipt.md` (to create) — M7.3

## Capabilities

Release management, operations, service retirement.

## Plan

Registers when its first unit is opened, after the tranche review. If M5A–M5C retire every v1
service this project names, it closes with the retirement evidence and no separate cutover.

Session starter: `docs/plans/merqi/M0/session-playbook.md` §M7 — the first unit, skills and
registration.
