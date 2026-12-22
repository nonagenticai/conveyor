---
document: merqi/wave-e/u8-gtm-engine
version: 1
status: draft
project: M4, M8
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
wave: E
live_status: live-pending
---

# Wave E.7 — GTM engine (U8, local definition)

## Ruling 26 status

Deferred by ruling 26; the owner lifted ruling 26 on 2026-12-22 for **local Wave E definitions
only**. This is local build-out only: **no live writes**, no live state claimed; status
`live-pending`.

## What exists at HEAD

- Strategy capability (shipped, #2779 / PR #2849): `strategy.set_create`, `strategy.set_get`,
  `strategy.claim_add`, `strategy.claim_use`, `strategy.brand_identity_set` (5 actions;
  `crates/actions/src/strategy.rs`; `migrations/0200_strategy_capability.sql`,
  `migrations/0242_strategy_architecture_join.sql`); plan
  `docs/plans/merqi/M8/strategy-capability.md`; tenant A subject package
  `docs/plans/merqi/M8/tenant-a/README.md`.
- GTM building-block action families at HEAD (`docs/design/data/actions.json`): `research.*`
  (8 actions: `research.web_capture`, `research.media_search`, `research.media_transcript`,
  `research.papers_search`, `research.repo_read`, `research.repo_snapshot`,
  `research.artifact_lookup`, `research.book_query`), `webscraper.scrape_url`,
  `webscraper.scrape_bulk` (2), `analyse.*` (18 actions, including `analyse.site`,
  `analyse.content`, `analyse.app`, `analyse.brand`, `analyse.icp`, `analyse.assess`,
  `analyse.report`, `analyse.fixes_rank`), `produce.*` (22), `decks.render`, `blog.*` (38),
  `site.plan`, `site.publish`, `site.publish_page`, `site.verify`, `site.inventory_list` (5),
  `lead.*` (7), `campaign.create`, `campaign.get`, `campaign.list` (3), `email.send`,
  `conversations.*` (2), `webdesign.redesign`, `webdesign.refine` (2).
- Orchestration primitives at HEAD (`docs/design/data/actions.json`): `procedures.*` (13 actions,
  including `procedures.create`, `procedures.publish`, `procedures.validate`,
  `procedures.list`) and `runs.*` (12 actions, including `runs.create`, `runs.start`, `runs.get`,
  `runs.list`).
- Strict `campaign.create`: requires a reviewed brief, an accountable seat, `strategy_set_id`, a
  published `course_of_action_element_id` and programme/project anchors
  (`crates/actions/src/campaign.rs`; R-07; `migrations/0242_strategy_architecture_join.sql`).
- Wave D local campaign definitions: `docs/plans/merqi/wave-d/campaigns.json` (rows D1/D2/D3/D5/D6,
  local, live-pending on #3164 / #3337 / owner approval); lead qualification and handover
  shipped in #2916 (`lead.capture`, `lead.qualify`, `lead.handover`;
  `crates/actions/src/lead_handover.rs`, `migrations/0212_lead_qualification_handover.sql`).

## What is absent or designed

- Absent at HEAD: no `gtm.*` action namespace (0 names in `docs/design/data/actions.json`); no
  GTM engine action, procedure row or engine test; no `go-to-market`, BMC or operating-model
  category in `seed/output-standard.json` (recorded gap in
  `docs/plans/procedures/line-management-architecture-procedures.md` §4); the Gemba Walk
  Go-To-Market room has no route (honest gate; `docs/plans/merqi/M0/owner-vision-coverage.md`);
  no automated strategy → campaign → measurement loop and no engine cadence.
- Archived Python marketing/sales/growth is reference only and nothing ports (D12 ruling 4 /
  D4 read-only inputs; the owner delivery plan's motion table records "nothing ports; GTM
  rebuilds research/claims").
- Designed locally (not built): the GTM engine (U8, stage 10 of the owner delivery plan) is a
  governed `procedures.*` / `runs.*` loop over existing capability actions — read the approved
  strategy (`strategy.set_get`), research and reconnaissance (`research.*`, `webscraper.*`,
  `analyse.*`), content plan (`produce.*`, `blog.*`), placement (`site.*`, `blog.*`), demand
  generation (`lead.*`, `campaign.*`, `email.send`) and diagnostics (`analyse.*`) — with each
  step an `action_invocation` row; it stops at qualification + handover (ruling 26). Any new
  `gtm.*` action is a future delivery decision and is not claimed here.

## Local definition

- **Owner:** M4 (demand generation/leads/campaigns) with M8 (strategy input).
- **Boundary:** the GTM engine orchestrates existing actions through governed procedures and
  runs; it owns no second action registry, no second procedure store, no external CRM (D4) and
  no sales pipeline (ruling 26); the book product's own GTM is separate (ruling 29).
- **Sequence:** approved strategy set (`strategy.set_get`) → research/analysis (`research.*`,
  `analyse.*`) → content plan (`produce.*`, `blog.*`) → placement (`site.*`, `blog.*`) →
  campaign/lead capture, qualification and handover (`campaign.create`, `lead.capture`,
  `lead.qualify`, `lead.handover`, `email.send`) → diagnostics (`analyse.*`).
- **Order:** tenant A (conveyor) is the first proving ground (ruling 27); client tenants reuse
  the same procedure afterwards; U8 follows the Wave D proof.

## Acceptance criteria

```gherkin
Feature: the GTM engine runs a governed strategy-to-proof loop on existing conveyor actions

  @verify=WVE.7.1
  Scenario: one GTM loop runs as a governed procedure from an approved strategy set to a measured outcome
    Given an approved strategy set and the existing research, analysis, content, placement and lead actions
    When the GTM engine procedure runs
    Then every step is an action invocation recorded as an action_invocation row
    And the loop closes publish to proof with a diagnostics measurement

  @verify=WVE.7.2
  Scenario: every campaign created by the engine requires an approved strategy set and published course of action
    Given a campaign requested by the engine
    When campaign.create is invoked
    Then it fails closed without an approved strategy set or published course_of_action element
    And the realises trace link is written with the campaign

  @verify=WVE.7.3
  Scenario: the engine stops at qualification and handover
    Given a qualified, consented lead produced by the engine
    When the handover runs
    Then one handover record is written for a manual sales process
    And no sales pipeline step is part of the engine (ruling 26)

  @verify=WVE.7.4
  Scenario: tenant A is the first subject and client tenants reuse the procedure
    Given conveyor (tenant A) as the first proving ground
    When the engine procedure is proven
    Then tenant A runs first and client tenants reuse the same procedure afterwards
    And no per-tenant forked procedure exists

  @verify=WVE.7.5
  Scenario: archived Python marketing, sales and growth are not ported
    Given the archived Python marketing, sales and growth repositories as read-only inputs
    When the GTM engine is designed
    Then no runtime dependency on them exists and nothing is ported
    And the engine rebuilds research and claims on conveyor actions
```

Verify: `bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.7`

## Dependencies and blockers

- **M8 strategy capability:** shipped (#2779 / PR #2849); tenant A subject package
  `docs/plans/merqi/M8/tenant-a/README.md` (#3337) is live-pending.
- **Wave D:** local definitions at `docs/plans/merqi/wave-d/campaigns.json` (#3345), live-pending
  on **#3164**, **#3337** and owner approval.
- **M4:** lead capture, qualification, handover and campaigns (#2916); W1, BLOG-PROGRAMME,
  M5A/M5B/M5C and C1 supply the content and measurement actions; `procedures.*` / `runs.*`
  supply orchestration.
- **GTM actions at HEAD:** `strategy.*` (approved strategy set), `research.*` (reconnaissance),
  `analyse.*` (diagnostics), `produce.*`/`site.*`/`blog.*`/`lead.*`/`campaign.*`/`email.send`.
- **Rulings:** ruling 26 (stop at handover), ruling 27 (tenant A first), ruling 29 (book product
  separate, no book GTM here), D12 ruling 4 (no Python port). The owner delivery plan records
  U8 stage 10 depends on U2 (book parity rows); the book is a separate product, so this
  definition consumes only the shared primitives.
- **Live blockers:** **#3164**, **#3337**, the Wave D live run and owner approval.

## Live-pending

Status: `live-pending`. No GTM engine procedure or run has been executed; no strategy-to-proof
loop has run live; no live writes were made and no live state claimed. Blocked by owner
approval, #3164, #3337 and the Wave D live run.

## Non-claims

- No `gtm.*` action, GTM engine, procedure row or engine run exists or is shipped at HEAD.
- No `go-to-market` / BMC / operating-model output-standard category and no GTM room route is
  claimed.
- No sales pipeline (ruling 26), no book plan or book GTM (ruling 29), no Python port and no
  live state is claimed.
