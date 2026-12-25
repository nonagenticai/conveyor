---
document: merqi/wave-e/sales-pipeline
version: 1
status: draft
project: M3
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
wave: E
live_status: live-pending
---

# Wave E.2 — Sales pipeline (M3, local definition and WP-E1 build-out)

## Ruling 26 status

Deferred by ruling 26; the owner lifted ruling 26 on 2026-12-22 for **local Wave E definitions
only**. This is local build-out only: **no live writes**, no live state claimed; status
`live-pending`. M3 remains a seed row marked deferred; its closure is deferred to tranche 15.
WP-E1 landed the sales-pipeline source locally (migration, store, actions, tests, harness) and
its shared wiring landed in `d89a876a4b` (module lines, migration ledger, action dump and
registry); compile and runtime verdicts are from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25,
and no live pipeline exists.

## What exists at HEAD

- Sales and campaign surfaces from #2719: `sales.advance` and `sales.approve` (2 actions;
  `crates/actions/src/sales.rs`; AS-33). `sales.advance` moves a lead card along a published sales
  procedure (default `crm_lead.READY`), records the procedure step and its evidence and fails
  closed naming the missing procedure when none is published; `sales.approve` opens the approval
  that closes a sale and refuses the bound job that carried the card.
- Campaign and lead intake: `campaign.create`, `campaign.get`, `campaign.list` (3 actions;
  `crates/actions/src/campaign.rs`) and 7 `lead.*` actions (`lead.capture`, `lead.intake`,
  `lead.qualify`, `lead.qualification_get`, `lead.handover`, `lead.handover_get`,
  `lead.handover_list`; `crates/actions/src/lead.rs`, `crates/actions/src/lead_handover.rs`).
- Tables: `campaign`, `lead`, `sales_transition` (`migrations/0208_campaign_lead_sales.sql`);
  `lead_qualification`, `lead_handover` (`migrations/0212_lead_qualification_handover.sql`);
  `lead_capture` (`migrations/0192_lead_capture.sql`). All carry `tenant_id` with ENABLE + FORCE
  row-level security (`tenant_isolation`).
- Document and approval primitives the pipeline steps reuse: `documents.compose`,
  `documents.create`, `documents.request_publish`, `documents.publish`, `documents.get`,
  `documents.list` (17 `documents.*` actions; `docs/design/data/actions.json`,
  `crates/actions/src/documents/actions.rs`) and `approvals.request`, `approvals.decide`,
  `approvals.list`, `approvals.escalate` (4 actions).
- The M3 brief and its acceptance: `docs/plans/merqi/M0/briefs/M3-sales-capability.md` carries
  M3.1–M3.4; the local verify documents exist under `docs/plans/merqi/M3/` (prepared,
  live-pending); the M2 architecture design exists at
  `docs/plans/merqi/M2/architecture-design.md` (00-INDEX records M2 paused by ADR 0037).
- WP-E1 local build-out at this head: migration `migrations/0247_sales_pipeline.sql` (tables
  `sales_pipeline`, `company`, `contact`, `contact_company_link`, `opportunity`, `deal`,
  `sales_step`, RLS ENABLE + FORCE with `tenant_isolation`, and the `usage_event` kind widening);
  store `crates/store/src/sales_pipeline.rs`; action module
  `crates/actions/src/sales_pipeline.rs`; acceptance tests
  `crates/actions/tests/sales_pipeline.rs`; offline harness
  `scripts/ci/tests/merqi_wave_e_sales_pipeline.sh`. The shared wiring landed in commit
  `d89a876a4b`: the module declaration in `crates/actions/src/lib.rs` and
  `crates/store/src/lib.rs`, the `(247, "sales pipeline")` migration ledger entry in
  `crates/store/src/migrate.rs`, the test module in `crates/actions/tests/all.rs`, and the 16
  actions in `docs/design/data/actions.json` and the compiled registry (1413 actions / 221
  families at HEAD after the session 21 integration; 1243 with the parity samples when that
  wiring landed). The destinations acceptance record is
  `docs/plans/merqi/M3/acceptance/destinations.md`.
- Step ledger behaviour: a document-bearing step moves `active` -> `pending_approval` when
  `opportunity.step_document` attaches its document and approval gate, and records `completed`
  when the gate is approved and the stage is left (`opportunity.advance`) or a won deal closes
  (`deal.close`); `approved` and `refused` remain valid recorded schema states.
- `deal.open` opens only at the `contract` stage with the contract step's governed document and
  approval gate already in place (a pending gate is enough to open; `deal.close` won still needs
  the approved gate); an opportunity at an earlier stage, `onboarding`, `won` or `lost` is
  refused `409 sales_deal_not_ready`.
- Seeded M3 procedure template (local source): `seed/content-produce-procedures.json` carries
  one `procedures` row keyed sales.m3 with five steps in the M3 stage order (demo, pricing,
  proposal, contract, onboarding) naming registered actions (`opportunity.paid_step`,
  `pricing.quote_compute`, `opportunity.step_document`, `opportunity.advance`), bound to
  `store::sales_pipeline::M3_PROCEDURE_KEY`; the content-procedure seed
  (`crates/store/src/process_seed.rs`) installs it per tenant as a published SOP and matching
  published process.

## What is absent or designed

- Registered locally at HEAD but absent as live capability: the `opportunity.*`, `deal.*`,
  `pipeline.*`, `contact.*` and `company.*` namespaces (16 actions) are in
  `docs/design/data/actions.json` and the compiled registry since `d89a876a4b`, but no live
  invocation has run. There is no live published M3 procedure set on a deployed tenant (the M3
  procedure template is seeded locally in `seed/content-produce-procedures.json` and the
  `crm_lead` seed procedure is types data only), no live M3 sales run, and no live
  contact/company relation in any deployed database.
- Locally built in WP-E1 (source landed, runtime pending): the typed `contact_company_link`
  relation closing gap G5; the typed company/contact/opportunity/deal records beside the
  existing cards (D5: no second CRM store); the M3 procedure set (`sales.m3`: demo, pricing,
  proposal, contract, onboarding) seeded as the `sales.m3` procedure template in
  `seed/content-produce-procedures.json` and bound to `M3_PROCEDURE_KEY`; governed
  proposal/contract documents behind server-side approval gates; and the licence-gated, metered
  paid demo step (`sales_paid_step` usage kind).
- Designed locally from the M3 brief: a qualified lead from the marketing handover becomes a
  governed typed sales card (`crm_lead` + `opportunity`), the demo, pricing, proposal, contract
  and onboarding steps are governed procedures with documents and approvals, and every step is
  the same auditable record the rest of the programme uses. The pipeline is a project board;
  the work rides the existing Portfolio & plan destinations (D5), with no new walk room and no
  external CRM (D4).
- Seams still not built: a live deployed M3 procedure run, live publication of the M3 procedure
  set, and live proposal/pricing/contract templates (the M3 template is seeded locally and the
  default templates are seeded from `seed/sales-templates.json`; the document generation is a
  governed store write in the local action, not a live run; proposals/pricing/contracts detail
  is [`proposals-pricing-contracts.md`](proposals-pricing-contracts.md)).

## Local definition

- **Owner:** M3 (`merqi`, tranche 15; deferred by ruling 26). **Activation:** owner approval.
- **In scope locally:** the sales-domain actions and procedures, their tables and RLS, the
  documents and templates, the approval gates, the metering of paid steps, and destinations in
  the operator app on existing Portfolio & plan routes.
- **Out of scope:** marketing acquisition (M4); any external CRM system of record (D4); the
  production actions themselves (M5A); a second board, approval store or document store; new walk
  rooms (D5); conversational SDR and proposals/pricing/contracts detail are their own Wave E
  definitions.
- **Sequence:** `lead.handover` record → typed `crm_lead` card → `sales.advance` along a published
  procedure (`crm_lead.READY` default) → governed opportunity stages `sales.m3` (demo, pricing,
  proposal, contract, onboarding) → `opportunity.step_document` documents behind approval gates
  (`sales.proposal`, `sales.contract`) → `sales.approve` approval at the closing step →
  documents/approvals for proposal and contract steps → `deal.open` at the contract step with
  its document gate and `deal.close` won/lost behind the approved contract gate.

## Acceptance criteria

```gherkin
Feature: a qualified lead can be sold through conveyor without leaving the record

  @verify=WVE.2.1
  Scenario: a qualified lead becomes a governed typed sales card
    Given an accepted lead from the marketing handover
    When the sales procedure starts with sales.advance along a published procedure
    Then the card carries the typed fields, the linked contact/company cards and the owner
    And the run is visible in the manifest and both clients
    And the advance fails closed naming the missing procedure when none is published

  @verify=WVE.2.2
  Scenario: proposal and contract steps produce documents behind approvals
    Given a card at the proposal step
    When the proposal is generated as a governed document and sent for approval
    Then the document is stored and versioned in conveyor
    And the approval is the gate, never a client rule

  @verify=WVE.2.3
  Scenario: paid generation is gated and metered
    Given a step that generates a paid asset
    When the step runs
    Then the licence gate allows or refuses before the spend
    And the usage is recorded against the tenant

  @verify=WVE.2.4
  Scenario: the sales work is reachable on the existing destinations
    Given M2's client-surface reuse map
    When the capability is delivered
    Then the operator app renders it on the existing Portfolio & plan routes
    And no new walk room is required

  @verify=WVE.2.5
  Scenario: contact and company cards are linked through the typed card relation
    Given a crm_contact card and a crm_company card in tenant A
    When contact.link_company links the contact card to the company card
    Then the typed contact_company_link row is stored and read back by contact.links
    And a wrong card type, a self link and a duplicate link are refused with no row written

  @verify=WVE.2.6
  Scenario: the M3 procedure set declares its stages and advances in order
    Given a sales pipeline bound to a board
    When pipeline.create and pipeline.get return the procedure
    Then the stages are demo, pricing, proposal, contract and onboarding in order
    And proposal and contract declare a document and an approval and demo declares a paid step
    And an out-of-order stage advance is refused with no card change

  @verify=WVE.2.7
  Scenario: a deal opens at contract and closes behind the contract approval
    Given an opportunity at the contract step with a contract document gate
    When deal.open opens the deal and deal.close requests won before approval
    Then the open deal carries the value snapshot and the contract document
    And the won close is refused until a distinct approver approves the contract gate
    And after approval the deal closes won and the opportunity stage becomes won

  @verify=WVE.2.8
  Scenario: sales records never cross a tenant boundary
    Given a company and a contact created in tenant A
    When tenant B reads the company or the contact by id
    Then both reads answer not-found and no tenant B row is written

  @verify=WVE.2.9
  Scenario: the local implementation and delivery item are recorded while live stays pending
    Given the local WP-E1 implementation and BDD delivery item in this document
    When the offline Wave E sales pipeline harness and the Wave E definitions harness run
    Then the implementation record names the migration, store, actions, tests and harness
    And every live clause stays live-pending with no live state claimed
    And the BDD story, Gherkin @verify scenarios, INVEST DoR and per-scenario DoD are present
```

Verify: `bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.2`
Verify: `bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh`

## Dependencies and blockers

- **blocked-by M2:** a live architecture contract; the M2 design is at
  `docs/plans/merqi/M2/architecture-design.md` and M2 is paused by ADR 0037
  (`docs/plans/merqi/00-INDEX.md`).
- **acceptance-blocked-by M5A:** paid asset generation must be gated and metered.
- **related M6:** only if M1 confirms an autonomy-governance gap; **related M4:** the lead
  handover contract; **ruling 26** defers the M3 pipeline and needs **owner approval** to build.
- **Sales surface at HEAD:** `sales.advance` and `sales.approve` (#2719) are the existing steps
  this pipeline extends; the M3 procedure template is seeded locally in
  `seed/content-produce-procedures.json` (key `sales.m3`) while the live M3 procedure set is not
  published on a deployed tenant.
- **Live blockers:** **#3164** (C-U6 published-model bindings), **#3337** (tenant A package),
  the Wave D live run and owner approval.

## Live-pending

Status: `live-pending`. No `sales.advance` or `sales.approve` invocation, no M3 sales procedure
run, no new `opportunity.*`/`deal.*`/`pipeline.*`/`contact.*`/`company.*` invocation and no M3
acceptance document has run live; no live writes were made and no live state claimed. Blocked by
ruling 26 / owner approval, #3164, #3337 and the M2 contract.

## Non-claims

- The M3 sales pipeline is **shipped in `b9b96f9849` (PR #3449, deployed 2026-12-25) and not
  live**; the #2719 surface (`sales.advance`, `sales.approve`, `campaign.*`, `lead.*` and their
  tables) plus the WP-E1 source (registered in `docs/design/data/actions.json` and the compiled
  registry in `d89a876a4b`; compile and runtime verdicts from PR #3449 CI) is all that exists at
  this head.
- No live typed contact/company card link, no live published M3 procedure set and no live sales
  step exist or are claimed (the `crm_lead`/`crm_contact`/`crm_company` seed types and the
  `crm_lead` seed procedure exist as seed data only; the M3 procedure template is seeded locally
  in `seed/content-produce-procedures.json` as source, not a live published procedure).
- The dedicated `pricing.*`/`proposal.*`/`contract.*` family is defined and registered locally
  in [`proposals-pricing-contracts.md`](proposals-pricing-contracts.md) and remains
  live-pending; beyond the local `opportunity.step_document` governed document write no live
  proposal/pricing/contract action is claimed here; no external CRM (D4).
- Compile and runtime verdicts are from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25; no
  local Rust compilation was run.

## Local implementation status

Landed in the shared worktree (branch `lane/architecture-buildout`) and merged in PR #3449
(`b9b96f9849`), deployed 2026-12-25; live clauses above and below stay `live-pending`, and
compile/runtime verdicts are from PR #3449 CI.

| Surface | Local source |
|---|---|
| Migration `0247_sales_pipeline.sql` | `migrations/0247_sales_pipeline.sql` — `sales_pipeline`, `company`, `contact`, `contact_company_link` (G5 typed card relation), `opportunity`, `deal`, `sales_step`; every table ENABLE + FORCE RLS with `tenant_isolation`; tenant-composite FKs and CHECK constraints; `usage_event.kind` widened to `sales_paid_step` |
| Store | `crates/store/src/sales_pipeline.rs` — `_tx` helpers bound to `tenant.as_uuid()`, typed card insert, M3 procedure constants (`sales.m3`; demo, pricing, proposal, contract, onboarding) |
| Procedure seed template | `seed/content-produce-procedures.json` — `procedures` row `sales.m3` (title "M3 sales procedure"; five steps in M3 stage order demo, pricing, proposal, contract, onboarding bound to `opportunity.paid_step`, `pricing.quote_compute`, `opportunity.step_document` with `proposal.default`/`contract.default`, and `opportunity.advance`), key bound to `store::sales_pipeline::M3_PROCEDURE_KEY`, installed per tenant as a published SOP and matching published process by the look-up-first content-procedure seed (`crates/store/src/process_seed.rs`) |
| Actions | `crates/actions/src/sales_pipeline.rs` — `pipeline.create`, `pipeline.get`, `company.create`, `company.get`, `contact.create`, `contact.get`, `contact.link_company`, `contact.links`, `opportunity.create`, `opportunity.get`, `opportunity.advance`, `opportunity.step_document`, `opportunity.paid_step`, `deal.open`, `deal.close`, `deal.get` (all internal, tenant-scoped) |
| Tests | `crates/actions/tests/sales_pipeline.rs` — WVE.2.1–WVE.2.8 acceptance tests plus the seeded M3 procedure template tests (`m3_procedure_template_is_seeded_in_the_content_seed`, `seeded_m3_procedure_template_publishes_for_a_tenant`; source-complete; runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25) |
| Harness | `scripts/ci/tests/merqi_wave_e_sales_pipeline.sh` — offline static checks and negative fixtures, prints `ok: WVE.2.x` |
| Shared wiring (landed in `d89a876a4b`) | `pub mod sales_pipeline;` in `crates/actions/src/lib.rs` and `crates/store/src/lib.rs`; `(247, "sales pipeline".to_owned())` in `crates/store/src/migrate.rs`; test module in `crates/actions/tests/all.rs`; `docs/design/data/actions.json` regenerated with the 16 actions; compiled registry at 1243 actions with parity samples at that landing (1413 actions / 221 families at HEAD after the session 21 integration) |
| Step ledger and deal readiness | Document-bearing steps move `active` -> `pending_approval` -> `completed` when the approval gate is approved and the stage is left or a won deal closes (`approved` and `refused` stay valid recorded states); `deal.open` only at the `contract` stage with the contract document and approval gate in place, refusing earlier stages, `onboarding`, `won` and `lost` |
| Bound-job self-approval guard | `opportunity.step_document` and `deal.close` compare the card's `job_binding_id` with the caller-supplied `job_binding_id` (and treat an unnamed non-user caller as the card's own bound job), refusing `409 sales_self_approval`; tests cover both paths against an active binding. Limitation: the engine's `HandlerCtx` carries no verified caller job binding, so a bound caller that supplies a different binding id or claims `actor_kind = "user"` is not cryptographically tied to the card's binding; the approval store's requester/decider separation remains the authoritative gate |

Runtime/compile status: **CI-verified** — no Rust compilation was run locally (owner direction
2026-11-20); the action modules are wired into `lib.rs` at HEAD (`d89a876a4b`), and the tests
compiled and executed in PR #3449 CI (`b9b96f9849`), deployed 2026-12-25. The offline harness and
`rustfmt --check` are the only local checks run.

## Delivery item (BDD)

**Story.** As a tenant sales operator, I want a qualified marketing handover to become a typed
opportunity that advances through the M3 procedure (demo, pricing, proposal, contract,
onboarding) with governed documents, approvals, licensed metered steps and a deal close, so that
a lead can be sold through conveyor without leaving the auditable record.

**Gherkin acceptance criteria.** The `## Acceptance criteria` block above carries one
`@verify=WVE.2.<n>` Scenario per criterion (WVE.2.1–WVE.2.9), each with Given/When/Then.

**Definition of Ready (INVEST).**

| Criterion | Question | Evidence |
|---|---|---|
| Independent | Lands without another unit's files? | Self-contained: migration `0247`, `crates/store/src/sales_pipeline.rs`, `crates/actions/src/sales_pipeline.rs`, `crates/actions/tests/sales_pipeline.rs`, the harness and this doc. Shared wiring (`lib.rs`, `migrate.rs`, `actions.json`, registry, parity) landed in `d89a876a4b`. |
| Negotiable | Outcome fixed, implementation settled at delivery? | The observable outcome is the M3 brief's lead-to-deal flow and the Gherkin scenarios; table/action names are documented in `## Local implementation status`. |
| Valuable | Does `so that` name a benefit or gap? | Closes M3 gaps G2 (sales capability) and G5 (typed contact/company card link) over the existing record, with no external CRM (D4) or new walk room (D5). |
| Estimable | Baseline, files and acceptance command named? | Baseline is the #2719 surface (`sales.advance`, `sales.approve`, `lead.*`, `campaign.*`); files are listed above; commands are the harness and `merqi_wave_e_definitions.sh WVE.2`. |
| Small | One unit, one branch, one PR? | One work package (WP-E1) on `lane/architecture-buildout`; one migration number 0247 and one action/store/test module pair. |
| Testable | Does every scenario carry `@verify`? | Every Scenario above carries `@verify=WVE.2.1`–`@verify=WVE.2.9` and the harness asserts each id offline. |

**Definition of Done (one row per scenario).**

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| WVE.2.1 | Local static harness green; `sales.advance`/`sales.approve` and the handler source are asserted; runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25 | `bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.1` |
| WVE.2.2 | Local static harness green (document + revision + approval store calls and the approved-status gate asserted); runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25 | `bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.2` |
| WVE.2.3 | Local static harness green (licence check ordered before usage write, `sales_paid_step` kind widened and metered; test asserts the HTTP `403 licence_required` boundary and the handler's own `403 sales_licence_refused` gate via the internal invoke path); runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25 | `bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.3` |
| WVE.2.4 | Local static harness green (existing destinations reused, no new route); runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25 | `bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.4` |
| WVE.2.5 | Local static harness green (typed link table, card-type verification, refusal codes); runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25 | `bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.5` |
| WVE.2.6 | Local static harness green (procedure constants, ordered advance, the seeded `sales.m3` template bound to `M3_PROCEDURE_KEY` and its stage/template bindings; negative seed fixtures refused); runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25 | `bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.6` |
| WVE.2.7 | Local static harness green (deal open only at contract with its document gate, won close and contract approval gate, contract step completed on win, bound-job self-approval refused); runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25 | `bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.7` |
| WVE.2.8 | Local static harness green (RLS policies and tenant bindings); runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25 | `bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.8` |
| WVE.2.9 | Local static harness green (implementation record, BDD delivery item, live-pending honesty, negative fixtures); `merqi_wave_e_definitions.sh WVE.2` green; runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25 | `bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.9` |

The live acceptance (a deployed tenant running the procedure end to end) remains `live-pending`;
no scenario's live clause is marked done here.
