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

# Wave E.3 — Proposals, pricing and contracts (local definition)

## Ruling 26 status

Deferred by ruling 26; the owner lifted ruling 26 on 2026-12-22 for **local Wave E definitions
only**. This is local build-out only: **no live writes**, no live state claimed; status
`live-pending`.

## What exists at HEAD

- Governed documents: `documents.compose`, `documents.create`, `documents.request_publish`,
  `documents.publish`, `documents.get`, `documents.list` (17 `documents.*` actions in
  `docs/design/data/actions.json`; `crates/actions/src/documents/actions.rs`).
- Approvals: `approvals.request`, `approvals.decide`, `approvals.list`, `approvals.escalate`
  (4 actions; `docs/design/data/actions.json`).
- Approved strategy claims: `strategy.set_create`, `strategy.set_get`, `strategy.claim_add`,
  `strategy.claim_use`, `strategy.brand_identity_set` (5 actions; `crates/actions/src/strategy.rs`;
  `migrations/0200_strategy_capability.sql`, `migrations/0242_strategy_architecture_join.sql`).
  Per `docs/plans/merqi/M8/strategy-capability.md`, every claim cites an approved source, a
  person approves every claim and the brand identity, and an unapproved claim cannot be used or
  published.
- Sending and suppression: `email.send` (`crates/actions/src/email.rs`) with `email_suppression`
  (`migrations/0193_email_sender.sql`, `migrations/0194_email_suppression.sql`,
  `migrations/0195_email_send.sql`); collateral render: `decks.render`, `produce.deck`.
- Name-collision facts at HEAD: `studio.proposal_decide` exists (`crates/actions/src/studio/proposal.rs`)
  and decides a video-editor timeline proposal (human-only, `proposal_decide_requires_human`);
  it is **not** a sales proposal action. `architecture.contracts_request`,
  `architecture.contracts_approve`, `architecture.contracts_get`, `architecture.contracts_list`,
  `architecture.contracts_supersede` are architecture contracts;
  `blog.contract_build`, `blog.contract_check`, `tools.contract_check` are content/spec
  contracts. None is a sales contract.

## What is absent or designed

- Absent at HEAD: no `pricing.*`, `proposal.*`, `quote.*`, `invoice.*` or sales `contract.*`
  action namespace (0 names in `docs/design/data/actions.json`); no dedicated sales
  pricing/proposal/contract table in `migrations/` (the `approval` table carries copilot
  proposals; `studio.proposal_decide` decides editor timeline proposals); no proposal or contract
  document templates, no pricing basis, no signature or acceptance flow.
- Designed locally (not built): a sales proposal is a governed conveyor document created and
  versioned through `documents.*`, citing only person-approved strategy claims via
  `strategy.claim_use`; a pricing basis is recorded as an approved governed document and the
  proposal carries its priced lines; a contract step is a governed document behind a person
  approval (`approvals.request` / `approvals.decide` with a distinct approver); sending uses
  `email.send` honouring `email_suppression`; version history is retained via
  `documents.revision_list`.

## Local definition

- **Owner:** M3 (deferred by ruling 26); M8 supplies approved claims/identity.
- **Boundary:** proposals, pricing and contracts are document-backed sales steps behind the same
  approval gate as the rest of conveyor. There is no pricing engine, no e-signature integration
  and no separate contract store claimed. The sales pipeline that advances the steps is M3
  ([`sales-pipeline.md`](sales-pipeline.md)); the handover that starts it is Wave D D4.
- **Seams:** claims → `strategy.claim_use`; proposal/pricing/contract documents → `documents.*`;
  approval gate → `approvals.*` (distinct approver, self-approval refused); delivery → `email.send`;
  collateral → `produce.deck` / `decks.render`; pipeline step → `sales.advance`.

## Acceptance criteria

```gherkin
Feature: sales proposals, pricing and contracts are governed documents behind person approvals

  @verify=WVE.3.1
  Scenario: a proposal cites only approved strategy claims
    Given an approved strategy claim and an unapproved claim draft
    When a sales proposal document is composed and stored through documents.*
    Then strategy.claim_use accepts the approved claim and refuses the unapproved one
    And the proposal is versioned as a governed document

  @verify=WVE.3.2
  Scenario: pricing is recorded from an approved pricing basis
    Given an approved pricing basis governed document
    When the proposal pricing is recorded
    Then the priced proposal references that basis and version
    And no pricing.* action is required or claimed at HEAD

  @verify=WVE.3.3
  Scenario: a contract step is a governed document behind a person approval
    Given a proposal at the contract step
    When the contract document is sent for approval and a person decides it
    Then a distinct human approver decides through approvals.decide
    And the requester cannot approve its own contract
    And no electronic signature is claimed
```

Verify: `bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.3`

## Dependencies and blockers

- **blocked-by M3:** the pipeline steps and card state; **blocked-by M2:** the architecture
  contract (`docs/plans/merqi/M2/architecture-design.md`).
- **M8:** approved strategy claims and pricing basis through `strategy.*`
  (`docs/plans/merqi/M8/strategy-capability.md`).
- **Reused primitives:** `documents.*`, `approvals.*`, `email.send` (+ `email_suppression`),
  `produce.deck` / `decks.render`; M5A metering for paid asset generation.
- **Deferred by ruling 26:** build needs **owner approval**.
- **Live blockers:** **#3164** (C-U6 published-model bindings), **#3337** (tenant A package),
  owner approval.

## Live-pending

Status: `live-pending`. No sales proposal, pricing basis or contract document has been composed,
approved or sent live; no live writes were made and no live state claimed. Blocked by ruling 26 /
owner approval, #3164 and #3337.

## Non-claims

- No `pricing.*`, `proposal.*`, `quote.*`, `invoice.*` or sales `contract.*` action exists at
  HEAD; no proposal, pricing or contract capability is shipped.
- `studio.proposal_decide` is the video-editor timeline decision, not a sales proposal;
  architecture, blog and tools contracts are not sales contracts.
- No electronic signature, automated pricing engine or live document is claimed.
