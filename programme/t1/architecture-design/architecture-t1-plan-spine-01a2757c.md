---
document_id: "01a2757c-1ec7-74dd-91e3-66e6c7b0a59a"
version: 1
title: "Architecture — T1 Plan spine"
project: "T1"
unit: "T1"
category: "architecture-design"
published_at: "2026-12-14T17:02:26.634888+00:00"
---

# Architecture — T1 Plan spine

**Project:** T1 — Plan spine · **Track:** v2 · **Tranche:** 1 · **Plan:** `docs/SPEC_V2.md` §12
**Unit:** #72 (blocked by #46 and by P0; this design is dependency-shaping work)
**Measured at:** `main@cc88052`, 2026-11-16 · **Project row:** `active`, `meta.depends_on = ["T0", "P0"]`

## Context and boundary

T1 gives a project four things it does not have today: a **baseline** that does not move, a
**change request** with an impact block and a person's decision, a **WSJF score** recomputed from
four typed inputs, and a **portfolio** view of the in-flight set. It adds the **dependency graph**
that the programme gate can read and that refuses a cycle at creation. It also adds the **MSP
programme-definition rows** — tranches, benefits, benefit links, transitions and stakeholder
profiles — so that a benefit is a measurement record and a tranche review is an approval with
evidence.

The boundary is the T1 row of SPEC_V2 §12 and issue #72's Out of scope:

- **In:** the tables and actions above, the requester/executor exclusion on approvals, the ten
  T1 acceptance scenarios, and the tests that prove them against real Postgres.
- **Out:** the decision ladder (T2), the PM job (T3), cadence materialisation and PI planning (T10),
  the benefits-realization procedure (T10), metrics (T11), and any migration or retirement of the
  V1 `outline` tree. The Portfolio page's WSJF-backlog, cadence and capacity tabs stay fixtures;
  only the in-flight set becomes live.

The engine already provides the pattern every new action follows: a declared `ActionSpec`, a
tenant-scoped transaction, If-Match on edits, an outbox event, and the generated HTTP/MCP/OpenAPI
surface (`crates/actions/src/spec.rs`, `crates/actions/src/invoke.rs`). T1 adds rows and actions; it
does not add a second execution path.

## Aggregates, tables and actions

### Tables (one migration set, `0044_plan_spine.sql`)

| Table | Shape | Why |
|---|---|---|
| `wbs_node` | `id, tenant_id, project_id, parent_id, position numeric, kind ∈ phase\|deliverable\|work_package\|milestone, title, body, status ∈ open\|accepted\|cancelled, acceptance jsonb, evidence jsonb, card_id, business_value int, time_criticality int, risk_reduction int, job_size int, meta, version` | The project's tree; the four WSJF inputs live here (§8.2, §10.3). `position` is numeric for sibling order; acceptance is by artefact/run, not a checkbox |
| `project_baseline` | `id, tenant_id, project_id, kind ∈ scope\|schedule\|cost\|management\|governance\|boundary, snapshot jsonb, taken_at, taken_by, approved_by, version` | A frozen approved snapshot; append-only. The snapshot holds the WBS/register/budget facts as they were at the take |
| `project_register_item` | `id, tenant_id, project_id, kind ∈ risk\|issue\|assumption\|dependency\|benefit\|change, code, title, body, owner_job_id, status, severity, probability, impact int, links jsonb, baseline_ref, meta, version` | One register replaces five PM tables (§5.5). A `change` carries the impact block and the baseline it changes |
| `project_dependency` | `id, tenant_id, programme_id, from_project, to_project, kind ∈ blocks\|needs\|supersedes\|informs, status, meta, version`; UNIQUE `(tenant_id, from_project, to_project, kind)` | Edges, not prose (§5.1). The cycle check runs in the same transaction as the insert |
| `programme_cadence` | `id, tenant_id, programme_id, kind ∈ pi, period, state, meta, version` | T1 stores the cadence row; T10 materialises its cards. No scheduler is built here |
| `programme_tranche` | `id, tenant_id, programme_id, number, state, entry_criteria jsonb, exit_criteria jsonb, baseline_ref, review_at, version` | The unit the programme manages and reviews together (§8.3) |
| `benefit_profile` | `id, tenant_id, programme_id, project_id, register_item_id, reference, description, category, objectives, observable_outcome, kpis jsonb, baseline jsonb, target jsonb, measurement_method, financial_value, cost jsonb, capabilities jsonb, preconditions jsonb, risks jsonb, owner_job_id, benefit_owner_job_id, operational_area, status, version` | The six field groups of §8.3 are mandatory; the row is the measurement record |
| `benefit_link` | `id, tenant_id, programme_id, output_ref, capability_ref, operational_outcome, benefit_id, strategic_objective, kind ∈ benefit\|disbenefit, meta, version` | A benefits-map edge names all five levels; an incomplete edge is refused |
| `benefit_transition` | `id, tenant_id, benefit_id, baseline_measured_at, readiness jsonb, enacted_at, post_measured_at, retired_at, evidence jsonb, version` | Transition and realization are per-benefit records (§8.3) |
| `stakeholder_profile` | `id, tenant_id, programme_id, project_id, name, concerns, sensitivities, importance, influence, interest, exposure, support_level, support_trend, engagement_target, benefits jsonb, disbenefits jsonb, version` | The MSP stakeholder profile, distinct from V1's `project_stakeholder` (who is involved) |
| `programme_baseline` | `id, tenant_id, programme_id, kind ∈ management\|governance\|boundary, snapshot jsonb, taken_at, taken_by, approved_by, version` | The baseline trio the next tranche is managed against (§8.3) |
| `governed_asset` (reused) | extend `kind` to `charter \| closure \| postmortem \| sop_source \| mandate \| programme_brief \| blueprint \| business_case \| refined_vision \| benefits_strategy \| benefits_realization_plan \| projects_dossier` | The MSP narrative artefacts are governed assets on the programme-definition project, not new tables (§10.3). The existing lifecycle and approval path carry them |

Every table is tenant-scoped with the existing `app_current_tenant()` default, carries `version`
for If-Match, and is added to the store's scope. No V1 table is altered; `outline` and
`outline_node` stay untouched.

### Actions

| Family | Actions | Notes |
|---|---|---|
| `wbs.*` | `create`, `update`, `move`, `accept`, `list`, `get` | `accept` requires evidence; `move` uses the `position` midpoint helper; the four WSJF inputs are edited, the score is never written |
| `baselines.*` | `take`, `get`, `list` | `take` snapshots the current WBS/register/budget facts and freezes them; there is no update |
| `registers.*` | `create`, `update`, `get`, `list` | A `change` requires the scope/schedule/cost/risk impact block and a `baseline_ref`; the approval records the rationale |
| `project_dependencies.*` | `create`, `delete`, `list` | `create` refuses a cycle with `409 dependency_cycle`; the insert and the check are one transaction |
| `portfolio.*` | `in_flight` | A read model over `project` and `programme`; no row; the tenant's in-flight set defaults to `active,paused` |
| `cadences.*` | `create`, `update`, `list` | T1 stores the cadence row; the materialisation that reads it is T10's, not built here |
| `tranches.*` | `create`, `update`, `get`, `list`, `review` | `review` requires baselines, benefit status and the risk register as evidence; the decision is continue, pause or stop |
| `benefits.*` | `create`, `update`, `get`, `list`, `link`, `unlink`, `baseline`, `transition`, `measure`, `close` | `create` refuses a profile missing baseline, target, method or owner; `link` refuses an edge missing one of the five levels; `baseline` is the writer of `benefit_transition.baseline_measured_at`; `close` records the post-transition measurement |
| `governed_assets.*` | `compose`, `submit`, `approve` | The MSP narrative artefacts (`benefits_strategy`, `benefits_realization_plan`, `projects_dossier`, the mandate/brief/blueprint/case) use the existing governed-asset lifecycle with the extended kinds |
| `stakeholders.*` | `profile_create`, `profile_update`, `profile_list` | The MSP profile; V1's `stakeholder` family is not extended |
| `approvals.*` | `decide` (changed) | The requester/executor cannot decide the gate that judges their work; the rule applies to every gate, not only T1's |

The one cross-cutting change is in `approvals.decide`: the pending row's `requested_by` and the
run's/card's executor are compared with `ctx.actor_id` before the decision is written. The existing
`(approval_id, approver_id)` unique index remains the second half of dual control.

## Decisions

| # | Decision | Rationale |
|---|---|---|
| D-T1-1 | `wbs_node` is a new table; the V1 `outline` tree is untouched and not backfilled | The V1 tree has no typed WSJF inputs, no baseline and no acceptance-by-artefact; a new project-scoped table is smaller and reversible. The V1 `outline` kind `wbs` is a **name**, not this model |
| D-T1-2 | A baseline is an immutable JSON snapshot plus `taken_at`/`taken_by`/`approved_by`; later rows never update it | A baseline that is a copy of current rows is a forecast. Existing runs keep their pins |
| D-T1-3 | A change request is `project_register_item(kind='change')` with a required impact block and `baseline_ref`; the approval records the rationale | One register, one gate; a direct row edit is not the change path |
| D-T1-4 | The WSJF score is computed on read from four typed non-negative integers; `job_size > 0`; no score column | Arithmetic, not opinion; a stored score would go stale |
| D-T1-5 | `project_dependency` is the edge source; the programme gate reads it when present and falls back to `meta.depends_on` only for unmigrated seed rows | One fact per concept (P1), with a bounded transition. The fallback is tested |
| D-T1-6 | A cycle is refused in the creating transaction by a recursive reachability query | A post-hoc check is a race; the transaction is the guarantee |
| D-T1-7 | The portfolio is a read model with no row; the in-flight set is tenant configuration, default `active,paused` | P10: no speculative aggregate. The set is policy (P11), not a constant |
| D-T1-8 | The requester/executor exclusion lives in `approvals.decide`, for every gate | A UI check is not a rule (P3); the existing gate is the one primitive |
| D-T1-9 | A benefit profile's six groups are mandatory; a missing baseline/target/method/owner is `422 benefit_profile_incomplete` | The row is the measurement record; a wish is not a benefit |
| D-T1-10 | A tranche review requires baselines, benefit status and risk-register evidence; the decision is continue/pause/stop | A review with no evidence is refused (§8.3). A re-baseline goes through change control, never the review |
| D-T1-11 | T1 stores the MSP rows; the cadence materialisation and the benefits-realization procedure are T10 | Scope is the T1 row; building T10 here would exceed one PR |

## Acceptance

The ten scenarios of issue #72 are the build's acceptance, mapped to tests:

| Scenario | Test | What it proves |
|---|---|---|
| P1.1 | `plan_spine.rs::a_baseline_does_not_move_when_rows_change` | Take a baseline, change WBS/register rows, read the frozen snapshot |
| P1.2 | `plan_spine.rs::a_change_request_without_impact_is_refused` | The impact block and baseline ref are mandatory; with them, the approver's rationale is recorded |
| P1.3 | `approval_dual.rs::the_requester_cannot_decide_their_own_gate` | The requester's decision is refused; the gate stays pending |
| P2.1 | `plan_spine.rs::wsjf_recomputes_when_an_input_changes` | Change one input; the read score changes; no score column exists |
| P3.1 | `plan_spine.rs::the_portfolio_lists_only_the_in_flight_set` | `active`/`paused` listed; `closed`/`archived` not |
| P4.1 | `plan_spine.rs::a_two_node_dependency_cycle_is_refused` | A→B then B→A refused |
| P4.2 | `plan_spine.rs::a_deep_dependency_cycle_leaves_no_row` | A→B, A→C, B→D, C→D, D→A refused with no partial row |
| P5.1 | `plan_spine.rs::a_benefit_without_baseline_target_method_or_owner_is_refused` | The profile refusal and the absence of a register row |
| P5.2 | `plan_spine.rs::a_benefit_map_edge_names_its_five_levels` | An incomplete edge refused; a complete edge stored |
| P5.3 | `plan_spine.rs::a_tranche_review_without_evidence_is_refused` | The refusal, then a review with evidence recording continue/pause/stop |

Each test runs against real Postgres 18 in the repository's test harness; no engine run is needed.
The gate is the issue's `Verify:` command per scenario plus the repo's `rbuild --gate` and
`clippy --workspace --all-targets -- -D warnings` at the exact head.

## Architecture artefacts

The Preliminary-phase PSA set at inception:

**Principles applied.** P1 (one record per fact: the edge table is the dependency source, the
gate's fallback is bounded), P3 (no transition without an action; every new state change is an
action), P4 (the executor never approves its own work; the requester exclusion), P10 (no portfolio
row), P11 (the in-flight set and approval policies are tenant rows, not code constants).

**Requirements.** §5.3 (baseline ≠ forecast; plan ≠ evidence), §5.4 (gates and dual control),
§5.5 (the register), §8.2 (WSJF arithmetic), §8.3 (MSP rows and refusals), §10.3 (the tables) and
§12 T1 (the slice gate).

**Stakeholder map.** The programme's sponsoring group (tranche authorisation and benefit
approval), the SRO (benefit ownership and the coherent capability), the BCM (each benefit and its
transition), the PM (WBS, baseline, change control) and the project delivery teams (the WBS rows
they accept). The conveyor's own buildout runs under the same positions; T1 makes those positions
rows, not prose.

**Driver, goal and objective.** The driver is a programme that cannot answer what it promised,
what changed and which benefit the work serves. The goal is a plan spine where the promise is
frozen, the change is controlled, the priority is arithmetic and the benefit is measured. The
objective for this project is the ten-scenario gate above.

**Solution concept.** Reuse the engine's aggregate/action/tenancy patterns; add one migration set,
one plan-spine action family, the dependency edge table and the MSP rows; change only the approval
decision rule; prove every scenario locally against Postgres. No new subsystem, no external
service, no engine run.

**HLD/SD status at inception.** This is the High-Level Design. The detailed design (column-level
constraints, the recursive CTE, the baseline snapshot's exact payload, the console screens) lands
in the T1 build units; the decision record above is the boundary this design must not cross. The
project operates under the live blueprint and T0's contracts; a deviation is a decision record
(§8.1), not a silent fork.
