---
document_id: "01a2759c-b07f-7430-b078-a39b906d6a99"
version: 1
title: "Inception analysis — T20 Org charts, the chain of command and RACI"
project: "T20"
unit: "T20"
category: "inception-analysis"
published_at: "2026-12-14T17:48:12.147596+00:00"
---

# Inception analysis — T20 Org charts, the chain of command and RACI

## Current state

Measured by the plan at `main@831e63929` (2026-11-30), read-only in `docs/plans/T20/inception-analysis.md`:

- Reporting line **absent**: `department(id, parent_id)` is a department tree with no seats (`migrations/0001_platform.sql:60`); `job_binding` has no scope and no parent (`migrations/0040_organisation.sql:162`); no product hit for `report_to`, `chain_of_command` or `org_chart` under `crates/`.
- Position-scoped authority **absent**: `job_authority(tenant_id, meta_role, action, allowed)` (`migrations/0095_job_authority.sql:23`); the gate is `Scope::granted_to` (`crates/actions/src/spec.rs:548`) reached from `precheck` (`crates/actions/src/invoke.rs:1120`).
- RACI **absent**: `grep -rn "raci" migrations/ crates/` returns zero.
- Separation of duties **one column**: `development_project.implementer_id` (`migrations/0068_development_project.sql:46`).
- Escalation **prose only**: SPEC_V2 §6.6 rule 6 and `charter.escalation_path` free text (§4.2).
- Scope chain **exists**: `programme` → `project.programme_id` → `wbs_node(kind='work_package')` → `card` → `run`.
- Delegation vocabulary **one precedent**: `meeting_attendance.delegated_from`.
- UI **absent**: `/organisation` lists jobs; no chart, no RACI (`docs/design/GEMBA-WALK-SPEC.md:75`).

Assessed honestly, the primitives T20 composes already exist: the change scope chain, the card and run, the approval and its decision rows, the job binding, the meeting attendance row. The missing pieces are the edge (a seat's parent), the refinement (authority below the meta-role), the assignment surface (RACI) and the read (charts and queues).

## Reuse sources

| Source | Path:symbol | Question answered |
|---|---|---|
| Department tree | `migrations/0001_platform.sql:60` `department(parent_id)` | can a department carry a seat? No — a new table is required |
| Job placement | `migrations/0040_organisation.sql:162` `job_binding` | does a binding have a scope or a parent? No |
| Authority default | `migrations/0095_job_authority.sql:23` `job_authority` | can authority key on a seat? No — a position grant refines it |
| Gate | `crates/actions/src/spec.rs:548` `Scope::granted_to`; `crates/actions/src/invoke.rs:1120` `precheck` | where does the resolver insert? |
| SoD precedent | `migrations/0068_development_project.sql:46` `implementer_id` | what does the `R ≠ A` rule generalise? |
| Delegation vocabulary | `meeting_attendance.delegated_from` | can the vocabulary be reused? Yes |
| Scope chain | `migrations/0002_domain.sql`, `0044_plan_spine.sql`, `0097_work_package_card.sql` | what does a queue join? |
| Scoped-row shape | `migrations/0074` `organisation_layer` | is the five-nullable-FK pattern proven? Yes |
| Action registry | `crates/actions/src/control/approvals.rs`; `crates/actions/tests/` | declaration → HTTP/MCP/OpenAPI pattern |
| Console | `apps/web/src/app.rs`; `docs/design/v2.js` §10.5 | route and screen contract |

## Build vs reuse

The project is viable and incremental, not a rewrite. Build: one `position` graph (seat, parent, authority set, holder) with two chains; six new tables plus the `message` seat-addressing columns; the recursive read views `chain_of_command`, `position_queue`, `working_set`, `team_queue`; the resolver step at `precheck`; `positions.escalate_for`; the RACI surface and its three refusals; the three destinations and walk routes; the sole-holder rule and `benefits.accountable_seat`.

Reuse, never replace: `membership.role`, `tenant_role_scope` and `job_authority` remain the principals and defaults; `organisation_layer` stays configuration inheritance; the T19 approval row remains the only decision; `meeting_attendance.delegated_from` supplies the delegation vocabulary; the existing image, service, database and migration runner carry the change. Decline: a second role store, a stored chart or queue, a chat or second decision store, a second frontend, and a tenancy change.

## Risks

From `docs/plans/T20/inception-analysis.md` "Gap risks" and the plan §10:

- **Portfolio scope postdates the plan.** D78 (2026-12-02) makes portfolios first-class; the plan's `scope_kind` omits `portfolio`. Resolved (owner, 2026-12-07): `portfolio` joins vocabulary and chain validation in the design only, no migration; portfolio mechanics are D78/U2–U16.
- **Resolver regression at the common gate.** `precheck` is on every action; a wrong first step can withhold what a principal holds. Control: define the no-seat fallback (meta-role path unchanged) and prove one withhold through HTTP in U2.
- **Legacy implementer rows.** The reframe checks `raci_assignment` "where present"; rows before T20 carry only the column. Control: census and a backfill/no-backfill decision; keep the column.
- **Vacancy definition tension.** §4.7's field comment says `holder_user_id` null = vacant, while the queue paragraph says holder **and** binding null. Control: state in the design that a binding-holding seat is addressable and may decide through its job binding.
- **Second role store / sole-holder widening / messaging becoming chat.** Controlled by the fixed resolver order, the visible `sole_holder` mode, and `resolution_kind ∈ card|approval`.
- **R-T20-1..5** (role store, chart drift, chat, seed/spec disagreement, forgotten delegation) carry to the registers with the plan's mitigations.
