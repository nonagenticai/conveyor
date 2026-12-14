---
document: merqi/briefs/M5C-website-review-redesign
version: 1
status: draft
project: M5C
category: project-brief
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
---

# M5C — Website review and redesign

## Outcome

A website review and redesign runs as governed conveyor work: the `website_review`, `web_design`,
`web_design_v2`, `cro_audit` and `seo_audit` blueprints resolve to registered actions and
database-resident procedures, and the deliverables — a review report and a redesign
specification/mockup — are stored as conveyor documents with their evidence. No live website is
modified, deployed or cut over (D7).

## Boundary

**In:** the website-family blueprint phases and their action wiring; the review report, the
redesign specification/mockup and the CRO/SEO findings as documents; the converted orchestrator
website stages; the evidence sources (`analyse.site`, `analyse.app`, `analyse.content`,
`webscraper.*`, `media.render_html` where a mockup needs it).

**Out:** editing, deploying or cutting over any live website; a CMS integration; external
publishing (D7); the content creation tools (M5A); the non-website analysis procedures (M5B); a new
client or destination.

> **Amended 2026-12-13 by D82 (SPEC_V2 §15.1).** The "never deploys" boundary is narrowed to what
> this project owns: M5C still edits, deploys and cuts over nothing. Website **content** authoring
> and publication are the web-presence project W1's, into a separate shared harness the conveyor
> does not own. D7's video/render exclusion stands (D84); the publishing boundary moved, the
> content scope did not.

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| `crates/produce/blueprints/` (`website_review`, `web_design`, `web_design_v2`, `cro_audit`, `seo_audit`) | which phases exist, and which action does each require? |
| `analyse.site`, `analyse.app`, `analyse.content` | which review evidence is already an action? |
| `webscraper.*` | which site and competitor evidence is already available? |
| `media.render_html` | how is a mockup rendered without a deployment? |
| `docs/plans/05-W2V-ABSORPTION.md` §dispositions | the old website-redesign service is out; which blueprint replaces it? |
| `M0/decisions/D7…`, `D8…` | the document-only deliverable and the project split |

## Inception units

`analysis` (the website-family blueprint phases, their evidence sources and the old service's
used capability) and `architecture` (the review/redesign design against M2's contract).

## Dependencies

| Relation | Issue | Why |
|---|---|---|
| blocked-by | M2 | the contract that owns the actions, procedures and document types |
| related | M4 (acceptance) | marketing consumes the review and redesign outputs |
| related | M5A, M5B | shared action and procedure conventions; no shared file or unit |
| related | M7 | the old website-redesign service retires only with parity evidence |

## Acceptance

```gherkin
Feature: website review and redesign produce documents, never a live change

  @verify=M5C.1
  Scenario: a website review runs and stores its report
    Given a target website and the review blueprint
    When the review procedure runs
    Then every phase resolves to a registered action
    And the review report document names its findings and evidence sources

  @verify=M5C.2
  Scenario: a redesign specification is produced as a document
    Given a reviewed website
    When the redesign procedure runs
    Then the redesign specification/mockup is stored and versioned as a conveyor document
    And no live website is modified, deployed or cut over

  @verify=M5C.3
  Scenario: the CRO and SEO analyses carry their evidence
    Given the review findings
    When the CRO and SEO procedures run
    Then each recommendation names the evidence it rests on
    And an unmeasured claim is marked unmeasured

  @verify=M5C.4
  Scenario: the website procedures are database-resident and document-only
    Given the orchestrator website inventory
    When the conversion is complete
    Then each stage and step is a procedure or knowledge row
    And the procedures declare document effects with no deployment action
```

Verify: `docs/plans/merqi/M5C/acceptance/review-report.md` (to create) — M5C.1
Verify: `docs/plans/merqi/M5C/acceptance/redesign-spec.md` (to create) — M5C.2
Verify: `docs/plans/merqi/M5C/acceptance/cro-seo.md` (to create) — M5C.3
Verify: `docs/plans/merqi/M5C/procedure-conversion.md` (to create) — M5C.4

## Capabilities

Solution architecture, Rust delivery, web analysis, BPMN/procedure authoring.

## Plan

`docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md`; the project registers when its first
unit is opened, after the tranche-14 review. The deliverable is the document; a deployment is a
separate owner decision and is not in this increment.

Session starter: `docs/plans/merqi/M0/session-playbook.md` §M5C — the first unit, skills and
registration.
