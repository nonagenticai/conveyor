---
document: merqi/briefs/M5B-content-analysis
version: 1
status: draft
project: M5B
category: project-brief
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
---

# M5B — Content analysis (QC, performance, research)

## Outcome

Content analysis runs as governed conveyor work: produced assets are quality-checked
(`produce.qc`), campaign performance is analysed from the records the campaign already holds, and
audience/market research uses the existing scraping and analysis actions — all as registered actions
and database-resident procedures that store their findings and evidence as conveyor documents. The
three analysis domains D7 fixes (production QC, campaign performance, audience/market research) are
delivered; no second analytics store or client is built.

## Boundary

**In:** `produce.qc` and its schema/effect; the analysis procedures and the converted orchestrator
analysis stages; `analyse.*` (`analyse.content` is registered) and `webscraper.*`; the campaign
performance read (from programme, campaign, run, card and channel records the design confirms); the
analysis blueprints (`app_review`, `growth_bundle`, `marketing_scorecard`, `audit_video`) as M1
measures their phases; the documents that hold the findings.

**Out:** content creation tools (M5A); the website review and redesign blueprints (M5C); external
channel integrations or publishing (D7); a second analytics/event store or a client-side dashboard;
invented performance data where no source exists.

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| `analyse.*` (app, brand, content, report, site, video) | which analysis is already an action, and which output does it store? |
| `webscraper.*` | which research inputs are already available? |
| `produce.qc` (absent) and the blueprint quality phases | what does QC check, on which artefact, and what does it record? |
| The sixteen blueprints' analysis set | which analysis procedure must convert, and which is deferred or already carried by `analyse.*`? |
| Campaign, run, card and channel records | which performance facts exist in conveyor, and which are unmeasured? |
| `docs/plans/05-W2V-ABSORPTION.md` §dispositions | which analysis services are absorbed or out? |
| `M0/decisions/D7…`, `D8…`, `D9…` | the analysis scope, the project split and the operating control |

## Inception units

`analysis` (the analysis capability, its data sources and the orchestrator analysis inventory) and
`architecture` (the analysis design against M2's contract).

## Dependencies

| Relation | Issue | Why |
|---|---|---|
| blocked-by | M2 | the contract that owns the analysis actions, procedures and document types |
| related | M5A | QC checks the artefacts M5A produces |
| related | M4 (acceptance) | marketing consumes the performance and research outputs |
| related | M7 | analysis services retire only with parity evidence |

## Acceptance

```gherkin
Feature: content analysis is governed, evidenced and stored as documents

  @verify=M5B.1
  Scenario: the QC action is registered and records findings
    Given a produced asset and the QC criteria
    When produce.qc runs
    Then the QC findings are recorded against the asset
    And the result is reachable from the campaign record

  @verify=M5B.2
  Scenario: an analysis procedure runs end to end
    Given a published analysis blueprint in the v1 scope
    When its procedure runs
    Then every phase resolves to a registered action
    And the run stores its analysis document with its evidence

  @verify=M5B.3
  Scenario: campaign performance is analysed from recorded facts
    Given a campaign with recorded runs, cards and outcomes
    When the performance analysis runs
    Then the document names its data sources and the window
    And no figure is reported without a source

  @verify=M5B.4
  Scenario: audience and market research uses the existing actions
    Given a research question
    When the research procedure runs
    Then webscraper.* and analyse.* supply the evidence
    And the result is stored as a document with its sources

  @verify=M5B.5
  Scenario: the analysis procedures are database-resident
    Given the orchestrator analysis inventory
    When the conversion is complete
    Then each analysis stage and step is a procedure or knowledge row
    And no analysis definition remains hardcoded in an application
```

Verify: `docs/plans/merqi/M5B/acceptance/qc.md` (to create) — M5B.1
Verify: `crates/produce/tests/` (to create) — M5B.2
Verify: `docs/plans/merqi/M5B/acceptance/performance.md` (to create) — M5B.3
Verify: `docs/plans/merqi/M5B/acceptance/research.md` (to create) — M5B.4
Verify: `docs/plans/merqi/M5B/procedure-conversion.md` (to create) — M5B.5

## Capabilities

Solution architecture, Rust delivery, analysis pipelines, evidence standards.

## Plan

`docs/plans/merqi/M0/briefs/M5B-content-analysis.md`; the project registers when its first unit is
opened, after the tranche-14 review. Where a performance source does not exist, the analysis says
`unmeasured`; it never invents one.

Session starter: `docs/plans/merqi/M0/session-playbook.md` §M5B — the first unit, skills and
registration.
