---
document: merqi/briefs/M2-target-architecture
version: 2
status: draft
project: M2
category: project-brief
owner: programme-architect
reviewer: SRO
review_date: 2027-01-15
---

# M2 — Full capability design

## Outcome

One live architecture contract and its typed artefacts exist for the whole merqi capability: every
marketing and sales flow; the typed lead/contact/company card model and its pipeline board; the
content creation (M5A), content analysis (M5B) and website review/redesign (M5C) tools and the
converted w2v procedures; the client-surface reuse map; the action families, data model, procedures,
licence gates and the per-programme budget; and any autonomy-governance gap the coverage note
confirms. The design is validated by fresh agents and approved before any implementation unit is
claimed (D6).

## Boundary

**In:** TOGAF ADM A–F artefacts (PSA/HLD/SD sets) through the modeller skills; the
`architecture_contract`; the full capability design (flows, destinations, action families,
aggregates/tables, procedures, tools, schemas, licence gates, the per-programme budget); the
client-surface reuse map; the input-only dependency confirmation; the fresh-agent validation
evidence.

**Out:** implementation, migrations, UI code, new walk rooms (D5), new org units (D5), any Twenty or
growth runtime (D4), and any implementation decision — the owner decides after the validation (D6).

**Owner directions (2026-12-04).** D4: the four repositories are read-only inputs and conveyor takes
no runtime dependency; Twenty/growth default to no and reopen only on a measured M1 case. D5:
Marketing/Sales are work plus role presets, with no departments/jobs/positions and no walk rooms; a
lead is a typed card with linked contact/company cards; campaigns ride the existing Portfolio & plan
destinations. D6: M1 first, then this one full design, then fresh-agent validation and the owner's
implementation decision. D2: the w2v tools plus database-resident converted procedures and
knowledge. D7: v1 content scope (text/documents, stills, audio, website review/redesign; documents
only), amended in part by D10 (2026-12-06): video/render is in v1 through the tenant-registered
external provider, `media.generate_video` is delivered by M5T, and `produce.render` is deferred to
the M5V project (#1749) under CR-M5T-004. D8: the three content projects M5A–M5C. D9: autonomous
generation with audit and a per-programme budget.

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| M1's inventory and disposition register | what must the design carry, and what is dropped? |
| The conveyor primitives (typed cards, custom fields, trace links, boards, programmes, WBS, approvals, documents) | which new aggregates are genuinely new, and which gaps (`M0/autonomy-governance-coverage.md`) must be closed? |
| `analyse.*`, `media.*`, `produce.*`, `decks.*`, `youtube.*`, `webscraper.*` | which capability rides on them unchanged? |
| `docs/design/GEMBA-WALK-SPEC.md` §3, §4.1, §13 | which existing destinations and role presets carry the work, and what the completeness gate requires |
| `docs/plans/T9-architecture-capability.md` | the artefact standard and Phase-G compliance |
| `M0/decisions/D4…`, `D5…`, `D6…`, `D7…`, `D8…`, `D9…`, `D10…`, `M0/autonomy-governance-coverage.md` | the fixed posture, operating model, delivery gate, content split, budget control, tool estate and measured coverage |

## Inception units

`analysis` (the current-state design rationale) and `architecture` (the contract and artefacts).
A project without both published has an inception gap; no build unit is claimed.

## Dependencies

| Relation | Issue | Why |
|---|---|---|
| blocked-by | M0 | the definition set |
| blocked-by | M1 | the measured current state and signed drops |
| blocks | M3, M4, M5A, M5B, M5C | no delivery project starts without a live contract and the owner's implementation decision |
| related | M6 | only if M1 confirms an autonomy-governance gap that the design cannot close |

## Acceptance

```gherkin
Feature: the capability has one design the build can be held to

  @verify=M2.1
  Scenario: the architecture contract is live and fits the blueprint
    Given the M0 blueprint delta and the M1 evidence
    When the contract is approved
    Then it names the flows, aggregates, actions, modules, integrations, tools, licence gates and
      the per-programme budget enforcement
    And a deviation is a decision record, not a silent fork

  @verify=M2.2
  Scenario: the required artefacts are typed and valid
    Given the ADM phase and plateau
    When the artefacts are published
    Then each is a typed architecture_artifact row with its document
    And check-modelling-skills passes for the plan

  @verify=M2.3
  Scenario: every capability screen reuses an existing destination
    Given the walk spec's role presets and the existing Portfolio & plan routes
    When the client-surface map is published
    Then every capability screen names an existing apps/web or walk destination
    And no new walk room or GEMBA spec amendment is proposed

  @verify=M2.4
  Scenario: the input-only dependency posture is confirmed
    Given the four input repositories and the coverage note
    When the design is approved
    Then no runtime dependency on sales, marketing, growth or Twenty is introduced
    And any reopen has a measured M1 case and a recorded decision

  @verify=M2.5
  Scenario: a fresh agent validates the design before implementation
    Given the completed design and its artefacts
    When the independent verifier runs
    Then the verdict is recorded as evidence in the design pack
    And the owner's implementation decision follows the verdict
```

Verify: `docs/plans/merqi/M2/architecture-design.md` — To contain: the contract version and its approval, the flows, aggregates, actions, modules, integrations, tools, licence-gate and per-programme-budget sections, and the input-only confirmation; an empty file fails — M2.1
Verify: `python3 -I scripts/ci/check-modelling-skills.py --plan docs/plans/merqi/M2-target-architecture.md --require-model` — M2.2
Verify: `docs/plans/merqi/M2/client-surface-map.md` — To contain: one row per capability screen, each naming an existing `apps/web` or walk destination, and no new walk room; an empty file fails — M2.3
Verify: `docs/plans/merqi/M2/dependency-decisions.md` — To contain: the input-only confirmation for each of the four repositories and a recorded reopen decision for any measured M1 case; an empty file fails — M2.4
Verify: `docs/plans/merqi/M2/design-validation.md` — To contain: the independent verifier's verdict, its evidence and the owner's implementation decision; an empty file fails — M2.5

## Definition of ready

- [ ] **Independent** — the design's artefacts are this project's own files; it reads M1's published inventory by reference, lands no build code and touches no M5T or M5V lane file (#1725, #1749).
- [ ] **Negotiable** — the outcome (one live contract and typed artefacts the build is held to) is fixed; artefact family, model keys and section placement are settled at delivery.
- [ ] **Valuable** — the design is the gate every implementation unit is held to (D6) and the evidence the owner's implementation decision rests on.
- [ ] **Estimable** — baseline `M1`'s published inventory; the five artefact families and their gates are named in the acceptance above.
- [ ] **Small** — one brief, one design unit, one PR; no implementation, migration or UI code.
- [ ] **Testable** — every scenario carries a `@verify` id, and every artefact `Verify:` line asserts named content, so an empty file fails.

## Capabilities

Architecture (TOGAF), modelling (ArchiMate/UML/BPMN), programme architecture.

## Plan

`docs/plans/merqi/M0/blueprint-delta.md`; the project registers when its first unit is opened.

Session starter: `docs/plans/merqi/M0/session-playbook.md` §M2 — the first unit, skills and
registration.
