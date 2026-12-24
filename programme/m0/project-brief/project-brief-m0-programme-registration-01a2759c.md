---
document_id: "01a2759c-f270-703a-9c30-b88fd68c288d"
version: 1
title: "Project brief — M0 Programme registration"
project: "M0"
unit: "M0"
category: "project-brief"
published_at: "2026-12-14T17:48:28.030923+00:00"
---

# Project brief — M0 Programme registration

M0 is the programme-level unit; its brief follows the P0 §4 template it defines (`M0-programme-registration.md` §4).

## Outcome

The merqi consolidation increment is registered in the `conveyor-buildout` programme and its
definition set is published and adopted: mandate, programme brief, blueprint delta, projects
dossier, tranche plan, governance, stakeholder profiles, reuse and dependency map, as-is evidence
register, analysis plan, project briefs, decision register and session playbook. After M0, M1 and M2
can be claimed; before it, none can (`M0-programme-registration.md` §1–§3).

## Boundary

**In:** the definition set; the M0 seed row with issue #1513; tranches 14–16; the
`merqi-definition`/`merqi-proposed`/`merqi-built` output classes; the decision register D1–D11; the
session playbook.

**Out:** building the capability; any aggregate, table, action-family or RLS decision (M2's); benefit
profiles before a measured baseline (P0 §6); a new UI client or walk room (D5); changes to the four
applications (D4); cutover, migration or decommission; private hosts, credentials or repository paths.

## Reuse sources

| Source | Question it answers |
|---|---|
| P0's blueprint and §4/§5/§6/§7 | the template, inception standard and benefit rule M0 applies |
| `docs/plans/05-W2V-ABSORPTION.md` | which w2v components are absorbed, out or owed |
| `docs/design/GEMBA-WALK-SPEC.md` §3, §4.1 | the walk's marketing/sales surfaces and honest gate |
| `seed/programme.json`, `seed/programme-definition.json` | the 53 existing projects and tranches 0–13 |
| `seed/output-standard.json` | the category templates and merqi output classes |
| `docs/design/data/actions.json` | the measured action inventory M2 reuses |

## Inception units

M0's own inception pair is the increment-level analysis and architecture:

- **Analysis:** `M0/analysis-plan.md` (M1's method) and `M0/as-is-evidence-register.md` (measured vs
  unverified facts). M1 executes this analysis for the five sources.
- **Architecture:** `M0/blueprint-delta.md` (amends P0's blueprint, does not replace it), with
  `M0/owner-vision-coverage.md` and `M0/autonomy-governance-coverage.md`; M2 produces the contract.

A brief without both is an inception gap and its build units are not claimed (§5).

## Dependencies

| Relation | Target | Why |
|---|---|---|
| blocks | M1, M2 | they start from the definition set and analysis plan |
| blocks (via M2) | M3, M4, M5A, M5B, M5C, M6 | the design gate (D6) |
| relation | M5T (#1725), M5V (#1749) | seed rows today; M5T's definition unit is authorised by D10 |
| none | upstream | M0 depends on no project |

## Acceptance

From §9: the pack lands with frontmatter, `Programme project:` lines and doctrine; M0 is registered
with issue #1513 and tranches 14–16 exist with no benefit row; the merqi output classes pass
`check-output-standard.py`; `00-INDEX.md` and `build-docs.py --check` are green; the playbook and
decision register are asserted by the acceptance test; the owner accepts the set at the tranche-14
review, and only then are M1/M2 units created.

## Capabilities

Programme management, project management, business analysis and architecture (M0 frontmatter), delivered with MSP, TOGAF ADM, SAFe and BDD under the skills named in `M0/governance.md` §3.

## Plan

`docs/plans/merqi/M0-programme-registration.md`; project row `01a249bc-6ac5-7a1d-afc3-1dca46207ebf`
(`programme.json` `/projects[4]`), tranche 14, issue #1513, `measured_status: proposed`; the
operational start sequence is `M0/session-playbook.md`.
