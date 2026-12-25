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
and local source build-out only**. This is local build-out only: **no live writes**, no live
state claimed; published pages and the external `websites` repository remain `live-pending`.

## What exists at HEAD

Baseline at the start of WP-M3 (HEAD `1de64312a5`; all paths and actions below remain present):

- `site.plan` locale rows: each page declares `locales` (`locale`, `title`); a locale is a
  lower-case language tag validated as letters, digits and `-`; the deterministic target path is
  `<locale>/<route>/index.html` or `<locale>/index.html` for the root route
  (`crates/actions/src/site/plan.rs`).
- `site.publish` renders one file per planned locale target carrying `<html lang>`, the
  `conveyor-locale` meta, `conveyor-route` and `conveyor-plan-sha` markers
  (`crates/actions/src/site/publish.rs`; ledger `migrations/0191_site_publish.sql`). At that
  baseline it emitted only `<html lang>`; the local build-out adds `dir="rtl"` for `ar`/`he`
  (see Local implementation).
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

- At the pre-WP baseline HEAD: no i18n catalog table or action in `migrations/` or
  `docs/design/data/actions.json` (0 `locale.*`, `i18n.*` or `translation.*` actions); `catalogs`
  was accepted only as a page-spec policy value with no catalog store or key-complete gating;
  no translated page in the seven remaining locales authored or published through conveyor; no
  `dir` / `rtl` attribute emitted by `site.publish` (`<html lang>` only); no per-locale
  re-author status for merqi.nl beyond the inventory counts.
- Built locally in this work package (source and registry wiring landed locally; live state
  pending):
  migration `migrations/0257_locale_catalog.sql` with `i18n_locale`, `i18n_catalogue` and
  `i18n_catalogue_entry`; `crates/store/src/i18n.rs`; `crates/actions/src/i18n.rs` with
  `i18n.catalog_set`, `i18n.catalog_get`, `i18n.catalog_list` and `i18n.locale_list`;
  `crates/actions/src/site/locale.rs` plus `site.plan` closed-set validation and
  `site.publish` `dir="rtl"` emission for `ar`/`he`; tests
  `crates/actions/tests/locales_i18n.rs`; harness
  `scripts/ci/tests/merqi_wave_e_locales.sh`.
- Still absent: any translated page in the seven remaining locales authored or published
  through conveyor; any live locale catalogue row; the external shared `websites` repository
  harness (`sites/merqi`); and any live per-locale re-author status for merqi.nl. Published
  pages and the `websites` repository stay `live-pending`.
- Designed locally: the seven remaining locales are `ar`, `de`, `es`, `fr`, `he`, `nl` and
  `pl` (English `en` is first at the root — D12 ruling 10 English-first cutover; owner ruling
  20 of 2026-12-14 — all eight locales re-authored eventually; D12 records rulings 1–16). Each
  locale is one locale row per page planned by `site.plan`, rendered by `site.publish` and
  verified by `site.verify`, authored through the W1 page spec with an explicit i18n policy
  (`en_only` or `catalogs`); no locale is deleted, only re-homed (D12 ruling 10); `merqi-site`
  retires only after all eight locales are re-authored
  ([`u7-merqi-site-retirement.md`](u7-merqi-site-retirement.md)).

## Local definition

- **Owner:** W1 (web presence); U7 owns the merqi.nl retirement once locales are re-authored.
- **Locales:** the remaining seven are `ar`, `de`, `es`, `fr`, `he`, `nl`, `pl`; with `en` they
  form the eight merqi.nl locales in `docs/plans/web-presence/site-parity-inventory.md` §4.
  `ar` and `he` are right-to-left (`rtl = true`, `dir="rtl"` on the rendered `<html>`).
- **Boundary:** no locale is deleted (D12 ruling 10); no book edition work (ruling 29); no
  `merqi-site` deletion here (WVE.6); published pages and the external `websites` repository
  remain `live-pending` (no live write).
- **Path:** page spec (`site.page_spec` locale + i18n policy) → `site.plan` locale rows →
  `site.publish` per-locale files (with `dir="rtl"` for `ar`/`he`) → `site.verify` locale
  marker, with locale catalogues stored key-complete in `i18n_locale` / `i18n_catalogue` /
  `i18n_catalogue_entry` through `i18n.catalog_set|get|list` and `i18n.locale_list`, reusing the
  W1 publish seam into the shared website harness (`docs/plans/web-presence.md`).

## Acceptance criteria

```gherkin
Feature: the remaining seven locales are planned, catalogued and published with rtl through the site and i18n actions

  @verify=WVE.5.1
  Scenario: each of the seven remaining locales is declared as a locale row on the planned page
    Given a page with locale rows for ar, de, en, es, fr, he, nl and pl
    When site.plan validates the snapshot
    Then each locale is accepted as a lower-case language tag
    And each locale target is deterministic as <locale>/<route>/index.html or <locale>/index.html

  @verify=WVE.5.2
  Scenario: a locale catalogue is key-complete gated and publishes with its rtl flag
    Given a locale catalogue for ar declaring a required key set
    When i18n.catalog_set is given entries missing a required key and then the complete entries
    Then the incomplete set fails named catalogue_incomplete and writes no row
    And the complete set publishes complete with rtl true and reads back through i18n.catalog_get, i18n.catalog_list and i18n.locale_list

  @verify=WVE.5.3
  Scenario: a published locale page carries lang and the rtl dir attribute
    Given a plan with one locale row per locale including ar and he
    When site.publish renders the page
    Then the page carries lang, conveyor-locale, conveyor-route and conveyor-plan-sha
    And ar and he carry dir="rtl" while en carries no rtl dir attribute

  @verify=WVE.5.4
  Scenario: an unknown locale is refused and live publication stays pending
    Given the eight merqi.nl locales ar, de, en, es, fr, he, nl and pl with en first
    When site.plan or i18n.catalog_set names an unknown or upper-case locale
    Then the request is refused naming the supported locale set and writes no catalogue row
    And published pages and the external websites repository remain live-pending with no live state claimed
```

Verify: `bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.5`
Verify (local build-out harness): `bash scripts/ci/tests/merqi_wave_e_locales.sh WVE.5`

## Dependencies and blockers

- **W1** (`docs/plans/web-presence.md`), `site.plan`, `site.publish`, `site.verify`, the
  `site.page_spec` i18n policy (`en_only` / `catalogs`) and `content_brief`.
- **Remaining seven locales:** `ar`, `de`, `es`, `fr`, `he`, `nl` and `pl` (with `en` first).
- **External:** the shared website harness repository `websites` (`sites/merqi`, D12 rulings 13
  and 14), which is not in this repository.
- **U7:** `merqi-site` retirement depends on all eight locales being re-authored; **D12**
  ruling 10 (English-first; no locale deleted) and owner ruling 20 of 2026-12-14 (all eight
  locales eventually; D12 itself records rulings 1–16).
- **Live blockers:** **#3164**, **#3337** and owner approval; Wave D/B page publishing proof;
  the external `websites` harness.
- **Book product is separate (ruling 29):** its editions are not Wave E locales.

## Live-pending

Status: `live-pending`. No page in the seven remaining locales has been authored, published or
verified live; no locale has been re-homed from merqi.nl; no live locale catalogue row was
written; no live writes were made and no live state claimed. The i18n catalogue and `dir`/`rtl`
source exists locally only; published pages and the external `websites` repository remain
`live-pending`. Blocked by owner approval, #3164, #3337 and the `websites` harness.

## Non-claims

- No localized page is authored or published live by this build-out; no locale is live through
  conveyor; no merqi.nl locale is re-homed; published pages and the external `websites`
  repository remain `live-pending`.
- The i18n locale catalogue tables and actions exist as local source
  (`migrations/0257_locale_catalog.sql`, `crates/store/src/i18n.rs`,
  `crates/actions/src/i18n.rs`) and are wired into `lib.rs`, `actions.json` (1419 actions / 221
  families) and the compiled registry at HEAD; no live catalogue row or live action invocation
  is claimed.
- No locale is deleted; book editions are not Wave E locales; no live publish is claimed; the
  runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25.

## Local implementation (landed locally; merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25)

Landed locally in the shared worktree (branch `lane/architecture-buildout`) — local source and
shared wiring landed locally, per owner lifting ruling 26 on 2026-12-22. Live clauses stay
pending: no live write and no live state claimed.

| Surface | Local source |
|---|---|
| Migration `0257_locale_catalog.sql` | `migrations/0257_locale_catalog.sql` — `i18n_locale` (eight-locale CHECK, `rtl = (code IN ('ar', 'he'))`, direction CHECK), `i18n_catalogue` (required keys JSON, `draft|published` status, key-complete CHECK `status <> 'published' OR (complete AND entry_count > 0)`), `i18n_catalogue_entry` (`UNIQUE (tenant_id, catalogue_id, key)`); every table ENABLE + FORCE RLS with `tenant_isolation`; composite tenant FKs |
| Store | `crates/store/src/i18n.rs` — `upsert_locale_tx`, `get_locale_tx`, `list_locales_tx`, `upsert_catalogue_tx`, `get_catalogue_tx`, `list_catalogues_tx`, `list_entries_tx`; every query binds `tenant.as_uuid()` |
| Actions | `crates/actions/src/i18n.rs` — `i18n.catalog_set` (key-complete gating, missing keys fail 422 `catalogue_incomplete` named before any write; `publish` flag), `i18n.catalog_get`, `i18n.catalog_list`, `i18n.locale_list` (the closed valid set `ar, de, en, es, fr, he, nl, pl` with `rtl` for `ar`/`he`) |
| Site locale seam | `crates/actions/src/site/locale.rs` — `SUPPORTED_LOCALES`, `RTL_LOCALES`, `valid_locale`, `is_rtl`, `direction`, `target_path`; `crates/actions/src/site/plan.rs` validates locale rows against the closed set and keeps deterministic `<locale>/<route>/index.html` / `<locale>/index.html` targets |
| Publish rtl emission | `crates/actions/src/site/publish.rs` — `<html lang="<locale>">` plus `dir="rtl"` for `ar` and `he`; ltr locales carry only `lang` |
| Tests | `crates/actions/tests/locales_i18n.rs` — WVE.5.1 declared locale rows, WVE.5.2 key-complete catalog gating, WVE.5.3 `lang` + `dir="rtl"` emission, WVE.5.4 unknown/upper-case locale refusal (source-complete; runtime CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25) |
| Harness | `scripts/ci/tests/merqi_wave_e_locales.sh` — offline static checks + negative fixtures, `ok: WVE.5.1`–`WVE.5.4` |
| Shared wiring (landed in the integration pass) | `pub mod i18n;` in `crates/actions/src/lib.rs` and `crates/store/src/lib.rs`; `(257, "locale catalog".to_owned())` in `crates/store/src/migrate.rs`; `locales_i18n.rs` module in `crates/actions/tests/all.rs`; the four `i18n.*` actions in `docs/design/data/actions.json` (1419 actions / 221 families) and parity samples; registry mirrors/count pins |

Runtime/compile status: **CI-verified** — no Rust compilation was run locally (owner direction
2026-11-20); the action/store modules are wired into `lib.rs` at HEAD, and the tests compiled and
executed in PR #3449 CI (`b9b96f9849`), deployed 2026-12-25. The offline harness and `rustfmt
--check` are the only local checks run.

## Pending owner/peer coordination

- **Peer integration (landed):** `pub mod i18n;` in both `crates/actions/src/lib.rs` and
  `crates/store/src/lib.rs`; migration ledger row `(257, "locale catalog".to_owned())` in
  `crates/store/src/migrate.rs`; `locales_i18n.rs` declared in `crates/actions/tests/all.rs`;
  `i18n.catalog_set`, `i18n.catalog_get`, `i18n.catalog_list` and `i18n.locale_list` in
  `docs/design/data/actions.json` with parity samples and count pins.
- **Live publication:** published localized pages and the shared `websites` repository
  (`sites/merqi`) remain `live-pending`; no live write is made here.

## Delivery item (BDD)

**Story.** As a web presence owner, I want the remaining seven merqi.nl locales to be planned
from a closed locale set, catalogued with key-complete gating and published with the right
`lang` and `dir` attributes, so that every locale page carries the markers verification asserts
without any locale being deleted and while live publication stays pending.

**Gherkin acceptance criteria.** The `## Acceptance criteria` block above carries one
`@verify=WVE.5.<n>` Scenario per criterion (WVE.5.1–WVE.5.4), each with Given/When/Then.

#### INVEST Definition of Ready

| Criterion | Evidence |
|---|---|
| Independent | Self-contained: migration `0257_locale_catalog.sql`, `crates/store/src/i18n.rs`, `crates/actions/src/i18n.rs`, `crates/actions/src/site/locale.rs`, the `site.plan`/`site.publish` edits, `crates/actions/tests/locales_i18n.rs`, `scripts/ci/tests/merqi_wave_e_locales.sh` and this document; shared wiring (`lib.rs`, `migrate.rs`, `all.rs`, `actions.json`, parity) landed in the integration pass |
| Negotiable | Outcome fixed by WVE.5.1–WVE.5.4; implementation settled as a closed eight-locale set, a tenant-scoped catalogue store with `catalogue_incomplete` gating and `dir="rtl"` for `ar`/`he` |
| Valuable | Enables all eight merqi.nl locales (English first, no locale deleted) to be planned, catalogued and rendered consistently with correct RTL direction, while live publication remains explicitly pending |
| Estimable | Baseline is the shipped `site.plan`/`site.publish`/`site.verify` seam and the signup locale set; files, tables, actions and local acceptance commands are named in Local implementation |
| Small | One work package (WP-M3), local source build-out only; one migration number 0257 and one action/store/test module pair; no live writes, no GitHub writes, no seed edits |
| Testable | Each scenario carries `@verify=WVE.5.<n>`; source-complete tests in `crates/actions/tests/locales_i18n.rs`; offline harness `scripts/ci/tests/merqi_wave_e_locales.sh` |

#### Definition of Done (per scenario)

| Scenario | Local evidence | Verify command | Result at completion |
|---|---|---|---|
| WVE.5.1 | Closed locale set and deterministic targets in `site::locale`/`site.plan`; test `wve_5_1_declared_locale_rows_plan_deterministic_targets` | `bash scripts/ci/tests/merqi_wave_e_locales.sh WVE.5.1` | exit 0 (local static harness); Rust verified in PR #3449 CI (`b9b96f9849`), deployed 2026-12-25 |
| WVE.5.2 | `i18n.catalog_set|get|list` + `i18n.locale_list` and `i18n_catalogue`/`i18n_catalogue_entry` key-complete gating; test `wve_5_2_key_complete_catalog_gating` | `bash scripts/ci/tests/merqi_wave_e_locales.sh WVE.5.2` | exit 0 (local static harness); Rust verified in PR #3449 CI (`b9b96f9849`), deployed 2026-12-25 |
| WVE.5.3 | `site.publish` emits `<html lang>` plus `dir="rtl"` for `ar`/`he`; test `wve_5_3_publish_emits_lang_and_rtl_dir` | `bash scripts/ci/tests/merqi_wave_e_locales.sh WVE.5.3` | exit 0 (local static harness); Rust verified in PR #3449 CI (`b9b96f9849`), deployed 2026-12-25 |
| WVE.5.4 | `site.plan` and `i18n.catalog_set` refuse unknown/upper-case locales naming the supported set; test `wve_5_4_unknown_and_uppercase_locales_refused`; live-pending honesty | `bash scripts/ci/tests/merqi_wave_e_locales.sh WVE.5.4` | exit 0 (local static harness); Rust verified in PR #3449 CI (`b9b96f9849`), deployed 2026-12-25 |

The live acceptance (authored and published localized pages through the shared `websites`
repository and a locale re-home from merqi.nl) remains `live-pending`; no scenario's live
clause is marked done here.
