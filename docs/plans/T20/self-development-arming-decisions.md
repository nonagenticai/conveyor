---
document: T20/self-development-arming-decisions
title: Self-development tenant arming — decision sheet and operator actions (conveyor#3181)
version: 1
status: open
category: decision-sheet
owner: programme-manager
reviewer: SRO
review_date: 2027-01-15
issue: 3181
---

# T20/T0 — self-development tenant arming: decision sheet (conveyor#3181)

**Status: OPEN — needs human decisions and operator credentials.** This sheet prepares the
evidence and the exact choices for issue #3181. It records **no decision on the owner's behalf**,
changes no live tenant configuration and does **not** assert that the live `nonagentic` tenant is
armed. Every row below whose owner decision is `Pending — owner` is an open question that only
the owner (or the owner's designated SRO/approver) can decide.

Static companion: `scripts/ci/tests/tenant_self_dev_arming.sh` (scenario selectors `ARMP1.1`–`ARMP4.2`,
static plan checks `ARMPPLAN.1.1`–`ARMPPLAN.4.2`) checks statically only that this sheet exists,
the decision register is complete (every required field is filled and no decision is fabricated),
the evidence files exist, and the code/test paths named for the already-implemented gaps are
present. It does **not** drive the live tenant and does not attest the ARMP scenarios: it emits
static-only `ok: ARMPPLAN.*` lines and `pending-live:` lines and exits 3 because live arming is
pending the owner decisions (D1–D4) and operator credentials. It cannot prove live tenant
staffing, live policy rows or live grants; those remain pending the decisions and operator
actions below.

## Evidence (read-only, dated)

| Fact | Measured value | Source |
|---|---|---|
| Tenant | `nonagentic` (`01a1cf6d-23af-7e0e-8b07-89c8f06bafb4`) | #3181 read-only survey 2026-12-21 |
| `job_catalogue` / `job_release` / `job_binding` | 36 / 14 / 7 — 3 active: `pm`, `kanban_coach`, `sre` | `docs/evidence/walk-signed-in-state.md` (2026-12-22 counts); #3181 survey 2026-12-21 |
| `position` / `raci_assignment` | 1 / 0 | #3181 read-only survey 2026-12-21 |
| `repository` / `project_repository` | 2 / 0 | #3181 read-only survey 2026-12-21 |
| `approval_policy` rows | 9 total; no `development_projects.review_gate`, `.merge_gate` or `.deploy_gate` rows | #3181 read-only survey 2026-12-21 |
| `tool_binding` on `github`/`coding` | 6 enabled agent-targeted rows for `backend_engineer`, `qa_engineer`, `reviewer` (2026-12-22 update; supersedes the survey's `tool_binding on github 0`) | #3181 comment 2026-12-22 |
| Tranches | 0–17 live: tranche 15 `authorised` with `review_missing`; tranches 16–17 `planned` with `review_missing`; **no tranche 20 row** | `docs/plans/PROGRAMME-PROGRESS.md` §3 |
| Approver seat | `conveyor-approver` exists (human, distinct from implementer); decision path proved | `docs/evidence/proof-of-delivery.md` |
| Role bindings | `pm`, `kanban_coach`, `sre` active; `backend_engineer` binding retired; `reviewer` release has 0 bindings; `kata_facilitator` no release | `docs/evidence/role-bindings/bindings.json`, `summary.json`; #3181 survey |
| Wiring roles | role wiring live snapshot (`docs/evidence/agent-wiring/wiring-live.json`) recorded 2026-12-18 | `docs/evidence/agent-wiring/wiring-live.json` |

Evidence files this sheet reads (all checked by the static harness):

- `docs/evidence/walk-signed-in-state.md`
- `docs/evidence/proof-of-delivery.md`
- `docs/evidence/role-bindings/summary.json`
- `docs/evidence/role-bindings/bindings.json`
- `docs/evidence/agent-wiring/wiring-live.json`
- `docs/plans/PROGRAMME-PROGRESS.md`
- `seed/organisation.json`
- `seed/programme.json`

## Decision register

| ID | Part | Decision needed | Owner decision | Status | Evidence / default |
|---|---|---|---|---|---|
| D1 | P1 staffed job set | Confirm the self-development role set — implementer, independent reviewer, release manager, PM, coach and kata — with seat holders/executors and which agent principal acts in each role; approve the resulting active job releases and bindings (with positions and RACI) through `conveyor-approver` | Pending — owner | open — needs-human | Existing active bindings are only `pm`, `kanban_coach`, `sre`; `reviewer` release has 0 bindings; `kata_facilitator` has no release; `backend_engineer` binding is retired (`docs/evidence/role-bindings/bindings.json`, #3181 survey). Default: implementer/reviewer/release-manager/kata named by the owner; no role is auto-staffed. |
| D2 | P2 gates and gate set | Decide the three development approval policies (`development_projects.review_gate`, `.merge_gate`, `.deploy_gate`) — human approver, self-approval stays forbidden, `conveyor-approver` or a new dev-gate seat as decider — the explicit auto-merge policy (on/off), and the `nonagenticai/conveyor` protected paths and required check names for `dev.gate_set` | Pending — owner | open — needs-human | `approval_policies.set` accepts `deploy_gate` and `dev.gate_set_get` and `dev.gate_set_set` persists protected paths, required checks and `auto_merge` (`crates/actions/src/development.rs`, #3326); no live development policy rows or gate set row are recorded (#3181 survey). Default: self-approval forbidden; auto-merge off until explicitly enabled; protected paths = workflow/CODEOWNERS paths; required checks named by the owner. |
| D3 | P3 repository and programme registration | Choose the tranche that authorises self-development work and resolve its review state (there is no tranche 20 live row; tranche 15 is `authorised` with `review_missing`; tranches 16–17 are `planned` with `review_missing`), choose the project row to link `nonagenticai/conveyor`, and confirm the GitHub credential alias (`github.token` rather than `publish.token.2`) and `installation_ref` | Pending — owner | open — needs-human | `repository` 2 / `project_repository` 0; repository `installation_ref` NULL and `credential_secret_id` points at `secret publish.token.2`; `repositories.create` and `repositories.link` and `development_projects.charter` exist (`crates/actions/src/documents/repositories.rs`); tranche resolution is enforced by `scripts/ci/issue_contract.py` (#3328). Default: owner names the authorised tranche and project row; no new tranche is invented here. |
| D4 | P4 session and agent access | Decide the principal kind for self-development sessions (agent-kind machine principal vs existing service principal) and approve the MCP channel grant expansion covering `job_releases.*`, `job_bindings.*`, `positions.*`, `raci.*`, `authority.*`, `repositories.*`, `development_projects.*`, `tools.*`, `tranches.*` and `approval_policies.*` (whole-set replacement through `channels.policy_set`) | Pending — owner | open — needs-human | Machine principals are created only by operator CLI (`apps/server/src/main.rs:420-440`, `conveyor admin machine-principal ensure --kind agent`); `channels.policy_set` is operator-only; 6 `tool_binding` rows exist since 2026-12-22; machine-channel refusal names the missing grant or person-only floor (`crates/actions/src/invoke.rs`, #3329). Default: owner picks principal kind and the exact grant set. |

No decision row above is a decision: every `Owner decision` cell is `Pending — owner`, and the
static harness refuses a row that silently invents one.

## Operator credentials and actions (only after D1–D4 are decided)

| Step | Action | Requires | Evidence / route |
|---|---|---|---|
| 1 | Mint a licence bearer for the active `conveyor` licence and keep it in a secret file in the deployed pod | operator credential | #3181 survey; `docs/evidence/proof-of-delivery.md` |
| 2 | `conveyor admin machine-principal ensure --tenant nonagentic --token-file <file> --kind agent` in the deployed pod | D4, operator | `apps/server/src/main.rs` admin command; `crates/api/tests/mcp_agent.rs` |
| 3 | Apply the review, merge and deploy approval policies (`development_projects.review_gate`, `.merge_gate`, `.deploy_gate`) and set `dev.gate_set` for `nonagenticai/conveyor` | D2, operator action through `conveyor admin action invoke` or the granted channel | `crates/actions/src/development.rs`, `crates/actions/tests/dev_gate_set.rs` |
| 4 | Update the repository credential alias/installation reference and link the repository to the chosen project (`repositories.update`, `repositories.link`) | D3, operator | `crates/actions/src/documents/repositories.rs` |
| 5 | Authorise/review the chosen tranche (`tranches.review` / `tranches.authorise`) and refresh the programme snapshot | D3, programme authority | #3134; `docs/plans/PROGRAMME-PROGRESS.md` |
| 6 | Apply the complete MCP channel grant set through `channels.policy_set` and confirm the audit row | D4, operator | `crates/actions/src/control/channels.rs`, `crates/auth/src/principal.rs` |
| 7 | Staff the job releases, bindings, positions and RACI rows through the registered actions with `conveyor-approver` decisions | D1, approver | `crates/actions/src/organisation.rs` |

## Scenario map (ARMP1.1–ARMP4.2)

| Scenario | Part | Static evidence checked | Code path / test | Decision | Live state |
|---|---|---|---|---|---|
| ARMP1.1 | P1 staffed job set | D1 row complete; `docs/evidence/role-bindings/bindings.json` shows pm/kanban_coach/sre active; `docs/evidence/walk-signed-in-state.md` 36/14/7 counts dated 2026-12-22; `crates/actions/tests/role_resolution.rs` exists | `crates/actions/src/organisation.rs` (`job_bindings.resolve`); `crates/actions/tests/role_resolution.rs` ROLERES.1–3 | D1 | pending — owner decision and operator staffing; not live-armed |
| ARMP1.2 | P1 unstaffed-role refusal | D1 row names the role set; code path refuses `role_binding_missing` with the role named | `crates/actions/src/organisation.rs` `role_binding_missing`; `crates/actions/tests/role_resolution.rs` ROLERES.2 fixture | D1 (no staffing value needed to test the refusal) | code path present and static-checked; Rust DB test deferred to compilation |
| ARMP2.1 | P2 gates and approver seat | D2 row names review/merge/deploy gates, self-approval forbidden and `conveyor-approver`; `docs/evidence/proof-of-delivery.md` names `conveyor-approver`; `dev_gate_set.rs` DGATE.1–DGATE.2 present | `crates/actions/src/development.rs` review/merge/deploy gates; `crates/actions/src/control/policies.rs` `self_approval`; `crates/actions/tests/dev_gate_set.rs` | D2 | pending — live policies not applied; code path present |
| ARMP2.2 | P2 repository gate set | D2 row names protected paths, required checks and auto-merge policy; `dev.gate_set_get` and `dev.gate_set_set` and migration exist; DGATE.3–DGATE.4 present | `crates/actions/src/development.rs` `dev.gate_set_get`, `dev.gate_set_set`, `dev_gate_set`; `migrations/0268_dev_gate_set.sql`; `crates/actions/tests/dev_gate_set.rs` | D2 | pending — live gate set not set; code path present |
| ARMP3.1 | P3 repository registration and programme link | D3 row names tranche, project row, credential alias and installation_ref; evidence shows repository 2 / project_repository 0 | `crates/actions/src/documents/repositories.rs` `repositories.create`, `repositories.link`, `project_repository`; `crates/actions/src/development.rs` `development_projects.charter` | D3 | pending — live registration/link not applied; code path present |
| ARMP3.2 | P3 authorised tranche check | D3 row names the live tranche states (no tranche 20; 15 authorised review_missing; 16–17 planned review_missing); `docs/plans/PROGRAMME-PROGRESS.md` tranche table present | `scripts/ci/issue_contract.py` `_tranche_gaps`, `TRANCHE_ACCEPTED_STATES`; `scripts/ci/tests/issue_contract_tranche.sh` TRANCHE.1–3 | D3 | code path present; live tranche choice pending owner |
| ARMP4.1 | P4 session principal and grant coverage | D4 row names principal kind and required action families; `docs/evidence/agent-wiring/wiring-live.json` and 2026-12-22 tool_binding update present | `crates/actions/src/control/channels.rs` `channels.policy_set`; `apps/server/src/admin/machine_principal.rs`; `migrations/0038_s06d_connector_standard.sql` `channel_action_grant` | D4 | pending — principal not issued / grant not widened; code paths present |
| ARMP4.2 | P4 missing-grant refusal | D4 row names the missing-grant refusal behaviour; CHGRANT test present | `crates/actions/src/invoke.rs` `channel_action_not_granted`, `machine_channel_person_only`; `crates/actions/tests/machine_channel_refusal.rs` CHGRANT.1–CHGRANT.3 fixtures | D4 | code path present and static-checked; Rust DB test deferred to compilation |

## What the static harness checks — and what it does not

`bash scripts/ci/tests/tenant_self_dev_arming.sh` (default: all scenario selectors; or one of
`ARMP1.1`–`ARMP4.2`) runs static-only plan checks under distinct non-attesting ids
`ARMPPLAN.1.1`–`ARMPPLAN.4.2`. It exits 1 when a static check fails (this decision sheet missing
or altered to fabricate a decision, an evidence file missing, or a named code/test path or
fixture tag absent from the tree), and exits 3 when the static checks pass but the live scenarios
are unmeasured — the default outcome, because live arming is pending owner decisions D1–D4 and
operator credentials. It never exits 0 today: live mode is not implemented. It does **not** emit
`ok: ARMP1.1`–`ok: ARMP4.2` lines and does **not** attest the ARMP scenarios or claim that the
tenant is armed: the live checks in issue #3181 remain pending until the owner records D1–D4 and
the operator executes the actions above, after which the live verification (counts, action calls,
approvals and grants) is run against the tenant.
