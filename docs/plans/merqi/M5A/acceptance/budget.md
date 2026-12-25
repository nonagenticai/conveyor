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

Status: acceptance verify record authored from repository evidence, including the local WP-CB
build-out (locally built source, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending). No live spend, refusal or
approval is claimed; every live clause is marked live-pending.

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
- **The campaign-programme budget, roll-up and approval path are locally built source (WP-CB).**
  Migration `migrations/0258_campaign_budget.sql` adds one USD budget per campaign programme
  (`campaign_budget`, tenant-scoped with ENABLE + FORCE RLS and a tenant-composite FK to
  `campaign`) and the append-only crossing link `campaign_budget_approval` to an existing
  `approval` gate row (`gate = 'campaign.budget'`). `crates/store/src/campaign_budget.rs`
  implements budget create/get/list, the read-time usage roll-up over the existing
  `inference_call`, `tool_call` and `usage_event` ledgers (no second meter), the budget
  assessment and the crossing/approval helpers. `crates/actions/src/campaign_budget.rs` adds
  `campaign.budget_set`, `campaign.budget_get`, `campaign.budget_list`, `campaign.usage_get`
  (closed input: `campaign_id` only, no caller-supplied metric) and
  `campaign.budget_approval_request` (opens the existing `approvals.*` gate; a person decides
  through `approvals.decide` and the requester cannot decide; raising the ceiling requires an
  approved exact-target gate). `crates/actions/src/invoke.rs` (`enforce_run_budget`) and
  `crates/actions/src/broker.rs` (`check_spend_budget`) enforce the campaign budget before
  dispatch, beside the existing per-run ceiling, and leave the behaviour unchanged when no
  campaign budget exists. Tests `crates/actions/tests/campaign_budget.rs` and offline harness
  `scripts/ci/tests/merqi_campaign_budget.sh` (scenarios CBUDGET.1–3) pin the shape, gate,
  refusal-before-dispatch, approval and tenant-scoping claims; the design note is
  `docs/plans/merqi/wave-e/campaign-budget.md`.
- **What remains pending.** This is locally built source, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending: the
  Rust tests are source-complete and their compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25; no
  live budget row, live spend, refusal or approval was produced and every live clause below
  stays live-pending. No approval or owner row is written here.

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
- `migrations/0258_campaign_budget.sql`
- `crates/store/src/campaign_budget.rs`
- `crates/actions/src/campaign_budget.rs`
- `crates/actions/tests/campaign_budget.rs`
- `scripts/ci/tests/merqi_campaign_budget.sh`
- `docs/plans/merqi/wave-e/campaign-budget.md`

## Evidence status

The enforcement code, decision, local WP-CB budget/roll-up/approval source and tests exist in the
repository (locally built source, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending). The offline harness
`merqi_campaign_budget.sh` passes locally; the Rust tests' compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25. No live spend, refusal or approval was performed.

## Live clauses

| Clause | State |
|---|---|
| A paid generation within a campaign programme's spend budget proceeds on a deployed tenant and records its usage against that programme | live-pending |
| A generation that would cross the programme budget is refused server-side before spend, or routed to a person's approval, on a deployed tenant | live-pending |
| The programme-level budget field, usage roll-up and approval path are present and read back in the live record | live-pending |
