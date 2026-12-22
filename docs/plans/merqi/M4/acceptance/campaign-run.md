---
document: merqi/M4/acceptance/campaign-run
version: 1
status: draft
project: M4
category: acceptance
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M4 acceptance — a campaign engages through governed runs (M4.2)

Status: acceptance verify record authored from existing repository evidence. No live engagement
is claimed; every live clause is marked live-pending.

## Scenario (M4.2)

From `docs/plans/merqi/M0/briefs/M4-marketing-capability.md`:

> **M4.2 — a campaign engages through governed runs.** Given a campaign and its target set, when
> the sequence runs, then each engagement step is a recorded action with its outcome, and a
> refusal or suppression is recorded, not silently skipped.

## Design grounded in the repository

- **Campaign creation is a governed record on the programme.** `crates/actions/src/campaign.rs`
  registers `campaign.create`, `campaign.get`, `campaign.list` and `lead.intake`. A campaign is
  created from a reviewed brief with an accountable seat, a published campaign contract, an
  anchored strategy set and a `realises` trace link; `crates/actions/tests/campaign_join.rs`
  (CU4.5–CU4.7, CADR.1–CADR.4) pins the anchored creation and the derived lead counts, and
  `crates/actions/src/campaign.rs` fails closed before any model call when the contract is not
  published. `migrations/0208_campaign_lead_sales.sql` adds the `campaign`, `lead` and
  `sales_transition` rows with tenant-isolation RLS; `crates/store/src/campaign.rs` is the store.
- **Every engagement step is the existing run/action record.** A sequence step is an action
  invocation or a step of a published procedure run on the existing process/run engine; the
  invocation row carries input, effect and outcome. No second scheduler or queue is introduced
  (M2 `docs/plans/merqi/M2/architecture-design.md` §5; `D5`).
- **Refusals and suppression are typed and recorded.** `crates/actions/src/campaign.rs` refuses
  a lead without recorded consent or an accountable seat with `422` and writes no row
  (`crates/actions/tests/campaign_lead.rs` PBI-31.1–PBI-31.4), and refuses an unconsented outbound
  step with no message row. `crates/actions/src/email.rs` checks `email_suppression` server-side
  before any transport call and refuses a suppressed recipient as `422 recipient_suppressed` with
  zero network calls and zero usage rows; `migrations/0194_email_suppression.sql` is the table and
  `migrations/0195_email_send.sql` the send record. These refusals are outcomes of the step, not
  silent skips.
- **Lead qualification and handover continue the governed record.** `lead.qualify` and
  `lead.handover` (`crates/actions/src/lead_handover.rs`, `crates/actions/tests/lead_qualification_handover.rs`,
  `migrations/0212_lead_qualification_handover.sql`) append qualification and handover records
  that sales starts from (see `docs/plans/merqi/M4/acceptance/handover.md`).
- **Boundary:** engagement output is recorded work, documents and cards; external publishing is
  out of v1 (`D7`), and no conversational SDR, pricing, proposal or CRM sync is claimed.

## Sources

- `docs/plans/merqi/M0/briefs/M4-marketing-capability.md`
- `docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md`
- `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `crates/actions/src/campaign.rs`
- `crates/store/src/campaign.rs`
- `crates/actions/src/email.rs`
- `crates/actions/src/lead.rs`
- `crates/actions/src/lead_handover.rs`
- `crates/actions/tests/campaign_lead.rs`
- `crates/actions/tests/campaign_join.rs`
- `crates/actions/tests/lead_capture.rs`
- `crates/actions/tests/lead_qualification_handover.rs`
- `crates/actions/tests/m4.rs`
- `migrations/0208_campaign_lead_sales.sql`
- `migrations/0212_lead_qualification_handover.sql`
- `migrations/0194_email_suppression.sql`
- `migrations/0195_email_send.sql`
- `docs/plans/merqi/M4/acceptance/handover.md`

## Evidence status

The cited actions, migrations, store module and tests exist in the repository. Their compile and
runtime results are the preflight/CI gate's, not claimed here. A live multi-step engagement
sequence has not been executed for this record.

## Live clauses

| Clause | State |
|---|---|
| A live campaign sequence runs its engagement steps as recorded action invocations with outcomes on a deployed build | live-pending |
| A live refusal (unconsented lead, missing contract, budget gate) or suppression is recorded as a typed outcome and never silently skipped | live-pending |
| Sequence outcomes and suppression records are visible on the deployed campaign/card records | live-pending |
