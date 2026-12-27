---
document: merqi/wave-e/pricing-acceptance
version: 1
status: draft
project: M3
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
wave: E
live_status: live-pending
---

# Wave E (WP-PRICE) — pricing engine, proposal/contract acceptance and document templates

## Status

WP-PRICE closes the stated Wave E.3 gap ("no pricing engine", "no signature or acceptance
flow", "no proposal/contract document templates") with a local build-out under the owner ruling
of 2026-12-22. It is **locally built source, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending**: the
source and the offline harness exist in the repository, the Rust tests are source-complete and
their compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25, and no live write,
acceptance, template or deployment is claimed. No approval, owner or approver row is
written here.

The acceptance flow is explicitly **non-electronic-signature**: a person records an acceptance
event with `e_signature_claimed` pinned false. No electronic signature is claimed and no
e-signature integration is provided.

## BDD delivery item

**User story.** As a tenant sales operator, I want deterministic quote snapshots computed from
approved pricing lines, versioned proposal/contract document templates, and a person-recorded
non-electronic-signature acceptance event pinned to the current proposal or contract version,
so that pricing and acceptance are auditable in conveyor without claiming an electronic
signature.

```gherkin
Feature: pricing snapshots, versioned document templates and non-e-signature acceptance

  @verify=PRICING.1
  Scenario: the pricing, template and acceptance records are tenant-scoped and append-only
    Given migration 0260_pricing_acceptance.sql
    When the migration is inspected
    Then sales_quote, sales_quote_line, sales_document_template,
      sales_proposal_acceptance and sales_contract_acceptance carry ENABLE + FORCE row-level
      security and the tenant_isolation policy on app_current_tenant()
    And tenant-composite FKs bind the new tables to each other, sales_proposal,
      sales_contract, pricing_basis, opportunity, approval and approval_decision
    And the discount/tax/total arithmetic, template versioning, template source shape and
      non-e-signature pins are CHECK constraints
    And every snapshot and acceptance table is append-only and the migration is expand-only

  @verify=PRICING.2
  Scenario: quotes are deterministic and acceptance pins the current version and a person
    Given an approved pricing basis and priced lines
    When pricing.quote_compute computes the quote snapshot
    Then explicit subtotal, discount, tax and total cents are computed in integer minor units
      with no float and negative/zero lines are refused
    And proposal.accept and contract.accept refuse a superseded version and a machine principal
      with acceptance_requires_person
    And an acceptance requires the approved distinct-human gate, records the terms snapshot,
      content hash and approval/decision reference, and pins e_signature_claimed false
    And pricing.template_set appends immutable versions with template_version_conflict on a
      stale base version and every new record is tenant-scoped

  @verify=PRICING.3
  Scenario: the local build is recorded honestly with live clauses pending
    Given the M3 proposal-contract acceptance record, the Wave E.3 definition and this note
    When the documentation is inspected
    Then the local migration, store, actions, tests and harness are named
    And the seed template records, M3 step template reference and
      opportunity.step_document template consumption are recorded as applied locally
    And no electronic signature is claimed and every live clause stays live-pending
```

## Local design

- **Migration `migrations/0260_pricing_acceptance.sql`.** Five new tenant-scoped tables plus the
  additive `approval_decision_tenant_id_key UNIQUE (tenant_id, id)`:
  - `sales_quote` and `sales_quote_line` — immutable deterministic quote snapshots (explicit
    `subtotal_cents`, `discount_cents`, `tax_cents`, `total_cents`, `discount_bps`, `tax_bps`,
    `line_count`, `content_hash`) pinned to an approved `pricing_basis` and its governed
    document id + version, with half-up integer math pinned by CHECK
    (`discount_cents = floor((subtotal_cents::numeric * discount_bps + 5000) / 10000)::bigint`,
    `tax_cents = floor(((subtotal_cents - discount_cents)::numeric * tax_bps + 5000) / 10000)::bigint`,
    `total_cents = subtotal_cents - discount_cents + tax_cents`); lines require
    `quantity >= 1`, `unit_amount_cents > 0` and `line_total_cents = quantity::bigint * unit_amount_cents`.
  - `sales_document_template` — versioned proposal/contract document templates keyed by
    `(tenant_id, template_kind, template_key, version)` with `template_kind IN ('proposal',
    'contract')`, exactly one of `body_template` or a governed `document_id` + `document_version`,
    and a sha256 `content_hash`; the highest version is the current template and every version is
    immutable.
  - `sales_proposal_acceptance` and `sales_contract_acceptance` — append-only
    non-electronic-signature acceptance events, one per proposal/contract, pinned to the subject
    row version and governed document version, recording `accepted_by` (pinned
    `accepted_by_kind = 'human'` and the membership `accepted_by_role` snapshot), the approving
    `approval_id` and human `decision_id`, the accepted `terms_snapshot` + sha256
    `content_hash`, and `e_signature_claimed` pinned false by CHECK.
  - Every table carries ENABLE + FORCE RLS with one `tenant_isolation` policy on
    `app_current_tenant()`; every new table carries tenant-composite FKs and the append-only
    trigger `refuse_pricing_acceptance_rewrite()`; the migration is expand-only (no DROP, DELETE,
    TRUNCATE, GRANT or REVOKE).
- **Store `crates/store/src/pricing.rs`.** Pure integer pricing math (`line_total_cents`,
  `sum_line_totals_cents`, `compute_quote_totals`: minor units + basis points, i128 checked
  arithmetic, half-up rounding, no float), quote snapshot helpers (`insert_quote_tx`,
  `insert_quote_line_tx`, `get_quote_tx`, `list_quotes_tx`, `list_quote_lines_tx`), template
  versioning helpers (`current_template_version_tx`, `insert_template_tx`,
  `get_template_by_id_tx`, `get_template_version_tx`, `list_templates_tx`), person/decision
  helpers (`person_membership_role_tx`, `human_approval_decision_tx`) and version-pinned
  acceptance inserts (`insert_proposal_acceptance_tx`, `insert_contract_acceptance_tx` guarded by
  the current row version, document version and approval; read/list helpers for both subjects).
  Every statement binds `tenant.as_uuid()` and the row-level security policy is forced.
- **Actions `crates/actions/src/pricing.rs`.** Twelve new internal tenant-scoped actions; no
  existing `pricing.*`, `proposal.*` or `contract.*` action is changed:
  - `pricing.quote_compute`, `pricing.quote_get`, `pricing.quote_list` — quote computation from
    lines + an approved pricing basis (`pricing_basis_unapproved` /
    `pricing_basis_version_mismatch` refusals) and reads;
  - `pricing.template_set`, `pricing.template_get`, `pricing.template_list` — append versions
    (`base_version` -> `template_version_conflict`), read by id or `(kind, key[, version])`;
  - `proposal.accept`, `proposal.acceptance_get`, `proposal.acceptance_list` and
    `contract.accept`, `contract.acceptance_get`, `contract.acceptance_list` — acceptance
    requires a person actor with active tenant membership (`acceptance_requires_person`), the
    current row version (`proposal_version_superseded` / `contract_version_superseded`), the
    approved distinct-human gate (`proposal_not_approved` / `contract_not_approved`) and no
    earlier acceptance (`proposal_already_accepted` / `contract_already_accepted`); the terms
    snapshot is the governed document body with its sha256 content hash; `e_signature_claimed`
    is always false.
- **Tests and harness.** `crates/actions/tests/proposals_acceptance.rs` covers the deterministic
  pricing math, quote snapshots, invalid/zero/negative refusal, proposal and contract acceptance
  version pinning and person/approval refusals, the non-e-signature pin, append-only triggers,
  template versioning/conflicts, cross-tenant scoping and forced RLS;
  `crates/actions/tests/sales_pipeline.rs::pricing_2_seeded_sales_templates_compose_step_documents`
  covers the seeded default templates, the M3 step template reference and
  `opportunity.step_document` template composition/refusals. The offline harness
  `scripts/ci/tests/merqi_pricing_acceptance.sh` verifies PRICING.1–PRICING.3 (including the
  applied seed/template binding) with fail-closed in-memory tamper fixtures.
- **Applied seed/template binding (WP-F).** The two default templates are seeded from
  `seed/sales-templates.json` (`proposal.default`, kind `proposal`; `contract.default`, kind
  `contract`) by `seed_catalogue` through `crates/store/src/pricing.rs::seed_sales_templates_tx`:
  version 1 is installed idempotently beside the catalogue vocabulary and an existing tenant
  template version is never overwritten. The M3 procedure descriptor
  (`store::sales_pipeline::M3_PROCEDURE`) binds the proposal step to
  `proposal.default@current` and the contract step to `contract.default@current`, exposed by
  `pipeline.create` / `pipeline.get` as `template_key` / `template_version`.
  `opportunity.step_document` now accepts optional `template_key` and `template_version`
  (positive integer or `"current"`) inputs: when present it resolves the template through the
  same store lookup `pricing.template_get` uses (`get_template_version_tx`), refuses a missing
  template/version or a kind mismatch with typed 409 codes (`template_not_found`,
  `template_version_not_found`, `template_kind_mismatch`, `template_document_*`) and malformed
  inputs with 422, composes the governed document body from the inline or document-backed
  template (`{{opportunity.name}}` etc. from the opportunity and its `crm_lead` card), and
  records the template id/key/version/content hash in `document.meta.template`; when absent the
  existing body-based behaviour is unchanged. The process-seed YAML schema (`StepSpec`) has no
  template field and `seed/processes/types/crm_lead.yaml` defines the list-stage ladder rather
  than the M3 `opportunity.step_document` steps, so that file is unchanged; the M3 template
  reference lives in the code-declared M3 procedure descriptor. The applied payload:

  ```json
  {
    "seed_file": "seed/sales-templates.json",
    "templates": [
      {
        "template_key": "proposal.default",
        "template_kind": "proposal",
        "title": "Default proposal template",
        "body_template": "# Proposal\n\nPrepared for {{opportunity.name}}.\n"
      },
      {
        "template_key": "contract.default",
        "template_kind": "contract",
        "title": "Default contract template",
        "body_template": "# Contract\n\nTerms for {{opportunity.name}}.\n"
      }
    ],
    "m3_step_binding": {
      "proposal": {"template_key": "proposal.default", "template_version": "current"},
      "contract": {"template_key": "contract.default", "template_version": "current"}
    }
  }
  ```
- **Integration landed.** The new modules `crates/store/src/pricing.rs` and
  `crates/actions/src/pricing.rs` are wired (`pub mod` lines, the `(260, "pricing acceptance")`
  migration ledger entry, the `proposals_acceptance` test module entry in
  `crates/actions/tests/all.rs`, and the action catalog / compiled registry / parity samples
  for the 12 new actions in `docs/design/data/actions.json`). The runtime/compile verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25; every live clause stays `live-pending`.

## Definition of Ready (INVEST)

| Criterion | Question | Evidence |
|---|---|---|
| Independent | Lands without another unit's files? | Self-contained: migration `0260`, `crates/store/src/pricing.rs`, `crates/actions/src/pricing.rs`, `crates/actions/tests/proposals_acceptance.rs`, harness, merqi docs, the `seed/sales-templates.json` seed plus its `seed_catalogue` hook, and the `opportunity.step_document` template inputs in `crates/actions/src/sales_pipeline.rs`. |
| Negotiable | Outcome fixed, implementation settled at delivery? | Outcome fixed by PRICING.1–PRICING.3 and the owner ruling of 2026-12-22; table/action names documented under Local design. |
| Valuable | Does `so that` name a benefit or gap? | Closes the stated Wave E.3 / M3.2 gaps: pricing engine, proposal/contract document templates and a non-e-signature acceptance flow, without claiming an electronic signature or live delivery. |
| Estimable | Baseline, files and acceptance command named? | Baseline: migrations `0247`/`0253`, `crates/store/src/proposals.rs`, `crates/actions/src/proposals.rs`, `docs/plans/merqi/wave-e/proposals-pricing-contracts.md`; files named above; commands `bash scripts/ci/tests/merqi_pricing_acceptance.sh PRICING.1|2|3`. |
| Small | One unit, one branch, one PR? | One work package (WP-PRICE + WP-F binding): one migration, one store/action/test triple, the default template seed and step binding, one static harness and docs on `lane/architecture-buildout`. |
| Testable | Does every scenario carry `@verify`? | PRICING.1–PRICING.3 each carry `@verify` and the harness asserts each offline with fail-closed negative fixtures; `crates/actions/tests/proposals_acceptance.rs` binds `@verify=PRICING.2`. |

## Definition of Done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| PRICING.1 | Locally run harness accepted the migration shape/RLS/composite FKs/math CHECKs/append-only triggers/expand-only checks; tampered migration fixtures refused for the intended reasons. | `bash scripts/ci/tests/merqi_pricing_acceptance.sh PRICING.1` |
| PRICING.2 | Locally run harness accepted the store/actions/tests wiring, deterministic math, version-pinned acceptance, person/approval rules, non-e-signature pin, template versioning, the default template seed and `opportunity.step_document` template composition; tampered fixtures refused. Rust tests source-complete, runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25; `rustfmt --edition 2024 --check` passes. | `bash scripts/ci/tests/merqi_pricing_acceptance.sh PRICING.2` |
| PRICING.3 | Locally run harness accepted the honest local record and live-pending clauses in the M3 and Wave E docs and this note; tampered docs refused. | `bash scripts/ci/tests/merqi_pricing_acceptance.sh PRICING.3` |

## Live clauses (live-pending)

| Clause | State |
|---|---|
| A deployed tenant computes a quote from lines and an approved pricing basis and reads the stored snapshot back | live-pending |
| A deployed tenant records a non-electronic-signature acceptance for an approved proposal or contract and reads it back | live-pending |
| A deployed tenant versions a proposal/contract document template and the M3 step composes a document from it | live-pending |

No live quote, acceptance, template row, seed binding or deployment is claimed; only local
source, the offline harness and rustfmt are evidenced here.
