---
document: merqi/M3/acceptance/paid-gate
version: 1
status: draft
project: M3
category: acceptance
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M3 acceptance — paid generation is gated and metered (M3.3)

Status: **draft — prepared acceptance verify record** authored from existing repository evidence.
This document is the local verify target for M3.3 (`acceptance/programme/M3.toml`). Its presence
satisfies the M3.3 presence check only; it does not prove a paid generation ran, was refused, or
was metered live. No live spend, refusal or usage row is claimed; every live clause is
live-pending. No approval or owner row is written here (separation of duties).

## Scenario (M3.3)

From `docs/plans/merqi/M0/briefs/M3-sales-capability.md`:

> **M3.3 — paid generation is gated and metered.** Given a step that generates a paid asset,
> when the step runs, then the licence gate allows or refuses before the spend, and the usage is
> recorded against the tenant.

## What exists in the repository

- **The licence gate and spend budget are enforced at the invoke boundary.** `crates/actions/src/invoke.rs`
  defines `licence_refused` and the run spend gate `enforce_run_budget` / `ensure_binding_budget`:
  a `captures_usage` action adds a gate before dispatch, a spend-class call with no declared
  budget is refused before any network call or usage write, and a call that would exceed the
  budget is refused before dispatch. The capability census records the same: every
  `captures_usage` action adds the run budget gate before dispatch, and a capturing action is
  refused without a declared budget (`docs/plans/merqi/M1/capability-inventory.md` §4).
- **The paid actions are declared.** `crates/actions/src/integrations/audio.rs` declares
  `produce.speech` and `media.transcribe` (`effect: Spend`, `captures_usage: true`) with the
  tenant's sealed `licence.token` credential (`LICENCE_TOKEN_SECRET`) and maps a host licence
  refusal to a typed conveyor refusal. `crates/actions/src/integrations/imagegen.rs` declares
  `media.generate_image` (`effect: Spend`, `captures_usage: true`, stored PNG artefact), and
  `crates/actions/src/media.rs` carries `media.generate_svg` metering and the directly served
  media capabilities. `crates/actions/src/produce/script.rs` registers `produce.script`.
- **Usage is recorded against the tenant and read back.** `crates/actions/src/inference/usage.rs`
  registers `inference_usage.report`; the metering read surfaces `billing.rollup`,
  `billing.summary` and `metrics.usage` are cited in `docs/plans/merqi/M1/capability-inventory.md`
  §4 and the M2 architecture design (`docs/plans/merqi/M2/architecture-design.md` §5);
  `docs/plans/merqi/M1/benefit-baselines.md` §3 cites only `inference_usage.report` and
  `billing.rollup`. The M2 architecture design
  (`docs/plans/merqi/M2/architecture-design.md` §5) fixes the licence gates on the paid actions
  and adds no second meter.
- **The gate is pinned by repository tests.** `crates/actions/tests/tool_budget.rs` proves the
  run spend budget is read from the declared sources, refusal happens before the upstream hit and
  the ledger carries cost; `crates/actions/tests/tool_spend_budget.rs`,
  `crates/actions/tests/project_start_budget.rs` and `crates/actions/tests/image_budgets.rs` pin
  the spend/rate and shared-host budgets; `crates/actions/tests/tool_ledger.rs` and
  `crates/actions/tests/speech_transcribe.rs` cover the usage/ledger path and the audio/transcript
  licence-gated calls. `docs/plans/merqi/M5A/acceptance/budget.md` records the same enforcement
  point and its own gap honestly.
- **The sales-specific paid step is locally built; the programme-level budget is not evidenced.**
  The local WP-E1 build-out adds `opportunity.paid_step` (migration `0247_sales_pipeline.sql`,
  `crates/actions/src/sales_pipeline.rs`): it gates a paid M3 stage on the tenant's licence row
  (`licence_get`) before any write, records the metered unit once in the tenant's `usage_event`
  ledger under the widened `sales_paid_step` kind, and refuses with `sales_licence_refused` /
  `403 licence_required` before any spend; `crates/actions/tests/sales_pipeline.rs` (WVE.2.3)
  covers the licence gate and the metered row. The earlier statement that no sales paid step was
  built is corrected: the step is locally built source, wired into
  `docs/design/data/actions.json` (1419 actions / 221 families) and the compiled registry by the
  integration pass, verified in PR #3449 CI (`b9b96f9849`), deployed 2026-12-25 and not live.
  WP-CB closes that stated gap in local source: migration `migrations/0258_campaign_budget.sql`
  adds the campaign-programme USD budget (`campaign_budget`) and the append-only crossing link
  (`campaign_budget_approval`) to the existing `approval` gate row; `crates/store/src/campaign_budget.rs`
  and `crates/actions/src/campaign_budget.rs` add `campaign.budget_set`, `campaign.budget_get`,
  `campaign.budget_list`, `campaign.usage_get` (closed input, read-time roll-up from the existing
  `inference_call`, `tool_call` and `usage_event` ledgers — no second meter) and
  `campaign.budget_approval_request` (opens the existing `approvals.*` gate; a person decides
  through `approvals.decide`, the requester cannot decide); the invoke/broker run budget gate
  (`enforce_run_budget` and `check_spend_budget`) enforces the campaign budget before dispatch,
  and a campaign with no budget keeps the existing behaviour. Tests
  `crates/actions/tests/campaign_budget.rs` and offline harness
  `scripts/ci/tests/merqi_campaign_budget.sh` (CBUDGET.1–3) pin the claims; the design note is
  `docs/plans/merqi/wave-e/campaign-budget.md`. This is **locally built source, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending**: no live budget, spend, refusal or approval is claimed. The M3 paid
  step remains **designed to call an existing capturing action, not a live shipped sales
  capability**.
- **Deck collateral is gated by the local D3 approval policy.** `produce.deck` and
  `decks.render` (`crates/actions/src/deck.rs`) declare `approval_target`
  (`target_produce_deck` / `target_decks_render`); `approval_policies.get` returns the tenant
  policy or the strict human-only default and `approval_policies.set` records it. The handler
  requires an approved approval for the computed `deck/<format>/<sha256>` target or an in-force
  earned waiver, otherwise it refuses `403 approval_required`. This gate is locally built
  source at HEAD; merged in PR #3449 (`b9b96f9849`) and deployed 2026-12-25; live-pending.

## Design and verify plan (prepared)

1. A sales step that generates a paid asset calls an existing registered capturing action
   (`media.generate_image`, `media.generate_svg`, `produce.speech` or the M5A production actions)
   rather than a new transport, so the licence gate, spend-class budget check and usage ledger
   apply unchanged. The local `opportunity.paid_step` is the built sales-side gate and meter for
   that step (`licence_get` before the `usage_event` write, kind `sales_paid_step`).
2. The tenant's sealed `licence.token` or BYO service endpoint resolves the destination; an
   unconfigured or refused destination returns the typed refusal before any spend.
3. Verify with repository tests that the refusal precedes the upstream call, the usage/cost row
   is written against the tenant, and no action bypasses the gate; then record the live proof
   only after a deployed tenant run.

## Sources

- `docs/plans/merqi/M0/briefs/M3-sales-capability.md`
- `docs/plans/merqi/M1/capability-inventory.md`
- `docs/plans/merqi/M1/benefit-baselines.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `docs/plans/merqi/M3/acceptance/proposal-contract.md`
- `docs/plans/merqi/M5A/acceptance/budget.md`
- `crates/actions/src/invoke.rs`
- `crates/actions/src/integrations/audio.rs`
- `crates/actions/src/integrations/imagegen.rs`
- `crates/actions/src/media.rs`
- `crates/actions/src/produce/script.rs`
- `crates/actions/src/inference/usage.rs`
- `crates/actions/src/sales.rs`
- `crates/actions/tests/tool_budget.rs`
- `crates/actions/tests/tool_spend_budget.rs`
- `crates/actions/tests/project_start_budget.rs`
- `crates/actions/tests/image_budgets.rs`
- `crates/actions/tests/tool_ledger.rs`
- `crates/actions/tests/speech_transcribe.rs`
- `migrations/0247_sales_pipeline.sql`
- `crates/actions/src/sales_pipeline.rs`
- `crates/actions/src/deck.rs`
- `crates/actions/tests/sales_pipeline.rs`
- `docs/plans/merqi/wave-e/sales-pipeline.md`
- `migrations/0258_campaign_budget.sql`
- `crates/store/src/campaign_budget.rs`
- `crates/actions/src/campaign_budget.rs`
- `crates/actions/tests/campaign_budget.rs`
- `scripts/ci/tests/merqi_campaign_budget.sh`
- `docs/plans/merqi/wave-e/campaign-budget.md`

## Evidence status

The invoke-boundary licence/spend gates, the capturing action declarations, the usage read
surfaces and the budget tests exist in the repository. The sales paid step (`opportunity.paid_step`,
migration 0247) is locally built source (WP-E1), registered in `docs/design/data/actions.json`:
it checks the tenant licence before writing and
meters the unit as `sales_paid_step`. WP-CB adds the local campaign-programme budget, read-time
usage roll-up and crossing approval path (migration 0258, `campaign.budget_*`/`campaign.usage_get`,
invoke/broker gate, tests and offline harness), which is locally built source, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25,
live-pending. All runtime verdicts are from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25. No live
spend, refusal, budget or usage ledger row was produced for this record, and neither the paid
step nor the budget path is claimed shipped or live.

## Live clauses

| Clause | State |
|---|---|
| A sales step in a deployed tenant calls a paid generation action whose tenant licence gate allows or refuses before any spend | live-pending |
| The usage and cost of that paid step are recorded against the tenant and read back through the metering surfaces | live-pending |
| A licence-refused or budget-exceeding sales step is refused before the upstream call on a deployed tenant | live-pending |
| The per-programme budget, roll-up and person-approval path required by the M3 brief and M5A design exist and are read back in the live record | live-pending |
