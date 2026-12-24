---
document_id: "01a2759c-eb05-727d-964d-1924571d3447"
version: 1
title: "Brief template — M0 Programme registration"
project: "M0"
unit: "M0"
category: "brief-template"
published_at: "2026-12-14T17:48:24.022007+00:00"
---

# Brief template — M0 Programme registration

Source: `docs/plans/merqi/M0-programme-registration.md` §4–§5, and the briefs it produced in
`docs/plans/merqi/M0/briefs/`. The template is the mandatory shape of a delivery brief, so every
merqi project is described the same way (P0 §4).

## Mandatory fields

Every candidate brief carries eight fields, in this order:

| Field | What it must contain |
|---|---|
| Outcome | one sentence: what is true after the project that is not true now |
| Boundary | what is out of scope, and which existing surfaces the project must not fork |
| Reuse sources | existing paths, estate services or upstream crates to analyse first, one line each with the question the analysis answers |
| Inception units | the `analysis` and `architecture` pair (below) |
| Dependencies | typed relations (`blocked-by`, `acceptance-blocked-by`, `relation`) with the issue or project and the reason |
| Acceptance | BDD Gherkin with a `@verify=<id>` per scenario and a `Verify:` line per scenario |
| Capabilities | the skills and roles the delivery needs |
| Plan | where the project's plan lives and how it is kept current |

The exemplars are `M0/briefs/M1-as-is-analysis.md` and `M0/briefs/M3-sales-capability.md`; both
carry all eight fields, a Definition of Ready with evidence for each INVEST letter, and a session
starter pointing at `M0/session-playbook.md` §M<key>. The project-brief output category's own
required headings (`seed/output-standard.json` `templates.project-brief`) match these fields
exactly, so a brief that satisfies P0 §4 satisfies the output standard.

## Inception units

Each project starts with an **analysis** unit and an **architecture** unit (P0 §5,
`M0-programme-registration.md` §5):

- **Analysis:** current state; reuse inventory with `path:symbol`; contract and licence constraints;
  the build-vs-reuse decision per candidate; risks. M1 is the exemplar: its outputs are the
  capability inventory, disposition register, duplication map and measured baselines
  (`M0/analysis-plan.md` §3).
- **Architecture:** aggregates, tables, actions, modules, integrations, a decision record and
  acceptance; the PSA/HLD/SD artefacts its ADM phase and plateau require; a live
  `architecture_contract` or an explicit `pending #<issue>`.

A project without both published is an **inception gap**, and its build units are not claimed. This
is the gate that keeps a delivery project from starting on an unvalidated design. M2 is the
increment-level architecture unit for M3, M4, M5A–M5C and M6; M5T is the documented exception under
D10 (2026-12-06), authorised for definition/SAFe work before the M2 gate.

## Plan

Each brief's Plan section names its plan path and the registration rule. A candidate project is
registered only when its first unit is opened, because `docs/design/scripts/check-coverage.cjs`
refuses a non-built project with no open unit; a placeholder issue is never used
(`M0-programme-registration.md` §8). Today the seed rows exist for M0 (issue #1513), M5T (issue
#1725) and M5V (issue #1749); the other candidates register when their first unit exists. The
session that opens a project follows `M0/session-playbook.md`: the start gate, the first-unit recipe
and the project card. M0 itself is the template's evidence that the shape is usable: its own plan is
`docs/plans/merqi/M0-programme-registration.md` and its acceptance is §9 of that plan.
