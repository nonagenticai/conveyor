---
document: merqi/wave-e/client-tenant-campaigns
version: 1
status: draft
project: M4, M8
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
wave: E
live_status: live-pending
---

# Wave E.4 — Client-tenant (B/C) campaigns (local definition)

## Ruling 26 status

Deferred by ruling 26; the owner lifted ruling 26 on 2026-12-22 for **local Wave E definitions
only**. This is local build-out only: **no live writes**, no live state claimed; status
`live-pending`.

## What exists at HEAD

- Tenant-isolated action families: `campaign.create`, `campaign.get`, `campaign.list` (3 actions;
  `crates/actions/src/campaign.rs`), 7 `lead.*` actions, 2 `conversations.*` actions, 5
  `strategy.*` actions (`crates/actions/src/strategy.rs`), `email.send` (1) and 5 `site.*`
  actions (`docs/design/data/actions.json`).
- Tenant row-level security: `campaign`, `lead`, `sales_transition` with ENABLE + FORCE
  `tenant_isolation` (`migrations/0208_campaign_lead_sales.sql`); `lead_qualification`,
  `lead_handover` (`migrations/0212_lead_qualification_handover.sql`); `strategy_set` and
  related tables (`migrations/0200_strategy_capability.sql`,
  `migrations/0281_strategy_architecture_join.sql`); `conversation` / `conversation_turn`
  (`migrations/0018_copilot.sql`).
- Strict `campaign.create`: requires a reviewed brief, an accountable seat, `strategy_set_id`, a
  published `course_of_action_element_id`, programme/project and a CRM board/list
  (`crates/actions/src/campaign.rs`; R-07/C-U4; `migrations/0281_strategy_architecture_join.sql`
  tenant-composite anchors).
- Three-tenant provisioning routine: `crates/store/src/provisioning.rs` documents the canonical
  tenant slugs `commonpractice`, `merqi` and `raisemyticket`, and the site slugs `commonpractice`,
  `merqi` and `raisemytickets`, written for tenant C first and reused (D12 ruling 8 records the three tenants A/B/C; owner ruling 23 of 2026-12-14
  extends the same three-tenant provisioning — D12 itself records rulings 1–16 of 2026-12-12).
- Strategy capability and tenant A package: `docs/plans/merqi/M8/strategy-capability.md` (M8
  shipped, #2779 / PR #2849); first subject conveyor tenant A
  `docs/plans/merqi/M8/tenant-a/README.md` (#3337); commonpractice remains the second strategy
  subject (ruling 31).
- Wave D local definitions are tenant A only: `docs/plans/merqi/wave-d/campaigns.json` names
  subject tenant A `nonagentic` (#3337), status local definitions, live-pending.
- Client-tenant strategy + brand content packages authored locally (not live; local
  definitions — live-pending): tenant B `docs/plans/merqi/M8/tenant-b/README.md`
  (raisemytickets; tenant slug `raisemyticket`, site slug `raisemytickets`) and tenant C
  `docs/plans/merqi/M8/tenant-c/README.md` (commonpractice; tenant and site slug
  `commonpractice`), each with manifest.json, strategy-set.json, strategy.md, brand-facts.json,
  evidence.md and evidence.json; every claim cites a published repository document section and
  quote, and unavailable brand facts are recorded as GAPs.
- Local cross-tenant proof and harness: `scripts/ci/tests/merqi_tenant_bc_content.sh`
  (scenarios `WVE.4.1`–`WVE.4.4`, static offline checks with negative fixtures) and
  `crates/actions/tests/merqi_tenant_bc.rs` (source-complete Postgres-backed test file for the
  runtime-testable anchors, RLS isolation, strategy action reuse and no live claim; compile and runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25; module line in `crates/actions/tests/all.rs` landed in the
  integration pass).

## What is absent or designed

- Absent live at HEAD: no client-tenant (B or C) campaign live run, no live tenant B or C
  strategy set, claim, brand identity, campaign, lead, conversation, measurement or approval
  row; no live cross-tenant campaign state and no separate client procedure. The local
  definitions exist as recorded above; the live run remains live-pending on the Wave D tenant A
  proof, #3164, #3337 and owner approval.
- Designed locally (not built): client tenants reuse the same procedures and actions as tenant A
  (ruling 27) — each tenant first authors and approves its own strategy + brand set through
  `strategy.*` (M8, ruling 31/32), then runs the Wave D rows D1–D6 through the same actions
  under its own tenant RLS; `campaign.create` requires that tenant's own approved strategy set
  and a published course-of-action element; there is no forked procedure and no cross-tenant
  sharing. Tenant C (`commonpractice`) is the second strategy subject; tenant B is
  `raisemytickets` (D12 ruling 8).

## Local definition

- **Owner:** M4 (campaigns/leads) with M8 (strategy + brand set per tenant).
- **Boundary:** client-tenant campaigns are the same pull-demand procedures proven first in
  tenant A (ruling 27), run per tenant; no new actions per client, no shared data across tenants,
  no external CRM (D4), and no sales pipeline (ruling 26).
- **Per-tenant sequence:** approved strategy + brand set (`strategy.*`) → campaign created with
  `campaign.create` (strategy set + published course of action) → Wave D rows D1/D3/D5/D6 and the
  shipped D4 lead capture/qualification/handover → diagnostics measurement; every step
  tenant-scoped.
- **Gate:** client campaigns activate only after the Wave D tenant A proof is live and the owner
  approves.
- **Local packages and proof:** tenant B (`docs/plans/merqi/M8/tenant-b/`) and tenant C
  (`docs/plans/merqi/M8/tenant-c/`) packages are authored locally as local definitions —
  live-pending; `scripts/ci/tests/merqi_tenant_bc_content.sh` runs the offline static checks and
  `crates/actions/tests/merqi_tenant_bc.rs` is the source-complete runtime test (compile CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25). No live write or live state is claimed.

## Acceptance criteria

```gherkin
Feature: client tenants B and C run the same campaign procedures as tenant A

  @verify=WVE.4.1
  Scenario: a client tenant runs the same campaign procedure as tenant A
    Given a client tenant with its own approved strategy set and published course-of-action element
    When campaign.create is invoked for that tenant
    Then the campaign is created under that tenant with its realises trace link
    And campaign.create fails closed when the tenant has no approved strategy set or published element

  @verify=WVE.4.2
  Scenario: one tenant cannot read another tenant's campaign, lead or conversation rows
    Given campaigns, leads and conversations stored in tenant A and in a client tenant
    When a caller in one tenant reads the other tenant's rows
    Then the read is refused by row-level security
    And no row crosses the tenant boundary

  @verify=WVE.4.3
  Scenario: commonpractice is the second strategy subject through the same actions
    Given commonpractice (tenant C) as the second strategy subject
    When its strategy + brand set is authored
    Then the same strategy.* actions serve it with tenant isolation
    And no separate strategy capability or forked procedure exists

  @verify=WVE.4.4
  Scenario: no client-tenant campaign is claimed live before the tenant A proof
    Given the local Wave E definition set at HEAD
    When the live clause is checked
    Then no tenant B or C campaign live run is claimed
    And the clause is marked live-pending pending the Wave D tenant A proof and owner approval
```

Verify: `bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.4`

Verify: `bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.1` / `WVE.4.2` / `WVE.4.3` / `WVE.4.4`

## Dependencies and blockers

- **Wave D (tenant A proof):** local definitions in `docs/plans/merqi/wave-d/campaigns.json`
  (#3345), live-pending on **#3164**, **#3337** and owner approval.
- **M8 strategy capability:** shipped (#2849); tenant C `commonpractice` is the second strategy
  subject (ruling 31); first proving ground is tenant A (`nonagentic`) (ruling 27).
- **M4:** lead capture, qualification and handover (#2916); W1 and BLOG-PROGRAMME for content;
  D12 three-tenant provisioning (`crates/store/src/provisioning.rs`, rulings 8 and 23).
- **Strict campaign creation:** `campaign.create` requires each tenant's own approved strategy
  set and published course-of-action element (`crates/actions/src/campaign.rs`).
- **ruling 26:** sales stays deferred for every tenant; **owner approval** is required to build
  and run client campaigns.

## Live-pending

Status: `live-pending`. The tenant B and tenant C strategy + brand content packages and the
offline harness are authored locally as local definitions only; the live campaign run is still
live-pending pending the Wave D tenant-A proof, #3164, #3337 and owner approval. No tenant B or C
strategy set, campaign, lead, conversation or measurement has run live; no live writes were made
and no live state claimed.

## Non-claims

- No client-tenant campaign is shipped or live; the tenant B and tenant C packages are local
  definitions only and no live tenant B or C strategy set, content, campaign, lead or
  conversation exists.
- No separate client procedure, no cross-tenant data sharing and no external CRM (D4).
- No sales pipeline for any tenant (ruling 26); no live state is claimed.
