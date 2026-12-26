---
document: merqi/wave-e/README
version: 1
status: draft
project: M3, M4, M7, W1, M8
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
wave: E
live_status: live-pending
---

# Wave E — deferred capabilities: local definitions (ruling 26 lifted, local only)

## Ruling 26 lift note

- **Ruling 26** (`docs/plans/merqi/V2-ROADMAP.md`) set the V1 sales boundary: V1 stops at lead
  capture + scoring/qualification + a handover record to a manual sales process; conversational
  SDR, proposals/pricing/contracts and the M3 pipeline are deferred; `sales_crm` stays in the
  nine-domain seed with no V1 unit.
- **Owner lift (2026-12-22):** the owner lifted ruling 26 for **local Wave E definitions only**.
  This directory is **local build-out only**: definitions written in the shared worktree; there
  are **no live writes**, no GitHub writes and **no live state claimed**.
- Every definition carries `live_status: live-pending`; every live clause is marked
  `live-pending`; **no live writes** were performed.

## Scope

Wave E is the deferred wave of `docs/plans/merqi/V2-ROADMAP.md` ("Wave E — Deferred (later)"):
conversational SDR, the sales pipeline (M3), proposals/pricing/contracts, client-tenant (B/C)
campaigns, the remaining seven locales, `merqi-site` retirement (U7), w2v retirement (M7), the
GTM engine (U8), and the book product's own separate plan and GTM (ruling 29).

This directory defines each Wave E item locally, grounded in what exists at HEAD and what is
absent or designed. It is a definition set, not a delivery: nothing here is shipped or live.

### Wave E items

| # | Wave E item | Definition file | Owning row(s) | @verify ids | Live state |
|---|---|---|---|---|---|
| 1 | Conversational SDR | [`conversational-sdr.md`](conversational-sdr.md) | M4 (deferred, ruling 26) | WVE.1.1–WVE.1.7 | live-pending |
| 2 | Sales pipeline (M3) | [`sales-pipeline.md`](sales-pipeline.md) | M3 (deferred, ruling 26) | WVE.2.1–WVE.2.9 | live-pending |
| 3 | Proposals / pricing / contracts | [`proposals-pricing-contracts.md`](proposals-pricing-contracts.md) | M3 | WVE.3.1–WVE.3.3 | live-pending |
| 4 | Client-tenant (B/C) campaigns | [`client-tenant-campaigns.md`](client-tenant-campaigns.md) | M4, M8 | WVE.4.1–WVE.4.4 | live-pending |
| 5 | Remaining seven locales | [`locales.md`](locales.md) | W1 | WVE.5.1–WVE.5.4 | live-pending |
| 6 | `merqi-site` retirement (U7) | [`u7-merqi-site-retirement.md`](u7-merqi-site-retirement.md) | W1, U7 | WVE.6.1–WVE.6.4 | live-pending |
| 7 | GTM engine (U8) | [`u8-gtm-engine.md`](u8-gtm-engine.md) | M4, M8 (U8) | WVE.7.1–WVE.7.8 | live-pending |

### Local build-out state at HEAD

Local Wave E work landed on the shared worktree under the owner ruling of 2026-12-22 (local
build-out only; every live clause remains `live-pending`):

- **E.1 conversational SDR** — `sdr.*` (5 actions), migration `migrations/0248_sdr_conversation.sql`,
  store/action modules, tests and harness built locally and registered in
  `docs/design/data/actions.json`.
- **E.2 sales pipeline (M3)** — `opportunity.*`, `pipeline.*`, `company.*`, `contact.*` and
  `deal.*` (16 actions), migration `migrations/0247_sales_pipeline.sql`, store/action modules,
  tests and harness built locally and registered in `docs/design/data/actions.json` beside the
  shipped #2719 `sales.advance`/`sales.approve`/`campaign.*`/`lead.*`.
- **E.3 proposals / pricing / contracts** — the `pricing.*`, `proposal.*` and `contract.*` (13
  actions) family built locally as source (`migrations/0253_proposals_pricing_contracts.sql`,
  `crates/actions/src/proposals.rs`, tests and harness) and registered in
  `docs/design/data/actions.json` (1419 actions / 221 families) with the compiled-registry
  wiring landed locally.
- **E.4 client-tenant (B/C) campaigns** — local tenant B and tenant C strategy + brand content
  packages, cross-tenant tests and offline harness (local packages only).
- **E.5 remaining seven locales** — i18n catalogue and locale/RTL source built locally
  (`migrations/0257_locale_catalog.sql`, `crates/actions/src/i18n.rs`, tests and harness), with
  the four `i18n.*` actions registered in `docs/design/data/actions.json` and wired into the
  compiled registry locally.
- **E.6 merqi-site retirement (U7)** — local parity checklist
  `docs/plans/merqi/wave-e/u7-retirement-parity.json`, guard
  `scripts/check-merqi-site-retirement.py` and offline harness
  `scripts/ci/tests/merqi_u7_retirement.sh` built locally (the guard adds no action to
  `docs/design/data/actions.json`); retirement is refused until all eight
  locales are re-authored and replacement-path live verify and release-receipt evidence exist.
- **E.7 GTM engine (U8)** — `gtm.*` (14 actions), migration `migrations/0249_gtm_engine.sql`,
  store/action modules, tests and harness built locally and registered in
  `docs/design/data/actions.json`.

All of the above are local source or local definitions only: no live invocation, live publish,
live retirement or live state is claimed.

### Wave E items defined outside this directory

- **w2v retirement (M7)** is named in the roadmap's Wave E row (`docs/plans/merqi/V2-ROADMAP.md`),
  but its definitions are authored by its owning session under `docs/plans/merqi/M7/` (the M7
  brief is `docs/plans/merqi/M0/briefs/M7-cutover-decommission.md`, scenarios M7.1–M7.3). This
  directory does **not** define M7 and no M7 file is touched.
- The book product is **out of scope** — see below.

## Out of scope

- **The book product is a separate product (ruling 29)** with its own platform and its own GTM.
  It is taken out of the merqi v2 strategy/marketing roadmap and out of U9. The `book.*` actions
  (21 in `docs/design/data/actions.json`) and migrations `migrations/0196_book_catalog.sql`,
  `migrations/0197_book_requests_downloads.sql`, `migrations/0198_book_followup.sql`,
  `migrations/0199_book_coaching.sql` stay as shipped. **No book plan and no book GTM are
  authored here**; the boundary/exclusion is recorded only. commonpractice remains the second
  strategy subject (ruling 31) through the same `strategy.*` actions.
- **M7 / w2v retirement files** under `docs/plans/merqi/M7/` — owned by another author; not
  touched.
- **Wave D** under `docs/plans/merqi/wave-d/` — owned by another session; not touched.
- **`docs/plans/merqi/V2-ROADMAP.md`** and `docs/plans/merqi/00-INDEX.md` — read-only here, not
  edited.
- Any live action, publish, send, deployment, DNS/tunnel change, GitHub write, commit, push or
  database write — none is performed by this definition set.

## Live-pending

Status: `live-pending`. Every Wave E item's live clause is blocked by owner approval and, where
applicable, by **#3164** (C-U6 published-model bindings), **#3337** (tenant A strategy + brand
content package, `docs/plans/merqi/M8/tenant-a/README.md`) and the Wave D live run. No live state
claimed; no live writes were made.

## Non-claims

- No Wave E item is shipped, delivered, live or verified by a live run.
- The local source families exist locally at HEAD but remain live-pending: E.1 `sdr.*` (5
  actions, registered in `docs/design/data/actions.json`), E.2 M3 sales pipeline (16 actions,
  registered), E.3 `pricing.*`/`proposal.*`/`contract.*` (13 actions, registered) and E.5
  `i18n.*`/locale source (4 `i18n.*` actions registered) — all wired into the compiled registry
  locally at 1419 actions / 221 families — plus E.7 `gtm.*` (14 actions, registered); E.4
  client-tenant packages, E.6 retirement guard and parity checklist are merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25; no
  `website.*` action exists at HEAD; no book plan or book GTM is authored here.
- No M7, Wave D, `docs/plans/merqi/V2-ROADMAP.md` or `docs/plans/merqi/00-INDEX.md` file is
  edited; no live state is claimed.

## Verification

```bash
bash scripts/ci/tests/merqi_wave_e_definitions.sh
bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.1
# ... WVE.2 … WVE.8
```
