---
document: T20/project-brief
version: 1
status: draft
project: T20
category: project-brief
owner: programme-manager
reviewer: SRO
review_date: 2026-12-07
artifact_kind: project-brief
phase: Preliminary
plateau: definition
---

# T20 — Org charts, the chain of command and RACI: project brief

## Outcome

The organisation becomes a command structure rather than a placement. Every seat is a `position`
with a parent, an authority set and a holder; the whole-organisation, programme, project and
work-package charts are four projections of one graph; RACI letters are assigned to seats over
capability, department, programme, project and work package; authority resolves down the chain and
a seat may lower a grant, never raise it; escalation resolves to the lowest ancestor holding the
decision class or refuses `409 no_authority_in_chain`; a delegation lapses on its own date; and
structured collaboration, the three work queues and recorded notes inform the work without any of
them deciding. A benefit resolves to its accountable seat through the RACI `A` or the change
chain's `approve` class.

## Business problem

Measured 2026-11-30 (`main@831e63929`, plan §2): a job is placed, not commanded.
`department(id, parent_id)` is a tree with no seats; `job_binding` has no scope and no parent;
position-scoped authority, RACI, and a separation-of-duties rule beyond
`development_project.implementer_id` do not exist; escalation is prose in a charter and a
hardcoded list in SPEC §6.6. The chain of work — programme → project → work package → card → run —
exists; the chain of command does not. SPEC §4.7 supplies the missing edges that §6.6 and §6.7
read instead of prose, and closes the field review's criticism of a hierarchical manager that
"says nothing about … an org chart".

## Boundary

**In:** the seven tables of SPEC §10.3 (`position`, `position_authority`, `position_delegation`,
`raci_assignment`, `collaboration_request`, `message_thread` and `message`'s seat-addressing
columns); migrations `0119` (positions), `0121` (RACI) and `0122` (collaboration); the
`chain_of_command` view and the three computed queues; the authority resolver at the gate; the
four chart projections; the RACI surface; structured collaboration and recorded messaging; and the
`/organisation/chart`, `/organisation/raci` and `/organisation/positions/:id` destinations in
`apps/web` and the walk.

**Out, deliberately:** `organisation_layer` stays configuration inheritance — gaining an org
chart does not make it one. `membership.role`, `tenant_role_scope` and `job_authority` stay the
principals and the defaults; a position refines them and never replaces them, so there is no
second role store. Tenancy is untouched: a tenant remains the isolation boundary (AP-10), and one
tenant may run several programmes and several line charts. The engine decision (P0) and the walk's
primacy gate (P6) are not engaged.

## Reuse sources

| Source | Path:symbol | Question the analysis answers |
|---|---|---|
| Department tree | `migrations/0001_platform.sql:60` `department(parent_id)` | can a department carry a seat? (No — a new table is required) |
| Job placement | `migrations/0040_organisation.sql:162` `job_binding` | does a binding have a scope or a parent? (No) |
| Authority default | `migrations/0095_job_authority.sql:23` `job_authority` | can authority key on a seat? (No — a position grant refines it) |
| Gate | `crates/actions/src/spec.rs:548` `Scope::granted_to`; `crates/actions/src/invoke.rs:1120` `precheck` | where does the resolver insert? |
| SoD precedent | `migrations/0068_development_project.sql:46` `implementer_id` | what is the project-scoped instance the `R ≠ A` rule generalises? |
| Delegation vocabulary | `meeting_attendance.delegated_from` | can the vocabulary be reused? (Yes — no new one) |
| Scope chain | `migrations/0002_domain.sql`, `0044_plan_spine.sql`, `0097_work_package_card.sql` | what does a queue join? |
| Scoped-row shape | `migrations/0074` `organisation_layer` | is the five-nullable-FK pattern the proven shape? (Yes) |
| Action registry | `crates/actions/src/control/approvals.rs`; `crates/actions/tests/` | the declaration → HTTP/MCP/OpenAPI pattern |
| Console | `apps/web/src/app.rs`; `docs/design/v2.js` §10.5 | the route and screen contract |

## Stakeholders

| Role | Interest |
|---|---|
| SRO / programme sponsor | a commanded organisation with an accountable seat per benefit; closure evidence |
| Programme manager | the tranche-10 record, T20's outputs and the benefit realisation increment |
| Programme architect / Architecture Board | the §4.7 contract, the model-backed architecture artefacts, phase-G compliance |
| BCM | the benefit → accountable-seat resolution and its measurement |
| Department heads and job holders | their seats, their authority and their computed queues |
| Delivery teams and agent holders | `working_set` and `team_queue`, and the unchanged card path |
| T12's acceptance | the organisation loop re-runs with the chart in place |

## Governance

The live `development_projects` row is `01a249bc-6380-7de8-bf09-8367397aa880`: `active`, programme
`nonagentic`, programme stage `capability`, ADM phase G. Its expected outputs are the 17:
project-brief, evidence, inception-analysis, architecture-analysis, architecture-design,
architecture-artifact, statement-of-architecture-work, delivery-contract, compliance-review,
project-wbs, project-baseline, project-registers, change-control, user-stories,
acceptance-criteria, definition-of-ready and definition-of-done; its closure output is
closure-review. This brief is one of them; the other 16 are to record, published and reviewed as
the project proceeds. The row's plan is `docs/plans/T20-org-charts-and-chain-of-command.md`; the
owner direction is 2026-11-30 (#1070).

Separation of duties holds: the role that builds a gate's subject never certifies it. The brief's
review by the SRO, and every approval row it may lead to, are to record — this draft claims none.

## Benefit and reason

The reason is structural, not incremental: without the chain of command, escalation cannot be
computed and accountability cannot be named. The benefit is a single graph from which the four
charts, the escalation path and the accountable seat are all read, so no chart and no escalation
list can drift from the seats that are actually held. It also generalises the one
separation-of-duties pin V2 enforces (`development_project.implementer_id`) into the seat-level
`R ≠ A` rule, with the sole-holder exception, instead of adding a second rule. T12's acceptance
re-runs with the chart in place and names the accountable seat per benefit it claims. A measured
realisation increment is to record through T10's benefit profiles; this brief claims no number.

## Constraints and assumptions

- Migrations are forward-only on real Postgres; every table is `ENABLE`/`FORCE ROW LEVEL SECURITY`
  with `tenant_isolation` on `app_current_tenant()`, as `0074` is.
- `chain_of_command`, `position_queue`, `working_set` and `team_queue` are recursive reads over
  rows, never stored structures; a computed surface cannot disagree with the work.
- No second role store: the resolver reads position → meta-role default → compiled role scope →
  refuse; a position grant may withhold, never add.
- No new event kind: a position change is a governed `event` row, and a note never decides.
- API routes are unversioned (`/api/<resource>`); the action declaration is the one HTTP, MCP and
  OpenAPI contract.
- The seed is frozen: T20's `seed/programme.json` row is hand-written by a repository PR, never
  regenerated by a publish.
- No local Rust compile; `preflight.yml` and the PR's CI are the compile and test verdicts.
- Assumed: `organisation_layer`'s five-nullable-scope-FK pattern is the proven scoped-row shape;
  `meeting_attendance.delegated_from` is the delegation vocabulary; T0, T1 and T2 exist, and T9,
  T10 and T19 are built (measured 2026-11-30), so the board, cadence and forum bindings are
  testable immediately.

## Dependencies

| Relation | Issue | Why |
|---|---|---|
| needs | T0 | model and contracts: job placement, the decision-ladder types |
| needs | #72 (T1) | plan spine, registers, `project_dependency` |
| needs | #73 (T2) | the decision ladder and policy evaluation |
| needs | #120 (P0) | the programme gate and this brief's standard |
| needs | #81 (T9) | `governance_body`; built — the board binding is testable |
| needs | #82 (T10) | `programme_cadence` and benefit profiles; built |
| needs | #606 (T19) | meetings and the approval primitive; built |
| related | T12 | the organisation-loop acceptance re-runs with the chart in place |

## Acceptance

The SPEC §12 T20 gate, in nine clauses: a programme and a project each render their chart from
the one graph; a seat resolves `accept` to the lowest ancestor holding it and refuses
`409 no_authority_in_chain` where none does; a second `A` on a subject is `409 accountable_exists`;
one seat as both `R` and `A` is `422 dual_control_same_holder`, while a tenant with exactly one
active human member may carry both letters on two seats held by that member; a benefit resolves to
its accountable seat through the RACI `A` or the change chain's `approve` class; the implementer
of a work package cannot be the seat that accepts it; a lapsed delegation stops resolving on its
own date; a note to a vacant seat is `409 position_vacant`; and no note moves a card. The plan's
units U1–U7 carry the per-part BDD and their own acceptance (§8–§9); each unit is one issue with
its `@verify` scenarios, INVEST DoR and per-scenario DoD. The plan's §8 snapshot (2026-11-30) is
superseded by the measured merge state in `docs/plans/T20/evidence.md`: all seven units are merged
on `origin/main` — U1 #1130 (PR #1133, 2026-12-01), U2 #1136 (PR #1164, 2026-12-01), U3 #1141
(PR #1150, 2026-12-01), U4 #1169 (PR #1294, 2026-12-02), U5 #1182 (PR #1323, 2026-12-03), U6 #1183
(PR #1353, 2026-12-03), U7 #1194 (PR #1309, 2026-12-02).

## Risks

| Risk | Posture |
|---|---|
| A second role store grows beside `membership`/`tenant_role_scope` | the resolver order is fixed; no action takes a position id where it today takes a role |
| The four charts drift because one is built as a stored structure | `positions.chart` is the only chart read; every chart is a projection of the graph |
| Messaging becomes a chat | a note carries no assignment and moves no card; a thread resolves into a card or an approval, never a decision |
| The seed row and SPEC §12 disagree | both are written in the registering unit and the seed has its own test |
| A delegation is forgotten into permanence | `ends_at` is mandatory and the resolver ignores a lapsed row |

## Not claimed and gaps

- No change to `organisation_layer`, to tenancy or to the compiled role matrix; no replacement of
  `job_authority`; no new decision store, chat or second frontend; RACI letters are not gates —
  only an `approval` row decides.
- The 16 sibling outputs (analysis, architecture set, SoAW, delivery contract, compliance review,
  WBS, baseline, registers, change control, stories, criteria, DoR, DoD) are to record; this brief
  does not stand in for them.
- The model-backed architecture artefacts' manifest exists at `docs/architecture/t20/manifest.json`
  (`model-artefacts/v1`, `project_key` T20, `project_id` `01a249bc-6380-7de8-bf09-8367397aa880`)
  with two models and two artefacts, and the live record carries seven approved rows traced in
  `docs/plans/T20/architecture-design.md:85-94` (the live project row exists, so
  `scripts/model-artefacts.py --inventory` names the project).

## Links

- Plan: `docs/plans/T20-org-charts-and-chain-of-command.md`
- Spec: `docs/SPEC_V2.md` §4.7, §4.2, §6.6, §6.7, §10.3–§10.5, §12 T20, §15.1 D70–D76
- Owner direction: issue #1070 (2026-11-30)
- Programme row: `seed/programme.json` `T20`; live `development_projects`
  `01a249bc-6380-7de8-bf09-8367397aa880`
- Design: `docs/design/v2.js` §10.5; `docs/design/GEMBA-WALK-SPEC.md:75`
- Analysis and architecture: to record (`docs/plans/T20/`)
