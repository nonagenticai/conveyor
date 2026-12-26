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
  `migrations/0281_strategy_architecture_join.sql`); plan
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
  `lead.*` (7), `campaign.create`, `campaign.get`, `campaign.list`, `campaign.diagnose`,
  `campaign.diagnostics_get`, `campaign.diagnostics_list` (6), `email.send`,
  `conversations.*` (2), `webdesign.redesign`, `webdesign.refine` (2).
- Orchestration primitives at HEAD (`docs/design/data/actions.json`): `procedures.*` (13 actions,
  including `procedures.create`, `procedures.publish`, `procedures.validate`,
  `procedures.list`) and `runs.*` (12 actions, including `runs.create`, `runs.start`, `runs.get`,
  `runs.list`).
- Strict `campaign.create`: requires a reviewed brief, an accountable seat, `strategy_set_id`, a
  published `course_of_action_element_id` and programme/project anchors
  (`crates/actions/src/campaign.rs`; R-07; `migrations/0281_strategy_architecture_join.sql`).
- Wave D local campaign definitions: `docs/plans/merqi/wave-d/campaigns.json` (rows D1/D2/D3/D5/D6,
  local, live-pending on #3164 / #3337 / owner approval); lead qualification and handover
  shipped in #2916 (`lead.capture`, `lead.qualify`, `lead.handover`;
  `crates/actions/src/lead_handover.rs`, `migrations/0212_lead_qualification_handover.sql`).
- Local GTM engine build-out (actions registered locally at HEAD; live-pending; merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25): migration `migrations/0249_gtm_engine.sql`, store `crates/store/src/gtm.rs`, action
  module `crates/actions/src/gtm.rs`, tests `crates/actions/tests/gtm.rs`, harness
  `scripts/ci/tests/merqi_wave_e_gtm.sh`, and the 14 `gtm.*` actions (`gtm.plan_create`,
  `gtm.plan_get`, `gtm.plan_list`, `gtm.cadence_set`, `gtm.cadence_get`, `gtm.cadence_list`,
  `gtm.run_start`, `gtm.run_get`, `gtm.run_list`, `gtm.run_step`, `gtm.run_complete`,
  `gtm.run_fail`, `gtm.campaign_create`, `gtm.measurement_record`) in
  `docs/design/data/actions.json`; wiring in `crates/actions/src/lib.rs`,
  `crates/store/src/lib.rs`, `crates/store/src/migrate.rs` and `crates/actions/tests/all.rs`.
  The local G1 read build-out adds the tenant-scoped read actions `gtm.run_step_get`,
  `gtm.run_step_list`, `gtm.measurement_get` and `gtm.measurement_list` over the same
  `gtm_run_step` / `gtm_measurement` tables (store getters and paged list queries in
  `crates/store/src/gtm.rs`, exercised in `crates/actions/tests/gtm.rs`). The engine is local
  source only: no live run is claimed.

## What is absent or designed

Still absent or designed after the local build-out below:

- `go-to-market`, BMC and operating-model categories were absent from `seed/output-standard.json`
  until 2026-12-22 (recorded gap in
  `docs/plans/procedures/line-management-architecture-procedures.md` §4, now closed; the seven
  strategic templates were added, `due: false`); the local web
  console route `/strategy/go-to-market` was built by WP-M8/C3 (`apps/web/src/screens/strategy.rs`,
  `apps/web/e2e/strategy-rooms.spec.ts`); the Gemba Walk census was re-frozen at 87 routes /
  1273 actions (`d3a44baca4`) and registers the go-to-market governance room (level 8;
  `apps/walk/src/destinations/strategy-rooms.js` + feature scenario + game catalogs); no live
  automated strategy → campaign → measurement loop, live
  procedure row or live engine cadence. The 14 `gtm.*` actions, migration, store, action module,
  tests and harness landed locally (see `## Local implementation` below) and are registered in
  `docs/design/data/actions.json`; they are merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, and remain live-pending.
- Archived Python marketing/sales/growth is reference only and nothing ports (D12 ruling 4 /
  D4 read-only inputs; the owner delivery plan's motion table records "nothing ports; GTM
  rebuilds research/claims").
- Designed locally (not built at shipped HEAD): the GTM engine (U8, stage 10 of the owner
  delivery plan) is a governed `procedures.*` / `runs.*` loop over existing capability actions —
  read the approved strategy (`strategy.set_get`), research and reconnaissance (`research.*`,
  `webscraper.*`, `analyse.*`), content plan (`produce.*`, `blog.*`), placement (`site.*`,
  `blog.*`), demand generation (`lead.*`, `campaign.*`, `email.send`) and diagnostics
  (`analyse.*`, `campaign.diagnose`) — with each step an `action_invocation` row; it stops at
  qualification + handover
  (ruling 26).

**Shipped in PR #3449 (`b9b96f9849`), deployed 2026-12-25:** migration
`migrations/0249_gtm_engine.sql` creates the tenant-scoped, FORCE-RLS tables `gtm_plan`,
`gtm_cadence`, `gtm_run`, `gtm_run_step` and `gtm_measurement`; store
`crates/store/src/gtm.rs` holds the tenant-bound queries; action module
`crates/actions/src/gtm.rs` implements `gtm.plan_create`, `gtm.plan_get`, `gtm.plan_list`,
`gtm.cadence_set`, `gtm.cadence_get`, `gtm.cadence_list`, `gtm.run_start`, `gtm.run_get`,
`gtm.run_list`, `gtm.run_step`, `gtm.run_complete`, `gtm.run_fail`, `gtm.campaign_create` and
`gtm.measurement_record`; source-complete integration tests are in
`crates/actions/tests/gtm.rs` and the offline harness is
`scripts/ci/tests/merqi_wave_e_gtm.sh`. The engine pins the one canonical published procedure key
`gtm.loop` (tenant A runs first; client tenants reuse the same key and template seeded in
`seed/content-produce-procedures.json` — each tenant materialises its own RLS-scoped `procedure`
row and matching process row from that template, no per-tenant fork), records steps
only from real successful `action_invocation` rows whose action the stage accepts, requires an
approved strategy set (its governed document active and published, and every claim and the brand
identity satisfying the canonical approval holds: approved version, canonical gate target and
deciding approval, and a still-published claim source document) and published `course_of_action`
element for every campaign with the `realises` trace link, records an `analyse.*` invocation as
the diagnostics measurement closing publish → proof (one measurement per invocation per tenant),
stops at qualification and handover with no sales stage (ruling 26), and never writes an
approval row or decides a gate (no self-approval). Wiring landed in `d89a876a4b`: `pub mod gtm;`
in `crates/actions/src/lib.rs` and `crates/store/src/lib.rs`, the `crates/store/src/migrate.rs`
ledger entry `(249, "gtm engine".to_owned())` for `0249_gtm_engine.sql`, the
`crates/actions/tests/all.rs` module line `#[path = "gtm.rs"] mod gtm;`, and the registry
mirrors (`docs/design/data/actions.json`, `crates/actions/tests/registry.rs`,
`crates/actions/tests/parity_http_mcp.rs`, `crates/api/src/lib.rs`). Preflight/compile
verification remains pending; no live run is claimed.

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
- **Canonical procedure and stages (local build-out):** one canonical procedure key `gtm.loop`
  and one canonical procedure template seeded in `seed/content-produce-procedures.json`
  (`procedures` row `gtm.loop`, seven steps, one per stage: `strategy.set_get`,
  `research.web_capture`, `produce.brief`, `site.plan`, `lead.capture`, `lead.handover`,
  `analyse.site`; tenant A first; every client tenant materialises its own tenant-scoped
  `procedure` row under RLS from the same key and template; no per-tenant forked procedure) with
  stages
  `strategy → research → content_plan → placement → demand → handover → diagnostics`; the stage
  vocabulary has no sales stage.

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

  @verify=WVE.7.6
  Scenario: the engine fails closed on unanchored or unapproved anchors and never self-approves
    Given an unanchored strategy set, a project outside the programme, or an unapproved strategy set
    When a GTM plan or loop start is requested
    Then it is refused before any row is written
    And the engine writes no approval row or approval decision

  @verify=WVE.7.7
  Scenario: the engine cadence and loop steps are governed by real invocations
    Given a GTM plan and a published gtm.loop procedure
    When a cadence is set and a loop step is recorded
    Then an invalid cron is refused and the next occurrence comes from the existing cron parser
    And a step is refused unless it names a real, successful, stage-accepted action invocation

  @verify=WVE.7.8
  Scenario: a measurement records a real diagnostics invocation's provenance
    Given a successful analyse.site invocation and an engine campaign matching the loop anchors
    When the measurement is recorded
    Then its action and input hash are copied from the action_invocation row
    And a non-diagnostics invocation or a duplicate measurement is refused
```

Verify: `bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.7`
Verify: `bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7`

## Dependencies and blockers

- **M8 strategy capability:** shipped (#2779 / PR #2849); tenant A subject package
  `docs/plans/merqi/M8/tenant-a/README.md` (#3337) is live-pending.
- **Wave D:** local definitions at `docs/plans/merqi/wave-d/campaigns.json` (#3345), live-pending
  on **#3164**, **#3337** and owner approval.
- **M4:** lead capture, qualification, handover and campaigns (#2916); W1, BLOG-PROGRAMME,
  M5A/M5B/M5C and C1 supply the content and measurement actions; `procedures.*` / `runs.*`
  supply orchestration.
- **GTM actions at HEAD:** `strategy.*` (approved strategy set), `research.*` (reconnaissance),
  `analyse.*` (diagnostics), `produce.*`/`site.*`/`blog.*`/`lead.*`/`campaign.*`/`email.send`;
  the local engine family `gtm.*` (14 actions: `gtm.plan_create`, `gtm.plan_get`, `gtm.plan_list`,
  `gtm.cadence_set`, `gtm.cadence_get`, `gtm.cadence_list`, `gtm.run_start`, `gtm.run_get`,
  `gtm.run_list`, `gtm.run_step`, `gtm.run_complete`, `gtm.run_fail`, `gtm.campaign_create`,
  `gtm.measurement_record`) is registered locally in `docs/design/data/actions.json` and remains
  live-pending; compile/runtime verdict from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25.
- **Rulings:** ruling 26 (stop at handover), ruling 27 (tenant A first), ruling 29 (book product
  separate, no book GTM here), D12 ruling 4 (no Python port). The owner delivery plan records
  U8 stage 10 depends on U2 (book parity rows); the book is a separate product, so this
  definition consumes only the shared primitives.
- **Live blockers:** **#3164**, **#3337**, the Wave D live run and owner approval.

- **Local build-out wiring (landed in `d89a876a4b`):** `pub mod gtm;` in
  `crates/actions/src/lib.rs` and `crates/store/src/lib.rs`; the `crates/store/src/migrate.rs`
  ledger entry `(249, "gtm engine".to_owned())` for `0249_gtm_engine.sql`; the
  `crates/actions/tests/all.rs` module line `#[path = "gtm.rs"] mod gtm;`; and the registry
  mirrors (`docs/design/data/actions.json`, `crates/actions/tests/registry.rs`,
  `crates/actions/tests/parity_http_mcp.rs`, `crates/api/src/lib.rs`). Preflight/compile
  verification remains pending.
- **Seed output-standard gap (closed 2026-12-22):** `seed/output-standard.json` carries the
  `go-to-market`, BMC and operating-model categories since 2026-12-22 (grounded templates,
  `due: false`, no live rows); this build-out edited only its own `gtm.loop` procedure template
  row in `seed/content-produce-procedures.json` (see Pending owner/peer coordination below).

## Live-pending

Status: `live-pending`. No GTM engine procedure or run has been executed; no strategy-to-proof
loop has run live; no live writes were made and no live state claimed. Blocked by owner
approval, #3164, #3337 and the Wave D live run.

The local implementation is source-only: migration 0249, the store/action modules, the
source-complete Rust tests and the offline harness landed locally with live clauses
`live-pending`; merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25. No live GTM loop, cadence or measurement ran and no
database row was written.

## Non-claims

- No live `gtm.*` action, GTM engine procedure row or engine run is shipped or claimed; the 14
  local `gtm.*` actions exist in `docs/design/data/actions.json`, `crates/actions/src/gtm.rs` and
  `crates/actions/tests/gtm.rs` at HEAD, merged in PR #3449 (`b9b96f9849`) and deployed 2026-12-25; every live clause is live-pending.
- No live `go-to-market` / BMC / operating-model output-standard document is claimed (the
  categories were added 2026-12-22 as templates only, `due: false`), and no deployed/live Gemba
  Walk room rendering is claimed (the local `/strategy/go-to-market` web route and the re-frozen
  walk census/destination at 87 routes / 1273 actions, `d3a44baca4`, are merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25;
  deployed rendering remains live-pending; the source merged in PR #3449 (`b9b96f9849`) and deployed 2026-12-25).
- No sales pipeline (ruling 26), no book plan or book GTM (ruling 29), no Python port and no
  live state is claimed.
- The local build-out is compiled and runtime-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25; no live
  `gtm.*` invocation, procedure row, cadence or measurement exists.
- `seed/output-standard.json` was not edited by this build-out; the
  `go-to-market`/BMC/operating-model categories landed separately on 2026-12-22 as templates only,
  and no live output is claimed. The only seed edit is the canonical `gtm.loop` procedure
  template row in `seed/content-produce-procedures.json`; no live procedure or process row is
  claimed from it.

## Local implementation (landed locally; merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25)

| Surface | Local artefact |
|---|---|
| Migration | `migrations/0249_gtm_engine.sql` — `gtm_plan`, `gtm_cadence`, `gtm_run`, `gtm_run_step`, `gtm_measurement`; ENABLE + FORCE RLS and `tenant_isolation` on every table; tenant-composite plan anchors and `gtm_run` cadence/run FKs; canonical `procedure_key = 'gtm.loop'`; one measurement per `(tenant_id, action_invocation_id)`; no sales stage; expand-only / forward-only |
| Seed template | `seed/content-produce-procedures.json` — `procedures` row `gtm.loop`, seven computed steps in canonical stage order (`strategy`, `research`, `content_plan`, `placement`, `demand`, `handover`, `diagnostics`), installed per tenant as a published SOP and matching published process by the look-up-first content-procedure seed |
| Store | `crates/store/src/gtm.rs` — tenant-bound plan, cadence, run, step, invocation-proof and measurement queries; `strategy_set_approval_tx` mirrors the canonical strategy approval holds |
| Actions | `crates/actions/src/gtm.rs` — `gtm.plan_create`, `gtm.plan_get`, `gtm.plan_list`, `gtm.cadence_set`, `gtm.cadence_get`, `gtm.cadence_list`, `gtm.run_start`, `gtm.run_get`, `gtm.run_list`, `gtm.run_step`, `gtm.run_complete`, `gtm.run_fail`, `gtm.campaign_create`, `gtm.measurement_record`, plus the tenant-scoped read actions `gtm.run_step_get`, `gtm.run_step_list`, `gtm.measurement_get`, `gtm.measurement_list`; `gtm.plan_create` and `gtm.run_start` refuse an unapproved set before any write |
| Tests | `crates/actions/tests/gtm.rs` — source-complete WVE.7.1–WVE.7.8 tests including approval-holds drift and cross-run duplicate measurement (runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25) |
| Harness | `scripts/ci/tests/merqi_wave_e_gtm.sh` — offline static checks + negative fixtures, `ok: WVE.7.<n>` |
| Wiring (landed `d89a876a4b`) | `pub mod gtm;` in actions and store `lib.rs`; `migrate.rs` ledger `(249, "gtm engine")`; `tests/all.rs` `#[path = "gtm.rs"] mod gtm;`; registry mirrors (`actions.json`, `registry.rs`, `parity_http_mcp.rs`, `crates/api/src/lib.rs`) |

Behaviour guaranteed in source:

- the one canonical published procedure key and template is `gtm.loop`, seeded in
  `seed/content-produce-procedures.json`; each tenant materialises its own RLS-scoped `procedure`
  row (and matching process row) from the same key and template (no per-tenant fork);
  `gtm.plan_create` and `gtm.run_start` refuse without an approved strategy set (published
  governed document, and claims and brand identity satisfying the canonical approval holds:
  matching `approved_version`, canonical gate target and deciding approval, and a still-active
  published claim source document) before any row is written, and `gtm.run_start` also refuses
  without the tenant's published `gtm.loop` procedure and creates one governed `run` row;
- `gtm.run_step` accepts only a real, successful `action_invocation` row whose action the stage
  accepts, in non-decreasing stage order; the stage vocabulary ends at handover (ruling 26);
- `gtm.campaign_create` fails closed without an approved strategy set, published
  `course_of_action` element, anchor agreement or published campaign contract, and writes the
  campaign → model_element `realises` trace link with its lead;
- `gtm.measurement_record` requires a successful `analyse.*` action invocation and copies the
  action name and input hash from the invocation row; one measurement per invocation per tenant
  (`uq_gtm_measurement_invocation (tenant_id, action_invocation_id)`), so the same invocation on a
  later run is refused as a duplicate;
- `gtm.run_complete` requires a recorded step in every required stage and a diagnostics
  measurement naming the campaign, then succeeds the governed `run` row;
- the engine writes no approval row or approval decision (no self-approval).

## Pending owner/peer coordination

- **Output-standard categories (closed 2026-12-22):** `seed/output-standard.json` now carries
  `go-to-market`, BMC (business model canvas) and operating-model categories
  (`business-model-canvas`, `target-operating-model`, `go-to-market`) added on 2026-12-22 as
  grounded templates (`due: false`, no live rows); this file was not edited by that change, and
  no pending owner/peer coordination remains for the categories. WP-M8/C3
  landed the local `/strategy/go-to-market` web route (`apps/web/src/screens/strategy.rs`); the
  Gemba Walk census was re-frozen at 87 routes / 1273 actions (`d3a44baca4`) with the
  go-to-market governance room registered (`apps/walk/src/destinations/strategy-rooms.js`);
  deployed walk rendering remains live-pending (source merged in PR #3449 (`b9b96f9849`) and deployed 2026-12-25; the owner-vision-coverage gate
  is now the deployed rendering/verification, not the route's existence).
- **Registry/migration mirrors (landed `d89a876a4b`):** the `pub mod gtm;` lines, the migration
  ledger entry, the merged-test module line and the served-spec/action registry mirrors landed in
  `d89a876a4b`; preflight/CI compile verification passed in PR #3449 (`b9b96f9849`), deployed 2026-12-25.
- **Seed template (closed):** the canonical `gtm.loop` procedure template now lives in
  `seed/content-produce-procedures.json` (`procedures` row `gtm.loop`, seven steps in canonical
  stage order); the look-up-first content-procedure seed installs it as a published SOP and
  matching published process per tenant with no new migration. The tests assert the template's
  stages/actions and that a fresh tenant publishes it.

## Delivery item (BDD)

**Story:** As a programme owner of conveyor's own go-to-market (tenant A), I want one governed
GTM engine loop that runs from an approved strategy set to a recorded diagnostics measurement and
stops at qualification and handover, so that strategy, campaign, lead and measurement steps are
all real, auditable conveyors actions rather than a forked process, with no sales pipeline and no
Python port.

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

  @verify=WVE.7.6
  Scenario: the engine fails closed on unanchored or unapproved anchors and never self-approves
    Given an unanchored strategy set, a project outside the programme, or an unapproved strategy set
    When a GTM plan or loop start is requested
    Then it is refused before any row is written
    And the engine writes no approval row or approval decision

  @verify=WVE.7.7
  Scenario: the engine cadence and loop steps are governed by real invocations
    Given a GTM plan and a published gtm.loop procedure
    When a cadence is set and a loop step is recorded
    Then an invalid cron is refused and the next occurrence comes from the existing cron parser
    And a step is refused unless it names a real, successful, stage-accepted action invocation

  @verify=WVE.7.8
  Scenario: a measurement records a real diagnostics invocation's provenance
    Given a successful analyse.site invocation and an engine campaign matching the loop anchors
    When the measurement is recorded
    Then its action and input hash are copied from the action_invocation row
    And a non-diagnostics invocation or a duplicate measurement is refused
```

### INVEST Definition of Ready

| Criterion | Evidence |
|---|---|
| Independent | Lands as its own migration 0249, store/action modules, tests and harness; the `pub mod gtm;` wiring and mirrors are landed (session 21 integration; local build only, live clauses live-pending) |
| Negotiable | Outcome fixed by WVE.7.1–WVE.7.8; implementation settled as a governed loop over existing strategy/research/analyse/produce/site/blog/lead/campaign actions with no second registry, procedure store or CRM |
| Valuable | One governed strategy → campaign → measurement loop for conveyor's own GTM (tenant A), reusable by client tenants, with ruling 26 boundary and no Python port |
| Estimable | Baseline is the shipped strategy/campaign/lead/procedure/run primitives; files, tables, actions and local acceptance commands are named above |
| Small | One work package (WP-E3), local source build-out only; no live writes, no GitHub writes; one seed row (the `gtm.loop` procedure template in `seed/content-produce-procedures.json`) |
| Testable | Each scenario carries `@verify=WVE.7.<n>`; source-complete tests in `crates/actions/tests/gtm.rs`; offline harness `scripts/ci/tests/merqi_wave_e_gtm.sh` |

### Definition of Done (per scenario)

| Scenario | Local evidence | Verify command | Result at completion |
|---|---|---|---|
| WVE.7.1 | Loop start/step/complete + measurement actions and gtm_run/gtm_run_step/gtm_measurement tables; source test `gtm_loop_closes_strategy_to_measurement` | `bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7.1` | exit 0 (local static harness); Rust runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25 |
| WVE.7.2 | Approved strategy set + published COA gate + `realises` trace link in `gtm.campaign_create`; source test `gtm_campaign_requires_approved_strategy_and_published_coa` | `bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7.2` | exit 0 (local static harness); Rust runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25 |
| WVE.7.3 | Handover stage accepts only `lead.handover`; no sales stage/action in migration or actions; source test `gtm_handover_stops_at_manual_sales` | `bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7.3` | exit 0 (local static harness); Rust runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25 |
| WVE.7.4 | One canonical `GTM_LOOP_PROCEDURE_KEY = "gtm.loop"` + DB CHECK; seeded `gtm.loop` template in `seed/content-produce-procedures.json`; source tests `tenant_a_first_and_client_tenant_reuses_procedure`, `gtm_loop_procedure_template_is_seeded_in_the_content_seed`, `seeded_gtm_loop_template_publishes_for_a_tenant` | `bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7.4` | exit 0 (local static harness); Rust runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25 |
| WVE.7.5 | No python/legacy reference; research/claim actions in the stage map; source test `gtm_engine_has_no_python_marketing_port_dependency` | `bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7.5` | exit 0 (local static harness); Rust runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25 |
| WVE.7.6 | Unanchored/unanchored-mismatch/unapproved refusals; no approval writes; source test `gtm_fails_closed_and_never_self_approves` | `bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7.6` | exit 0 (local static harness); Rust runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25 |
| WVE.7.7 | `Cron::parse`/`next_after` cadence; invocation-backed step checks + stage order; source test `gtm_cadence_and_step_are_governed` | `bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7.7` | exit 0 (local static harness); Rust runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25 |
| WVE.7.8 | `analyse.*` invocation provenance (action + input hash); duplicate refusal; source test `gtm_measurement_requires_analyse_invocation_provenance` | `bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7.8` | exit 0 (local static harness); Rust runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25 |
