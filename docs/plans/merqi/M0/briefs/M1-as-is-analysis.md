---
document: merqi/briefs/M1-as-is-analysis
version: 1
status: draft
project: M1
category: project-brief
owner: business-analyst
reviewer: SRO
review_date: 2027-01-15
---

# M1 — As-is capability audit

## Outcome

An evidenced capability inventory and disposition register exist for the sales application, the
marketing application, the growth application, the CRM and the w2v stack, with the duplication map
and the measured benefit baselines, so M2 designs from facts instead of from the old applications'
own claims. The four repositories are **read-only inputs** (D4): no runtime dependency, no
decommission, no traffic change. The audit also measures the CRM facts and growth surfaces actually
used, confirms or corrects the autonomy/RACI coverage in
`M0/autonomy-governance-coverage.md`, and inventories the w2v orchestrator's procedure set (D2).

## Boundary

**In:** read-only inventory of the five sources; evidence gathering; the disposition register; the
duplication map; the baselines; the signed drop list.

**Out:** any code change, migration, decommission or live traffic change; any build unit; any
re-architecture. The audit reads and records; it does not fix.

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| `docs/plans/05-W2V-ABSORPTION.md` | which w2v capabilities are absorbed, out, or still owed? |
| `crates/produce/{src/manifest.rs,blueprints/}` | which blueprints map to marketing/sales deliverables? |
| `docs/design/GEMBA-WALK-SPEC.md` §3, §4.1 | which department surfaces the walk expects |
| The five in-scope applications | every route, worker, table, screen, integration |
| The CRM and growth application's used facts | which CRM objects, fields and writes do sales, marketing and growth actually use, and which governance surfaces are used? (D4) |
| `M0/autonomy-governance-coverage.md` | which growth/RACI claims are already covered, partial or absent in conveyor? |
| The w2v orchestrator's procedures | which stage/step, project-type and deliverable definitions must convert to conveyor procedures and knowledge? (D2) |
| Logs, row counts, licence/metering records | which surfaces are actually used |
| `M0/analysis-plan.md` | the method and taxonomy this project follows |

## Inception units

This project **is** the analysis inception: its outputs are the current-state and reuse half of P0
§5. Its architecture unit is M2.

## First unit — the content and production slice

The first unit is deliberately focused: it inventories `crates/produce` (the manifest and sixteen
blueprints), the unresolved phases and their actions,
`produce.*`/`media.*`/`analyse.*`/`decks.*`/`youtube.*`/`webscraper.*`, the website blueprints, the
licensing and metering of stills and audio, and the `w2v_orchestrator` procedure set. It publishes
the first partial capability inventory, disposition rows and baselines for those sources. The sales,
marketing, growth and CRM sources follow in later units. The acceptance below applies when the
project completes; the first unit's evidence is a subset and never claims an unread source.

## Dependencies

| Relation | Issue | Why |
|---|---|---|
| blocked-by | M0 | the definition set and the analysis plan |
| blocks | M2 | the current state and dispositions M2 designs from |

## Acceptance

```gherkin
Feature: the audit answers what exists and what it is worth

  @verify=M1.1
  Scenario: every surface is inventoried with a source
    Given the five in-scope sources
    When the inventory is published
    Then every route, worker, table and screen has a row and a source or unverified

  @verify=M1.2
  Scenario: every capability has a signed disposition
    Given the inventory
    When the register is published
    Then every capability is keep, refactor, drop, reuse or unknown
    And every drop is signed by the owner

  @verify=M1.3
  Scenario: duplication is mapped across applications
    Given the overlapping applications
    When the duplication map is published
    Then every duplicated capability names its copies and their differences

  @verify=M1.4
  Scenario: baselines are measured, not assumed
    Given the candidate measures
    When the baselines are published
    Then each has a value, method, window and source, or is marked unmeasured
```

Verify: `test -f docs/plans/merqi/M1/capability-inventory.md` — M1.1
Verify: `test -f docs/plans/merqi/M1/disposition-register.md` — M1.2
Verify: `test -f docs/plans/merqi/M1/duplication-map.md` — M1.3
Verify: `test -f docs/plans/merqi/M1/benefit-baselines.md` — M1.4

## Capabilities

Business analysis, programme management (benefits), architecture analysis.

## Plan

`docs/plans/merqi/M0/analysis-plan.md`; the project registers when its first unit is opened.

Session starter: `docs/plans/merqi/M0/session-playbook.md` §M1 — the first unit, skills and
registration.
