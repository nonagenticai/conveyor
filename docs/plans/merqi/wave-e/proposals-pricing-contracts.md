---
document: merqi/wave-e/proposals-pricing-contracts
version: 1
status: draft
project: M3
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
wave: E
live_status: live-pending
---

# Wave E.3 — Proposals, pricing and contracts (local definition and WP-M1 build-out)

## Ruling 26 status

Deferred by ruling 26; the owner lifted ruling 26 on 2026-12-22 for **local Wave E definitions
only**, and by the owner ruling of 2026-12-22 WP-M1 adds the dedicated sales proposal, pricing
and contract action family locally (migration 0253, store, actions, tests and offline harness).
This is local build-out only: **no live writes**, no live state claimed; status `live-pending`.
WP-M1 did not edit shared wiring; the integration pass wired the module lines, migration ledger
entry, test module, action catalog dump, compiled registry and parity samples. By the same local
owner ruling the local WP-PRICE build-out adds migration `0260_pricing_acceptance.sql`, store
`crates/store/src/pricing.rs` and actions `crates/actions/src/pricing.rs` for deterministic quote
computation, versioned proposal/contract document templates and non-electronic-signature
acceptance events (local source only, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending; see
[`pricing-acceptance.md`](pricing-acceptance.md)).

## What exists at HEAD

- Governed documents: `documents.compose`, `documents.create`, `documents.request_publish`,
  `documents.publish`, `documents.get`, `documents.list`, `documents.revision_list` (17
  `documents.*` actions in `docs/design/data/actions.json`;
  `crates/actions/src/documents/actions.rs`, `crates/actions/src/documents/revisions.rs`).
- Approvals: `approvals.request`, `approvals.decide`, `approvals.list`, `approvals.escalate`
  (4 actions; `docs/design/data/actions.json`; `crates/actions/src/control/approvals.rs`).
- Approved strategy claims: `strategy.set_create`, `strategy.set_get`, `strategy.claim_add`,
  `strategy.claim_use`, `strategy.brand_identity_set` (5 actions;
  `crates/actions/src/strategy.rs`; `migrations/0200_strategy_capability.sql`,
  `migrations/0281_strategy_architecture_join.sql`). Per
  `docs/plans/merqi/M8/strategy-capability.md`, every claim cites an approved source, a person
  approves every claim and the brand identity, and an unapproved claim cannot be used or
  published.
- Sending and suppression: `email.send` (`crates/actions/src/email.rs`) with `email_suppression`
  (`migrations/0193_email_sender.sql`, `migrations/0194_email_suppression.sql`,
  `migrations/0195_email_send.sql`); collateral render: `decks.render`, `produce.deck`.
- Name-collision facts at HEAD: `studio.proposal_decide` exists
  (`crates/actions/src/studio/proposal.rs`) and decides a video-editor timeline proposal
  (human-only, `proposal_decide_requires_human`); it is **not** a sales proposal action.
  `architecture.contracts_request`, `architecture.contracts_approve`,
  `architecture.contracts_get`, `architecture.contracts_list`,
  `architecture.contracts_supersede` are architecture contracts; `blog.contract_build`,
  `blog.contract_check`, `tools.contract_check` are content/spec contracts. None is a sales
  contract and none is reused.
- WP-M1 local source in this shared worktree (wired into the implemented registry):
  `migrations/0253_proposals_pricing_contracts.sql`, `crates/store/src/proposals.rs`,
  `crates/actions/src/proposals.rs`, `crates/actions/tests/proposals_pricing_contracts.rs` and
  `scripts/ci/tests/merqi_wave_e_proposals.sh`; see `## Local implementation status`.
- Local catalog facts: the registered action catalog in `docs/design/data/actions.json` carries
  the 13 sales pricing, proposal and contract actions (1419 actions / 221 families at HEAD),
  with the compiled-registry wiring (module lines, migration ledger entry, test module and
  parity samples) landed by the integration pass.
- Existing governance ERP invoice actions (the invoice target at HEAD): `erp.invoice_create`,
  `erp.invoice_get`, `erp.invoice_list`, `erp.invoice_update`, `erp.invoice_issue`,
  `erp.invoice_pay`, `erp.invoice_void` (7 actions; `crates/actions/src/erp/invoice.rs`;
  `migrations/0243_erp_register.sql`). They invoice against `erp_contract` / `erp_commitment`
  with a caller-owned `extra` JSON document and have no link to `sales_contract` or
  `sales_contract_acceptance`.

## What is absent or designed

- Absent as live capability: the WP-M1 family
  (`pricing.basis_create|basis_get|basis_list`, `proposal.create|get|list|submit|send`,
  `contract.create|get|list|submit|send`) is registered in `docs/design/data/actions.json` and
  the compiled registry, but no live invocation, tenant row, published template or live send
  exists.
- Locally built in WP-M1 (source and registry wiring complete locally, runtime pending
  preflight): migration 0253 with the
  typed `pricing_basis`, `sales_proposal`, `sales_proposal_claim`, `sales_proposal_line` and
  `sales_contract` tables (ENABLE + FORCE RLS, tenant-composite FKs, `e_signature_claimed`
  pinned false); the store and action module; the acceptance tests and the offline harness. The
  governed documents themselves remain in the existing `document` + `revision` store and the
  approval rows remain in the existing `approval` + `approval_decision` store.
- Locally built in WP-PRICE (locally built source, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending): migration
  `0260_pricing_acceptance.sql` adds the pricing engine quote snapshot records
  (`sales_quote`, `sales_quote_line`) with deterministic integer minor-unit math and explicit
  totals pinned by CHECK, versioned proposal/contract document templates
  (`sales_document_template`: template key, kind, version, inline body template or governed
  document id + version, sha256 content hash) and non-electronic-signature acceptance events
  (`sales_proposal_acceptance`, `sales_contract_acceptance`: person actor + membership role,
  terms snapshot + content hash, approval/decision reference, `e_signature_claimed` pinned
  false, append-only triggers). Store `crates/store/src/pricing.rs`, actions
  `crates/actions/src/pricing.rs` (`pricing.quote_compute`, `pricing.quote_get`,
  `pricing.quote_list`, `pricing.template_set`, `pricing.template_get`,
  `pricing.template_list`, `proposal.accept`, `proposal.acceptance_get`,
  `proposal.acceptance_list`, `contract.accept`, `contract.acceptance_get`,
  `contract.acceptance_list`), tests `crates/actions/tests/proposals_acceptance.rs` and
  harness `scripts/ci/tests/merqi_pricing_acceptance.sh`.
- Still not built: an e-signature integration (explicitly not claimed: the local
  acceptance flow is a person-recorded non-electronic-signature acceptance event with
  `e_signature_claimed` pinned false) and any live deployment of the family.
  **Invoice disposition (built 2026-12-25):** the sales-acceptance → ERP invoice bridge is
  `erp.invoice_from_acceptance` (`crates/actions/src/erp/invoice.rs`, store
  `crates/store/src/erp.rs`, `migrations/0330_sales_acceptance_invoice_bridge.sql`). It links
  `erp_invoice.sales_contract_acceptance_id` to `sales_contract_acceptance` (tenant-composite
  FK, one invoice per acceptance) and, in one transaction, maps an accepted sales contract
  to a draft receivable invoice (`amount_minor = sales_contract.amount_cents`, `currency =
  sales_contract.currency`, `direction = 'receivable'`, `due_at` required, `issued_at` default
  now): an absent `erp_contract_id` creates a draft `erp_contract` from the sales contract
  title, a supplied one must be active (`409 erp_contract_not_active`); a zero-amount contract
  is refused `422 sales_contract_amount_zero`; a second bridge is refused `409 invoice_exists`
  carrying the existing invoice id; the invoice `extra` records `sales_contract_id`,
  `sales_contract_acceptance_id`, `acceptance_content_hash`, `document_id`, `document_version`
  and `terms_snapshot_sha256`. The existing `erp.invoice_create` and the other `erp.invoice_*`
  actions (`crates/actions/src/erp/invoice.rs`; migration `0243_erp_register.sql`) are
  unchanged. The
  WP-PRICE action catalog/registry wiring is landed. The default templates
  `proposal.default` and `contract.default` are seeded from `seed/sales-templates.json` by
  `seed_catalogue`, the M3 procedure descriptor binds the proposal/contract steps to them, and
  `opportunity.step_document` composes a governed document from an explicit `template_key` /
  `template_version`; `seed/processes/types/crm_lead.yaml` is unchanged because the process
  seed schema carries no M3 template field.
- Designed seams reused: claims obey the `strategy.claim_use` person-approval contract; pricing
  bases pin an approved governed document + version; approvals open through the approval store
  and are decided through `approvals.decide`; sending dispatches `email.send` after the
  `email_suppression` check.

## Local definition

- **Owner:** M3 (deferred by ruling 26; local build-out authorised by the owner ruling of
  2026-12-22); M8 supplies approved claims/identity.
- **Boundary:** proposals, pricing bases and contracts are document-backed sales steps behind
  the same approval gate as the rest of conveyor, backed locally by the dedicated migration 0253
  tables and the WP-M1 action family. The dedicated `pricing.*`, `proposal.*` and `contract.*`
  families now exist locally (owner ruling 2026-12-22) and are registered in
  `docs/design/data/actions.json` at HEAD.
  The local WP-PRICE build-out adds a deterministic quote computation engine, versioned
  proposal/contract document templates and a person-recorded non-electronic-signature acceptance
  flow, and the owner-directed sales-acceptance → ERP invoice bridge is built (2026-12-25,
  `erp.invoice_from_acceptance`, migration `0330_sales_acceptance_invoice_bridge.sql`); there is
  no e-signature integration, no second document or approval store, and no live run claimed.
  The sales pipeline that advances the steps is M3
  ([`sales-pipeline.md`](sales-pipeline.md)); the handover that starts it is Wave D D4.
- **Seams:** claims → `strategy.claim_use` (the same `strategy.claim.approve` gate contract);
  proposal/pricing/contract documents → the governed document store (`documents.*`);
  approval gate → `approvals.*` (distinct human approver, self-approval refused); delivery →
  `email.send` honouring `email_suppression`; collateral → `produce.deck` / `decks.render`;
  pipeline step → `sales.advance`.

## Acceptance criteria

```gherkin
Feature: sales proposals, pricing and contracts are governed documents behind person approvals

  @verify=WVE.3.1
  Scenario: a proposal cites only approved strategy claims
    Given an approved strategy claim and an unapproved claim draft
    When proposal.create records a sales proposal and its governed document
    Then strategy.claim_use accepts the approved claim and refuses the unapproved one
    And proposal.create refuses the unapproved claim with no row written
    And the proposal is stored and versioned as a governed document

  @verify=WVE.3.2
  Scenario: pricing is recorded from an approved pricing basis
    Given an approved, published pricing-basis governed document and an unapproved draft
    When pricing.basis_create records the basis and the priced proposal is created
    Then pricing.basis_create accepts only the approved document and pins its id and version
    And the priced proposal lines reference that basis and governed document version
    And an unapproved or stale pricing basis is refused
    And the pricing.* family is registered locally while the live capability remains pending

  @verify=WVE.3.3
  Scenario: a contract step is a governed document behind a person approval
    Given a contract at the contract step
    When the contract is submitted for approval and a person decides it
    Then contract.submit opens an approvals.* gate with a distinct human approver
    And the requester cannot approve its own contract
    And no electronic signature is claimed
    And sending goes through email.send and refuses a suppressed recipient
```

Verify: `bash scripts/ci/tests/merqi_wave_e_proposals.sh WVE.3`
Verify: `bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.3`

## Dependencies and blockers

- **blocked-by M3:** the pipeline steps and card state; **blocked-by M2:** the architecture
  contract (`docs/plans/merqi/M2/architecture-design.md`).
- **M8:** approved strategy claims through `strategy.*` and the claim approval contract
  (`docs/plans/merqi/M8/strategy-capability.md`); the pricing-basis governed document reuses the
  `documents.publish` approval gate.
- **Reused primitives:** `documents.*`, `approvals.*`, `email.send` (+ `email_suppression`),
  `produce.deck` / `decks.render`; M5A metering for paid asset generation.
- **Ruling 26 / owner ruling 2026-12-22:** local build-out only; live activation needs **owner
  approval**.
- **Live blockers:** **#3164** (C-U6 published-model bindings), **#3337** (tenant A package),
  owner approval; the WP-M1 modules, migration ledger, catalog and parity samples are wired
  locally, while live activation remains pending.

## Live-pending

Status: `live-pending`. No sales proposal, pricing basis or contract document has been composed,
approved or sent live; no live writes were made and no live state claimed. Blocked by ruling 26 /
owner approval, #3164 and #3337.

## Non-claims

- The 13 sales pricing, proposal and contract actions are registered in
  `docs/design/data/actions.json` and the compiled-registry wiring at this head (WP-PRICE's 12
  actions are wired there too), but none is shipped or live; the local source is not a
  deployed capability.
- `studio.proposal_decide` is the video-editor timeline decision, not a sales proposal;
  architecture, blog and tools contracts are not sales contracts.
- No electronic signature is claimed: the local acceptance flow records a person's
  non-electronic-signature acceptance event with `e_signature_claimed` pinned false, and no
  e-signature integration exists. No live document, live acceptance or live deployment is
  claimed.
- The local WP-PRICE pricing engine, document templates and acceptance actions are locally
  built source (merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending); their action catalog/registry wiring is
  landed. The default templates are seeded from `seed/sales-templates.json`, the M3 step
  template reference is on the code-declared procedure descriptor, and
  `opportunity.step_document` consumes an explicit template binding. The owner-directed
  sales-acceptance → ERP invoice bridge is built locally (2026-12-25):
  `erp.invoice_from_acceptance` (`crates/actions/src/erp/invoice.rs`, `crates/store/src/erp.rs`,
  migration `0330_sales_acceptance_invoice_bridge.sql`) maps an accepted sales contract to a
  draft receivable invoice; no live deployment is claimed.

## Local implementation status

Landed locally in the shared worktree (branch `lane/architecture-buildout`) under the owner
ruling of 2026-12-22 adding the dedicated action family; live clauses above and below stay
`live-pending`, and runtime is CI-verified in PR #3449 (`b9b96f9849`) and deployed 2026-12-25; live clauses stay live-pending.

| Surface | Local source |
|---|---|
| Migration `0253_proposals_pricing_contracts.sql` | `migrations/0253_proposals_pricing_contracts.sql` — `pricing_basis`, `sales_proposal`, `sales_proposal_claim`, `sales_proposal_line`, `sales_contract`; every table ENABLE + FORCE RLS with `tenant_isolation`; tenant-composite FKs; `status <> 'approved'` approval shape; `line_total_cents = quantity::bigint * unit_amount_cents`; `e_signature_claimed` pinned false |
| Store | `crates/store/src/proposals.rs` — `_tx` helpers bound to `tenant.as_uuid()` for pricing bases, proposals, cited claims, priced lines and contracts |
| Actions | `crates/actions/src/proposals.rs` — `pricing.basis_create`, `pricing.basis_get`, `pricing.basis_list`, `proposal.create`, `proposal.get`, `proposal.list`, `proposal.submit`, `proposal.send`, `contract.create`, `contract.get`, `contract.list`, `contract.submit`, `contract.send` (all internal, tenant-scoped) |
| Tests | `crates/actions/tests/proposals_pricing_contracts.rs` — WVE.3.1–WVE.3.3 acceptance tests and negatives (source-complete; runtime pending preflight) |
| Harness | `scripts/ci/tests/merqi_wave_e_proposals.sh` — offline static checks and negative fixtures, prints `ok: WVE.3.x` |
| Approval rules | claims enforce the `strategy.claim_use` person-approval contract (`strategy.claim.approve` gate, target `strategy_claim/<id>`, refusal `claim_unapproved`); a pricing basis requires an active, published governed document at its pinned version with a human-approved `documents.publish` gate (`pricing_basis_unapproved` otherwise); `proposal.submit` opens `proposal.approve` for `proposal/<id>` and `contract.submit` opens `contract.approve` for `contract/<id>` through the approval store, decided by a distinct human (requester and machine decisions refused); `e_signature_claimed` stays false |
| Sending rule | `proposal.send` and `contract.send` require a human-approved gate for the current governed document, normalise the recipient, check `email_suppression` and refuse `422 recipient_suppressed` before dispatching the existing `email.send` action; no new transport is added |
| Integration wiring (landed in the integration pass) | `pub mod proposals;` in `crates/actions/src/lib.rs` and `crates/store/src/lib.rs`; the `(253, ...)` migration ledger entry in `crates/store/src/migrate.rs`; the `proposals_pricing_contracts` test module in `crates/actions/tests/all.rs`; `docs/design/data/actions.json` (1273 actions / 219 families), compiled registry and parity samples for the 13 actions |
| M3 docs updated | `docs/plans/merqi/M3/acceptance/proposal-contract.md`, `docs/plans/merqi/M3/architecture-design.md` |
| WP-PRICE migration | `migrations/0260_pricing_acceptance.sql` — `sales_quote`, `sales_quote_line`, `sales_document_template`, `sales_proposal_acceptance`, `sales_contract_acceptance`; every table ENABLE + FORCE RLS with `tenant_isolation`; tenant-composite FKs; additive `approval_decision_tenant_id_key`; deterministic discount/tax/total CHECK math; template version uniqueness and one-source CHECK; `e_signature_claimed = false` and `accepted_by_kind = 'human'` pins; append-only triggers |
| WP-PRICE store | `crates/store/src/pricing.rs` — pure integer pricing math (`line_total_cents`, `sum_line_totals_cents`, `compute_quote_totals`, no float), quote snapshot helpers, versioned template helpers, membership/decision helpers and version-pinned acceptance inserts (`insert_proposal_acceptance_tx`, `insert_contract_acceptance_tx`) |
| WP-PRICE actions | `crates/actions/src/pricing.rs` — `pricing.quote_compute`, `pricing.quote_get`, `pricing.quote_list`, `pricing.template_set`, `pricing.template_get`, `pricing.template_list`, `proposal.accept`, `proposal.acceptance_get`, `proposal.acceptance_list`, `contract.accept`, `contract.acceptance_get`, `contract.acceptance_list` (all internal, tenant-scoped; locally built source, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending) |
| WP-PRICE tests and harness | `crates/actions/tests/proposals_acceptance.rs` (PRICING.2, source-complete; runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25), `crates/actions/tests/sales_invoice_bridge.rs` (PRICING.4, built locally 2026-12-25 in session 31 after PR #3449; runtime/preflight pending, not in PR #3449) and `scripts/ci/tests/merqi_pricing_acceptance.sh` (PRICING.1–PRICING.4 offline with fail-closed negative fixtures) |
| WP-PRICE rules | A quote needs an approved pricing basis at its pinned version; lines must be positive (quantity >= 1, unit_amount_cents > 0); discount/tax basis points are 0..=10000 with integer half-up rounding. An acceptance requires a person actor with active tenant membership (`acceptance_requires_person`), the current subject row version (`proposal_version_superseded` / `contract_version_superseded`), the approved distinct-human gate (`proposal_not_approved` / `contract_not_approved`), no earlier acceptance (`proposal_already_accepted` / `contract_already_accepted`), and pins `e_signature_claimed` false. Template versions append immutably by `(template_kind, template_key, version)` with `template_version_conflict` on a stale base version |
| WP-PRICE seed/template binding status | Applied locally: `seed/sales-templates.json` carries `proposal.default` and `contract.default`, `seed_catalogue` installs them idempotently at version 1, the M3 procedure descriptor binds proposal/contract `template_key`/`template_version`, and `opportunity.step_document` composes a governed document from an explicit `template_key`/`template_version` via `pricing.template_get`'s `get_template_version_tx`; `seed/processes/types/crm_lead.yaml` is unchanged (no M3 template field in the seed schema) |
| WP-PRICE integration wiring | Landed: `pub mod pricing` in `crates/store/src/lib.rs` and `crates/actions/src/lib.rs`, the `(260, "pricing acceptance")` migration ledger entry, the `proposals_acceptance` test module entry in `crates/actions/tests/all.rs`, and the 12 actions in `docs/design/data/actions.json`, compiled registry and parity samples. Live clauses stay `live-pending`. |
| Invoice disposition | Built locally 2026-12-25 (session 31; preflight-pending, live-pending): `erp.invoice_from_acceptance` (`crates/actions/src/erp/invoice.rs`, store `crates/store/src/erp.rs`, `migrations/0330_sales_acceptance_invoice_bridge.sql`) bridges an accepted `sales_contract_acceptance` to a draft receivable `erp_invoice` linked by `erp_invoice.sales_contract_acceptance_id` (tenant-composite FK, unique per acceptance). Mapping policy: `amount_minor = sales_contract.amount_cents` (zero refused `422 sales_contract_amount_zero`), `currency = sales_contract.currency`, `direction = 'receivable'`, `issued_at` default now, `due_at` required; absent `erp_contract_id` creates a draft `erp_contract`, a supplied one must be active (`409 erp_contract_not_active`); duplicate bridge `409 invoice_exists` carrying the existing id; `extra` records the sales contract, acceptance, acceptance content hash, document id/version and `terms_snapshot_sha256`. The existing `erp.invoice_create` and other `erp.invoice_*` actions (`crates/actions/src/erp/invoice.rs`, migration `0243_erp_register.sql`) are unchanged; tests `crates/actions/tests/sales_invoice_bridge.rs` and harness `PRICING.4`. |

Runtime/preflight status: **WP-PRICE CI-verified and deployed; invoice bridge preflight-pending** —
PR #3449 (`b9b96f9849`) CI ran the workspace compile, clippy and tests for the WP-PRICE source
and main deployed on 2026-12-25; the owner-directed sales-acceptance → ERP invoice bridge
(migration `0291`, `erp.invoice_from_acceptance`, `sales_invoice_bridge.rs`) was built locally on
2026-12-25 after that merge and its runtime/preflight verdict is pending. The offline harness
and `rustfmt --edition 2024 --check` remain the local checks. WP-PRICE is locally built source,
merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending; the invoice bridge is
locally built source, preflight-pending, live-pending: no live write or live acceptance is
claimed.

## Delivery item (BDD)

**Story.** As a tenant sales operator, I want sales proposals, pricing bases and contracts to be
governed documents backed by approved strategy claims, an approved pricing basis and a distinct
human approval gate, so that selling through conveyor cites only approved evidence and no
contract is approved or sent without a person's decision.

**Gherkin acceptance criteria.** The `## Acceptance criteria` block above carries one
`@verify=WVE.3.<n>` Scenario per criterion (WVE.3.1–WVE.3.3), each with Given/When/Then.

**Definition of Ready (INVEST).**

| Criterion | Question | Evidence |
|---|---|---|
| Independent | Lands without another unit's files? | Self-contained: migration `0253`, `crates/store/src/proposals.rs`, `crates/actions/src/proposals.rs`, `crates/actions/tests/proposals_pricing_contracts.rs`, the harness, the Wave E doc and the M3 docs. Shared wiring (`lib.rs`, `migrate.rs`, `all.rs`, `actions.json`, registry, parity) landed in the integration pass. |
| Negotiable | Outcome fixed, implementation settled at delivery? | The observable outcome is the Gherkin scenarios and the owner ruling of 2026-12-22; table/action names are documented in `## Local implementation status`. |
| Valuable | Does `so that` name a benefit or gap? | Closes the Wave E.3 sales pricing/proposal/contract gap over existing governed documents, approvals, approved claims and email suppression, with no e-signature claim and no live write. |
| Estimable | Baseline, files and acceptance command named? | Baseline is the existing documents/approvals/strategy/email surfaces at HEAD; files are listed above; commands are `merqi_wave_e_proposals.sh WVE.3` and `merqi_wave_e_definitions.sh WVE.3`. |
| Small | One unit, one branch, one PR? | One work package (WP-M1) on `lane/architecture-buildout`; one migration number 0253 and one action/store/test module triple. |
| Testable | Does every scenario carry `@verify`? | Every Scenario above carries `@verify=WVE.3.1`–`@verify=WVE.3.3` and the harness asserts each id offline with negative fixtures. |

**Definition of Done (one row per scenario).**

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| WVE.3.1 | Local static harness green (proposal document + revision, claim approval contract and `claim_unapproved` refusal asserted; tests source-complete); runtime pending preflight | `bash scripts/ci/tests/merqi_wave_e_proposals.sh WVE.3.1` |
| WVE.3.2 | Local static harness green (approved pricing-basis governed document + version, priced line basis/version reference, `pricing_basis_unapproved` and `pricing_basis_version_mismatch` refusals asserted); runtime pending preflight | `bash scripts/ci/tests/merqi_wave_e_proposals.sh WVE.3.2` |
| WVE.3.3 | Local static harness green (contract governed document, `contract.approve` gate, distinct human approver, self-approval and machine decision refusals, `e_signature_claimed` false, `email.send` + `email_suppression` refusal, cross-tenant isolation asserted); runtime pending preflight | `bash scripts/ci/tests/merqi_wave_e_proposals.sh WVE.3.3` |

The live acceptance (a deployed tenant composing, approving and sending a proposal or contract)
remains `live-pending`; no scenario's live clause is marked done here. The sibling local
WP-PRICE build-out (pricing engine, versioned proposal/contract document templates and
non-electronic-signature acceptance) is recorded with its own PRICING.1–PRICING.3 BDD delivery
item in `docs/plans/merqi/wave-e/pricing-acceptance.md`, all live clauses `live-pending`; the
sales-acceptance → ERP invoice bridge adds PRICING.4 (`erp.invoice_from_acceptance`, migration
`0330_sales_acceptance_invoice_bridge.sql`), also `live-pending`.
