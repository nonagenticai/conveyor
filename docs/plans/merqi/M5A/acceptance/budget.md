---
document: merqi/M5A/acceptance/budget
version: 1
status: draft
project: M5A
category: acceptance
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M5A acceptance — paid generation respects the programme budget (M5A.5)

Status: acceptance verify record authored from existing repository evidence. No live spend,
refusal or approval is claimed; every live clause is marked live-pending.

## Scenario (M5A.5)

From `docs/plans/merqi/M0/briefs/M5A-content-creation.md`:

> **M5A.5 — paid generation respects the programme budget.** Given a campaign programme with a
> spend budget, when a paid generation runs within the budget, then it proceeds and the usage is
> recorded against the programme; when it would cross the budget, then the server refuses before
> the spend or requires a person's approval.

## Design grounded in the repository

- **The decision and enforcement point are named.** `D9`
  (`docs/plans/merqi/M0/decisions/D9-autonomous-content-and-budget.md`) decides autonomous
  content with audit and a per-programme spend budget; crossing it needs a person's approval
  (never a client-side rule). `docs/plans/merqi/M2/architecture-design.md` §5 fixes the
  enforcement point as the existing run budget gate and adds no second meter.
- **The server-side run spend gate exists.** `crates/actions/src/invoke.rs` defines
  `enforce_run_budget`: a spend-class call with no declared budget is refused
  `429 tool_budget_exceeded` before any network call or usage write, and a call that would exceed
  `limits.cost_budget_usd` is refused before dispatch. `crates/actions/src/broker.rs` carries the
  same check for brokered tool calls (`check_spend_budget`). The budget is read from the job
  release's `anatomy.limits.cost_budget_usd`, the binding's `meta.limits` override and a run's
  lower `inputs.limits` (`crates/store/src/inference.rs`, `crates/actions/src/invoke.rs`), and
  `crates/actions/src/produce/run.rs` forwards `cost_budget_usd` into `run.inputs.limits`.
  Paid actions declare `effect: Spend` and `captures_usage: true` (for example
  `produce.speech` and `media.transcribe` in `crates/actions/src/integrations/audio.rs`), so the
  usage/cost ledger row is written.
- **The gate is pinned by repository tests.** `crates/actions/tests/tool_budget.rs` proves the
  run spend budget is read from the declared sources, refusal happens before the upstream hit and
  the `tool_call` ledger carries cost; `crates/actions/tests/tool_spend_budget.rs` pins the
  spend-class refusal beside the per-minute rate gate; `crates/actions/tests/project_start_budget.rs`
  proves the project-start run declares and passes the spend budget gate;
  `crates/actions/tests/image_budgets.rs` pins the shared-host action budgets.
- **The gap is stated honestly.** The repository evidence above covers the existing per-run
  `cost_budget_usd` gate and usage ledger. It does not evidence a campaign-programme-level budget
  field, a programme usage roll-up or the "requires a person's approval" path; those parts of
  the acceptance clause are recorded as live-pending and are not claimed.

## Sources

- `docs/plans/merqi/M0/briefs/M5A-content-creation.md`
- `docs/plans/merqi/M0/decisions/D9-autonomous-content-and-budget.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `crates/actions/src/invoke.rs`
- `crates/actions/src/broker.rs`
- `crates/actions/src/produce/run.rs`
- `crates/actions/src/integrations/audio.rs`
- `crates/store/src/inference.rs`
- `crates/actions/tests/tool_budget.rs`
- `crates/actions/tests/tool_spend_budget.rs`
- `crates/actions/tests/project_start_budget.rs`
- `crates/actions/tests/image_budgets.rs`

## Evidence status

The enforcement code, decision and tests exist in the repository. Their runtime verdict belongs
to preflight/CI and is not claimed here. No live spend, refusal or approval was performed.

## Live clauses

| Clause | State |
|---|---|
| A paid generation within a campaign programme's spend budget proceeds on a deployed tenant and records its usage against that programme | live-pending |
| A generation that would cross the programme budget is refused server-side before spend, or routed to a person's approval, on a deployed tenant | live-pending |
| The programme-level budget field, usage roll-up and approval path are present and read back in the live record | live-pending |
