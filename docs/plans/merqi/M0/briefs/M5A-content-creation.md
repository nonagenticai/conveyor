---
document: merqi/briefs/M5A-content-creation
version: 1
status: draft
project: M5A
category: project-brief
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
---

# M5A — Content creation (text, stills, audio)

## Outcome

A tenant's content creation runs as governed conveyor work: text and documents, still images and
audio/voice are produced by registered actions and database-resident procedures under a campaign
programme, the artefacts land as conveyor documents, and paid generation is metered against the
programme's budget. The `w2v_orchestrator`'s production procedures — stage and step definitions,
project types, deliverable templates and blueprint bindings — are converted to conveyor procedures,
knowledge and artefacts (D2); nothing remains hardcoded in an application. Video/render is in v1
under D10 through the tenant-registered external provider; `produce.render` is delivered by the
M5V project (#1749, CR-M5T-004), which produces this project's video deliverables.

## Boundary

**In:** `produce.still` and its schema/effect; the text and document path (`produce.script`,
`decks.render`, the unresolved `produce.brief`/`produce.asset`/`produce.storyboard` phases and the
`produce.deliver` phase as measured by M1); the audio path (`produce.speech`, `media.*`); the
converted production procedures and knowledge rows; the per-programme budget enforcement; the
documents that hold the artefacts.

**Out:** `produce.render` (deferred to M5V, #1749, under CR-M5T-004) and video production (M5V); the content analysis tools (M5B); website
review/redesign (M5C); the marketing/sales domain actions (M3/M4); resurrecting the orchestrator
service or the Studio SPA; external publishing (D7); a second run store, scheduler or document
store.

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| `crates/produce/src/manifest.rs` + `crates/produce/blueprints/` | which blueprint phases are production phases, and which are unresolved? |
| `produce.script`, `produce.speech`, `decks.render`, `media.*` | which phase already has its action, and which render/audio primitive is reused? |
| `docs/plans/05-W2V-ABSORPTION.md` §dispositions | what is out, what is absorbed, and what remains owed? |
| The w2v orchestrator's production procedures (M1 inventory) | which stage/step/project-type/template definitions must convert to procedures and knowledge? |
| Per-tenant licensing and usage records in the old stack | how are paid stills and audio gated and metered now? |
| `M0/decisions/D7…`, `D8…`, `D9…` | the v1 scope, the project split and the budget control |

## Inception units

`analysis` (the production gap, the unresolved phases and the orchestrator procedure inventory) and
`architecture` (the production design against M2's contract, including the budget enforcement).

## Dependencies

| Relation | Issue | Why |
|---|---|---|
| blocked-by | M2 | the contract that owns the action families, procedures and budget field |
| blocks | M3, M4 (acceptance) | paid generation must be gated and metered before those flows complete |
| related | M5B, M5C | shared action and procedure conventions; no shared file or unit |
| related | M7 | the v1 production services retire here, with parity evidence |

## Acceptance

```gherkin
Feature: content creation runs as governed conveyor work

  @verify=M5A.1
  Scenario: the still-image action is registered
    Given the blueprint manifest and its unresolved production phases
    When the production actions are added
    Then produce.still is in the registry with an input schema and a declared effect
    And the manifest phase that needs it resolves

  @verify=M5A.2
  Scenario: a text/document production procedure runs end to end
    Given a published production blueprint in the v1 scope
    When its procedure runs
    Then every phase resolves to a registered action
    And the run stores its documents on the campaign work

  @verify=M5A.3
  Scenario: the audio path produces its asset
    Given a content brief that needs narration
    When the audio procedure runs
    Then the speech asset is produced through the registered audio action
    And the asset is recorded as a conveyor artefact with its cost

  @verify=M5A.4
  Scenario: the orchestrator's production procedures are database-resident
    Given the orchestrator procedure inventory
    When the conversion is complete
    Then each stage, step, project type, template and blueprint binding is a procedure or
      knowledge row
    And no production definition remains hardcoded in an application

  @verify=M5A.5
  Scenario: paid generation respects the programme budget
    Given a campaign programme with a spend budget
    When a paid generation runs within the budget
    Then it proceeds and the usage is recorded against the programme
    When it would cross the budget
    Then the server refuses before the spend or requires a person's approval
```

Verify: `crates/actions/tests/registry.rs` (to update) — M5A.1
Verify: `crates/produce/tests/` (to create) — M5A.2
Verify: `docs/plans/merqi/M5A/acceptance/audio.md` (to create) — M5A.3
Verify: `docs/plans/merqi/M5A/procedure-conversion.md` (to create) — M5A.4
Verify: `docs/plans/merqi/M5A/acceptance/budget.md` (to create) — M5A.5

## Capabilities

Solution architecture, Rust delivery, media pipelines, licensing and metering.

## Plan

`docs/plans/merqi/M0/briefs/M5A-content-creation.md`; the project registers when its first unit is
opened, after the tranche-14 review. `produce.render` and video production remain the honest gate
(D7) and are not acceptance claims.

Session starter: `docs/plans/merqi/M0/session-playbook.md` §M5A — the first unit, skills and
registration.
