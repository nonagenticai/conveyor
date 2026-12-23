---
document: merqi/M3/acceptance/destinations
version: 1
status: draft
project: M3
category: acceptance
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M3 acceptance — the sales work is reachable on the existing destinations (M3.4)

Status: **draft — prepared acceptance verify record** authored from existing repository evidence.
This document is the local verify target for M3.4 (`acceptance/programme/M3.toml`). Its presence
satisfies the M3.4 presence check only; it does not prove the deployed clients render sales work.
No deployed UI is claimed; the local Playwright suite ran in session 27 (see Evidence status);
every live clause is live-pending. No new walk room,
department, job or position is proposed (D5); no owner or approval row is written here.

## Scenario (M3.4)

From `docs/plans/merqi/M0/briefs/M3-sales-capability.md`:

> **M3.4 — the sales work is reachable on the existing destinations.** Given M2's client-surface
> reuse map, when the capability is delivered, then the operator app renders it on the existing
> Portfolio & plan routes, and no new walk room is required.

## Design grounded in the repository

- **The reuse map is the authority.** `docs/plans/merqi/M2/client-surface-map.md` maps every
  capability screen onto an existing destination and proposes no new walk room, department or
  GEMBA spec amendment. `docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md`
  fixes the same boundary for sales: pipeline, lead and card work rides `/portfolio`,
  `/portfolio/:programme_id`, `/programme`, `/plan`, `/validation`, `/execution`, `/boards`,
  `/board/:board_id` and `/card/:card_id`; no Marketing or Sales room is built.
- **The operator-app routes exist.** `apps/web/src/app.rs` registers the Portfolio & plan routes
  (`/portfolio`, `/portfolio/:programme_id`, `/programme`, `/plan`, `/validation`, `/execution`)
  and the board/card routes (`/boards`, `/board/:board_id`, `/card/:card_id`) and mounts
  `PortfolioScreen`, `ProgrammeScreen`, `PlanScreen`, `BoardIndex`, `BoardScreen` and `Cockpit`.
  The portfolio screen is `apps/web/src/screens/v2.rs`, the plan screen
  `apps/web/src/screens/plan.rs`, the board screens `apps/web/src/screens/boards.rs`, the
  project screens `apps/web/src/screens/projects.rs` and the card cockpit
  `apps/web/src/screens/cockpit.rs`. `apps/web/src/status.rs` enumerates the same destination
  rooms under "Portfolio & plan".
- **The walk reuses its existing portfolio/organisation destination.** The walk route is
  `apps/walk/src/router/routes/portfolio-organisation.js` with the destination
  `apps/walk/src/destinations/portfolio.js` and the feature `apps/walk/features/portfolio.feature`;
  no new room is added.
- **The read surfaces have executable browser coverage in the repository.**
  `apps/web/e2e/portfolio.spec.ts`, `apps/web/e2e/portfolio-read.spec.ts`,
  `apps/web/e2e/programme.spec.ts`, `apps/web/e2e/plan.spec.ts` and `apps/web/e2e/board.spec.ts`
  exercise the existing portfolio, programme, plan and board reads through the real API actions.
- **Sales records render through those reads.** A sales pipeline is a project board under the
  existing programme/project destinations (`migrations/0208_campaign_lead_sales.sql`; the `crm`
  project type and `crm_lead`/`crm_contact`/`crm_company` card types in `seed/catalogue.json`),
  so the lead card, its links and its procedure run are existing programme/project/board/card
  records.
- **Local C3 sales screen (WP-M8, 2026-12-22; live-pending).** `apps/web` now registers `/sales`
  (`apps/web/src/screens/sales.rs`, `apps/web/e2e/sales.spec.ts` @verify=C3UI.1) reading the
  served `pipeline.get`, `company.get`, `contact.get`/`contact.links`, `opportunity.get`,
  `deal.get`, `sdr.policy_get` and `lead.handover_list` actions with four states and no fixture
  data. **Walk census:** re-frozen at 87 routes / 1273 actions (`d3a44baca4`; the sales and
  strategy-rooms walk destinations are registered there). **What is still not claimed:** the
  browser e2e verdict against a deployed build and deployed rendering are live-pending, and the
  "run is visible in the manifest and both clients" clause of M3.1 remains live-pending for both
  deployed clients (the local run ledger, `/runs/:id` and walk runs destination exist; the local
  Playwright suite ran in session 27: full suite pre-merge 640 passed / 2 failed, both portfolio
  specs hardened; merged-bundle targeted board+tools+portfolio 60 passed / 0 failed).

## Sources

- `docs/plans/merqi/M0/briefs/M3-sales-capability.md`
- `docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `docs/plans/merqi/M2/client-surface-map.md`
- `docs/plans/merqi/M3/architecture-design.md`
- `apps/web/src/app.rs`
- `apps/web/src/status.rs`
- `apps/web/src/screens/v2.rs`
- `apps/web/src/screens/sales.rs`
- `apps/web/e2e/sales.spec.ts`
- `apps/web/src/screens/plan.rs`
- `apps/web/src/screens/boards.rs`
- `apps/web/src/screens/projects.rs`
- `apps/web/src/screens/cockpit.rs`
- `apps/web/e2e/portfolio.spec.ts`
- `apps/web/e2e/portfolio-read.spec.ts`
- `apps/web/e2e/programme.spec.ts`
- `apps/web/e2e/plan.spec.ts`
- `apps/web/e2e/board.spec.ts`
- `apps/walk/src/router/routes/portfolio-organisation.js`
- `apps/walk/src/destinations/portfolio.js`
- `apps/walk/features/portfolio.feature`
- `seed/catalogue.json`
- `migrations/0208_campaign_lead_sales.sql`

## Evidence status

The routes, screens, walk destination, e2e specs and design decisions exist in the repository,
including the local `/sales` screen; the local Playwright suite ran under the browser lease in
session 27 (full suite pre-merge 640 passed / 2 failed, both portfolio specs hardened;
merged-bundle targeted board+tools+portfolio 60 passed / 0 failed); the browser e2e specs
against a deployed build remain live-pending; no live deployment was inspected and no live
sales-specific screen is claimed.

## Live clauses

| Clause | State |
|---|---|
| The deployed operator app renders sales pipeline, lead and card work on the existing Portfolio & plan, board and card routes | live-pending |
| The deployed walk renders the same work through its existing portfolio/organisation destination with no new room | live-pending |
| The browser e2e specs for portfolio, programme, plan and board pass against the deployed build | live-pending |
| The sales run is visible in the manifest and both deployed clients without a sales-specific screen | live-pending |
