#!/usr/bin/env bash
# conveyor#3147 — C-U1 capability catalogue, domain vocabulary 9→7, DB-truth rows and
# capabilities.portfolio.
#
# One scenario per @verify id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_capability_catalogue.sh CU1.1
#   ...
#   bash scripts/ci/tests/arch_capability_catalogue.sh CU1.12
# Reads committed files only: no network, no clock, no database. The Rust tests named below are
# checked as source; the Postgres suites run in CI.
#
# @verify=CU1.1  migration 0268 seeds the seven default domains and remaps every capability
#                without loss, restoring FORCE RLS.
# @verify=CU1.2  each legacy domain maps to its corrected new domain.
# @verify=CU1.3  the trigger ensures defaults only and chooses organisation_governance (or the
#                tenant's first domain).
# @verify=CU1.4  a prior-release lazy ensure of the nine codes stays runnable after 0268.
# @verify=CU1.5  tenant custom and renamed domains survive; unreferenced legacy rows are deleted;
#                no CHECK freezes the code set.
# @verify=CU1.6  DOMAIN_CODES, the store fallback and STARTER_CAPABILITIES carry the seven-code
#                mapping in the same PR.
# @verify=CU1.7  no catalogue seed file or importer exists — the database is the truth.
# @verify=CU1.8  the 24 active capabilities C-01…C-24 are created through
#                capabilities.create and published through capabilities.publish; C-11 is active
#                (opened with M3 on 2026-12-27, DEC-M3-DEFERRAL).
# @verify=CU1.9  a tenant edit through capabilities.update survives and no seed path overwrites it.
# @verify=CU1.10 seed/capability.json stays separate: 20 rows, source_note names 20, no catalogue_id.
# @verify=CU1.11 capabilities.get returns the catalogue links for an active row.
# @verify=CU1.12 capabilities.portfolio aggregates delivery by C-ID over existing rows and trace
#                links, reports unlinked items as unlinked, and all action mirrors are updated.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
if [ -z "$scenario" ]; then
  echo "usage: bash scripts/ci/tests/arch_capability_catalogue.sh CU1.{1..12}" >&2
  exit 2
fi

python3 -I - "$scenario" <<'PY'
import json
import re
import subprocess
import sys
from pathlib import Path

scenario = sys.argv[1]
root = Path.cwd()
errors: list[str] = []


def check(condition: bool, message: str) -> None:
    if not condition:
        errors.append(message)


def read(path: str) -> str:
    target = root / path
    if not target.is_file():
        errors.append(f"{path} is missing")
        return ""
    return target.read_text(encoding="utf-8")


SCENARIOS = [f"CU1.{n}" for n in range(1, 13)]
if scenario not in SCENARIOS:
    print(f"FAIL: unknown scenario {scenario}; expected one of {', '.join(SCENARIOS)}")
    sys.exit(2)

MIGRATION = "migrations/0288_capability_domain_vocabulary.sql"
STORE_DOMAIN = "crates/store/src/capability_domain.rs"
STORE_CAP = "crates/store/src/capability.rs"
STORE_PROV = "crates/store/src/provisioning.rs"
STORE_PORTFOLIO = "crates/store/src/capability_portfolio.rs"
STORE_TEST = "crates/store/tests/capability_domain_vocabulary.rs"
ACTION_CAP = "crates/actions/src/capability/capabilities.rs"
ACTION_PORTFOLIO = "crates/actions/src/capability/portfolio.rs"
ACTION_VIEWS = "crates/actions/src/capability/views.rs"
CATALOGUE_TEST = "crates/actions/tests/capability_catalogue.rs"
PORTFOLIO_TEST = "crates/actions/tests/capability_portfolio.rs"
FIXTURE = "crates/actions/tests/fixtures/capability_portfolio_v1.json"

SEVEN = [
    "strategy_architecture",
    "programme_benefits",
    "organisation_governance",
    "delivery_operations",
    "market_content",
    "measurement_data",
    "platform_tools",
]
SEVEN_LABELS = [
    "Strategy & architecture",
    "Programme & benefits",
    "Organisation & governance",
    "Delivery & operations",
    "Market & content",
    "Measurement & data",
    "Platform & tools",
]
LEGACY_NINE = [
    "content",
    "website",
    "marketing",
    "sales_crm",
    "fulfilment",
    "conversation",
    "research",
    "money",
    "operations",
]
CORRECTED_MAP = {
    "content": "market_content",
    "website": "market_content",
    "marketing": "market_content",
    "sales_crm": "market_content",
    "operations": "organisation_governance",
    "fulfilment": "delivery_operations",
    "conversation": "platform_tools",
    "research": "measurement_data",
    "money": "measurement_data",
}
STARTER_MAP = [
    ("content", "market_content"),
    ("website", "market_content"),
    ("marketing", "market_content"),
    ("sales_crm", "market_content"),
    ("fulfilment", "delivery_operations"),
    ("conversation", "platform_tools"),
    ("research_insight", "measurement_data"),
    ("money", "measurement_data"),
    ("operations_governance", "organisation_governance"),
]
ACTIVE_CATALOGUE = [f"C-{n:02d}" for n in range(1, 25)]


def strip_sql_comments(sql: str) -> str:
    return "\n".join(line.split("--", 1)[0] for line in sql.splitlines())


if scenario == "CU1.1":
    sql = read(MIGRATION)
    check(bool(sql), "migration 0268 is missing")
    check("FROM tenant t" in sql, "0268 must seed the defaults for every tenant row")
    check("CROSS JOIN (VALUES" in sql and "ON CONFLICT (tenant_id, code) DO NOTHING" in sql,
          "0268 must insert the seven defaults with ON CONFLICT DO NOTHING")
    for code, label in zip(SEVEN, SEVEN_LABELS):
        check(f"'{code}'" in sql and f"'{label}'" in sql, f"default domain {code} / {label} is not seeded")
    check("UPDATE capability c" in sql and "SET domain_id = nd.id" in sql,
          "0268 must remap capability.domain_id")
    for table in ("capability", "capability_domain"):
        check(re.search(rf"ALTER TABLE {table}\s+NO FORCE ROW LEVEL SECURITY;", sql) is not None,
              f"0268 must lift FORCE on {table} for the data move")
        check(re.search(rf"ALTER TABLE {table}\s+FORCE ROW LEVEL SECURITY;", sql) is not None,
              f"0268 must restore FORCE on {table}")
    restore = re.search(r"ALTER TABLE capability\s+FORCE ROW LEVEL SECURITY;", sql)
    check(restore is not None and restore.start() > sql.find("DELETE FROM capability_domain"),
          "FORCE must be restored after the data move")
    test = read(STORE_TEST)
    check("fresh_at(225)" in test, "the migration test must start from the prior schema (fresh_at(225))")
    check("raw_sql(MIGRATION)" in test, "the migration test must execute 0268 as the owner")
    check("loses no capability" in test and "count(*)" in test,
          "the test must assert the capability count is unchanged")
    check("ensure_capability_domains_tx" in test,
          "the test must prove capability_domains.list returns the seven defaults")

elif scenario == "CU1.2":
    sql = read(MIGRATION)
    found = dict(re.findall(r"WHEN '([a-z_]+)'\s+THEN '([a-z_]+)'", sql))
    check(found == CORRECTED_MAP,
          f"the included 9→7 map differs: wanted {CORRECTED_MAP}, found {found}")
    check(set(found.values()) <= set(SEVEN), "every map target must be one of the seven defaults")
    test = read(STORE_TEST)
    for old, new in CORRECTED_MAP.items():
        check(old in test and new in test, f"the mapping test must cover {old} → {new}")
    check("each_legacy_domain_maps_to_its_corrected_new_domain" in test,
          "the CU1.2 test scenario is missing")

elif scenario == "CU1.3":
    sql = read(MIGRATION)
    match = re.search(
        r"CREATE OR REPLACE FUNCTION ensure_capability_default_domain\(\) RETURNS trigger(.*?)\$\$;",
        sql,
        re.S,
    )
    check(match is not None, "the trigger function ensure_capability_default_domain is not replaced")
    body = match.group(1) if match else ""
    check("IF NEW.domain_id IS NULL THEN" in body, "the trigger must act only when domain_id is absent")
    check("INSERT INTO capability_domain" in body and "ON CONFLICT (tenant_id, code) DO NOTHING" in body,
          "the trigger must ensure defaults only, never overwrite tenant rows")
    for code in SEVEN:
        check(f"'{code}'" in body, f"the trigger does not ensure default {code}")
    check("ORDER BY (code = 'organisation_governance') DESC, code" in body,
          "the trigger must choose organisation_governance, falling back to the first domain by code")
    check("LIMIT 1" in body, "the trigger's fallback must select one domain")
    check("DELETE" not in body, "the trigger must not delete tenant domain rows")
    check("DROP TRIGGER" not in sql, "the trigger attachment stays unchanged")
    test = read(STORE_TEST)
    check("trigger_ensures_defaults_only_and_chooses_the_fallback_domain" in test,
          "the CU1.3 trigger scenario is missing")
    check("organisation_governance" in test and "brand_voice" in test,
          "the trigger test must prove default fallback and custom-code preservation")

elif scenario == "CU1.4":
    sql = read(MIGRATION)
    plain = strip_sql_comments(sql)
    check(re.search(r"\bCHECK\b", plain) is None, "0268 must not add a CHECK freezing the code set")
    check(re.search(r"\bDROP\s+(TABLE|COLUMN)\b", plain, re.I) is None,
          "0268 must be expand-only (no table/column drop)")
    check(re.search(r"\bRENAME\b", plain, re.I) is None, "0268 must not rename schema objects")
    check("NO FORCE ROW LEVEL SECURITY;" in plain, "0268 must lift FORCE for its data move")
    test = read(STORE_TEST)
    check("prior_release_lazy_ensure_of_the_nine_codes_still_runs" in test,
          "the CU1.4 prior-release lazy-ensure test is missing")
    for code in LEGACY_NINE:
        check(f'("{code}",' in test or f'"{code}"' in test,
              f"the prior-release test must exercise legacy code {code}")
    check("ON CONFLICT (tenant_id, code) DO NOTHING" in test,
          "the test must replay the prior release's idempotent insert")
    check("16" in test, "the test must assert the nine codes are re-ensured alongside the seven")

elif scenario == "CU1.5":
    sql = read(MIGRATION)
    plain = strip_sql_comments(sql)
    match = re.search(
        r"DELETE FROM capability_domain d\s+WHERE d\.code IN \(([^)]*)\)\s+AND NOT EXISTS \(\s*SELECT 1 FROM capability c WHERE c\.domain_id = d\.id\s*\)",
        sql,
        re.S,
    )
    check(match is not None, "the legacy-row delete must carry NOT EXISTS on capability references")
    deleted = set(re.findall(r"'([a-z_]+)'", match.group(1))) if match else set()
    check(deleted == set(LEGACY_NINE), f"the delete list must be the nine legacy codes, found {sorted(deleted)}")
    check("UPDATE capability_domain" not in plain, "0268 must not rewrite tenant domain labels")
    check(re.search(r"\bCHECK\b", plain) is None, "no CHECK may freeze the capability_domain code set")
    test = read(STORE_TEST)
    check("custom_and_renamed_domains_survive_while_unreferenced_legacy_rows_are_deleted" in test,
          "the CU1.5 scenario is missing")
    check("brand_voice" in test and "Market & Story" in test,
          "the test must prove a custom code and a renamed default survive")
    check("legacy_left" in test and "pg_constraint" in test and "tenant_extra" in test,
          "the test must prove legacy rows are deleted and the code set is open")

elif scenario == "CU1.6":
    domain = read(STORE_DOMAIN)
    match = re.search(r"pub const DOMAIN_CODES: \[\(&str, &str\); 7\] = \[(.*?)\];", domain, re.S)
    check(match is not None, "DOMAIN_CODES must be the seven-entry default seed set")
    pairs = re.findall(r'\("([^"]+)",\s*"([^"]+)"\)', match.group(1)) if match else []
    check([code for code, _ in pairs] == SEVEN, f"DOMAIN_CODES codes are {pairs}")
    check([label for _, label in pairs] == SEVEN_LABELS, f"DOMAIN_CODES labels are {pairs}")
    check("ORDER BY (code = 'organisation_governance') DESC, code" in domain,
          "the store's default-domain helper must pick organisation_governance, else the first code")
    check("pub async fn default_domain_id_tx" in domain, "default_domain_id_tx is missing")
    cap = read(STORE_CAP)
    check(cap.count("default_domain_id_tx") >= 2,
          "both create_capability_tx and import_capability_tx must use the seven-code fallback")
    check('"operations"' not in cap, "capability.rs must not still hard-code the operations fallback")
    prov = read(STORE_PROV)
    starters = re.findall(
        r'StarterCapability\s*\{\s*code:\s*"([^"]+)",\s*label:\s*"[^"]*",\s*domain:\s*"([^"]+)"',
        prov,
        re.S,
    )
    check(starters == STARTER_MAP, f"starter codes/domains differ: {starters}")
    for code, domain_code in starters:
        check(domain_code in SEVEN, f"starter {code} maps outside the seven defaults: {domain_code}")
    test = read(STORE_TEST)
    check("DOMAIN_CODES" in test and "STARTER_CAPABILITIES" in test and "fallback_probe" in test,
          "the store fallback/starter test is missing")

elif scenario == "CU1.7":
    check(not (root / "seed/capability-catalogue.json").exists(),
          "seed/capability-catalogue.json must not exist")
    seeds = read("seed/capability.json")
    check(bool(seeds), "seed/capability.json must remain")
    for base in ["crates", "apps", "seed", "scripts"]:
        for path in sorted((root / base).rglob("*")):
            if not path.is_file():
                continue
            if path.name == "arch_capability_catalogue.sh":
                continue
            if "tests" in path.parts or path.suffix in {".png", ".jpg", ".jpeg", ".gif", ".webp"}:
                continue
            try:
                text = path.read_text(encoding="utf-8")
            except UnicodeDecodeError:
                continue
            check("capability-catalogue" not in text,
                  f"{path.relative_to(root)} names a catalogue seed path")
    cap = read(STORE_CAP)
    match = re.search(r"pub struct CapabilityImport \{(.*?)\n\}", cap, re.S)
    check(match is not None, "CapabilityImport is missing")
    block = match.group(1) if match else ""
    for field in ("domain", "owner_role", "catalogue_id"):
        check(field not in block, f"CapabilityImport must not be extended with {field}")
    check("catalogue_id" not in cap, "import_capability_tx must have no catalogue branch")
    check("seed/capability.json" in cap, "the agent-capability importer stays documented on seed/capability.json")
    seed = read("crates/store/src/seed.rs")
    check("seed/capability.json" in seed and "capability-catalogue" not in seed,
          "the seed module reads only the agent-capability vocabulary")
    test = read(CATALOGUE_TEST)
    check("no_catalogue_seed_or_importer_exists" in test,
          "the CU1.7 no-catalogue-seed test is missing")

elif scenario == "CU1.8":
    test = read(CATALOGUE_TEST)
    block_match = re.search(r"const CATALOGUE: \[CatalogueDefinition; 24\] = \[(.*?)\n\];", test, re.S)
    check(block_match is not None, "the 24-row catalogue test fixture is missing")
    codes = re.findall(r'code: "(C-\d\d)"', block_match.group(1)) if block_match else []
    check(sorted(codes) == sorted(ACTIVE_CATALOGUE),
          f"the catalogue fixture must be the 24 active C-IDs, found {sorted(codes)}")
    check("C-11" in codes, "C-11 is active (M3 opened 2026-12-27) and must be in the active set")
    check('capabilities.create' in test and '"capabilities.publish"' in test,
          "the test must create and publish through the capability actions")
    check("approvals.decide" in test, "publish must pass the human gate")
    check('"catalogue_id": "business"' in test, "created rows carry meta.catalogue_id='business'")
    check("C-11" in test and "is an active row" in test, "the test must prove C-11 is an active row")
    cap = read(ACTION_CAP)
    for name in ("capabilities.create", "capabilities.publish", "capabilities.list", "capabilities.get"):
        check(f'name = "{name}"' in cap, f"action {name} is not registered")
    views = read(ACTION_VIEWS)
    check("pub meta: Option<Value>" in views and "pub domain_id: Option<Uuid>" in views,
          "capabilities.create must accept metadata and a domain")

elif scenario == "CU1.9":
    test = read(CATALOGUE_TEST)
    check("a_tenant_edit_through_update_survives_and_no_seed_path_overwrites_it" in test,
          "the CU1.9 scenario test is missing")
    check('"capabilities.update"' in test and "capabilities.update:" in test,
          "the test must edit through capabilities.update")
    check("seed_catalogue" in test and "no seed path overwrites" in test,
          "the test must prove no seed path overwrites the edited row")
    cap = read(STORE_CAP)
    check("catalogue_id" not in cap, "import_capability_tx must not write catalogue rows")
    seeds = json.loads(read("seed/capability.json"))
    codes = {row["code"] for row in seeds["capabilities"]}
    check(not (codes & set(ACTIVE_CATALOGUE)),
          "the agent-capability seed must not carry catalogue C-IDs")
    action = read(ACTION_CAP)
    check('name = "capabilities.update"' in action, "capabilities.update is not registered")

elif scenario == "CU1.10":
    raw = read("seed/capability.json")
    document = json.loads(raw)
    rows = document["capabilities"]
    check(len(rows) == 20, f"seed/capability.json must carry 20 rows, found {len(rows)}")
    note = document["source_note"]
    check("20" in note and "18 capability" not in note, f"source_note must name 20 rows: {note}")
    for row in rows:
        check(not str(row["code"]).startswith("C-"), f"agent row {row['code']} must not be a C-ID")
        check("catalogue_id" not in (row.get("meta") or {}),
              f"agent row {row['code']} must carry no catalogue_id")
    check("catalogue_id" not in raw, "seed/capability.json must stay separate from the catalogue")

elif scenario == "CU1.11":
    views = read(ACTION_VIEWS)
    check("pub domain: Option<DomainOut>" in views and "pub catalogue: Option<CapabilityCatalogueOut>" in views,
          "CapabilityDetailOut must carry domain and catalogue links")
    for field in ("owner_role", "value_stream_stages", "goals", "principles", "projects"):
        check(f"pub {field}:" in views, f"CapabilityCatalogueOut lacks {field}")
    action = read(ACTION_CAP)
    check("catalogue_links_tx" in action and "get_capability_domain_tx" in action,
          "capabilities.get must resolve the domain and catalogue links")
    test = read(CATALOGUE_TEST)
    check("capabilities_get_returns_the_catalogue_links_for_an_active_row" in test,
          "the CU1.11 scenario test is missing")
    for needle in ('"capabilities.get"', '["catalogue"]["owner_role"]',
                   '["catalogue"]["value_stream_stages"]', '["catalogue"]["goals"]',
                   '["catalogue"]["principles"]', '["catalogue"]["projects"]',
                   '["domain"]["code"]'):
        check(needle in test, f"the CU1.11 test does not assert {needle}")

elif scenario == "CU1.12":
    action = read(ACTION_PORTFOLIO)
    check('name = "capabilities.portfolio"' in action and 'effect = "read"' in action,
          "the capabilities.portfolio read action is missing")
    check('scopes = ["capabilities:read"]' in action, "capabilities.portfolio must be a tenant read")
    store = read(STORE_PORTFOLIO)
    check("PORTFOLIO_SCHEMA_VERSION" in store and "capability-portfolio/v1" in store,
          "the portfolio output schema version pin is missing")
    check("meta->>'catalogue_id' = 'business'" in store, "portfolio must aggregate the catalogue rows by C-ID")
    for table in ("project", "architecture_contract", "benefit_profile", "benefit_link", "proof", "trace_link"):
        check(table in store, f"portfolio must read existing table {table}")
    check("unlinked" in store and "UnlinkedPortfolio" in store,
          "portfolio must report unlinked rows as unlinked")

    fixture = json.loads(read(FIXTURE))
    check(fixture.get("schema_version") == "capability-portfolio/v1",
          "the frozen fixture must carry the version pin")
    check("unlinked" in fixture.get("expected", {}), "the frozen fixture must pin the unlinked output")
    test = read(PORTFOLIO_TEST)
    check("capabilities_portfolio_aggregates_by_c_id_and_reports_unlinked_items" in test,
          "the CU1.12 scenario test is missing")
    check("fixtures/capability_portfolio_v1.json" in test,
          "the portfolio test must load the frozen fixture")

    # The action mirrors: registry invariants (EXPECTED, api count, parity sample, actions.json),
    # served-spec lock, walk census/exemption and grounding.
    result = subprocess.run(
        [sys.executable, "-I", "scripts/check-registry-invariants.py", "--root", ".", "--check"],
        capture_output=True,
        text=True,
    )
    check(result.returncode == 0, f"registry invariants fail: {result.stdout}{result.stderr}")
    actions_dump = json.loads(read("docs/design/data/actions.json"))
    check("capabilities.portfolio" in actions_dump["actions"], "actions.json lacks capabilities.portfolio")
    parity = read("crates/actions/tests/parity_http_mcp.rs")
    check('plain("capabilities.portfolio"' in parity, "parity_http_mcp lacks the portfolio sample")
    check("sample.deterministic = true;" in parity, "the portfolio parity sample must be deterministic")
    lock = json.loads(read("served-spec.lock.json"))
    operation = "POST /api/actions/capabilities.portfolio/invocations"
    check(operation in lock["operations"], "served-spec.lock.json lacks the portfolio operation")
    check(bool(re.fullmatch(r"[0-9a-f]{64}", lock["operations"].get(operation, ""))),
          "the portfolio lock hash is not a sha256")
    census = json.loads(read("docs/evidence/walk-census.json"))
    check(any(row["name"] == "capabilities.portfolio" for row in census["actions"]),
          "walk-census.json lacks capabilities.portfolio")
    exemptions = json.loads(read("docs/evidence/walk-exemptions.json"))
    entry = next((row for row in exemptions["exemptions"]
                  if row.get("surface") == "capabilities.portfolio"), None)
    check(entry is not None and entry.get("signer") and entry.get("expires"),
          "walk-exemptions.json lacks a signed, dated exemption for capabilities.portfolio")
    grounding = subprocess.run(
        [sys.executable, "-I", "scripts/ci/walk-grounding-check.py", "--actions",
         "--served", "served-spec.lock.json"],
        capture_output=True,
        text=True,
    )
    check(grounding.returncode == 0, f"walk grounding fails: {grounding.stdout}{grounding.stderr}")

if errors:
    for message in errors:
        print(f"FAIL: {scenario}: {message}")
    sys.exit(1)
print(f"ok: {scenario} — arch_capability_catalogue")
PY
