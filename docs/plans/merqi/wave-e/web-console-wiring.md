---
document: merqi/wave-e/web-console-wiring
version: 1
status: local-source-only
live_status: live-pending
---

# Web console wiring for the session-23 strategy, campaign management and discovery actions

## Status

Local source — **local source wired** in the shared worktree and merged in PR #3449
(`b9b96f9849`), deployed 2026-12-25 (the PR's CI compiled the touched Rust screens);
**Playwright execution pending** against a deployed build (the local
Playwright suite was run in session 27: full suite pre-merge 640 passed / 2 failed, both
portfolio specs hardened; merged-bundle targeted board+tools+portfolio 60 passed / 0 failed);
**live-pending** (no deployed rendering, no live reads, no live writes). No approval row, owner
row or live state is claimed by this note.

## Scope wired (apps/web)

- `apps/web/src/screens/strategy.rs` — the three strategy rooms (`/strategy/business-model-canvas`,
  `/strategy/operating-model`, `/strategy/go-to-market`) read the room's strategic category from
  `strategy.artefact_list` (closed list schema: pagination plus `category`) and
  `strategy.artefact_get` on selection, showing title, structure, governed document id, document
  version, row version and body. An ICP profiles panel reads `strategy.icp_list` (optionally
  filtered by `strategy_set_id`), `strategy.icp_get` for personas and segments, and
  `strategy.icp_match` for the deterministic profiling read; a `measured: false` /
  `evidence_state: "unmeasured"` answer is rendered explicitly with its server reason and no
  score is computed or invented. The old dedicated-action honest absence is removed; the
  strategy-set picker reads the tenant's sets with `strategy.set_list` and one set with
  `strategy.set_get` (with an id fallback when `strategy.set_list` is not in the role's manifest),
  so no strategy read is claimed absent at HEAD.
- `apps/web/src/screens/marketing.rs` — the campaign management panel reads
  `campaign.list` for campaign selection, `campaign.lifecycle_get` for lifecycle and schedule,
  `campaign.target_list` and `campaign.member_list`, `campaign.budget_get` and
  `campaign.usage_get`, `campaign.performance_report_list` and `campaign.qc_findings_get`, each
  with loading/empty/error/refusal states and the QC unmeasured state shown honestly. The write
  controls invoke `campaign.pause`, `campaign.resume`, `campaign.close`, `campaign.archive`
  (confirmation prompts on the irreversible close/archive transitions), `campaign.schedule_set`
  and `campaign.budget_set`; a failure shows the server's refusal sentence verbatim.
- `apps/web/src/screens/sales.rs` — the existing sales actions are unchanged; a new ICP profiles
  panel surfaces `strategy.icp_list` / `strategy.icp_get` (personas and segments) with a
  cross-link to the strategy room. No `strategy.artefact_*` read is added to the sales screen.
- Existing route paths are unchanged (no new routes; the walk census is unaffected).

## BDD delivery item

As a delivery operator, I want the strategy rooms, marketing screen and sales screen to read and
act through the served strategy, campaign management, budget/usage and performance actions, so
that the console shows the real governed records and server refusals instead of honest-absence
statements or invented figures.

```gherkin
Feature: Web console wiring for strategy artefacts, ICP profiling and campaign management

  @verify=WEBREAD.1
  Scenario: the strategy screen wires the artefact and ICP reads with four-state reads and no fabricated figures
    Given apps/web/src/screens/strategy.rs and docs/design/data/actions.json
    When the offline harness inspects the strategy screen
    Then the screen names strategy.artefact_list/get and strategy.icp_list/get/icp_match
    And it sends the room category to strategy.artefact_list and only the profile id to strategy.icp_match
    And the four-state and explicit measured:false / unmeasured states are present
    And the old dedicated-action honest absence is gone while the remaining absent read is noted

  @verify=WEBREAD.2
  Scenario: the marketing screen wires campaign management reads and writes with refusal states
    Given apps/web/src/screens/marketing.rs
    When the offline harness inspects the marketing screen
    Then the screen names campaign.lifecycle_get, target/member/budget/usage/performance/QC reads
    And it offers pause, resume, close, archive, schedule_set and budget_set controls with confirmation on close/archive
    And a write refusal renders the server sentence via refusal_text

  @verify=WEBREAD.3
  Scenario: the Playwright specs and honest web note cover the wired reads and state the local run result and deployed execution pending
    Given the three Playwright specs and docs/plans/merqi/wave-e/web-console-wiring.md
    When the offline harness inspects them
    Then each spec keeps its four-state titles, its @verify tag and route visits, and every testid it names exists in its screen
    And the note states local source wired, merged in PR #3449 (`b9b96f9849`) and deployed 2026-12-25, the local Playwright run result, Playwright execution pending against a deployed build and live-pending
    And no approval or owner row is claimed
```

### INVEST Definition of Ready

| Criterion | Evidence |
|---|---|
| Independent | Touches only `apps/web/src/screens/{strategy,sales,marketing}.rs`, the three Playwright specs, the new offline harness and this note; peer-owned paths are read only. |
| Negotiable | The outcomes are fixed by WEBREAD.1–WEBREAD.3; the exact panel layout and wording remain delivery choices. |
| Valuable | Removes the stale honest-absence statements and wires the real governed reads and refusal sentences without inventing metrics or scores. |
| Estimable | Three screen files, three specs, one static harness and one note; schemas read from `crates/actions/src/{strategy,campaign,campaign_budget,campaign_performance}.rs`. |
| Small | One web wiring work package on the lane; no new routes and no generated integration files edited. |
| Testable | `bash scripts/ci/tests/merqi_web_strategy_reads.sh WEBREAD.1|2|3` is static, offline and fail-closed with negative fixtures. |

### Definition of Done (per scenario)

| Scenario | Command | Result |
|---|---|---|
| WEBREAD.1 | `bash scripts/ci/tests/merqi_web_strategy_reads.sh WEBREAD.1` | local static pass (see harness run); merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25 |
| WEBREAD.2 | `bash scripts/ci/tests/merqi_web_strategy_reads.sh WEBREAD.2` | local static pass; merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25 |
| WEBREAD.3 | `bash scripts/ci/tests/merqi_web_strategy_reads.sh WEBREAD.3` | local static pass; local Playwright suite run in session 27 (full suite pre-merge 640 passed / 2 failed, both portfolio specs hardened; merged-bundle targeted board+tools+portfolio 60 passed / 0 failed); **Playwright execution pending** against a deployed build; **live-pending** |

## Pending (not yet validated)

| Item | State |
|---|---|
| Web bundle build / preflight compile verdict for the touched Rust screens | merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25 |
| Playwright execution of `strategy-rooms.spec.ts`, `marketing.spec.ts`, `sales.spec.ts` against a deployed build | local run complete in session 27 (full suite pre-merge 640 passed / 2 failed, both portfolio specs hardened; merged-bundle targeted board+tools+portfolio 60 passed / 0 failed); deployed-build execution pending |
| Deployed console reads and writes against a live tenant | live-pending |
