---
document: merqi/M3/acceptance/proposal-contract
version: 1
status: draft
project: M3
category: acceptance
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M3 acceptance — proposal and contract steps produce documents behind approvals (M3.2)

Status: **draft — prepared acceptance verify record** authored from existing repository evidence.
This document is the local verify target for M3.2 (`acceptance/programme/M3.toml`). Its presence
satisfies the M3.2 presence check only; it does not prove a proposal or contract was generated,
approved or deployed. No approval, owner, `approved_by` or SRO row is written here; the approval
engine and the owner/SRO record decisions (separation of duties).

## Scenario (M3.2)

From `docs/plans/merqi/M0/briefs/M3-sales-capability.md`:

> **M3.2 — proposal and contract steps produce documents behind approvals.** Given a card at
> the proposal step, when the proposal is generated and sent for approval, then the document is
> stored and versioned in conveyor, and the approval is the gate, never a client rule.

## What exists in the repository

- **The document store and version history exist.** `crates/actions/src/documents/actions.rs`
  registers `documents.create`, `documents.compose`, `documents.get`, `documents.list`,
  `documents.download`, `documents.update` and `documents.delete`; the schema is
  `migrations/0013_documents.sql`. `crates/actions/src/documents/revisions.rs` registers
  `documents.revision_list`, `documents.revision_get` and `documents.revision_restore`; a
  revision is the complete post-image of a document version and a restore copies a text revision
  forward as a new draft version (binary documents are immutable).
- **Publication is already gated by a server-side approval.** `documents.publish` in
  `crates/actions/src/documents/revisions.rs` requires a completed approving decision on a
  `documents.publish` gate whose target is `document/<id>`, records the approval id in the row's
  `meta.gate`, and leaves an unapproved publish refused; `crates/actions/tests/document_gate.rs`
  pins that rule.
- **The approval store is server-side and refuses self-decision.** `crates/actions/src/control/approvals.rs`
  registers `approvals.request`, `approvals.decide`, `approvals.list` and `approvals.escalate`;
  the `approval` table is in `migrations/0002_domain.sql` and the per-action policy table in
  `migrations/0050_approval_policies.sql`; `crates/actions/src/control/policies.rs` registers
  `approval_policies.list`, `approval_policies.get` and `approval_policies.set`. The coverage note
  records the statuses (`pending → approved / rejected / expired / voided`), immutable
  `approval_decision`, requester-cannot-decide and human-only gates
  (`docs/plans/merqi/M0/autonomy-governance-coverage.md`). `crates/actions/tests/approvals.rs` and
  `crates/actions/tests/approval_policies.rs` exercise the store.
- **A sales card already has a server-side gate path.** `sales.approve` in
  `crates/actions/src/sales.rs` opens a `sales.approve` gate on a `crm_lead` card with the
  evidence in `approval.meta.evidence`, and refuses `409 sales_self_approval` when the job bound
  to the card tries to approve its own sale (`crates/actions/tests/sales_lead_order.rs`,
  `PBI-33.3`). `seed/processes/types/crm_lead.yaml` parks the `crm_lead.READY` procedure on a
  `human_approval` gate and refuses any move past it until approved
  (`crates/actions/tests/m3.rs`, `M3-SALES-GATE`). M3's design invariant I3
  (`docs/plans/inception/M3/02-architecture-design.md`) makes the approval a server-side
  `approvals.*` decision, never a client rule.
- **Local WP-M1 build-out (owner ruling 2026-12-22).** The owner ruling of 2026-12-22 authorised
  a dedicated local sales proposals/pricing/contracts action family besides the documents-only
  design. WP-M1 lands it locally: migration `migrations/0253_proposals_pricing_contracts.sql`
  (`pricing_basis`, `sales_proposal`, `sales_proposal_claim`, `sales_proposal_line`,
  `sales_contract` with ENABLE + FORCE RLS, tenant-composite FKs and `e_signature_claimed`
  pinned false), store `crates/store/src/proposals.rs`, actions
  `crates/actions/src/proposals.rs` (`pricing.basis_create|basis_get|basis_list`,
  `proposal.create|get|list|submit|send`, `contract.create|get|list|submit|send`), tests
  `crates/actions/tests/proposals_pricing_contracts.rs` and offline harness
  `scripts/ci/tests/merqi_wave_e_proposals.sh` (WVE.3.1–WVE.3.3 in
  `docs/plans/merqi/wave-e/proposals-pricing-contracts.md`). A proposal cites only person-approved
  strategy claims through the `strategy.claim_use` contract, a pricing basis requires an approved,
  published governed document + version, and a contract submission opens an `approvals.*` gate
  decided by a distinct human; sending uses `email.send` and honours `email_suppression`; no
  electronic signature is claimed. The family is wired into `docs/design/data/actions.json`
  (13 actions; 1419 actions / 221 families) and the compiled registry by the integration pass,
  and every live clause stays `live-pending`; runtime/preflight verdict is pending.
- **Local WP-PRICE build-out (owner ruling 2026-12-22, local only).** Migration
  `migrations/0260_pricing_acceptance.sql`, store `crates/store/src/pricing.rs` and actions
  `crates/actions/src/pricing.rs` add the pricing engine, versioned proposal/contract document
  templates and the non-e-signature acceptance flow locally:
  - the pricing engine computes an immutable `sales_quote` snapshot + `sales_quote_line` rows
    from lines and an approved `pricing_basis` with deterministic integer minor-unit arithmetic
    and basis points (no float), explicit subtotal/discount/tax/total cents and half-up
    rounding pinned by CHECK (`pricing.quote_compute`, `pricing.quote_get`, `pricing.quote_list`);
  - `sales_document_template` versions proposal/contract document templates by
    `(template_kind, template_key, version)` with either an inline body template or a governed
    document id + version and a sha256 content hash (`pricing.template_set`,
    `pricing.template_get`, `pricing.template_list`); the default templates
    `proposal.default` and `contract.default` are seeded from `seed/sales-templates.json`
    through `seed_catalogue`, the code-declared M3 procedure descriptor binds the proposal and
    contract steps to them (`template_key` / `template_version`), and `opportunity.step_document`
    composes the governed document from an explicit `template_key` / `template_version` via the
    `pricing.template_get` store lookup (the process-seed YAML schema has no template field, so
    `seed/processes/types/crm_lead.yaml` is unchanged);
  - `sales_proposal_acceptance` and `sales_contract_acceptance` are append-only,
    non-electronic-signature acceptance events per proposal/contract pinned to the current row
    version and governed document version, recorded only by an active human tenant member
    against the approved distinct-human gate with the approved decision reference, the terms
    snapshot + sha256 and `e_signature_claimed` pinned false (`proposal.accept`,
    `proposal.acceptance_get`, `proposal.acceptance_list`, `contract.accept`,
    `contract.acceptance_get`, `contract.acceptance_list`). No electronic signature is claimed.
  The new tables carry ENABLE + FORCE RLS on `app_current_tenant()`, tenant-composite FKs and
  append-only triggers. Tests are `crates/actions/tests/proposals_acceptance.rs` and the
  offline harness is `scripts/ci/tests/merqi_pricing_acceptance.sh` (PRICING.1–PRICING.4, see
  `docs/plans/merqi/wave-e/pricing-acceptance.md`). The default templates are seeded from
  `seed/sales-templates.json` by `seed_catalogue`, the M3 procedure descriptor binds the
  proposal/contract steps to `proposal.default` / `contract.default`, and
  `opportunity.step_document` composes a governed document from an explicit `template_key` /
  `template_version`. This is locally built source, merged in PR #3449 (`b9b96f9849`), deployed
  2026-12-25, live-pending; no live writes are claimed.
- **Sales-acceptance → ERP invoice bridge (owner direction 2026-12-25, local only).** Migration
  `0291_sales_acceptance_invoice_bridge.sql`, store `crates/store/src/erp.rs` and action
  `erp.invoice_from_acceptance` (`crates/actions/src/erp/invoice.rs`) bridge an accepted
  `sales_contract_acceptance` to a draft receivable `erp_invoice` in one transaction: it links
  `erp_invoice.sales_contract_acceptance_id` (tenant-composite FK, unique per acceptance), maps
  `amount_minor = sales_contract.amount_cents` and `currency = sales_contract.currency` (zero
  refused `422 sales_contract_amount_zero`), creates a draft `erp_contract` when
  `erp_contract_id` is absent or requires the supplied one to be active (`409
  erp_contract_not_active`), refuses a second bridge `409 invoice_exists` carrying the existing
  invoice id, and records the sales contract, acceptance, content hash, governed document
  id/version and `terms_snapshot_sha256` in `extra`. No electronic signature is claimed and no
  live deployment is claimed; tests are `crates/actions/tests/sales_invoice_bridge.rs`
  (`@verify=PRICING.4`).
- **What is built locally and what is still not built.** The earlier statement that no
  proposal/contract document-generation step existed is corrected: `opportunity.step_document`
  (WP-E1, migration `0247_sales_pipeline.sql` / `crates/actions/src/sales_pipeline.rs`) stores
  a versioned governed proposal or contract document and parks the M3 step on a server-side
  approval gate (`sales.proposal` / `sales.contract`), and the local WP-M1 family (migration
  `0253_proposals_pricing_contracts.sql`, `crates/actions/src/proposals.rs`) builds the dedicated
  pricing/proposal/contract records over the same governed document store, extended locally by
  WP-PRICE (migration `0260_pricing_acceptance.sql`, `crates/store/src/pricing.rs`,
  `crates/actions/src/pricing.rs`). The default proposal/contract templates are seeded from
  `seed/sales-templates.json`, the M3 step binding is carried by the code-declared M3
  procedure descriptor, and `opportunity.step_document` consumes an explicit template binding;
  `seed/processes/types/crm_lead.yaml` is unchanged because the process-seed YAML schema has
  no template field. The sales-acceptance → ERP invoice bridge is locally built (2026-12-25:
  `erp.invoice_from_acceptance`, migration `0291_sales_acceptance_invoice_bridge.sql`,
  `crates/actions/src/erp/invoice.rs`, `crates/store/src/erp.rs`). What is still not built: no
  e-signature integration — the local acceptance flow records a person's non-electronic-signature
  acceptance event with `e_signature_claimed` pinned false, and no electronic signature is
  claimed; no live deployment of any family. The M3 brief's proposal and contract steps are
  locally built and registered as source, **not claimed as shipped or delivered live**.

## Design and verify plan (prepared)

1. Model the proposal and contract as governed procedure steps (data rows per D7, not code paths):
   the step calls `documents.compose` (or `documents.create`) to store the document, then
   `approvals.request` on the card or the document target.
2. Store each version through the existing document store and its revision history
   (`documents.update` writes a new version; `documents.revision_list` reads history); a
   contract signature or public release uses the approved `documents.publish` gate or the
   `sales.approve` card gate.
3. Verify with repository tests: a card at the proposal step produces a stored, versioned
   document; the gate stays `pending` until a distinct approver decides; the requester cannot
   decide; a client-side state change alone cannot pass the gate. Run the tests through the
   repository's CI/preflight verdict and record the result.
4. Record the live proof only after a tenant exercises the step end to end.

## Sources

- `docs/plans/merqi/M0/briefs/M3-sales-capability.md`
- `docs/plans/inception/M3/02-architecture-design.md`
- `docs/plans/merqi/M0/autonomy-governance-coverage.md`
- `migrations/0002_domain.sql`
- `migrations/0013_documents.sql`
- `migrations/0050_approval_policies.sql`
- `crates/actions/src/documents/actions.rs`
- `crates/actions/src/documents/revisions.rs`
- `crates/actions/src/control/approvals.rs`
- `crates/actions/src/control/policies.rs`
- `crates/actions/src/sales.rs`
- `crates/actions/tests/document_gate.rs`
- `crates/actions/tests/approvals.rs`
- `crates/actions/tests/approval_policies.rs`
- `seed/processes/types/crm_lead.yaml`
- `crates/actions/tests/m3.rs`
- `crates/actions/tests/sales_lead_order.rs`
- `migrations/0253_proposals_pricing_contracts.sql`
- `crates/store/src/proposals.rs`
- `crates/actions/src/proposals.rs`
- `crates/actions/tests/proposals_pricing_contracts.rs`
- `scripts/ci/tests/merqi_wave_e_proposals.sh`
- `docs/plans/merqi/wave-e/proposals-pricing-contracts.md`
- `migrations/0247_sales_pipeline.sql`
- `crates/actions/src/sales_pipeline.rs`
- `crates/actions/tests/sales_pipeline.rs`
- `docs/plans/merqi/wave-e/sales-pipeline.md`
- `migrations/0260_pricing_acceptance.sql`
- `crates/store/src/pricing.rs`
- `crates/actions/src/pricing.rs`
- `crates/actions/tests/proposals_acceptance.rs`
- `scripts/ci/tests/merqi_pricing_acceptance.sh`
- `docs/plans/merqi/wave-e/pricing-acceptance.md`

## Evidence status

The document store, revision history, approval store, publication gate and the existing sales
approval path exist in the repository, and the local `opportunity.step_document` governed
document step (migration 0247) plus the local dedicated proposals/pricing/contracts source
(migration 0253, WP-M1) and the local pricing/acceptance/template source (migration 0260,
WP-PRICE) are built as source under the owner ruling of 2026-12-22. The WP-M1 family and the
WP-PRICE local source are wired into the action catalog and registry (locally built source,
merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25 and live-pending). The default templates are seeded from
`seed/sales-templates.json`, the M3 step template reference is on the code-declared procedure
descriptor, and `opportunity.step_document` consumes an explicit `template_key` /
`template_version`; a live e-signature integration (never claimed; acceptance is explicitly a
non-electronic-signature event), live execution and compile/runtime verdict remain pending
and are not claimed here.

## Live clauses

| Clause | State |
|---|---|
| A deployed tenant's proposal step generates a proposal document stored and versioned in conveyor and parks on a server-side approval gate | live-pending |
| A contract step produces a stored versioned contract whose approval is an `approvals.*` decision and not a client rule | live-pending |
| The proposal/contract step and template exist in the deployed build and pass their repository tests in CI | live-pending |
| A distinct approver decides the gate in the live record and the decision is read back | live-pending |
