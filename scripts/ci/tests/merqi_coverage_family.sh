#!/usr/bin/env bash
# WP-M6M2 — the read-only `coverage.*` family: `coverage.census`, `coverage.read`,
# `coverage.diff` over tenant rows plus compile-time embedded snapshots.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_coverage_family.sh COVR.1
#   bash scripts/ci/tests/merqi_coverage_family.sh COVR.2
#   bash scripts/ci/tests/merqi_coverage_family.sh COVR.3
#   bash scripts/ci/tests/merqi_coverage_family.sh        # runs all three scenarios
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: COVR.<n> ...` / `FAIL: COVR.<n> ...` line and exits non-zero on
# failure; unknown scenario exits 2. Negative fixtures mutate the real file contents in memory
# only and require each tampered source/store/test/doc/migration fixture to be refused for the
# intended reason.
#
# @verify=COVR.1 `coverage.census` is declared read-only in `crates/actions/src/coverage.rs`
#                 over tenant-bound reads in `crates/store/src/coverage.rs`, the compiled action
#                 registry and compile-time `include_str!` snapshots (no runtime filesystem read,
#                 no new table, migration 0262 absent, no raw write, closed input); integration
#                 wiring expectations are recorded for main thread; negative fixtures are refused.
# @verify=COVR.2 `coverage.read` reads one tenant project beside the embedded coverage record,
#                 architecture counts and latest tranche review, names every absent source in
#                 `unmeasured`, refuses unknown/foreign projects 404 and closed input 422; tests
#                 bind COVR.2 and negative fixtures are refused.
# @verify=COVR.3 `coverage.diff` compares declared tenant state with the embedded record by tranche
#                 number with observed match/differs/unrecorded/recorded-only counts, never
#                 invents a figure and reports criteria evaluation explicitly unmeasured; docs
#                 record the local build honestly with preflight pending and live-pending, plus
#                 the peer procedure `to create` lines; negative fixtures are refused.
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
import re
import sys
from pathlib import Path

ROOT = Path.cwd()
TAG = sys.argv[1]
if TAG not in ("COVR.1", "COVR.2", "COVR.3"):
    print(f"FAIL: {TAG} unknown scenario")
    raise SystemExit(2)

MIGRATION = "migrations/0262_m6_m2_coverage.sql"
ACT = "crates/actions/src/coverage.rs"
STORE = "crates/store/src/coverage.rs"
TESTS = "crates/actions/tests/coverage_family.rs"
DOC = "docs/plans/merqi/coverage-family.md"

OVERRIDES = {}


def read(rel, errors):
    if rel in OVERRIDES:
        return OVERRIDES[rel]
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        errors.append(f"{rel} is unreadable: {exc}")
        return ""


def exists(rel):
    return rel in OVERRIDES or (ROOT / rel).exists()


def has(text, pattern, flags=re.S):
    return re.search(pattern, text, flags) is not None


def require(errors, condition, message):
    if not condition:
        errors.append(message)


def code_only(text):
    return "\n".join(
        line for line in text.splitlines() if not line.lstrip().startswith("//")
    )


def action_decls(text):
    found = {}
    for match in re.finditer(r"#\[crate::action\((.*?)\)\]\s*async fn\s+(\w+)", text, re.S):
        decl, fn = match.group(1), match.group(2)
        name_match = re.search(r'name\s*=\s*"([^"]+)"', decl)
        if name_match:
            found[name_match.group(1)] = (decl, fn)
    return found


def fn_block(text, name):
    match = re.search(rf"async fn {re.escape(name)}\s*\(.*?\n\}}\n", text, re.S)
    return match.group(0) if match else ""


ACTIONS = ["coverage.census", "coverage.read", "coverage.diff"]
STORE_FUNCS = [
    "list_coverage_projects_tx",
    "get_coverage_project_tx",
    "get_coverage_programme_tx",
    "list_coverage_tranches_tx",
    "project_status_counts_tx",
    "tranche_state_counts_tx",
    "measured_status_counts_tx",
    "project_architecture_counts_tx",
    "latest_tranche_reviews_tx",
]
FORBIDDEN_LIVE = [
    (re.compile(r"(?i)\blive[_ -]?(?:verified|complete|completed|done|passed|adopted)\b"), "forbidden live claim"),
    (re.compile(r"(?i)\bclaimed\s*[:=]\s*true\b"), "forbidden live claim"),
    (re.compile(r"(?i)\blive_status\s*:\s*(?:done|live-verified|complete)\b"), "forbidden live status"),
    (re.compile(r"(?i)\bapproved_by\s*:"), "owner/approval row written"),
    (re.compile(r"(?i)\bSRO\s*:\s*[A-Za-z]"), "owner/SRO row written"),
]


def common_errors(act, store, tests, doc):
    errors = []
    if exists(MIGRATION):
        errors.append(f"{MIGRATION} must not exist: migration 0262 is not created (the coverage family adds no table)")
    for rel, text in ((ACT, act), (STORE, store)):
        if not text:
            continue
        code = code_only(text)
        require(errors, "#![forbid(unsafe_code)]" in text, f"{rel} must forbid unsafe code")
        require(errors, "unsafe" not in re.sub(r"forbid\(unsafe_code\)", "", code), f"{rel} must contain no unsafe block")
        require(
            errors,
            not re.search(r"\b(CREATE\s+TABLE|ALTER\s+TABLE|INSERT\s+INTO|UPDATE\s+[A-Za-z_]+\s+SET|DELETE\s+FROM|TRUNCATE\s+TABLE)\b", code),
            f"{rel} must be a read-only projection with no raw DDL/DML",
        )
    decls = action_decls(act)
    for name in ACTIONS:
        require(errors, name in decls, f"{ACT} must declare {name}")
        if name in decls:
            decl, fn = decls[name]
            for needle in (
                "version = 1",
                'kind = "internal"',
                'scopes = ["portfolio:read"]',
                "idempotent = true",
                'effect = "read"',
                'confirm = "none"',
                'tenancy = "tenant"',
            ):
                require(errors, needle in decl, f"{name} declaration must carry {needle}")
            body = fn_block(act, fn)
            require(errors, bool(body), f"{name} handler body must be present")
            require(errors, "ctx.tenant" in body, f"{name} must bind ctx.tenant")
            require(errors, "store::coverage::" in body, f"{name} must call the tenant-bound store::coverage reads")
    for struct in ("CoverageCensusIn", "CoverageReadIn", "CoverageDiffIn"):
        require(
            errors,
            has(act, rf"#\[serde\(deny_unknown_fields\)\]\s*pub struct {struct}\b"),
            f"{struct} must be a closed input (deny_unknown_fields)",
        )
    for function in STORE_FUNCS:
        require(errors, has(store, rf"pub async fn {function}\("), f"{STORE} must define pub async fn {function}")
        block = fn_block(store, function)
        if block:
            tenant_bound = "tenant_id = $1" in block or (
                "list_coverage_projects_tx(" in block and ", tenant," in block
            )
            require(errors, tenant_bound, f"{function} must bind the tenant explicitly")
    for needle in ("programme-coverage-snapshot-2026-12-22.json", "coverage-register.json", "data-entities.json", "include_str!("):
        require(errors, needle in act, f"{ACT} must embed {needle} at compile time")
    require(errors, "std::fs" not in act and "File::open" not in act and "read_to_string" not in act, f"{ACT} must not read repository files at runtime")
    require(errors, "crate::registry::registry()" in act, f"{ACT} must census actions from the compiled registry")
    require(errors, "@verify=COVR.1" in tests and "coverage.census" in tests, f"{TESTS} must bind @verify=COVR.1 and exercise coverage.census")
    # Integration wiring expectations recorded for the main thread.
    for needle in (
        "pub mod coverage;",
        "mod coverage_family;",
        "docs/design/data/actions.json",
        "main-thread wiring pending",
    ):
        require(errors, needle in doc, f"{DOC} must record wiring expectation {needle}")
    return errors


def check_covr1():
    errors = []
    act = read(ACT, errors)
    store = read(STORE, errors)
    tests = read(TESTS, errors)
    doc = read(DOC, errors)
    errors.extend(common_errors(act, store, tests, doc))
    for needle in (
        "coverage_record_sha256",
        "coverage_register_sha256",
        "data_entities_sha256",
        "source_sha256",
        "CoverageTableCensusOut",
    ):
        require(errors, needle in act, f"{ACT} must carry {needle}")
    for needle in (
        "project_status_counts_tx",
        "tranche_state_counts_tx",
        "measured_status_counts_tx",
        "with_measured_status",
        "empty",
    ):
        require(errors, needle in act, f"{ACT} census must use {needle}")
    return errors


def check_covr2():
    errors = []
    act = read(ACT, errors)
    store = read(STORE, errors)
    tests = read(TESTS, errors)
    doc = read(DOC, errors)
    errors.extend(common_errors(act, store, tests, doc))
    read_body = fn_block(act, "coverage_read")
    require(errors, bool(read_body), f"{ACT} must define coverage_read")
    for needle in (
        "store::coverage::get_coverage_project_tx",
        "coverage_record()",
        "record_project(",
        "store::coverage::project_architecture_counts_tx",
        "store::coverage::latest_tranche_reviews_tx",
        "unmeasured",
        "declared.measured_status:",
        "coverage_record:",
        "architecture_artifacts:",
        "tranche_review:",
        'resource_not_found("project")',
    ):
        require(errors, needle in read_body, f"coverage.read must carry {needle}")
    require(errors, "@verify=COVR.2" in tests and "coverage.read" in tests, f"{TESTS} must bind @verify=COVR.2 and exercise coverage.read")
    require(errors, "record.found" in tests or '["found"]' in tests, f"{TESTS} must assert record found/unfound honesty")
    return errors


def check_covr3():
    errors = []
    act = read(ACT, errors)
    store = read(STORE, errors)
    tests = read(TESTS, errors)
    doc = read(DOC, errors)
    errors.extend(common_errors(act, store, tests, doc))
    diff_body = fn_block(act, "coverage_diff")
    require(errors, bool(diff_body), f"{ACT} must define coverage_diff")
    for needle in (
        '"match"',
        '"differs"',
        "recorded_only",
        "missing_in_tenant_count",
        "entry_criteria_evaluation",
        "exit_criteria_evaluation",
        "never invents a figure",
        "declared_count",
        "recorded_count",
    ):
        require(errors, needle in diff_body or needle in act, f"coverage.diff must carry {needle}")
    require(errors, 'verdict: "unrecorded".to_owned()' in diff_body, "coverage.diff must classify an unrecorded project")
    require(errors, 'criteria_evaluation: "unmeasured".to_owned()' in diff_body, "coverage.diff must keep criteria_evaluation explicitly unmeasured")
    require(errors, "store::coverage::list_coverage_tranches_tx" in diff_body and "store::coverage::list_coverage_projects_tx" in diff_body, "coverage.diff must read tranche and project rows tenant-scoped")
    require(errors, "@verify=COVR.3" in tests and "coverage.diff" in tests, f"{TESTS} must bind @verify=COVR.3 and exercise coverage.diff")
    for needle in (
        "As an architecture or programme reviewer",
        "@verify=COVR.1",
        "@verify=COVR.2",
        "@verify=COVR.3",
        "INVEST",
        "Definition of Done",
        "preflight pending",
        "live-pending",
        "never inventing a figure",
        "coverage.census",
        "coverage.read",
        "coverage.diff",
        "PR-ARCH-03",
        "PR-ARCH-05",
        "to create",
    ):
        require(errors, needle in doc, f"{DOC} must record {needle}")
    for pattern, reason in FORBIDDEN_LIVE:
        require(errors, not pattern.search(doc), f"{DOC}: {reason}: {pattern.pattern}")
    return errors


def fail(errors):
    for message in errors:
        print(f"FAIL: {TAG} {message}")
    raise SystemExit(1)


def guard(errors):
    if errors:
        fail(errors)


if TAG == "COVR.1":
    def check():
        guard(check_covr1())
elif TAG == "COVR.2":
    def check():
        guard(check_covr2())
else:
    def check():
        guard(check_covr3())

check()
print(f"ok: {TAG} local source/tests/docs validated")

if TAG == "COVR.1":
    fixtures = [
        ("action wrong scope", ACT, lambda t: t.replace('scopes = ["portfolio:read"]', 'scopes = ["actions:read"]', 1), "scopes"),
        ("action open input", ACT, lambda t: t.replace("#[serde(deny_unknown_fields)]\n", "", 1), "closed input"),
        ("action drops include_str", ACT, lambda t: t.replace("include_str!(", "read_asset!("), "include_str!("),
        ("action runtime fs read", ACT, lambda t: t + "\nconst LEAK: &str = std::fs::read_to_string(\"x\").unwrap();\n", "must not read repository files at runtime"),
        ("store dropped tenant bind", STORE, lambda t: t.replace("tenant_id = $1", "tenant_id = tenant_id"), "bind the tenant"),
        ("store missing function", STORE, lambda t: t.replace("pub async fn latest_tranche_reviews_tx(", "async fn hidden_tranche_reviews_tx("), "latest_tranche_reviews_tx"),
        ("test dropped COVR.1 tag", TESTS, lambda t: t.replace("@verify=COVR.1", "@verify=COVR.9"), "@verify=COVR.1"),
        ("migration 0262 added", MIGRATION, lambda t: "CREATE TABLE coverage_cache (id uuid);\n", "migration 0262"),
        ("doc drops wiring expectation", DOC, lambda t: t.replace("pub mod coverage;", "// wiring removed"), "pub mod coverage;"),
    ]
elif TAG == "COVR.2":
    fixtures = [
        ("read drops unmeasured record", ACT, lambda t: t.replace("coverage_record: no embedded record entry", "record: no entry"), "coverage_record:"),
        ("read drops project 404", ACT, lambda t: t.replace('ActionError::resource_not_found("project")', "ActionError::internal()"), "resource_not_found"),
        ("read drops tenant store call", ACT, lambda t: t.replace("store::coverage::get_coverage_project_tx(", "hidden_project_get("), "get_coverage_project_tx"),
        ("store project read drops tenant", STORE, lambda t: t.replace("p.tenant_id = $1", "p.tenant_id = p.tenant_id"), "bind the tenant"),
        ("test dropped COVR.2 tag", TESTS, lambda t: t.replace("@verify=COVR.2", "@verify=COVR.9"), "@verify=COVR.2"),
    ]
else:
    fixtures = [
        ("diff criteria claimed measured", ACT, lambda t: t.replace('criteria_evaluation: "unmeasured".to_owned()', 'criteria_evaluation: "measured".to_owned()'), "criteria_evaluation"),
        ("diff drops unrecorded verdict", ACT, lambda t: t.replace('verdict: "unrecorded".to_owned()', 'verdict: "ok".to_owned()'), "unrecorded"),
        ("diff drops never-invents note", ACT, lambda t: t.replace("never invents a figure", "always guarantees"), "never invents a figure"),
        ("test dropped COVR.3 tag", TESTS, lambda t: t.replace("@verify=COVR.3", "@verify=COVR.9"), "@verify=COVR.3"),
        ("doc drops story", DOC, lambda t: t.replace("As an architecture or programme reviewer", "A reviewer"), "architecture or programme reviewer"),
        ("doc drops COVR tag", DOC, lambda t: t.replace("@verify=COVR.3", "@verify=COVR.9"), "@verify=COVR.3"),
        ("doc preflight pending upgraded", DOC, lambda t: t.replace("preflight pending", "preflight completed"), "preflight pending"),
        ("doc live-pending upgraded", DOC, lambda t: t.replace("live-pending", "live-verified"), "live claim"),
        ("doc procedure to-create dropped", DOC, lambda t: t.replace("PR-ARCH-05", "PR-ARCH-XX"), "PR-ARCH-05"),
        ("doc owner approval row injected", DOC, lambda t: t + "\napproved_by: someone\n", "owner/approval row"),
    ]

for label, rel, mutate, needle in fixtures:
    original = read(rel, [])
    mutated = mutate(original)
    if mutated == original:
        print(f"FAIL: {TAG} fixture '{label}' anchor absent in {rel}")
        raise SystemExit(1)
    OVERRIDES.clear()
    OVERRIDES[rel] = mutated
    try:
        if TAG == "COVR.1":
            errs = check_covr1()
        elif TAG == "COVR.2":
            errs = check_covr2()
        else:
            errs = check_covr3()
    finally:
        OVERRIDES.clear()
    text = " | ".join(errs)
    if not errs:
        print(f"FAIL: {TAG} fixture '{label}' was accepted")
        raise SystemExit(1)
    if needle.lower() not in text.lower():
        print(f"FAIL: {TAG} fixture '{label}' refused for the wrong reason: {text[:240]}")
        raise SystemExit(1)

print(f"ok: {TAG} negative fixtures refused")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  COVR.1 | COVR.2 | COVR.3) run_check "$scenario" ;;
  "")
    for id in COVR.1 COVR.2 COVR.3; do
      run_check "$id"
    done
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_coverage_family.sh COVR.1|COVR.2|COVR.3" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_coverage_family: FAIL" >&2
  exit 1
fi
