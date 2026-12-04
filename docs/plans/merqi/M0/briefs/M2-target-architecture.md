---
document: merqi/briefs/M2-target-architecture
version: 1
status: draft
project: M2
category: project-brief
owner: programme-architect
reviewer: SRO
review_date: 2027-01-15
---

# M2 — Target architecture and dependency decisions

## Outcome

A live architecture contract and the typed architecture artefacts exist for the merqi capability:
the action families and data model it adds, the Gemba Walk Marketing/Sales rooms and routes, and
the recorded decisions on the CRM, the growth/control-service boundary, the media dependency and
licensing/metering.

## Boundary

**In:** TOGAF ADM A–F artefacts (PSA/HLD/SD sets) produced through the modeller skills; the
`architecture_contract`; the dependency decisions; the Gemba destination map.

**Out:** implementation, migrations, UI code. The contract is the design; the build is M3–M6.

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| M1's inventory and disposition register | what must the design carry, and what is dropped? |
| The conveyor primitives (cards, runs, procedures, approvals, documents, memory) | which new aggregates are genuinely new? |
| `analyse.*`, `media.*`, `produce.*`, `decks.*`, `youtube.*`, `webscraper.*` | which capability rides on them unchanged? |
| `docs/design/GEMBA-WALK-SPEC.md` §3, §4.1, §13 | which rooms/routes and what the completeness gate requires |
| `docs/plans/T9-architecture-capability.md` | the artefact standard and Phase-G compliance |
| The CRM fork and its SSO overlay | fork depth priced |

## Inception units

`analysis` (the current-state design rationale) and `architecture` (the contract and artefacts).
A project without both published has an inception gap; no build unit is claimed.

## Dependencies

| Relation | Issue | Why |
|---|---|---|
| blocked-by | M0 | the definition set |
| blocked-by | M1 | the measured current state and signed drops |
| blocks | M3, M4, M5, M6 | no delivery project starts without a live contract |
| related | the CRM decision | carried into M6's inception |

## Acceptance

```gherkin
Feature: the capability has a design the build can be held to

  @verify=M2.1
  Scenario: the architecture contract is live and fits the blueprint
    Given the M0 blueprint delta
    When the contract is approved
    Then it names the aggregates, actions, modules and integrations
    And a deviation is a decision record, not a silent fork

  @verify=M2.2
  Scenario: the required artefacts are typed and valid
    Given the ADM phase and plateau
    When the artefacts are published
    Then each is a typed architecture_artifact row with its document
    And check-modelling-skills passes for the plan

  @verify=M2.3
  Scenario: the Gemba Marketing and Sales destinations are designed
    Given the walk spec's role and building map
    When the destination map is published
    Then each new capability screen has a room and a route
    And the completeness-gate obligations are recorded

  @verify=M2.4
  Scenario: each external dependency has a recorded decision
    Given the reuse and dependency map
    When the design is approved
    Then each dependency is keep, replace or drop, with the reason and the contract
```

Verify: `python3 -I scripts/ci/check-modelling-skills.py --plan docs/plans/merqi/M2-target-architecture.md --require-model` — M2.2 (the plan is created by the project)
Verify: `test -f docs/plans/merqi/M2/architecture-design.md` — M2.1
Verify: `test -f docs/plans/merqi/M2/gemba-destination-map.md` — M2.3
Verify: `test -f docs/plans/merqi/M2/dependency-decisions.md` — M2.4

## Capabilities

Architecture (TOGAF), modelling (ArchiMate/UML/BPMN), programme architecture.

## Plan

`docs/plans/merqi/M0/blueprint-delta.md`; the project registers when its first unit is opened.
