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

Status: **draft — prepared design/verify plan.** This document is the local verify target for
M6.2 (`acceptance/programme/M6.toml`). **No gap has been confirmed** (M6 is paused, the reopen
decision is owner-pending — see `docs/plans/merqi/M6/reopen-decision.md`), so no closure is
claimed built or tested here; the plan below states how a confirmed gap would close on existing
conveyor primitives, with no Twenty or growth runtime. Every live clause is live-pending. No
owner, approval row or build verdict is written here (separation of duties).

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
| G1 RACI per agent | `raci.assign/revoke/list/matrix` and `crates/store/src/raci.rs`; subject kinds capability, department, programme, project, work_package; agent reachable through a position's holder/binding (`migrations/0119_organisation_position.sql`, `crates/actions/src/positions.rs`); `crates/actions/tests/raci.rs` | derived agent accountability read or explicit linkage only if M1 measures a used growth fact that needs it; no new table by default | designed, not built; owner-pending |
| G2 tenant-editable capability matrix | `job_authorities.get/set` (`crates/actions/src/organisation.rs`, `crates/store/src/job_authority.rs`); `authority.grant/revoke/list/resolve` (`crates/actions/src/authority.rs`); `capability_agents.create/update/get/list` (`crates/actions/src/capability/agents.rs`); `capability_autonomy` (`migrations/0189_capability_autonomy.sql`) | map the matrix semantics onto these layers as a derived read; no new table unless M1 proves the use | designed, not built; owner-pending |
| G3 policy history | `audit.list` and `events.list` (`crates/actions/src/handlers.rs`), `ladder.list` (`crates/actions/src/ladder/mod.rs`); `decision_policy` carries a version; coverage note states `approval_policy` has no version column | derive change history from the audit/event/ladder reads; add a version read only if M1 proves the need | designed, not built; owner-pending |
| G4 effective autonomy | Already carried in part: `authority.autonomy` and `authority.autonomy_set` (`crates/actions/src/authority.rs`), `crates/store/src/autonomy.rs`, `capability_autonomy` and programme/project ceilings (`migrations/0225_autonomy_ceiling.sql`), halt collapse via `authority.halt_set`; tests `crates/actions/tests/autonomy_read.rs`, `crates/actions/tests/autonomy_console.rs`, `crates/actions/tests/autonomy_enforcement.rs` | re-measure any residual growth fact against these before proposing anything; likely dispositioned rather than built | measured code exists; residual gap owner-pending |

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
