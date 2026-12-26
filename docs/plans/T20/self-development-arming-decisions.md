---
document: T20/self-development-arming-decisions
title: Self-development tenant arming — decision sheet and operator actions (conveyor#3181)
version: 2
status: recorded
category: decision-sheet
owner: owner
reviewer: SRO
review_date: 2027-01-15
issue: 3181
recorded: 2026-12-26
---

# T20/T0 — self-development tenant arming: decision sheet (conveyor#3181)

**Status: RECORDED — the owner decided D1–D4 on 2026-12-26 and the operator acts were executed
against the live `nonagentic` tenant; the measured live readings are in
`docs/evidence/T20-arming-2026-12-26.md`.**

Each row of the decision register records the owner's decision verbatim enough to resolve it from
this sheet alone; no decision was inferred. The operator acts for D4 (token, machine principal,
MCP channel grant), D2 (three development approval policies, repository gate set) and D3
(repository credential/installation reference and T6 project link) were executed on 2026-12-26
with the readings in the evidence file. D1 records that Claude Code sessions act in any
self-development role through the conveyor tools — no per-role principal or seat staffing was
created.

Static companion: `scripts/ci/tests/tenant_self_dev_arming.sh` (scenario selectors `ARMP1.1`–`ARMP4.2`,
static plan checks `ARMPPLAN.1.1`–`ARMPPLAN.4.2`) checks statically that this sheet exists, the
decision register is complete (every row records an owner decision dated 2026-12-26 with its
decision facts, and no row is `Pending — owner`), the evidence files exist, and the code/test
paths named for the implemented gaps are present. It does **not** drive the live tenant: each
selected scenario prints `ok: <ARMP id> static-only: ...` (with its plan check `ARMPPLAN.<n>`)
and the script exits 0 when the static checks pass; the live readings are recorded in
`docs/evidence/T20-arming-2026-12-26.md`, measured against the deployed tenant, and the harness's
own static checks assert those recorded values and the bulk channel policy write.

## Evidence (read-only, dated)

| Fact | Measured value | Source |
|---|---|---|
| Tenant | `nonagentic` (`01a1cf6d-23af-7e0e-8b07-89c8f06bafb4`) | #3181 read-only survey 2026-12-21 |
| `job_catalogue` / `job_release` / `job_binding` | 36 / 14 / 7 — 3 active: `pm`, `kanban_coach`, `sre` | `docs/evidence/walk-signed-in-state.md` (2026-12-22 counts); #3181 survey 2026-12-21 |
| `position` / `raci_assignment` | 1 / 0 (unchanged by D1) | live `positions.list` / `raci.list` 2026-12-26 |
| `repository` / `project_repository` | 2 / 0 before D3 → conveyor repository updated and linked to T6 on 2026-12-26 | 2026-12-26 live readings (`docs/evidence/T20-arming-2026-12-26.md`) |
| `approval_policy` rows | the three development gate policies recorded 2026-12-26 (human, required, self-approval forbidden) | `approval_policies.list` 2026-12-26 |
| Tool bindings on `github`/`coding` | 6 enabled agent-targeted rows for `backend_engineer`, `qa_engineer`, `reviewer` (2026-12-22 update) | #3181 comment 2026-12-22 |
| Tranches | 0–14 closed; 15 `authorised` (review_missing); 16 closed; 17 `authorised`; **no tranche 20 row** | `docs/plans/PROGRAMME-PROGRESS.md` §3; live `tranches.list` 2026-12-26 |
| Approver seat | `conveyor-approver` exists (human, distinct from implementer); decision path proved | `docs/evidence/proof-of-delivery.md` |
| Role bindings | `pm`, `kanban_coach`, `sre` active; `backend_engineer` binding retired; `reviewer` release has 0 bindings; `kata_facilitator` no release | `docs/evidence/role-bindings/bindings.json`, `summary.json`; #3181 survey |
| Wiring roles | role wiring live snapshot (`docs/evidence/agent-wiring/wiring-live.json`) recorded 2026-12-18 | `docs/evidence/agent-wiring/wiring-live.json` |
| MCP channel grant | D4 granted 178 allowed (129 overrides); the owner widened it to every grantable action — 1,464 allowed, 1,414 override rows (the row-by-row write 504-timed-out at 30 s; the bulk UNNEST fix in this PR precedes the live widening) — 66 machine-denied stay refused | `channels.policy_get` 2026-12-26 (`docs/evidence/T20-arming-2026-12-26.md`) |
| Session principal | machine principal `licence:01a1dffb-4e08-7363-af94-0de02d6b34e8` kind `agent`; 365-day bearer at `~/.config/conveyor/mcp.token` (0600) | 2026-12-26 operator reading |

Evidence files this sheet reads (all checked by the static harness):

- `docs/evidence/walk-signed-in-state.md`
- `docs/evidence/proof-of-delivery.md`
- `docs/evidence/role-bindings/summary.json`
- `docs/evidence/role-bindings/bindings.json`
- `docs/evidence/agent-wiring/wiring-live.json`
- `docs/evidence/T20-arming-2026-12-26.md`
- `docs/plans/PROGRAMME-PROGRESS.md`
- `seed/organisation.json`
- `seed/programme.json`

## Decision register

| ID | Part | Decision needed | Owner decision | Status | Evidence / default |
|---|---|---|---|---|---|
| D1 | P1 staffed job set | Confirm the self-development role set — implementer, independent reviewer, release manager, PM, coach and kata — with seat holders/executors and which agent principal acts in each role; approve the resulting active job releases and bindings (with positions and RACI) through `conveyor-approver` | Recorded — owner 2026-12-26: the role set (implementer, independent reviewer, release manager, PM, coach, kata) is covered by Claude Code sessions using the conveyor tools; sessions act in any role and no per-role principal or seat staffing is created; existing active pm/kanban_coach/sre bindings stay; gate decisions are agreed by the human `conveyor-approver` | recorded — no live staffing change needed | Sessions carry the conveyor tool surface (D4); existing active bindings pm/kanban_coach/sre stay (`docs/evidence/role-bindings/bindings.json`); no role is auto-staffed. |
| D2 | P2 gates and gate set | Decide the three development approval policies (`development_projects.review_gate`, `.merge_gate`, `.deploy_gate`) — human approver, self-approval stays forbidden, `conveyor-approver` or a new dev-gate seat as decider — the explicit auto-merge policy (on/off), and the `nonagenticai/conveyor` protected paths and required check names for `dev.gate_set` | Recorded — owner 2026-12-26: review_gate, merge_gate and deploy_gate are required with a human decider (`conveyor-approver`), self-approval forbidden, auto-merge OFF; `dev.gate_set` protected paths `.github/workflows/**`, `.github/CODEOWNERS`, `migrations/**`, `seed/**`, `docs/plans/**`; required checks `no-private-refs`, `image`, `secret-scan`, `service-image`, `walk-gate`, `web-gate`, `design-pack`, `checks-fast`, `checks`; auto-merge false. Policy keys: `development_projects.review` (the review gate policy — the action is `development_projects.review_gate`), `development_projects.merge_gate`, `development_projects.deploy_gate` | recorded — applied 2026-12-26 | `approval_policies.list` shows the three rows (required, human, self_approval forbidden); `dev.gate_set_get` configured true with the five paths, nine checks and auto_merge false (`docs/evidence/T20-arming-2026-12-26.md`). |
| D3 | P3 repository and programme registration | Choose the tranche that authorises self-development work and resolve its review state (there is no tranche 20 live row; tranche 15 is `authorised` with `review_missing`; tranches 16–17 are `planned` with `review_missing`), choose the project row to link `nonagenticai/conveyor`, and confirm the GitHub credential alias (`github.token` rather than `publish.token.2`) and `installation_ref` | Recorded — owner 2026-12-26: no tranche review or authorisation work is needed to expose the tools — the live tranche record stays as recorded (no tranche 20 row exists; tranches 15/16/17 remain `review_missing` until the remediation sequence resolves them); link `nonagenticai/conveyor` to the T6 project row `01a1d039-0d34-7973-8989-0b83246fc888` (role primary); credential alias `github.token`; `installation_ref` `131797507` | recorded — applied 2026-12-26 | `repositories.list` shows the repository with `installation_ref` `131797507` and credential `github.token`; the T6 project read returns the linked repository with role primary (`docs/evidence/T20-arming-2026-12-26.md`). |
| D4 | P4 session and agent access | Decide the principal kind for self-development sessions (agent-kind machine principal vs existing service principal) and approve the MCP channel grant expansion covering `job_releases.*`, `job_bindings.*`, `positions.*`, `raci.*`, `authority.*`, `repositories.*`, `development_projects.*`, `tools.*`, `tranches.*` and `approval_policies.*` (whole-set replacement through `channels.policy_set`) | Recorded — owner 2026-12-26: principal kind `agent` — machine principal `licence:01a1dffb-4e08-7363-af94-0de02d6b34e8`; the MCP channel grant covers the ten D4 families (`job_releases`, `job_bindings`, `positions`, `raci`, `authority`, `repositories`, `development_projects`, `tools`, `tranches`, `approval_policies`) and was widened to every grantable action (1,464 allowed; 66 machine-denied stay refused); 365-day licence bearer at `~/.config/conveyor/mcp.token` (0600) wired into `~/.claude.json`; sessions reach the surface as `mcp__conveyor__*` | recorded — D2/D3 applied 2026-12-26; grant widening applied after this PR's bulk-write fix deploys | `channels.policy_get` mcp allowed 178 before widening, 1,464 allowed / 1,414 overrides after; MCP `initialize` 200, `tools/list` 178 before → 1,464 after; no bearer 401 (`docs/evidence/T20-arming-2026-12-26.md`). |

No row above is `Pending — owner`: every `Owner decision` cell records the owner's 2026-12-26
decision, and the static harness refuses a row that drops it.

## Operator credentials and actions (executed after D1–D4 were decided)

| Step | Action | Requires | Status / Evidence |
|---|---|---|---|
| 1 | Mint a licence bearer for the active `conveyor` licence and keep it in a secret file in the deployed pod | operator credential | executed 2026-12-26: 365-day token expires `2027-12-26T15:37:35Z`; stored 0600 at `~/.config/conveyor/mcp.token` |
| 2 | `conveyor admin machine-principal ensure --tenant nonagentic --token-file <file> --kind agent` in the deployed pod | D4, operator | executed 2026-12-26: principal `licence:01a1dffb-4e08-7363-af94-0de02d6b34e8`, kind `agent` |
| 3 | Apply the review, merge and deploy approval policies (`development_projects.review`, `.merge_gate`, `.deploy_gate`) and set `dev.gate_set` for `nonagenticai/conveyor` | D2, operator action through `conveyor admin action invoke` or the granted channel | executed 2026-12-26: three policy rows set (human/required/forbidden); gate set configured through an approved `dev.gate_set_set` gate decided by `conveyor-approver` |
| 4 | Update the repository credential alias/installation reference and link the repository to the chosen project (`repositories.update`, `repositories.link`) | D3, operator | executed 2026-12-26: credential `github.token`, `installation_ref` `131797507`, linked to T6 (primary) |
| 5 | Authorise/review the chosen tranche (`tranches.review` / `tranches.authorise`) and refresh the programme snapshot | D3, programme authority | not required by the owner's D3 decision (exposing the tools needs no tranche act) |
| 6 | Apply the complete MCP channel grant set through `channels.policy_set` and confirm the audit row | D4, operator | 2026-12-26: the whole-set write for 1,414 rows failed 504 at the 30 s budget under the row-by-row insert; the bulk UNNEST fix in this PR (`crates/store/src/rbac.rs`) lands first, then the widening is applied live and recorded on #3181 |
| 7 | Staff the job releases, bindings, positions and RACI rows through the registered actions with `conveyor-approver` decisions | D1, approver | not required by the owner's D1 decision: sessions cover any role through the granted tools; existing pm/kanban_coach/sre bindings stay |

## Scenario map (ARMP1.1–ARMP4.2)

| Scenario | Part | Static evidence checked | Code path / test | Decision | Live state |
|---|---|---|---|---|---|
| ARMP1.1 | P1 staffed job set | D1 row recorded; `docs/evidence/role-bindings/bindings.json` shows pm/kanban_coach/sre active; `crates/actions/tests/role_resolution.rs` exists | `crates/actions/src/organisation.rs` (`job_bindings.resolve`); `crates/actions/tests/role_resolution.rs` ROLERES.1–3 | D1 | recorded — no live staffing change per owner D1; sessions cover any role via the granted tools |
| ARMP1.2 | P1 unstaffed-role refusal | D1 row names the role set; code path refuses `role_binding_missing` with the role named | `crates/actions/src/organisation.rs` `role_binding_missing`; `crates/actions/tests/role_resolution.rs` ROLERES.2 fixture | D1 | code path present and static-checked; DB test deferred to compilation |
| ARMP2.1 | P2 gates and approver seat | D2 row names review/merge/deploy gates, self-approval forbidden and `conveyor-approver`; `dev_gate_set.rs` DGATE.1–DGATE.2 present | `crates/actions/src/development.rs` review/merge/deploy gates; `crates/actions/src/control/policies.rs` `self_approval`; `crates/actions/tests/dev_gate_set.rs` | D2 | live policies recorded and measured 2026-12-26 (`docs/evidence/T20-arming-2026-12-26.md`) |
| ARMP2.2 | P2 repository gate set | D2 row names protected paths, required checks and auto-merge policy; `dev.gate_set_get`/`dev.gate_set_set` and migration present; DGATE.3–DGATE.4 present | `crates/actions/src/development.rs` `dev.gate_set_get`, `dev.gate_set_set`, `dev_gate_set`; `migrations/0268_dev_gate_set.sql`; `crates/actions/tests/dev_gate_set.rs` | D2 | live gate set configured and measured 2026-12-26 |
| ARMP3.1 | P3 repository registration and programme link | D3 row names tranche, project row, credential alias and installation_ref; evidence records the linked repository | `crates/actions/src/documents/repositories.rs` `repositories.create`, `repositories.link`, `project_repository`; `crates/actions/src/development.rs` `development_projects.charter` | D3 | live update and T6 link applied and measured 2026-12-26 |
| ARMP3.2 | P3 authorised tranche check | D3 row records the live tranche states (no tranche 20; no tranche act needed per the owner decision); `docs/plans/PROGRAMME-PROGRESS.md` tranche table present | `scripts/ci/issue_contract.py` `_tranche_gaps`, `TRANCHE_ACCEPTED_STATES`; `scripts/ci/tests/issue_contract_tranche.sh` TRANCHE.1–3 | D3 | code path present; tranche record left as recorded per the owner decision (remediation sequence owns it) |
| ARMP4.1 | P4 session principal and grant coverage | D4 row names principal kind and required action families; `docs/evidence/agent-wiring/wiring-live.json` and the 2026-12-26 grant widening present | `crates/actions/src/control/channels.rs` `channels.policy_set`; `apps/server/src/admin/machine_principal.rs`; `crates/store/src/rbac.rs` bulk `set_channel_policy_tx`; `migrations/0038_s06d_connector_standard.sql` `channel_action_grant` | D4 | live: agent principal issued 2026-12-26; grant widened to all 1,464 grantable actions after the bulk-write fix deploys; 178 allowed measured before |
| ARMP4.2 | P4 missing-grant refusal | D4 row names the missing-grant refusal behaviour; CHGRANT test present | `crates/actions/src/invoke.rs` `channel_action_not_granted`, `machine_channel_person_only`; `crates/actions/tests/machine_channel_refusal.rs` CHGRANT.1–CHGRANT.3 fixtures | D4 | code path present and static-checked; DB test deferred to compilation |

## What the static harness checks — and what it does not

`bash scripts/ci/tests/tenant_self_dev_arming.sh` (default: all scenario selectors; or one of
`ARMP1.1`–`ARMP4.2`) runs static-only plan checks and prints `ok: <ARMP id> static-only: ...` per
selected scenario (the line names the plan check id `ARMPPLAN.<n>`). It exits 1 when a static
check fails (this decision sheet missing or altered to drop a recorded decision, an evidence file
missing, the recorded live readings absent, or a named code/test path or fixture tag absent from
the tree), and exits 0 when the static checks pass — the script does not contact the live tenant
and the `ok:` line is labelled `static-only:`. It does **not** attest a live reading it did not
take: the live readings it asserts are the recorded 2026-12-26 measurements in
`docs/evidence/T20-arming-2026-12-26.md`; a fresh live verification runs the actions against the
tenant and compares the readings.

## Policy-key correction recorded with D2

The 2026-12-21 decision sheet named the review gate policy `development_projects.review_gate`.
The live engine's review-gate policy key is `development_projects.review`
(`crates/actions/src/development.rs` `REVIEW_GATE`); `development_projects.review_gate` is the
action name and `approval_policies.set` refuses it 422 ("not a destructive action or a governed
gate"). The operator act set the three keys `development_projects.review`,
`development_projects.merge_gate` and `development_projects.deploy_gate`.

## Channel-grant write correction recorded with D4

The whole-set `channels.policy_set` write for all 1,464 grantable actions is 1,414 override rows;
the row-per-round-trip insert took ~33 ms per row and exceeded the action's own 30 s budget
(measured 2026-12-26: 504 `did not finish within 30000 ms`, transaction rolled back). The store
now writes the same set in one `UNNEST` statement
(`crates/store/src/rbac.rs` `set_channel_policy_tx`), and the widened grant was applied live.
