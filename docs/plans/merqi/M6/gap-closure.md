---
document: merqi/M6/gap-closure
version: 1
status: draft
project: M6
category: architecture-design
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M6 acceptance — a confirmed gap closes on an existing conveyor primitive (M6.2)

Status: **draft — locally built source for the G1–G3 derived reads, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25; live-pending.**
This document is the local verify target for M6.2 (`acceptance/programme/M6.toml`). **No gap has
been confirmed live** (M6 is paused, the reopen decision is owner-pending — see
`docs/plans/merqi/M6/reopen-decision.md`), so no live closure or adoption is claimed here. WP-M6M2
locally built the G1–G3 derived reads over existing conveyor primitives in source (actions,
store reads, tests and offline harness), with no Twenty or growth runtime and no new table; the
compile/runtime verdict is green in PR #3449 (`b9b96f9849`), deployed 2026-12-25, and every live clause is live-pending. G4 was
re-measured against the existing autonomy primitives and requires no new read. No owner,
approval row or build verdict is written here (separation of duties).

## Scenario (M6.2)

From `docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md`:

> **M6.2 — a confirmed gap closes on an existing conveyor primitive.** Given a confirmed
> autonomy-governance gap, when the unit lands, then the read or linkage exists and is covered by
> tests, and no Twenty or growth runtime is added.

## Candidate gaps and the existing primitives

From `docs/plans/merqi/M0/autonomy-governance-coverage.md` (G1–G4) and
`docs/plans/merqi/M6/disposition-register.md`:

| Gap | Nearest existing primitive (measured in repo) | Prepared closure shape (design only) | State |
|---|---|---|---|
| G1 RACI per agent | `raci.assign/revoke/list/matrix` and `crates/store/src/raci.rs`; subject kinds capability, department, programme, project, work_package; agent reachable through a position's holder/binding (`migrations/0119_organisation_position.sql`, `crates/actions/src/positions.rs`); `crates/actions/tests/raci.rs` | **locally built source**: `governance.agent_raci` in `crates/actions/src/governance_reads.rs` (store `crates/store/src/governance_reads.rs`) derives the seats that hold or bind an agent and the `raci_assignment` letters those seats carry; no `agent` subject kind and no new table | locally built source (merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25; live-pending); live adoption owner-pending |
| G2 tenant-editable capability matrix | `job_authorities.get/set` (`crates/actions/src/organisation.rs`, `crates/store/src/job_authority.rs`); `authority.grant/revoke/list/resolve` (`crates/actions/src/authority.rs`); `capability_agents.create/update/get/list` (`crates/actions/src/capability/agents.rs`); `capability_autonomy` (`migrations/0189_capability_autonomy.sql`) | **locally built source**: `governance.capability_matrix` projects `job_authority`, `position_authority`, `capability_agent` and `capability_autonomy` (with programme ceiling) joined to the capability rows; read-time derived, no new table | locally built source (merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25; live-pending); live adoption owner-pending |
| G3 policy history | `audit.list` and `events.list` (`crates/actions/src/handlers.rs`), `ladder.list` (`crates/actions/src/ladder/mod.rs`); `decision_policy` carries a version; coverage note states `approval_policy` has no version column | **locally built source**: `governance.policy_history` derives change history from `audit_event` policy write rows and ladder `decision.changed` events, and reads the existing version columns (`decision_policy`, `decision_policy_refinement`, `decision_option_set`, `capability_autonomy`); `approval_policy.version` exists (migration 0215) and is read and reported (`versioned: true`); `job_authority` is the one family reported unversioned — no version column or table was added | locally built source (merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25; live-pending); live adoption owner-pending |
| G4 effective autonomy | Already carried: `authority.autonomy`, `authority.autonomy_set` and `authority.halt_set` (`crates/actions/src/authority.rs`), `crates/store/src/autonomy.rs` (`effective_ceiling_tx`), `capability_autonomy` and programme/project ceilings (`migrations/0189_capability_autonomy.sql`, `migrations/0225_autonomy_ceiling.sql`); tests `crates/actions/tests/autonomy_read.rs`, `crates/actions/tests/autonomy_console.rs`, `crates/actions/tests/autonomy_enforcement.rs` | re-measured by WP-M6M2: these existing reads already carry the effective-autonomy concept; no duplicate read was built and no new table is needed | re-measured existing code; residual growth fact owner-pending |

The approval queue and lifecycle (disposition `reuse`, M6-S11) and RACI per area of work
(disposition `reuse`, M6-S12) ride the existing `approvals.*` / `approval_policies.*`
(`crates/actions/src/control/approvals.rs`, `crates/actions/src/control/policies.rs`,
`migrations/0050_approval_policies.sql`) and `raci.*` primitives with no build. CRM facts
(M6-S01/S15) are native typed cards, tables and documents: the `crm_lead`/`crm_contact`/`crm_company`
seed types (`seed/catalogue.json:2072-2094`), the `crm_lead` seed procedure, the M4 lead
capture/qualification/handover surface (`migrations/0212_lead_qualification_handover.sql`) and
M3's sales pipeline built locally at HEAD (`migrations/0247_sales_pipeline.sql`,
`crates/actions/src/sales_pipeline.rs`, `crates/actions/tests/sales_pipeline.rs`,
`crates/actions/tests/m3.rs`, offline harness `scripts/ci/tests/merqi_wave_e_sales_pipeline.sh`;
actions in `docs/design/data/actions.json`; live-pending) — not an M6 build.

## Local implementation (WP-M6M2 — merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25; live-pending)

**User story.** As a programme governor, I want agent accountability, the tenant-editable
capability matrix and policy history served as derived reads over conveyor's existing rows, so
that the growth governance surfaces are reachable without a Twenty or growth runtime and without
a second store.

**Definition of Ready (INVEST).**

| Criterion | Evidence |
|---|---|
| Independent | New modules only (`governance_reads` actions/store, tests, offline harness) plus this doc; no peer-owned path and no migration are edited. |
| Negotiable | The outcome is fixed (G1–G3 derived reads over existing rows, no new table/runtime); exact shapes settle at delivery. |
| Valuable | Closes the locally built G1–G3 governance read gap on existing conveyor primitives without a Twenty or growth runtime. |
| Estimable | Baseline tables, actions and tests named in the table above and in Sources; no new schema. |
| Small | One work package: two new modules, one test file, one harness and the doc reconciliation. |
| Testable | Every scenario carries `@verify=M6R.<n>`; the offline harness verifies M6R.1–M6R.3 with negative fixtures; Rust tests are CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25. |

**What landed (built source; merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25; live-pending):**

- `crates/actions/src/governance_reads.rs`: `governance.agent_raci` (G1),
  `governance.capability_matrix` (G2) and `governance.policy_history` (G3), all read-only
  (`effect = "read"`, idempotent, `tenancy = "tenant"`, scope `governance:read`) with closed
  (`deny_unknown_fields`) inputs.
- `crates/store/src/governance_reads.rs`: tenant-bound reads over `position`, `job_binding`,
  `raci_assignment`, `capability`, `capability_agent`, `capability_autonomy`, `position_authority`,
  `job_authority`, `audit_event`, `event`, `decision_policy`, `decision_policy_refinement`,
  `decision_option_set`, `approval_policy` and `programme`; no table is created or written.
- `crates/actions/tests/m6_m2_reads.rs`: Postgres-backed tests tagged `@verify=M6R.1` covering
  G1–G3 derivation, tenant isolation, closed inputs and explicit empty results (CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25).
- `scripts/ci/tests/merqi_m6_m2.sh`: offline static harness for `M6R.1`–`M6R.3` with negative
  fixtures.

**G4 re-measure note.** Effective autonomy is already carried by `authority.autonomy`,
`authority.autonomy_set`, `authority.halt_set` and the capability/programme/project ceiling
store; WP-M6M2 adds no duplicate read. Any residual growth fact remains owner-pending and
unmeasured here.

**Integration.** Module registration in `crates/store/src/lib.rs`, `crates/actions/src/lib.rs`,
`crates/actions/tests/all.rs` and `docs/design/data/actions.json` is landed (main-thread wiring
completed); migration 0262 is not needed and not created.

## Prepared design and verification rules

1. Any closure is a read or linkage over the existing conveyor tables and registered actions —
   `approvals.*`, `authority.*`, `raci.*`, `job_authorities.*`, `capability_agents.*`, `audit.list`
   / `events.list` / `ladder.list` — never a Twenty fork, Twenty runtime, growth host or external
   service (D4; M6 brief §Boundary).
2. The unit lands as a new or extended action in `crates/actions/src/` registered in the action
   registry, with tests in `crates/actions/tests/` covering the read or linkage, tenancy
   isolation and refusal paths; the compile/lint verdict comes from the repository's CI/preflight
   gate, not from a local build.
3. No new table unless M1 measures a used fact that the derived read cannot carry; any schema
   change follows the existing tenant RLS pattern.
4. No Twenty or growth runtime is added to the deployment; verify by the action registry and the
   dependency list at the candidate head.

## Local acceptance scenarios and Definition of Done (WP-M6M2)

```gherkin
Feature: M6 G1–G3 derived governance reads

  @verify=M6R.1
  Scenario: agent RACI, the capability matrix and policy history are derived from existing rows
    Given a tenant with positions, a binding, raci assignments, capability layers, policy writes
    When governance.agent_raci, governance.capability_matrix and governance.policy_history are called
    Then the reads return tenant-scoped, derived-only results with no new table
    And unknown or foreign ids and undeclared input fields are refused
    And an agent, capability or policy set with no rows yields an explicit empty/unmeasured result

  @verify=M6R.2
  Scenario: the M2 free pause, resume and regenerate calls reuse the run and process tables
    Given a running process run and, separately, a terminal source process run
    When runs.pause, runs.resume and runs.regenerate are called
    Then a free pause parks the run in waiting_approval with no approval row and stops the step executor
    And resume requeues the pending step only when no approval gate is pending
    And regenerate starts a new root process run on the same card without mutating the source
    And runs.checkpoints_get and runs.restart_plan remain the checkpoint and restart-plan reads

  @verify=M6R.3
  Scenario: the local build is recorded honestly with live clauses pending
    Given the M6 gap closure, M2 design reconciliation and M5A lifecycle mapping documents
    When the documentation is inspected
    Then the local source, tests and harness are named as merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, and live-pending
    And no live adoption or reopen decision is claimed and no owner or approval row is written
```

**Definition of Done (one row per scenario).**

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| M6R.1 | Offline harness accepted the G1–G3 action/store/test/schema fixture set; tampered fixtures refused. Rust tests are source-complete and CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25. | `bash scripts/ci/tests/merqi_m6_m2.sh M6R.1` |
| M6R.2 | Offline harness accepted the M2 pause/resume/regenerate action/store/test bindings and doc reconciliation; tampered fixtures refused. Rust tests CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25. | `bash scripts/ci/tests/merqi_m6_m2.sh M6R.2` |
| M6R.3 | Offline harness accepted the honest local docs and live-pending clauses; tampered docs refused. | `bash scripts/ci/tests/merqi_m6_m2.sh M6R.3` |

## Sources

- `docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md`
- `docs/plans/merqi/M0/autonomy-governance-coverage.md`
- `docs/plans/merqi/M6/disposition-register.md`
- `docs/plans/merqi/M6/reopen-decision.md`
- `docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md`
- `crates/actions/src/control/approvals.rs`
- `crates/actions/src/control/policies.rs`
- `crates/actions/src/raci.rs`
- `crates/store/src/raci.rs`
- `crates/actions/src/positions.rs`
- `crates/actions/src/authority.rs`
- `crates/actions/src/organisation.rs`
- `crates/store/src/job_authority.rs`
- `crates/actions/src/capability/agents.rs`
- `crates/actions/src/handlers.rs`
- `crates/actions/src/ladder/mod.rs`
- `crates/store/src/autonomy.rs`
- `migrations/0119_organisation_position.sql`
- `migrations/0121_organisation_raci.sql`
- `migrations/0189_capability_autonomy.sql`
- `migrations/0225_autonomy_ceiling.sql`
- `migrations/0050_approval_policies.sql`
- `crates/actions/tests/raci.rs`
- `crates/actions/tests/job_authority.rs`
- `crates/actions/tests/approval_policies.rs`
- `crates/actions/tests/autonomy_read.rs`
- `crates/actions/tests/autonomy_console.rs`
- `crates/actions/tests/autonomy_enforcement.rs`
- `crates/actions/tests/m6.rs`
- `seed/catalogue.json`

## Evidence status

The named primitives, migrations and tests exist in the repository at this revision. No gap has
been confirmed by M1, no closure unit has landed for M6, and no test or deployment verdict is
claimed here.

## Live clauses

| Clause | State |
|---|---|
| A gap confirmed by the M6.1 reopen decision has a read or linkage landed on an existing conveyor primitive | live-pending |
| The landed read or linkage is covered by tests whose CI verdict is recorded | live-pending |
| The deployed build carries no Twenty or growth runtime | live-pending |
| The residual growth facts are reconciled with the existing autonomy primitives in the live record | live-pending |
| `governance.agent_raci` serves a deployed tenant's derived agent-RACI read | live-pending |
| `governance.capability_matrix` serves a deployed tenant's derived capability matrix | live-pending |
| `governance.policy_history` serves a deployed tenant's derived policy history | live-pending |
