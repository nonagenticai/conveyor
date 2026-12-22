---
document: merqi/wave-e/locales
version: 1
status: draft
project: W1
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
wave: E
live_status: live-pending
---

# Wave E.5 — The remaining seven locales (local definition)

## Ruling 26 status

Deferred by ruling 26; the owner lifted ruling 26 on 2026-12-22 for **local Wave E definitions
only**. This is local build-out only: **no live writes**, no live state claimed; status
`live-pending`.

## What exists at HEAD

- `site.plan` locale rows: each page declares `locales` (`locale`, `title`); a locale is a
  lower-case language tag validated as letters, digits and `-`; the deterministic target path is
  `<locale>/<route>/index.html` or `<locale>/index.html` for the root route
  (`crates/actions/src/site/plan.rs`).
- `site.publish` renders one file per planned locale target carrying `<html lang>`, the
  `conveyor-locale` meta, `conveyor-route` and `conveyor-plan-sha` markers
  (`crates/actions/src/site/publish.rs`; ledger `migrations/0191_site_publish.sql`).
- `site.verify` fetches the live URL and checks the caller-supplied markers recorded for the
  page (it does not itself derive or assert a `conveyor-locale` marker from the response;
  `crates/actions/src/site/verify.rs` lines 45, 349-359).
- `site.page_spec` / `site.page_spec/2` carries a `locale` and the i18n policy `en_only` or
  `catalogs` (`CONTENT_I18N_POLICIES` in `crates/actions/src/site/page_spec.rs`);
  `content_brief` requires an i18n policy (`crates/actions/src/site/content_brief.rs`); content
  channels are `website`, `newsletter`, `video_input`, `multimedia` (`crates/actions/src/site/page_spec.rs`).
- `lead.capture` accepts an optional `locale` (`crates/actions/src/lead.rs`); the signup locale
  check admits `ar`, `de`, `en`, `es`, `fr`, `he`, `nl`, `pl`
  (`migrations/0214_signup_approvals.sql`).
- merqi.nl inventory (measured 2026-12-12): 8 locales `ar de en es fr he nl pl`, 4 pages per
  locale, 32 `dist/` HTML files, 6 source HTML pages, no hreflang, repo HEAD `edb061a`; served by
  `services-istio/merqi-site` (`docs/plans/web-presence/site-parity-inventory.md` §1, §2.3, §4).
  For comparison, raisemytickets.com carries 1 locale (`en`) and nonagentic.ai carries 10
  (`docs/plans/web-presence/site-parity-inventory.md` §4).
- Book editions carry the same eight languages (`migrations/0196_book_catalog.sql`,
  `crates/actions/src/book.rs`) — the book product is separate (ruling 29); cited only as the
  existing locale set, not as Wave E locale delivery.

## What is absent or designed

- Absent at HEAD: no i18n catalog table or action in `migrations/` or
  `docs/design/data/actions.json` (0 `locale.*`, `i18n.*` or `translation.*` actions); `catalogs`
  is accepted only as a page-spec policy value — no catalog store or key-complete gating exists
  at HEAD (`docs/plans/content-production.md` names i18n catalogs as optional later depth); no
  translated page in the seven remaining locales authored or published through conveyor; no
  `dir` / `rtl` attribute emitted by `site.publish` (`<html lang>` only at HEAD); no per-locale
  re-author status for merqi.nl beyond the inventory counts.
- Designed locally (not built): the seven remaining locales are `ar`, `de`, `es`, `fr`, `he`,
  `nl` and `pl` (English `en` is first at the root — D12 ruling 10 English-first cutover;
  owner ruling 20 of 2026-12-14 — all eight locales re-authored eventually; D12 records
  rulings 1–16). Each locale is one locale row per page
  planned by `site.plan`, rendered by `site.publish` and verified by `site.verify`, authored
  through the W1 page spec with an explicit i18n policy (`en_only` or `catalogs`); no locale is
  deleted, only re-homed (D12 ruling 10); `merqi-site` retires only after all eight locales are
  re-authored ([`u7-merqi-site-retirement.md`](u7-merqi-site-retirement.md)).

## Local definition

- **Owner:** W1 (web presence); U7 owns the merqi.nl retirement once locales are re-authored.
- **Locales:** the remaining seven are `ar`, `de`, `es`, `fr`, `he`, `nl`, `pl`; with `en` they
  form the eight merqi.nl locales in `docs/plans/web-presence/site-parity-inventory.md` §4.
- **Boundary:** no locale is deleted (D12 ruling 10); no book edition work (ruling 29); no
  `merqi-site` deletion here (WVE.6); no new locale action or catalog table is claimed until a
  delivery builds it.
- **Path:** page spec (`site.page_spec` locale + i18n policy) → `site.plan` locale rows →
  `site.publish` per-locale files → `site.verify` locale marker, reusing the W1 publish seam
  into the shared website harness (`docs/plans/web-presence.md`).

## Acceptance criteria

```gherkin
Feature: the remaining seven locales are planned, published and verified through the site actions

  @verify=WVE.5.1
  Scenario: each of the seven remaining locales is declared as a locale row on the planned page
    Given a page with locale rows for ar, de, es, fr, he, nl and pl
    When site.plan validates the snapshot
    Then each locale is accepted as a lower-case language tag
    And each locale target is deterministic as <locale>/<route>/index.html or <locale>/index.html

  @verify=WVE.5.2
  Scenario: a published locale page carries the locale markers that site.verify asserts
    Given a plan with one locale row per locale
    When site.publish renders the page and site.verify checks the live URL
    Then the page carries lang, conveyor-locale, conveyor-route and conveyor-plan-sha
    And a missing conveyor-locale marker fails verification

  @verify=WVE.5.3
  Scenario: i18n policy is explicit and catalog gating is recorded as a gap
    Given a page spec declaring its locale and i18n policy
    When the policy is en_only or catalogs
    Then the policy is accepted only from the declared set
    And key-complete catalog gating is required for catalogs and absent at HEAD (no catalog action claimed)

  @verify=WVE.5.4
  Scenario: the eight merqi.nl locales are re-authored English-first with no locale deleted
    Given merqi.nl's eight locales ar, de, en, es, fr, he, nl and pl
    When the locales are re-authored through conveyor and the websites harness
    Then en is re-authored first and the seven remaining locales follow
    And no locale is deleted and merqi-site retires only after all eight are re-authored
```

Verify: `bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.5`

## Dependencies and blockers

- **W1** (`docs/plans/web-presence.md`), `site.plan`, `site.publish`, `site.verify`, the
  `site.page_spec` i18n policy (`en_only` / `catalogs`) and `content_brief`.
- **Remaining seven locales:** `ar`, `de`, `es`, `fr`, `he`, `nl` and `pl` (with `en` first).
- **External:** the shared website harness repository `websites` (`sites/merqi`, D12 rulings 13
  and 14), which is not in this repository.
- **U7:** `merqi-site` retirement depends on all eight locales being re-authored; **D12**
  ruling 10 (English-first; no locale deleted) and owner ruling 20 of 2026-12-14 (all eight
  locales eventually; D12 itself records rulings 1–16).
- **Live blockers:** **#3164**, **#3337** and owner approval; Wave D/B page publishing proof.
- **Book product is separate (ruling 29):** its editions are not Wave E locales.

## Live-pending

Status: `live-pending`. No page in the seven remaining locales has been authored, published or
verified live; no locale has been re-homed from merqi.nl; no live writes were made and no live
state claimed. Blocked by owner approval, #3164, #3337 and the `websites` harness.

## Non-claims

- No localized page is authored or published by this definition; no locale is live through
  conveyor; no merqi.nl locale is re-homed.
- No i18n catalog table or action exists at HEAD; accepting the `catalogs` policy value is not
  catalog storage or key-complete gating.
- No locale is deleted; book editions are not Wave E locales; no live publish is claimed.
