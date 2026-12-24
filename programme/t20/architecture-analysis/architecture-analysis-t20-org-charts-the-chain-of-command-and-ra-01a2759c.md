---
document_id: "01a2759c-8505-7480-a4f9-642aadcacc0b"
version: 1
title: "Architecture analysis — T20 Org charts, the chain of command and RACI"
project: "T20"
unit: "T20"
category: "architecture-analysis"
published_at: "2026-12-14T17:48:03.148299+00:00"
---

# Architecture analysis — T20 Org charts, the chain of command and RACI

## Current state

Measured by the plan at `main@831e63929` (2026-11-30), restated in `docs/plans/T20/inception-analysis.md`:

| Part | State | Evidence |
|---|---|---|
| Reporting line | absent | `department(id, parent_id)` is a tree with no seats (`migrations/0001_platform.sql:60`); `job_binding` has no scope or parent (`migrations/0040_organisation.sql:162`) |
| Position-scoped authority | absent | `job_authority(tenant_id, meta_role, action, allowed)` keys on a role kind (`migrations/0095_job_authority.sql:23`); gate `Scope::granted_to` (`crates/actions/src/spec.rs:548`) reached from `precheck` (`crates/actions/src/invoke.rs:1120`) |
| RACI | absent | `grep -rn "raci" migrations/ crates/` returns zero |
| Separation of duties | one column | `development_project.implementer_id` (`migrations/0068_development_project.sql:46`) |
| Escalation | prose only | SPEC_V2 §6.6 rule 6; `charter.escalation_path` free text (§4.2) |
| Scope chain | exists | `programme` → `project.programme_id` → `wbs_node(kind='work_package')` → `card` → `run` |
| Delegation vocabulary | one precedent | `meeting_attendance.delegated_from` |
| UI | absent | `/organisation` lists jobs; no chart, no RACI (`docs/design/GEMBA-WALK-SPEC.md:75`) |

## Options considered

The inception analysis weighs the alternatives per decision.

1. **Chart structure.** Keep the `department` tree and add holder columns (fails: the tree has no seats, so it cannot carry authority, delegation or a holder); author one stored chart per scope (fails: two authored charts drift); model the change chain only as WBS edges (fails: no line overlay, no vacant seat, no portfolio root). Chosen: one `position` graph read by four projections.
2. **Authority.** Replace `job_authority` with position rows (a second role store); let position grants add upward (org authors mint privilege, contradicting §4.2); check only some routes (leaves the common gate unrefined). Chosen: resolver order position → meta-role default → compiled scope → refuse, downward only.
3. **Escalation.** Keep the hardcoded §6.6 order; keep charter free text authoritative; build a routing table. Chosen: compute the lowest ancestor holding the class from `chain_of_command`, or `409 no_authority_in_chain`.
4. **Charts, RACI, messaging, queues** are all derived reads; storing any of them is the named anti-pattern (plan §4, §10).

## Risks

From the plan §10 and `project-wbs-baseline-registers.md` §4.1:

- **R-T20-1** a second role store grows beside `membership`/`tenant_role_scope` — controlled by the fixed resolver order and U2's withholding refusal.
- **R-T20-2** the four charts drift via a stored structure — `positions.chart` is the only chart read; views are not tables.
- **R-T20-3** messaging becomes a chat — a note carries no assignment and moves no card; a thread resolves into a card or an approval.
- **R-T20-4** the seed row and SPEC_V2 §12 disagree — both written in U6 in one PR, with a seed test.
- **R-T20-5** a delegation is forgotten into permanence — `ends_at` mandatory, lapsed rows ignored.
- Inception gap risks add: the resolver regresses the common gate; legacy `implementer_id` rows; the vacancy definition tension; the sole-holder exception widening dual control.

## Dependency map

| Relation | Dependency | What T20 consumes |
|---|---|---|
| needs | T0 | `job`, `job_binding`, `job_authority`; the `0074` five-nullable-scope-FK pattern |
| needs | T1 (#72) | plan spine, registers, `project_dependency` |
| needs | T2 (#73) | decision ladder and policy evaluation; the `approve` class |
| needs | T9 (#81) | `governance_body`; typed-artefact repository |
| needs | T10 (#82) | `programme_cadence` and benefit profiles; the tranche review |
| needs | T19 (#606) | meetings and the approval primitive; `delegated_from` vocabulary |
| needs | P0 (#120) | the programme gate and the artefact standard |
| related | T12 | the organisation-loop acceptance re-runs with the chart in place |

Unit dependencies: U2 and U3 need U1; U4 follows U2; U7 follows U4 and precedes U5; U5 needs U1–U4 and U7; U6 closes the sequence. Source: `docs/plans/T20/project-wbs-baseline-registers.md` §4.3.
