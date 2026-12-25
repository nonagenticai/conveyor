---
document: merqi/M4/acceptance/destinations
version: 1
status: draft
project: M4
category: acceptance
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M4 acceptance — marketing work on the existing destinations (M4.4)

Status: acceptance verify record authored from existing repository evidence. No deployed UI is
claimed; every live clause is marked live-pending.

## Scenario (M4.4)

From `docs/plans/merqi/M0/briefs/M4-marketing-capability.md`:

> **M4.4 — the marketing work is reachable on the existing destinations.** Given M2's
> client-surface reuse map, when the capability is delivered, then the operator app renders it on
> the existing Portfolio & plan routes, and no new walk room is required.

## Design grounded in the repository

- **The reuse map is the authority.** `docs/plans/merqi/M2/client-surface-map.md` maps every
  content capability screen onto an existing destination and states that no new walk room,
  department or GEMBA spec amendment is proposed. `docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md`
  fixes the same boundary for Marketing and Sales: campaign, lead and pipeline work rides
  `/portfolio`, `/portfolio/:programme_id`, `/programme`, `/plan`, `/validation`, `/execution`,
  `/boards`, `/board/:board_id` and `/card/:card_id`; no Marketing/Sales room is built.
- **The operator-app routes exist.** `apps/web/src/app.rs` registers the Portfolio and plan
  routes (`/portfolio`, `/portfolio/:programme_id`, `/programme`, `/plan`) and mounts
  `PortfolioScreen`, `ProgrammeScreen` and `PlanScreen`; the portfolio screen lives in
  `apps/web/src/screens/v2.rs`, the plan screen in `apps/web/src/screens/plan.rs`, and the board
  and project screens in `apps/web/src/screens/boards.rs` and `apps/web/src/screens/projects.rs`.
  `apps/web/src/status.rs` enumerates the same destination rooms.
- **The read surfaces have executable browser coverage in the repository.**
  `apps/web/e2e/portfolio.spec.ts`, `apps/web/e2e/portfolio-read.spec.ts`,
  `apps/web/e2e/programme.spec.ts` and `apps/web/e2e/plan.spec.ts` exercise the existing
  portfolio, programme and plan reads through the real API actions (`portfolios.list`,
  `portfolio.in_flight`, `programmes.*`, WBS/baseline actions).
- **Marketing records render through those reads.** Campaign, lead and typed card records are the
  existing programme/project/board/card records (`docs/plans/merqi/M2/architecture-design.md`,
  `crates/actions/src/campaign.rs`, `crates/actions/src/lead.rs`); the local C3 screen adds the
  `/marketing` operator route below, and no new walk room is required to make the marketing
  work reachable.
- **Local C3 marketing screen (WP-M8, 2026-12-22; live-pending).** `apps/web` now registers
  `/marketing` (`apps/web/src/screens/marketing.rs`, `apps/web/e2e/marketing.spec.ts`
  @verify=C3UI.2) reading `campaign.list`/`campaign.get`, `gtm.plan_list`/`gtm.cadence_list`/
  `gtm.run_list`, `gtm.measurement_list`/`gtm.measurement_get`, `sequence.list`/`sequence.get`
  (with the `sequence.status` write control), `discovery.list`/`discovery.get` and
  `lead.handover_list`/`lead.qualification_get`/`lead.handover_get` with four states and no
  fixture data (the former GTM-measurement absence panel is replaced by the served
  `gtm.measurement_list` / `gtm.measurement_get` read). The
  walk census was re-frozen at 87 routes / 1273 actions (`d3a44baca4`, including the marketing
  walk destination); the local Playwright suite was run in session 27 (full suite pre-merge 640
  passed / 2 failed, both portfolio specs hardened; merged-bundle targeted board+tools+portfolio
  60 passed / 0 failed); the browser e2e verdict against a deployed build remains live-pending
  and no live destination is claimed.

## Sources

- `docs/plans/merqi/M0/briefs/M4-marketing-capability.md`
- `docs/plans/merqi/M0/decisions/D1-gemba-marketing-sales-placement.md`
- `docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `docs/plans/merqi/M2/client-surface-map.md`
- `apps/web/src/app.rs`
- `apps/web/src/status.rs`
- `apps/web/src/screens/v2.rs`
- `apps/web/src/screens/marketing.rs`
- `apps/web/e2e/marketing.spec.ts`
- `apps/web/src/screens/plan.rs`
- `apps/web/src/screens/projects.rs`
- `apps/web/src/screens/boards.rs`
- `apps/web/e2e/portfolio.spec.ts`
- `apps/web/e2e/portfolio-read.spec.ts`
- `apps/web/e2e/programme.spec.ts`
- `apps/web/e2e/plan.spec.ts`
- `crates/actions/src/campaign.rs`
- `crates/actions/src/lead.rs`
- `crates/actions/src/lead_handover.rs`

## Evidence status

The routes, screens, e2e specs and design decisions exist in the repository, and the local
Playwright suite ran under the browser lease in session 27 (full suite pre-merge 640 passed /
2 failed, both portfolio specs hardened; merged-bundle targeted board+tools+portfolio 60 passed
/ 0 failed). The browser e2e verdict against a deployed build remains live-pending; no live
deployment was inspected.

## Live clauses

| Clause | State |
|---|---|
| The deployed operator app renders campaign, lead and pipeline work on the existing Portfolio & plan routes | live-pending |
| The deployed walk renders the same work through its existing Portfolio & plan destinations with no new room | live-pending |
| The browser e2e specs pass against the deployed build | live-pending |
