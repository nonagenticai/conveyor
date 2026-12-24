---
document_id: "01a2759c-b2b2-777e-a77d-5b1b7feacb5d"
version: 1
title: "Project brief — T20 Org charts, the chain of command and RACI"
project: "T20"
unit: "T20"
category: "project-brief"
published_at: "2026-12-14T17:48:14.083200+00:00"
---

# Project brief — T20 Org charts, the chain of command and RACI

## Outcome

The organisation becomes a command structure rather than a placement. Every seat is a `position` with a parent, an authority set and a holder; the whole-organisation, programme, project and work-package charts are four projections of one graph; RACI letters are assigned to seats over capability, department, programme, project and work package; authority resolves down the chain and a seat may lower a grant, never raise it; escalation resolves to the lowest ancestor holding the decision class or refuses `409 no_authority_in_chain`; a delegation lapses on its own date; and structured collaboration, the three work queues and recorded notes inform the work without deciding. A benefit resolves to its accountable seat through the RACI `A` or the change chain's `approve` class. Source: `docs/plans/T20/project-brief.md`.

## Boundary

**In:** the seven tables of SPEC §10.3 (`position`, `position_authority`, `position_delegation`, `raci_assignment`, `collaboration_request`, `message_thread` and `message`'s seat-addressing columns); migrations `0119`, `0121`, `0122`; `chain_of_command` and the three computed queues; the authority resolver at the gate; the four chart projections; the RACI surface; structured collaboration and messaging; the three `apps/web` destinations and the walk routes.

**Out, deliberately:** `organisation_layer` stays configuration inheritance; `membership.role`, `tenant_role_scope` and `job_authority` stay the principals and defaults (a position refines, never replaces); tenancy is untouched (P11); the P0 engine decision and P6 primacy gate are not engaged.

## Reuse sources

| Source | Path:symbol | Question answered |
|---|---|---|
| Department tree | `migrations/0001_platform.sql:60` | can a department carry a seat? No |
| Job placement | `migrations/0040_organisation.sql:162` | does a binding have a scope or parent? No |
| Authority default | `migrations/0095_job_authority.sql:23` | can authority key on a seat? No — a grant refines it |
| Gate | `crates/actions/src/spec.rs:548`; `crates/actions/src/invoke.rs:1120` | where does the resolver insert? |
| SoD precedent | `migrations/0068_development_project.sql:46` | the project-scoped instance of `R ≠ A` |
| Delegation vocabulary | `meeting_attendance.delegated_from` | reuse, do not re-invent |
| Scope chain | `migrations/0002_domain.sql`, `0044_plan_spine.sql`, `0097_work_package_card.sql` | what a queue joins |
| Scoped-row shape | `migrations/0074` `organisation_layer` | the five-nullable-FK pattern |
| Action registry / console | `crates/actions/src/control/approvals.rs`; `apps/web/src/app.rs`; `docs/design/v2.js` §10.5 | declaration → HTTP/MCP/OpenAPI; route contract |

## Inception units

The build units are U1–U7: U1 seats and the chain (`0119`, `chain_of_command`); U2 the resolver, `positions.escalate_for` and the implementer reframe; U3 the RACI surface (`0121`, `raci.matrix`); U4 collaboration, threads and the three queues (`0122`); U5 the three destinations and walk routes; U6 registration and the T12 acceptance re-run; U7 the sole-holder rule and `benefits.accountable_seat`. All seven are merged: U1 #1130, U2 #1136, U3 #1141, U4 #1169, U5 #1182, U6 #1183, U7 #1194 (PRs and commits in `docs/plans/T20/evidence.md`).

## Dependencies

| Relation | Dependency | Why |
|---|---|---|
| needs | T0 | model and contracts: job placement, decision-ladder types |
| needs | #72 (T1) | plan spine, registers, `project_dependency` |
| needs | #73 (T2) | decision ladder and policy evaluation |
| needs | #120 (P0) | programme gate and this brief's standard |
| needs | #81 (T9) | `governance_body`; the typed-artefact repository |
| needs | #82 (T10) | `programme_cadence` and benefit profiles |
| needs | #606 (T19) | meetings and the approval primitive |
| related | T12 | the organisation-loop acceptance re-runs with the chart in place |

## Acceptance

The SPEC §12 T20 gate in nine clauses: one graph renders both a programme and a project chart; `accept` resolves to the lowest ancestor or `409 no_authority_in_chain`; a second `A` is `409 accountable_exists`; one seat as both `R` and `A` is `422 dual_control_same_holder`, with the one-human-tenant exception on two seats; a benefit resolves through the RACI `A` or the change chain's `approve`; the implementer cannot accept the work package; a lapsed delegation stops resolving; a note to a vacant seat is `409 position_vacant`; no note moves a card. Per-unit BDD and acceptance are in `docs/plans/T20/bdd-pack.md`.

## Capabilities

The live `Command structure capability map` (`01a25c4f-b1ca-7c89-9b89-19137b4afb59`) names: the command structure; authority resolution; accountable assignment; structured collaboration; recorded messaging; computed work surface; accountable benefit ownership. The superseded `Business capability map` row is history.

## Plan

`docs/plans/T20-org-charts-and-chain-of-command.md` — owner direction 2026-11-30 (#1070); SPEC_V2 §4.7, amended at §4.2, §6.6, §6.7, §10.3–10.5, §12 and §15.1; migrations `0119` (positions), `0121` (RACI), `0122` (collaboration). Live project row `01a249bc-6380-7de8-bf09-8367397aa880`, active, ADM phase G, programme stage capability; expected outputs are the 17 pack categories plus the declared `closure-review`.
