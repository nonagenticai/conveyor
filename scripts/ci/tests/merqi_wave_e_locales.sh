#!/usr/bin/env bash
# Wave E.5 — the remaining seven locales: local i18n catalogue, site locale rows and rtl dir.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_wave_e_locales.sh WVE.5.1
#   bash scripts/ci/tests/merqi_wave_e_locales.sh WVE.5.2
#   bash scripts/ci/tests/merqi_wave_e_locales.sh WVE.5.3
#   bash scripts/ci/tests/merqi_wave_e_locales.sh WVE.5.4
#   bash scripts/ci/tests/merqi_wave_e_locales.sh WVE.5    # runs all four scenarios
#   bash scripts/ci/tests/merqi_wave_e_locales.sh          # runs all four scenarios
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: WVE.5.<n> ...` / `FAIL: WVE.5.<n> ...` line and exits non-zero
# on failure; unknown scenario exits 2. Negative fixtures mutate the real file contents
# in-memory only and require each tampered migration/store/action/site/test/doc fixture to be
# refused for the intended reason.
#
# @verify=WVE.5.1 site.plan accepts the eight merqi.nl locales ar, de, en, es, fr, he, nl and pl
#                 as lower-case language tags and plans deterministic targets
#                 `<locale>/<route>/index.html` / `<locale>/index.html`; the closed locale set
#                 lives in crates/actions/src/site/locale.rs; tests bind WVE.5.1.
# @verify=WVE.5.2 migration 0257 defines i18n_locale, i18n_catalogue and i18n_catalogue_entry
#                 with ENABLE+FORCE RLS and tenant-composite FKs; i18n.catalog_set/get/list and
#                 i18n.locale_list gate key-completeness (missing required keys fail named
#                 catalogue_incomplete before any row is written) and publish with rtl for
#                 ar/he; tests bind WVE.5.2.
# @verify=WVE.5.3 site.publish emits `<html lang="<locale>"` plus `dir="rtl"` for the rtl
#                 locales ar/he while ltr locales carry only lang; tests bind WVE.5.3.
# @verify=WVE.5.4 site.plan and i18n.catalog_set refuse unknown and upper-case locales naming
#                 the supported eight-locale set with no catalogue row written; the doc keeps
#                 live_status live-pending with published pages and the websites repo pending;
#                 tests bind WVE.5.4.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import copy
import re
import sys
from pathlib import Path

ROOT = Path.cwd()
TAG = sys.argv[1]

MIGRATION = "migrations/0257_locale_catalog.sql"
STORE = "crates/store/src/i18n.rs"
ACTIONS = "crates/actions/src/i18n.rs"
SITE_LOCALE = "crates/actions/src/site/locale.rs"
SITE_PLAN = "crates/actions/src/site/plan.rs"
SITE_PUBLISH = "crates/actions/src/site/publish.rs"
TESTS = "crates/actions/tests/locales_i18n.rs"
DOC = "docs/plans/merqi/wave-e/locales.md"
HARNESS = "scripts/ci/tests/merqi_wave_e_locales.sh"

TABLES = ["i18n_locale", "i18n_catalogue", "i18n_catalogue_entry"]
LOCALE_CODES = ["ar", "de", "en", "es", "fr", "he", "nl", "pl"]
RTL_CODES = ["ar", "he"]
EXPECTED_ACTIONS = [
    "i18n.catalog_set",
    "i18n.catalog_get",
    "i18n.catalog_list",
    "i18n.locale_list",
]
STORE_FUNCTIONS = [
    "upsert_locale_tx",
    "get_locale_tx",
    "list_locales_tx",
    "upsert_catalogue_tx",
    "get_catalogue_tx",
    "list_catalogues_tx",
    "list_entries_tx",
]

DOC_FORBIDDEN_LIVE = [
    re.compile(r"(?i)live[_ ]?(?:status|run|acceptance)\s*[:=]\s*(?:done|complete|completed|passed|green|achieved)\b"),
    re.compile(r"(?i)\bclaimed\s*[:=]\s*true\b"),
    re.compile(r"(?i)\bwave e\b[^.\n]{0,40}\b(?:is|was)\s+(?:done|complete|completed)\b"),
    re.compile(r"(?i)\b(?:all|every) live (?:acts?|writes?|checks?) (?:are |were )?(?:done|complete|completed)\b"),
    re.compile(r"(?i)\bno live-pending\b"),
    re.compile(r"(?i)\bstatus\s*[:=]\s*`?(?:done|complete|completed|shipped|delivered)\b"),
]


def load():
    texts = {}
    for rel in (MIGRATION, STORE, ACTIONS, SITE_LOCALE, SITE_PLAN, SITE_PUBLISH, TESTS, DOC):
        path = ROOT / rel
        texts[rel] = path.read_text(encoding="utf-8") if path.is_file() else None
    return texts


def common_problems(t):
    problems = []
    missing = [rel for rel, text in t.items() if text is None or not text.strip()]
    if missing:
        return [f"{rel}: missing or empty local build-out file" for rel in missing]

    migration = t[MIGRATION]
    store = t[STORE]
    actions = t[ACTIONS]
    site_locale = t[SITE_LOCALE]
    site_plan = t[SITE_PLAN]
    site_publish = t[SITE_PUBLISH]
    tests = t[TESTS]
    doc = t[DOC]

    # ── migration ─────────────────────────────────────────────────────────────────────
    if "Expand-only" not in migration or "Forward only" not in migration:
        problems.append(f"{MIGRATION}: must state expand-only and forward-only")
    for table in TABLES:
        if f"CREATE TABLE {table} (" not in migration:
            problems.append(f"{MIGRATION}: CREATE TABLE {table} is missing")
        if f"ALTER TABLE {table} ENABLE ROW LEVEL SECURITY;" not in migration:
            problems.append(f"{MIGRATION}: {table} lacks ENABLE ROW LEVEL SECURITY")
        if f"ALTER TABLE {table} FORCE ROW LEVEL SECURITY;" not in migration:
            problems.append(f"{MIGRATION}: {table} lacks FORCE ROW LEVEL SECURITY")
        if f"CREATE POLICY tenant_isolation ON {table} FOR ALL" not in migration:
            problems.append(f"{MIGRATION}: {table} lacks tenant_isolation policy")
    if migration.count("USING (tenant_id = app_current_tenant())") < len(TABLES):
        problems.append(f"{MIGRATION}: every policy must scope USING on app_current_tenant()")
    if migration.count("WITH CHECK (tenant_id = app_current_tenant())") < len(TABLES):
        problems.append(f"{MIGRATION}: every policy must scope WITH CHECK on app_current_tenant()")
    if "tenant_id        uuid NOT NULL DEFAULT app_current_tenant()" not in migration:
        problems.append(f"{MIGRATION}: tenant_id default app_current_tenant() is missing")
    codes_sql = ", ".join(f"'{code}'" for code in LOCALE_CODES)
    if f"CHECK (code IN ({codes_sql}))" not in migration:
        problems.append(f"{MIGRATION}: i18n_locale must pin the eight-locale CHECK")
    if "CHECK (rtl = (code IN ('ar', 'he')))" not in migration:
        problems.append(f"{MIGRATION}: i18n_locale must pin rtl for ar/he")
    if (
        "FOREIGN KEY (tenant_id, locale_code)" not in migration
        or "REFERENCES i18n_locale (tenant_id, code)" not in migration
    ):
        problems.append(f"{MIGRATION}: i18n_catalogue.locale_code must use the tenant-composite FK")
    if (
        "FOREIGN KEY (tenant_id, catalogue_id)" not in migration
        or "REFERENCES i18n_catalogue (tenant_id, id)" not in migration
    ):
        problems.append(
            f"{MIGRATION}: i18n_catalogue_entry.catalogue_id must use the tenant-composite FK"
        )
    if "status <> 'published' OR (complete AND entry_count > 0)" not in migration:
        problems.append(f"{MIGRATION}: published catalogue must be key-complete by CHECK")
    if "UNIQUE (tenant_id, catalogue_key, locale_code)" not in migration:
        problems.append(f"{MIGRATION}: catalogue header unique (tenant_id, catalogue_key, locale_code) is missing")
    if "UNIQUE (tenant_id, catalogue_id, key)" not in migration:
        problems.append(f"{MIGRATION}: catalogue entry unique (tenant_id, catalogue_id, key) is missing")

    # ── store ─────────────────────────────────────────────────────────────────────────
    for function in STORE_FUNCTIONS:
        if f"pub async fn {function}" not in store:
            problems.append(f"{STORE}: pub async fn {function} is missing")
    if "tenant.as_uuid()" not in store:
        problems.append(f"{STORE}: store must bind tenant_id explicitly")
    for table in TABLES:
        if f"FROM {table}" not in store and f"INTO {table}" not in store and f"UPDATE {table}" not in store:
            problems.append(f"{STORE}: no statement touches {table}")
    for needle in (
        "ON CONFLICT (tenant_id, catalogue_key, locale_code) DO UPDATE",
        "DELETE FROM i18n_catalogue_entry",
        "ORDER BY key",
        "SUPPORTED_LOCALES",
        "RTL_LOCALES",
    ):
        if needle not in store:
            problems.append(f"{STORE}: lacks {needle!r}")

    # ── actions ───────────────────────────────────────────────────────────────────────
    for name in EXPECTED_ACTIONS:
        if f'name = "{name}"' not in actions:
            problems.append(f"{ACTIONS}: action {name} is missing")
    if actions.count("#[crate::action(") < len(EXPECTED_ACTIONS):
        problems.append(f"{ACTIONS}: fewer action declarations than expected")
    if 'kind = "internal"' not in actions:
        problems.append(f"{ACTIONS}: actions must be internal")
    if 'tenancy = "tenant"' not in actions:
        problems.append(f"{ACTIONS}: actions must be tenant-scoped")
    for needle in (
        "SUPPORTED_LOCALES",
        "RTL_LOCALES",
        "catalogue_incomplete",
        "unknown_locale",
        "invalid_locale",
        "required_keys",
        "is_rtl",
        "direction",
        "store::i18n::upsert_locale_tx",
        "store::i18n::list_locales_tx",
        "store::i18n::upsert_catalogue_tx",
        "store::i18n::get_catalogue_tx",
        "store::i18n::list_catalogues_tx",
        "store::i18n::list_entries_tx",
    ):
        if needle not in actions:
            problems.append(f"{ACTIONS}: lacks {needle!r}")
    supported_decl = re.search(
        r"SUPPORTED_LOCALES: \[&str; 8\] = \[(.*?)\];", site_locale, re.S
    )
    if not supported_decl:
        problems.append(f"{SITE_LOCALE}: SUPPORTED_LOCALES is missing")
    else:
        for code in LOCALE_CODES:
            if f'"{code}"' not in supported_decl.group(1):
                problems.append(f"{SITE_LOCALE}: supported locale set lacks {code!r}")
    rtl_decl = re.search(r"RTL_LOCALES: \[&str; 2\] = \[(.*?)\];", site_locale, re.S)
    if not rtl_decl:
        problems.append(f"{SITE_LOCALE}: RTL_LOCALES is missing")
    else:
        for code in RTL_CODES:
            if f'"{code}"' not in rtl_decl.group(1):
                problems.append(f"{SITE_LOCALE}: RTL_LOCALES lacks {code!r}")

    # ── site locale/plan/publish ─────────────────────────────────────────────────────
    for needle in (
        "SUPPORTED_LOCALES",
        "RTL_LOCALES",
        "pub fn valid_locale",
        "pub fn is_rtl",
        "pub fn direction",
        "pub fn target_path",
        'format!("{locale}/index.html")',
        'format!("{locale}/{route}/index.html")',
    ):
        if needle not in site_locale:
            problems.append(f"{SITE_LOCALE}: lacks {needle!r}")
    for needle in (
        "valid_locale(&row.locale)",
        "target_path(&page.path, &row.locale)",
        "invalid_locale",
        "unknown locale",
        "SUPPORTED_LOCALES",
    ):
        if needle not in site_plan:
            problems.append(f"{SITE_PLAN}: lacks {needle!r}")
    for needle in (
        "<html lang=",
        'dir=\\"rtl\\"',
        "is_rtl(locale)",
    ):
        if needle not in site_publish:
            problems.append(f"{SITE_PUBLISH}: lacks {needle!r}")

    # ── tests ─────────────────────────────────────────────────────────────────────────
    for index in range(1, 5):
        tag = f"@verify=WVE.5.{index}"
        if tag not in tests:
            problems.append(f"{TESTS}: missing {tag}")
    for needle in (
        "wve_5_1_",
        "wve_5_2_",
        "wve_5_3_",
        "wve_5_4_",
        "site.plan",
        "i18n.catalog_set",
        "catalogue_incomplete",
        'dir=\\"rtl\\"',
        "invalid_locale",
        "unknown_locale",
        "conveyor-locale",
    ):
        if needle not in tests:
            problems.append(f"{TESTS}: lacks {needle!r}")

    # ── doc ───────────────────────────────────────────────────────────────────────────
    for rel in (
        MIGRATION,
        STORE,
        ACTIONS,
        SITE_LOCALE,
        SITE_PLAN,
        SITE_PUBLISH,
        TESTS,
        HARNESS,
    ):
        if rel not in doc:
            problems.append(f"{DOC}: local build-out does not name {rel}")
    for table in TABLES:
        if table not in doc:
            problems.append(f"{DOC}: local build-out does not name table {table}")
    for name in EXPECTED_ACTIONS:
        if name not in doc:
            problems.append(f"{DOC}: local build-out does not name action {name}")
    for index in range(1, 5):
        if f"@verify=WVE.5.{index}" not in doc:
            problems.append(f"{DOC}: acceptance section lacks @verify=WVE.5.{index}")
    if "live_status: live-pending" not in doc:
        problems.append(f"{DOC}: frontmatter live_status must be 'live-pending'")
    if "live-pending" not in doc:
        problems.append(f"{DOC}: live-pending status must remain")
    for token in (
        "2026-12-22",
        "ruling 26",
        "no live writes",
        "no live state claimed",
        "websites",
        "catalogue_incomplete",
        "rtl",
        "ar, de, en, es, fr, he, nl, pl",
        "## Local implementation",
        "## Delivery item (BDD)",
        "As a ",
        "I want ",
        "so that ",
        "| Independent |",
        "| Negotiable |",
        "| Valuable |",
        "| Estimable |",
        "| Small |",
        "| Testable |",
        "Definition of Done",
        "runtime verdict is from pr #3449 ci",
        "deployed 2026-12-25",
    ):
        if token.lower() not in doc.lower():
            problems.append(f"{DOC}: local build-out record lacks {token!r}")
    for pattern in DOC_FORBIDDEN_LIVE:
        if pattern.search(doc):
            problems.append(f"{DOC}: forbidden live claim ({pattern.pattern})")
    return problems


def scenario_problems(tag, t):
    problems = common_problems(t)
    if any(t[rel] is None for rel in (MIGRATION, ACTIONS, SITE_LOCALE, SITE_PLAN, SITE_PUBLISH, TESTS, DOC)):
        return problems
    migration = t[MIGRATION]
    actions = t[ACTIONS]
    site_locale = t[SITE_LOCALE]
    site_plan = t[SITE_PLAN]
    site_publish = t[SITE_PUBLISH]
    tests = t[TESTS]
    doc = t[DOC]

    if tag == "WVE.5.1":
        for code in LOCALE_CODES:
            if f'"{code}"' not in site_locale:
                problems.append(f"{SITE_LOCALE}: WVE.5.1 needs supported locale {code!r}")
        if "fn target_path" not in site_locale:
            problems.append(f"{SITE_LOCALE}: WVE.5.1 needs target_path")
        if "valid_locale(&row.locale)" not in site_plan:
            problems.append(f"{SITE_PLAN}: WVE.5.1 must validate locale rows with valid_locale")
        if "target_path(&page.path, &row.locale)" not in site_plan:
            problems.append(f"{SITE_PLAN}: WVE.5.1 must plan targets with target_path")
        for target in (
            '"ar/index.html"',
            '"pl/index.html"',
            '"ar/about/index.html"',
        ):
            if target not in tests:
                problems.append(f"{TESTS}: WVE.5.1 target {target} is missing")
    elif tag == "WVE.5.2":
        for name in ("i18n.catalog_set", "i18n.catalog_get", "i18n.catalog_list", "i18n.locale_list"):
            if f'name = "{name}"' not in actions:
                problems.append(f"{ACTIONS}: WVE.5.2 needs action {name}")
        for needle in (
            "catalogue_incomplete",
            "required_keys",
            "required_keys",
            "complete",
            "is_rtl",
        ):
            if needle not in actions:
                problems.append(f"{ACTIONS}: WVE.5.2 needs {needle!r}")
        if 'status <> \'published\' OR (complete AND entry_count > 0)' not in migration:
            problems.append(f"{MIGRATION}: WVE.5.2 needs the published-complete CHECK")
        if "ON CONFLICT (tenant_id, catalogue_key, locale_code) DO UPDATE" not in t[STORE]:
            problems.append(f"{STORE}: WVE.5.2 needs the catalogue upsert")
        for needle in (
            "wve_5_2_",
            "catalogue_incomplete",
            "required_keys",
            "i18n.catalog_get",
            "i18n.catalog_list",
            "i18n.locale_list",
        ):
            if needle not in tests:
                problems.append(f"{TESTS}: WVE.5.2 needs {needle!r}")
    elif tag == "WVE.5.3":
        if 'dir=\\"rtl\\"' not in site_publish:
            problems.append(f'{SITE_PUBLISH}: WVE.5.3 needs dir=\\"rtl\\" emission')
        if "is_rtl(locale)" not in site_publish:
            problems.append(f"{SITE_PUBLISH}: WVE.5.3 needs is_rtl(locale)")
        rtl_decl_53 = re.search(
            r"RTL_LOCALES: \[&str; 2\] = \[(.*?)\];", site_locale, re.S
        )
        if not rtl_decl_53 or not all(f'"{code}"' in rtl_decl_53.group(1) for code in RTL_CODES):
            problems.append(f"{SITE_LOCALE}: WVE.5.3 needs RTL_LOCALES ar/he")
        for needle in (
            'wve_5_3_',
            '<html lang=\\"ar\\" dir=\\"rtl\\">',
            '<html lang=\\"he\\" dir=\\"rtl\\">',
            '<html lang=\\"en\\">',
            'conveyor-locale',
        ):
            if needle not in tests:
                problems.append(f"{TESTS}: WVE.5.3 needs {needle!r}")
    elif tag == "WVE.5.4":
        for needle in ("unknown_locale", "invalid_locale"):
            if needle not in actions:
                problems.append(f"{ACTIONS}: WVE.5.4 needs {needle!r}")
        if "invalid_locale" not in site_plan:
            problems.append(f"{SITE_PLAN}: WVE.5.4 needs invalid_locale refusal")
        if "unknown locale" not in site_plan:
            problems.append(f"{SITE_PLAN}: WVE.5.4 needs the unknown-locale detail")
        for needle in (
            "wve_5_4_",
            "unknown_locale",
            "invalid_locale",
            '"EN"',
            '"zz"',
        ):
            if needle not in tests:
                problems.append(f"{TESTS}: WVE.5.4 needs {needle!r}")
        for token in ("live-pending", "no live state claimed", "websites"):
            if token not in doc:
                problems.append(f"{DOC}: WVE.5.4 needs {token!r}")
    return problems


def fixture_mutations(tag):
    if tag == "WVE.5.1":
        return [
            (
                "supported locale dropped",
                lambda t: t.__setitem__(
                    SITE_LOCALE,
                    t[SITE_LOCALE].replace('"pl"', '"xx"', 1),
                ),
                "supported locale set lacks",
            ),
            (
                "target_path dropped from plan",
                lambda t: t.__setitem__(
                    SITE_PLAN,
                    t[SITE_PLAN].replace("target_path(&page.path, &row.locale)", "route_of(&page.path, &row.locale)", 1),
                ),
                "target_path",
            ),
        ]
    if tag == "WVE.5.2":
        return [
            (
                "catalog_set action dropped",
                lambda t: t.__setitem__(
                    ACTIONS,
                    t[ACTIONS].replace('name = "i18n.catalog_set"', 'name = "i18n.catalog_bad"', 1),
                ),
                "i18n.catalog_set",
            ),
            (
                "catalogue_incomplete code dropped",
                lambda t: t.__setitem__(
                    ACTIONS,
                    t[ACTIONS].replace("catalogue_incomplete", "catalogue_bad"),
                ),
                "catalogue_incomplete",
            ),
        ]
    if tag == "WVE.5.3":
        return [
            (
                "rtl dir emission dropped",
                lambda t: t.__setitem__(
                    SITE_PUBLISH,
                    t[SITE_PUBLISH].replace('dir=\\"rtl\\"', 'dir=\\"ltr\\"'),
                ),
                "rtl",
            ),
            (
                "is_rtl binding dropped",
                lambda t: t.__setitem__(
                    SITE_PUBLISH,
                    t[SITE_PUBLISH].replace("is_rtl(locale)", "false", 1),
                ),
                "is_rtl",
            ),
        ]
    if tag == "WVE.5.4":
        return [
            (
                "unknown_locale refusal dropped",
                lambda t: t.__setitem__(
                    ACTIONS,
                    t[ACTIONS].replace("unknown_locale", "bad_locale"),
                ),
                "unknown_locale",
            ),
            (
                "plan invalid_locale dropped",
                lambda t: t.__setitem__(
                    SITE_PLAN,
                    t[SITE_PLAN].replace("invalid_locale", "bad_locale"),
                ),
                "invalid_locale",
            ),
            (
                "live_status claimed done",
                lambda t: t.__setitem__(
                    DOC,
                    t[DOC].replace("live_status: live-pending", "live_status: done", 1),
                ),
                "live_status must be",
            ),
        ]
    return []


def main():
    texts = load()
    base = scenario_problems(TAG, texts)
    if base:
        for problem in base:
            print(f"FAIL: {TAG} {problem}")
        return 1
    baseline = "\n".join(base).lower()
    refused = 0
    errors = []
    for name, mutate, expected in fixture_mutations(TAG):
        mutated = copy.deepcopy(texts)
        mutate(mutated)
        problems = scenario_problems(TAG, mutated)
        joined = "\n".join(problems)
        if not problems:
            errors.append(f"negative fixture accepted: {name}")
            continue
        new = joined.lower()
        if expected.lower() not in new:
            errors.append(
                f"negative fixture {name!r} failed for the wrong reason (expected {expected!r}, got: {joined[:200]})"
            )
            continue
        if new == baseline:
            errors.append(f"negative fixture {name!r} added no new problem")
            continue
        refused += 1
    if errors:
        for error in errors:
            print(f"FAIL: {TAG} {error}")
        return 1
    messages = {
        "WVE.5.1": "site.plan accepts the eight merqi.nl locales as lower-case tags with deterministic targets; closed locale set in site::locale",
        "WVE.5.2": "i18n locale catalogue migration 0257, store and i18n.catalog_set|get|list + i18n.locale_list with key-complete gating (catalogue_incomplete) and rtl for ar/he",
        "WVE.5.3": "site.publish emits html lang plus dir=rtl for ar/he (ltr locales carry only lang) with the locale/route/plan markers",
        "WVE.5.4": "unknown and upper-case locales refused naming the supported set by site.plan and i18n.catalog_set with no row written; live-pending doc honesty",
    }
    print(
        f"ok: {TAG} {messages.get(TAG, '')} ; {refused} negative fixtures refused"
    )
    return 0


sys.exit(main())
PY
  then
    fail=1
  fi
}

case "$scenario" in
  WVE.5.1 | WVE.5.2 | WVE.5.3 | WVE.5.4)
    run_check "$scenario"
    ;;
  WVE.5 | "")
    run_check WVE.5.1
    run_check WVE.5.2
    run_check WVE.5.3
    run_check WVE.5.4
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_wave_e_locales.sh [WVE.5.1|WVE.5.2|WVE.5.3|WVE.5.4|WVE.5]" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_wave_e_locales: FAIL" >&2
  exit 1
fi
