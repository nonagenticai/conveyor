---
document: merqi/M4/acceptance/campaign-run
version: 2
status: draft
project: M4
category: acceptance
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M4 acceptance — a campaign engages through governed runs (M4.2)

Status: acceptance verify record authored from existing repository evidence, plus the local
WP-M4 demand-generation sequence build-out (source-complete; compile/runtime verdict belongs to
preflight/CI and is not claimed here). No live engagement is claimed; every live clause is
marked live-pending.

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
- **Local demand sequences are built over the same primitives (WP-M4).** `crates/actions/src/sequence.rs`
  registers the local family `sequence.create`, `sequence.get`, `sequence.list`,
  `sequence.add_step`, `sequence.enroll`, `sequence.run_step` and `sequence.status` over
  `crates/store/src/sequence.rs` and `migrations/0254_demand_sequences.sql`
  (`demand_sequence`, `demand_sequence_step`, `demand_sequence_enrollment`,
  `demand_sequence_step_execution`, each with ENABLE + FORCE RLS and tenant-composite FKs).
  The family is registered in `docs/design/data/actions.json` (1273 actions / 219 families) and
  wired into the compiled registry locally; the source is complete, and its compile/runtime
  verdict belongs to preflight/CI (`crates/actions/tests/sequences.rs`), not to this record.
- **Every engagement step is the existing run/action record.** A sequence step is dispatched
  through the existing action invocation seam (`invoke_with_build`, one depth deeper):
  an `email` step dispatches `email.send` and an `action` step dispatches its named registered
  action; the nested `action_invocation` id (and the `email_send` id for an email step) is
  recorded on `demand_sequence_step_execution`. No second scheduler, queue, runner, transport
  or store is introduced (M2 `docs/plans/merqi/M2/architecture-design.md` §5; `D5`).
- **Consent, suppression and caps are enforced and named.** `sequence.enroll` refuses a lead
  without recorded consent as `422 lead_consent_required` and writes no enrollment row;
  `sequence.run_step` re-checks live consent before any step (`422 lead_consent_required`),
  checks `email_suppression` server-side (`422 recipient_suppressed`, zero transport calls, zero
  `email_send` rows) and enforces the sequence caps with named refusals
  (`429 sequence_max_steps_exceeded`, `429 sequence_enrollment_send_cap`,
  `429 sequence_daily_send_cap`, `429 sequence_step_frequency_cap`,
  `429 sequence_step_delay_pending`). `email.send` keeps its own server-side suppression check
  and governed sender/alignment/usage contract. Every refused step records its named outcome
  (`outcome = 'refused'`, `outcome_code`) in `demand_sequence_step_execution` before returning
  the typed refusal, and the action invocation ledger records the refused invocation; nothing
  is silently skipped. `crates/actions/tests/campaign_lead.rs` (PBI-31.1–PBI-31.4) remains the
  campaign/lead intake acceptance, and `crates/actions/tests/email_send.rs` (U3-EMAIL.2) pins
  the `email.send` suppression refusal.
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
  out of v1 (`D7`), and no conversational SDR, pricing, proposal or CRM sync is claimed live
  (the Wave E.1 `sdr.*` and Wave E.3 `pricing.*`/`proposal.*`/`contract.*` families are
  registered locally and live-pending).

## Local implementation — demand sequences (WP-M4)

Status: local build-out only, registered in `docs/design/data/actions.json` and wired into the
compiled registry locally. Runtime/preflight pending — no compile or test run is claimed
here, no live run is claimed and no live writes were made.

- **Action family** (`crates/actions/src/sequence.rs`), all `kind = "internal"`,
  `tenancy = "tenant"`:
  - `sequence.create` — creates a sequence with cap settings (`max_steps` 1–50 default 10,
    `max_sends_per_enrollment` 1–50 default 3, `max_sends_per_day` 1–100000 default 100,
    `min_hours_between_steps` 0–8760 default 0); status `draft` default; duplicate name refused
    `409 sequence_name_conflict`.
  - `sequence.get` — returns the sequence and its ordered steps; unknown/cross-tenant id is
    `404 not_found`.
  - `sequence.list` — paginated sequences newest first (`cursor`, `limit`).
  - `sequence.add_step` — ordered step (`position` auto-append or explicit, `delay_hours`),
    `step_kind = "email"` with `email_template_ref` resolving an active governed `document`
    (`meta.kind = 'email_template'`, `meta.key`, non-blank `meta.subject`/`meta.body`) or
    `step_kind = "action"` with a registered `action_name` and JSON `step_input`. The step cap
    refuses `429 sequence_max_steps_exceeded`, duplicate position `409
    sequence_step_position_taken`, unknown action `422 action_unknown`, and `sequence.*`
    recursion `422` (`action_not_allowed`); an archived sequence refuses `409 sequence_archived`.
  - `sequence.enroll` — enrolls exactly one of `lead_id` or `card_id` (a `lead`/`crm_lead`
    card) into an active sequence; consent is required (`422 lead_consent_required`, no row
    written), the email is normalised and required (`422 lead_email_required` /
    `422 invalid_address`), one enrollment per (sequence, card) (`409 sequence_already_enrolled`).
  - `sequence.run_step` — executes the next pending step under the transaction advisory lock for
    the enrollment. Enforces the step delay, `min_hours_between_steps`, per-enrollment cap and
    rolling 24-hour daily cap; re-checks live consent; checks `email_suppression` for an `email`
    step; dispatches `email.send` or the named action through `invoke_with_build` at
    `depth + 1`; records `succeeded` with the nested `action_invocation` and `email_send` ids and
    advances the enrollment (`next_step_position`, `step_count`, `last_step_at`, `active` or
    `completed`). A refused step records `outcome = 'refused'` + `outcome_code` in its own short
    transaction before the typed refusal returns, and the invocation ledger records the refused
    invocation. Effect is `send`, scopes `cards:write` + `messages:write`.
  - `sequence.status` — closed transitions `draft -> active|archived`,
    `active -> paused|archived`, `paused -> active|archived`; `archived` is terminal
    (`409 sequence_archived`), other refusals are `409 sequence_status_transition_refused`.
- **Store** (`crates/store/src/sequence.rs`): sequence insert/get/by-name/list/status, step
  insert/get/list/count/max-position/next/after, enrollment insert/get/by-card/advance, lead
  lookup, email-template lookup, step-execution insert and recent-success count, advisory lock;
  every query binds `tenant_id`.
- **Migration** `migrations/0254_demand_sequences.sql`: expand-only, four new tables with
  ENABLE + FORCE RLS and one `tenant_isolation` policy each, tenant-composite FKs/uniques,
  shape CHECKs for email/action steps and refusal outcome codes, cap CHECKs matching the action
  bounds. No existing table is altered.
- **Tests** `crates/actions/tests/sequences.rs`: source-complete scenarios for create/add_step/
  enroll/run_step happy paths (email step through a local Graph stub + action step through
  `tenants.get`), unconsented enrollment and withdrawn consent refusal, suppressed-address
  refusal (zero transport calls, zero send/usage rows), step/delay/enrollment/daily caps,
  unknown and cross-tenant ids, lead-row enrollment and duplicate card refusal, and FORCE RLS
  owner reads. Compile/runtime verdict belongs to preflight/CI.
- **Harness** `scripts/ci/tests/merqi_demand_sequences.sh` (scenarios `SEQ.1`–`SEQ.4` and
  negative fixtures).
- **Local build note** `docs/plans/merqi/M4/demand-sequences.md`.

## BDD delivery item

### User story

As a marketing operator, I want a consented lead to receive an ordered sequence of governed
email/action steps with caps and recorded outcomes, so that demand generation runs inside
conveyor's existing capture, email and invocation primitives without silent skips or unconsented
outbound.

### Gherkin acceptance criteria

```gherkin
Feature: demand-generation sequences engage consented leads through governed steps

  @verify=SEQ.1
  Scenario: demand-sequence records are tenant-isolated
    Given a tenant with a sequence, step, enrollment and executed step
    When the schema owner reads the four demand-sequence tables without a tenant scope
    And another tenant reads or acts on the first tenant's sequence and enrollment ids
    Then FORCE RLS hides every row from the unscoped owner
    And the other tenant's reads and actions are refused 404

  @verify=SEQ.2
  Scenario: a sequence creates, enrolls and runs governed email and action steps
    Given an active sequence with an email template step and a registered action step
    And a consented lead captured with lead.capture
    When the lead is enrolled and sequence.run_step runs each step
    Then the email step dispatches email.send and records its email_send and action_invocation ids
    And the action step dispatches the named action and records its action_invocation id
    And the enrollment advances to completed

  @verify=SEQ.3
  Scenario: consent, suppression, caps and unknown ids are refused and recorded
    Given an unconsented lead, a withdrawn consent, a suppressed address and exceeded caps
    When sequence.enroll or sequence.run_step is called
    Then consent refusal returns 422 lead_consent_required with no enrollment or send
    And suppression returns 422 recipient_suppressed with zero transport calls and zero send rows
    And caps refuse 429 with sequence_max_steps_exceeded, sequence_enrollment_send_cap,
      sequence_daily_send_cap, sequence_step_frequency_cap or sequence_step_delay_pending
    And each refused step records outcome refused with its outcome code
    And unknown sequences, enrollments and actions are refused 404 or 422 action_unknown

  @verify=SEQ.4
  Scenario: the local acceptance record stays honest and its harness refuses tampering
    Given the local demand-sequence build and the acceptance record
    When the harness runs its scenarios and tampers with migration, action, store, test and doc
    Then every scenario passes on the committed files
    And every tampered fixture is refused
    And every live clause stays live-pending with no live run claimed
```

### INVEST Definition of Ready

| Criterion | Evidence |
|---|---|
| Independent | The demand-sequence family only adds `migrations/0254_demand_sequences.sql`, `crates/store/src/sequence.rs`, `crates/actions/src/sequence.rs`, `crates/actions/tests/sequences.rs`, the harness and this record; it reuses existing lead, email, suppression and invocation seams without changing them. |
| Negotiable | The action names (`sequence.*`), step kinds (`email`/`action`) and cap levels are settled in this design; the dispatch seam and table shape can be revisited at review before a live build. |
| Valuable | M4.2 requires each engagement step to be a recorded action with its outcome and every refusal/suppression recorded; the sequence family closes the roadmap's "newsletter/nurture procedures absent" gap locally. |
| Estimable | The scope is four tables, seven actions, one store module, one test module and one harness; the existing `email.send`, `lead.capture`, `lead_suppression` and `invoke_with_build` seams bound the work. |
| Small | One migration, one store/action pair, one test file, one harness and one acceptance record; no existing table or action is modified. |
| Testable | `scripts/ci/tests/merqi_demand_sequences.sh` checks the migration, source, tests and record offline and self-tests negative fixtures; `crates/actions/tests/sequences.rs` binds the Postgres-backed scenarios (preflight pending). |

### Definition of Done

| Scenario | Command | Result |
|---|---|---|
| SEQ.1 | `bash scripts/ci/tests/merqi_demand_sequences.sh SEQ.1` | pass locally; `crates/actions/tests/sequences.rs` `seq_1_*` runtime/preflight pending |
| SEQ.2 | `bash scripts/ci/tests/merqi_demand_sequences.sh SEQ.2` | pass locally; `crates/actions/tests/sequences.rs` `seq_2_*` runtime/preflight pending |
| SEQ.3 | `bash scripts/ci/tests/merqi_demand_sequences.sh SEQ.3` | pass locally; record live clauses remain live-pending |
| SEQ.4 | `bash scripts/ci/tests/merqi_demand_sequences.sh SEQ.4` | pass locally; negative fixtures refused |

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
- `crates/actions/src/sequence.rs`
- `crates/store/src/sequence.rs`
- `crates/actions/tests/campaign_lead.rs`
- `crates/actions/tests/campaign_join.rs`
- `crates/actions/tests/lead_capture.rs`
- `crates/actions/tests/lead_qualification_handover.rs`
- `crates/actions/tests/email_send.rs`
- `crates/actions/tests/m4.rs`
- `crates/actions/tests/sequences.rs`
- `migrations/0208_campaign_lead_sales.sql`
- `migrations/0212_lead_qualification_handover.sql`
- `migrations/0194_email_suppression.sql`
- `migrations/0195_email_send.sql`
- `migrations/0254_demand_sequences.sql`
- `scripts/ci/tests/merqi_demand_sequences.sh`
- `docs/plans/merqi/M4/acceptance/handover.md`
- `docs/plans/merqi/M4/demand-sequences.md`

## Evidence status

The cited existing actions, migrations, store modules and tests exist in the repository. The
local WP-M4 demand-sequence migration, store module, action module, test module, harness and
local build note are source-complete in this worktree and wired into
`docs/design/data/actions.json` and the compiled registry locally; their compile and runtime
results are the preflight/CI gate's and are not claimed here. A live multi-step engagement
sequence has not been executed for this record.

## Live clauses

| Clause | State |
|---|---|
| A live campaign sequence runs its engagement steps as recorded action invocations with outcomes on a deployed build | live-pending |
| A live refusal (unconsented lead, missing contract, budget gate) or suppression is recorded as a typed outcome and never silently skipped | live-pending |
| Sequence outcomes and suppression records are visible on the deployed campaign/card records | live-pending |
