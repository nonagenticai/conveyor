---
document: merqi/M0-autonomy-governance-coverage
version: 1
status: draft
project: M0
category: gap-analysis
owner: business-analyst
reviewer: SRO
review_date: 2027-01-15
---

# Autonomy and RACI coverage — what conveyor already configures

The owner asked whether conveyor is already sufficiently able to configure RACI for each agent or
area of work, and whether the growth application's autonomy-governance surface is already covered.
This note answers with measured primitives only. It decides nothing; it bounds D4's "reopen only on
evidence", D5's card model and M6's re-scope.

## Baseline

Measurement note (re-checked at HEAD 2026-12-22): the RACI, authority/approval and card-model
baseline below is unchanged; the CRM entities measured absent in M0 are now built locally at HEAD
(`migrations/0208_campaign_lead_sales.sql`, `migrations/0212_lead_qualification_handover.sql`,
`migrations/0247_sales_pipeline.sql`–`migrations/0254_demand_sequences.sql`) as native typed cards,
tables and actions, live-pending. The rows in Gaps and work packages are updated accordingly.

### RACI

- Actions: `raci.assign`, `raci.revoke`, `raci.list`, `raci.matrix` (`crates/actions/src/raci.rs`).
- Table: `raci_assignment(id, tenant_id, subject_kind, subject_id, letter, position_id, meta,
  version)` (`migrations/0121_organisation_raci.sql`).
- Subject kinds: `capability`, `department`, `programme`, `project`, `work_package`
  (`crates/store/src/raci.rs`). There is no `agent`, `user`, `process` or `portfolio` subject.
- An assignment names a **position**, not a person or agent. `position.holder_user_id` points at an
  `app_user` whose kind is `human`, `agent` or `service`; `position.binding_id` points at a
  `job_binding`, which names a `capability_agent` (`migrations/0119_organisation_position.sql`,
  `migrations/0040_organisation.sql`).
- Rules: exactly one `A` per subject; an `R` requires an `A`; the same seat cannot be both `A` and
  `R`; a sole-holder tenant has an exception. The letters are accountability metadata, not gates —
  only an `approval` row decides (`docs/SPEC_V2.md` §4.7).
- `positions.update` has no `binding_id` field: an agent executor binding can be set at
  `positions.create` but not changed afterwards (`crates/actions/src/positions.rs`).
- Surfaces: `/organisation/raci`, `/organisation/chart`, `/organisation/positions/:id` in
  `apps/web`; the walk RACI spec exists. `benefits.accountable_seat` resolves a benefit through the
  RACI `A` or the change-chain approve seat (`crates/actions/src/spine/mod.rs`).

### Authority, policy and approvals

| Layer | Dimensions | Actions / files |
|---|---|---|
| RBAC role scopes | tenant × role × scope | `roles.policy_get/set/reset`; `tenant_role_scope` |
| Meta-role authority | tenant × fixed meta-role (`pm`, `coach`, `kata`, `delivery`, `ops`) × action, with `stored` / `compiled_default` / `ungoverned` source | `job_authorities.get/set`; `crates/store/src/job_authority.rs` |
| Seat authority | position × action × decision class, optional `max_effect` | `authority.grant/revoke/list/resolve`; `position_authority` |
| Delegation | position × class × user × window | `positions.delegate/revoke_delegation`; `positions.escalate_for` |
| Action approval policy | tenant × action; required/waived, self-approval, approver kind, conditions, expiry, required decisions | `approval_policies.list/get/set`; `approval_policy` |
| Decision policy | tenant × case kind × gate; `fire_when`, threshold, fail policy, action | `decision_policies.create/update/list`; `refinements.publish/list`; `decision_options.*`; `laya_configs.*` |
| Agent allowlist | tenant × capability agent × action | `capability_agents.create/update/get/list`; `allowed_actions` |
| Job binding authority | tenant × job binding × action (narrows only) | `job_bindings.*`; `meta.authority` |
| Release grants | tenant × job release: `grants[]` and `limits` | `job_releases.publish/list/retire` |
| Tool ceiling | tenant × binding / run × toolkit | `tool_bindings.*`; `tool_calls.list` |

Enforcement order at the invoke boundary: RBAC scope → seat authority (grant, then delegation) →
run budget → job-binding meta-role/authority → destructive approval gate
(`crates/actions/src/invoke.rs`, `crates/actions/src/control/approvals.rs`).

Approvals: `approvals.request/decide/list`; `approval` parents on run, card or project, a `gate`
name, a status (`pending → approved / rejected / expired / voided`), `required_decisions`, and an
immutable `approval_decision`; expiry job `approval.expire`; requester-cannot-decide
(`403 requester_cannot_decide`); human-only gates (`403 human_only_gate`); OPS dual control. The
queue is filtered by parent object or status, not by approver or agent.

### Cards, boards and programmes

- A card always has a `card_type_id`; a `card_type` is `code`, `label`, `definition` and is
  **seed/import only** — `card_types.list` is the only card-type action (`card_types.rs`,
  `migrations/0002_domain.sql`).
- Custom fields are **board-scoped** and scalar (`text|number|date|select|checkbox`);
  `custom_fields.create/update/delete/set_value/clear_value`.
- `card.meta` is a 16 KiB object accepted by `cards.create`; `cards.update` cannot change it, and no
  public action patches it.
- A card has one `parent_card_id` on the same board, or a generic `trace_link`
  (`traces|realises|derives|satisfies|conflicts`, scope `governance:write`). There is no typed
  card-to-card relation and no child read.
- A board belongs to a project (`board.project_id NOT NULL`) and is created with the project from a
  board template; there is no `boards.create`. A campaign is not a board concept: it is the typed
  `campaign` row and the `campaign.create`/`campaign.get`/`campaign.list` actions
  (`migrations/0208_campaign_lead_sales.sql`). A lane has a free name and one
  of five kinds (`intake|active|waiting|done|archive`); WIP is soft for `cards.move`.
- The programme has `owner_user_id` and a portfolio, but no type, template, SRO, BCM or sponsor
  column; SRO/BCM/sponsoring group are jobs and seats. A WBS `work_package` must name a card.
- **CRM entities built locally at HEAD (not live):** beside the card/board spine, the seed carries
  the card types `crm_lead`, `crm_contact` and `crm_company` (`seed/catalogue.json`); migrations
  `migrations/0208_campaign_lead_sales.sql` (`campaign`, `lead`, `sales_transition`),
  `migrations/0212_lead_qualification_handover.sql` (`lead_qualification`, `lead_handover`),
  `migrations/0247_sales_pipeline.sql` (`sales_pipeline`, `company`, `contact`,
  `contact_company_link`, `opportunity`, `deal`, `sales_step`),
  `migrations/0253_proposals_pricing_contracts.sql` (`pricing_basis`, `sales_proposal`,
  `sales_proposal_claim`, `sales_proposal_line`, `sales_contract`) and
  `migrations/0254_demand_sequences.sql` (`demand_sequence`, `demand_sequence_step`,
  `demand_sequence_enrollment`, `demand_sequence_step_execution`),
  `migrations/0255_campaign_diagnostics.sql` (`campaign_diagnostic`) and
  `migrations/0256_crm_typed_links.sql` (`lead_link`) define the typed tables.
  Registered actions at HEAD (`docs/design/data/actions.json`, 1413 actions / 221 families)
  include `campaign.*` (including `campaign.diagnose`/`campaign.diagnostics_get`/
  `campaign.diagnostics_list`), `lead.*`, `sales.advance`/`sales.approve`, `pipeline.*`,
  `company.*`, `contact.*` (including `contact.link_lead`/`contact.lead_links`), `opportunity.*`,
  `deal.*`, `sdr.*`, `gtm.*`, `pricing.*`/`proposal.*`/`contract.*`
  (`crates/actions/src/proposals.rs`), `sequence.*` (`crates/actions/src/sequence.rs`) and
  `i18n.*` (`crates/actions/src/i18n.rs`) and `metrics.data_maturity`. No external CRM is
  introduced (D4); none of this is claimed live.

## Target

The growth surface claimed in D3 — effective autonomy, tenant-editable capability matrix, policy
history, approval queue and lifecycle — and RACI per agent or area of work.

## Gaps and work packages

| Item | Verdict | Evidence | Gap / owning project |
|---|---|---|---|
| RACI per area of work | **Covered** | four actions, five subject kinds, seat-addressed; one `A` per subject; console and walk screens | none |
| RACI per agent | **Partial** | agent only through the seat it holds or is bound to; no agent subject kind; `positions.update` cannot change `binding_id` | G1: decide in M2 whether seat-addressed accountability is sufficient; add an agent linkage only if M1 measures a used growth fact that needs it |
| Approval queue and lifecycle | **Covered** | `approvals.*`, policies, statuses, expiry, dual control, `/approvals`, walk approvals screen | none |
| Tenant-editable capability matrix | **Partial / different** | `job_authorities.*` is tenant × five fixed meta-roles × action; `authority.*` is seat × action; `capability_agents.allowed_actions` is agent × action; no capability × autonomy-level matrix | G2: M2 maps growth's matrix semantics to these layers and designs a derived read only if M1 proves the use |
| Policy history | **Partial** | `audit.list`, `events.list`, `ladder.list` give a derivable change log; `approval_policy` has no version column and no list-versions action; `decision_policy` is updated in place with a `version` | G3: M2/M6 design a policy-version read only if M1 proves the need |
| Effective autonomy | **Absent as a concept** | no autonomy vocabulary, level or per-agent/per-capability read in the census, crates or migrations; nearest are `authority.resolve`, `job_authorities.get`, `capability_agents.get` | G4: M2 decides whether a derived "effective authority" read is worth building; no new table unless M1 proves a used fact |
| Typed lead card and links | **Built locally (not live)** | `crm_lead`, `crm_contact` and `crm_company` card types (`seed/catalogue.json`); the typed `contact_company_link` card relation and `contact.link_company`/`contact.links` actions (`migrations/0247_sales_pipeline.sql`) and the `lead_link` relation and `contact.link_lead`/`contact.lead_links` actions (`migrations/0256_crm_typed_links.sql`), all in `docs/design/data/actions.json`; card types remain seed-only and custom fields board-scoped scalar; live deployment pending | G5 closed locally by M3 WP-E1 and WP-M6 (`crates/actions/src/sales_pipeline.rs`); live-pending |
| CRM entities | **Built locally (not live)** | typed tables in `migrations/0208_campaign_lead_sales.sql`, `migrations/0212_lead_qualification_handover.sql`, `migrations/0247_sales_pipeline.sql`, `migrations/0253_proposals_pricing_contracts.sql`, `migrations/0254_demand_sequences.sql`, `migrations/0255_campaign_diagnostics.sql`, `migrations/0256_crm_typed_links.sql`; registered actions (`campaign.*` including `campaign.diagnose`/`campaign.diagnostics_get`/`campaign.diagnostics_list`, `lead.*`, `sales.*`, `pipeline.*`, `company.*`, `contact.*`, `opportunity.*`, `deal.*`, `pricing.*`, `proposal.*`, `contract.*`, `sequence.*`) in `docs/design/data/actions.json` (1413 actions / 221 families); `crates/actions/src/sales_pipeline.rs` and `crates/actions/src/proposals.rs` | G6 closed locally by M3/M4 over native typed cards and tables (M6-S01/S15); no external CRM (D4); `pricing.*`/`proposal.*`/`contract.*` and `sequence.*` are registered in `docs/design/data/actions.json` and live-pending |

**Verdict for the owner.** The claim is **partly true, not sufficient as stated**. RACI per area of
work and the approval queue are genuinely covered. RACI per agent is only indirect, and the growth
autonomy surface — effective autonomy, a capability × autonomy matrix and policy-value history — is
absent or semantically different. The CRM entities are no longer absent: they are built locally at
HEAD as native typed cards, tables and actions (migrations 0208/0212/0247–0257), live-pending with
no external CRM. It cannot be dismissed as "already in conveyor"; the M2 design must state what it
maps, what it leaves to the existing resolution actions, and what it builds.

No work package is created in M0. M1 measures which growth facts are actually used; M2 designs;
M6 carries only the governance gap the evidence confirms, and retires if none is confirmed.

## Links

- `decisions/D4-fresh-build-posture.md`, `decisions/D5-marketing-sales-operating-model.md`
- `decisions/D3-twenty-and-growth.md`
- `briefs/M1-as-is-analysis.md`, `briefs/M2-target-architecture.md`,
  `briefs/M6-growth-and-twenty.md`
- `docs/SPEC_V2.md` §4.7, §5.4, §7.1–§7.3
- `docs/plans/T20-org-charts-and-chain-of-command.md`
