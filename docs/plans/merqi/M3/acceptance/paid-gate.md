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
- **The sales-specific step and the programme-level budget are not evidenced.** No `sales.*`
  action generates a paid asset today (`crates/actions/src/sales.rs` carries only `sales.advance`
  and `sales.approve`), and the repository does not evidence a per-programme spend-budget field,
  programme usage roll-up or a "crossing needs a person's approval" path — the M3 brief marks
  paid asset generation `acceptance-blocked-by M5A` for this reason. The M3 paid step is
  therefore **designed to call an existing capturing action, not a shipped sales capability**.

## Design and verify plan (prepared)

1. A sales step that generates a paid asset calls an existing registered capturing action
   (`media.generate_image`, `media.generate_svg`, `produce.speech` or the M5A production actions)
   rather than a new transport, so the licence gate, spend-class budget check and usage ledger
   apply unchanged.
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

## Evidence status

The invoke-boundary licence/spend gates, the capturing action declarations, the usage read
surfaces and the budget tests exist in the repository. Their runtime verdict belongs to
preflight/CI and is not claimed here. No live spend, refusal or usage ledger row was produced
for this record, and no sales paid step is claimed built.

## Live clauses

| Clause | State |
|---|---|
| A sales step in a deployed tenant calls a paid generation action whose tenant licence gate allows or refuses before any spend | live-pending |
| The usage and cost of that paid step are recorded against the tenant and read back through the metering surfaces | live-pending |
| A licence-refused or budget-exceeding sales step is refused before the upstream call on a deployed tenant | live-pending |
| The per-programme budget, roll-up and person-approval path required by the M3 brief and M5A design exist and are read back in the live record | live-pending |
