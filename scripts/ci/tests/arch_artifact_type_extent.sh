#!/usr/bin/env bash
# WP-EXTENT — TOGAF chart core-vs-extension extent on diagram `artifact_type` rows.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_artifact_type_extent.sh EXTENT.1
#   bash scripts/ci/tests/arch_artifact_type_extent.sh EXTENT.2
#   bash scripts/ci/tests/arch_artifact_type_extent.sh EXTENT.3
#   bash scripts/ci/tests/arch_artifact_type_extent.sh        # runs all three scenarios
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: EXTENT.<n> ...` / `FAIL: EXTENT.<n> ...` line and exits
# non-zero on failure; unknown scenario exits 2. Negative fixtures mutate the real file
# contents in memory only and require each tampered migration/store/helper/action/test/doc
# fixture to be refused for the intended reason.
#
# @verify=EXTENT.1 migration 0263 adds the nullable diagram-only chart_extent column with the
#                 named artifact_type_chart_extent_check (NULL allowed; only diagram rows carry
#                 core | extension), backfills the 13 core and 6 extension diagram keys under
#                 NO FORCE RLS with FORCE restored, leaves the 20 unclassified diagrams and all
#                 non-diagrams NULL, is expand-only and idempotent; negative fixtures (weakened
#                 check, dropped diagram guard, dropped NO FORCE/FORCE, destructive DROP,
#                 unevidenced key classified, non-idempotent add/backfill, NOT NULL default)
#                 are refused.
# @verify=EXTENT.2 seed_standard_tx carries the grounded extent on all 64 rows (13 core, 6
#                 extension, 45 NULL), the store read/validation helper and create_type_tx
#                 expose and validate the column, profile_get/types_create return it and refuse
#                 an invalid value, and the wired actions test asserts the mapping and database
#                 check; negative fixtures (wrong seed extent, unmeasured key classified, INSERT
#                 bind dropped, TYPE_COLUMNS field dropped, helper guard/values weakened, output
#                 field dropped, validation dropped, test assertion dropped, test wiring dropped)
#                 are refused.
# @verify=EXTENT.3 docs/evidence/architecture-buildout/artifact-type-extent/README.md quotes
#                 the committed taxonomy gap and Slide 58 chart summary, names migration 0263 and
#                 the peer doc lines, records the unmeasured diagrams and counts, keeps the live
#                 parts live-pending and writes no owner or approval row; negative fixtures
#                 (migration removed, live-pending upgraded, taxonomy quote removed, Gherkin tag
#                 removed, approval row added, unmeasured reason removed, peer doc lines removed,
#                 BDD story removed) are refused.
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
if TAG not in ("EXTENT.1", "EXTENT.2", "EXTENT.3"):
    print(f"FAIL: {TAG} unknown scenario")
    raise SystemExit(2)

MIGRATION = "migrations/0263_artifact_type_chart_extent.sql"
STORE = "crates/store/src/architecture.rs"
HELPER = "crates/store/src/artifact_type_extent.rs"
ACTIONS = "crates/actions/src/architecture.rs"
TESTS = "crates/actions/tests/architecture_artifact_type.rs"
ALL = "crates/actions/tests/all.rs"
DOC = "docs/evidence/architecture-buildout/artifact-type-extent/README.md"
TAXONOMY = "docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md"
DECK = "docs/conveyor-strategy-architecture-2026-12-19/03-sources/01-deck-togaf-adm-non-agentic.md"

REQUIRED_FILES = {
    "EXTENT.1": [MIGRATION],
    "EXTENT.2": [STORE, HELPER, ACTIONS, TESTS, ALL],
    "EXTENT.3": [DOC, TAXONOMY, DECK],
}

CORE_DIAGRAM_KEYS = [
    "solution_concept",
    "project_context_diagram",
    "benefits_diagram",
    "business_footprint",
    "functional_decomposition",
    "business_capability_map",
    "conceptual_data",
    "logical_data",
    "data_dissemination",
    "application_communication",
    "application_use_case",
    "platform_decomposition",
    "environments_locations",
]

EXTENSION_DIAGRAM_KEYS = [
    "business_use_case",
    "process_flow",
    "process_application_realization",
    "application_migration",
    "software_distribution",
    "processing",
]

UNMEASURED_DIAGRAM_KEYS = [
    "principle_derivation",
    "principle_realization",
    "class_diagram",
    "sequence_diagram",
    "value_stream_stages",
    "component_diagram",
    "package_diagram",
    "organization",
    "business_process_cooperation",
    "product",
    "application_cooperation",
    "application_structure",
    "application_usage",
    "service_realization",
    "physical",
    "requirements_realization",
    "strategy",
    "outcome_realization",
    "resource",
    "layered",
]

EXPECTED_EXTENTS = {key: "core" for key in CORE_DIAGRAM_KEYS}
EXPECTED_EXTENTS.update({key: "extension" for key in EXTENSION_DIAGRAM_KEYS})


def read_text(rel, errors):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        errors.append(f"{rel} is unreadable: {exc}")
        return ""


def has(text, pattern, flags=re.S):
    return re.search(pattern, text, flags) is not None


def block(text, marker):
    """The brace-balanced block starting at `marker`'s first `{`."""
    i = text.find(marker)
    if i < 0:
        return ""
    j = text.find("{", i)
    if j < 0:
        return ""
    depth = 0
    k = j
    while k < len(text):
        c = text[k]
        if c == '"':
            k += 1
            while k < len(text):
                if text[k] == "\\":
                    k += 2
                    continue
                if text[k] == '"':
                    break
                k += 1
        elif c == "/" and k + 1 < len(text) and text[k + 1] == "/":
            while k < len(text) and text[k] != "\n":
                k += 1
            continue
        elif c == "/" and k + 1 < len(text) and text[k + 1] == "*":
            k += 2
            while k + 1 < len(text) and not (text[k] == "*" and text[k + 1] == "/"):
                k += 1
            k += 1
        elif c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return text[j : k + 1]
        k += 1
    return text[j:]


def strip_sql_comments(text):
    return re.sub(r"--[^\n]*", "", text)


def migration_problems(text):
    problems = []
    if not text.strip():
        return ["migration file is empty"]
    sql = strip_sql_comments(text)
    flat = re.sub(r"\s+", " ", sql)

    if has(
        sql,
        r"\b(DROP\s+(TABLE|COLUMN)|RENAME\s+(TO|COLUMN)|TRUNCATE|DELETE\s+FROM)\b",
        re.I,
    ):
        problems.append("migration must be expand-only (destructive statement found)")

    if not has(
        sql,
        r"ALTER\s+TABLE\s+artifact_type\s+ADD\s+COLUMN\s+IF\s+NOT\s+EXISTS\s+chart_extent\s+text",
        re.I | re.S,
    ):
        if has(
            sql,
            r"ALTER\s+TABLE\s+artifact_type\s+ADD\s+COLUMN\s+chart_extent\s+text",
            re.I | re.S,
        ):
            problems.append(
                "migration must add chart_extent idempotently (ADD COLUMN IF NOT EXISTS)"
            )
        else:
            problems.append(
                "migration must ALTER TABLE artifact_type ADD COLUMN IF NOT EXISTS chart_extent text"
            )

    if has(sql, r"chart_extent\s+text\s+NOT\s+NULL", re.I):
        problems.append(
            "chart_extent must be nullable (catalogues/matrices and unclassified diagrams stay NULL)"
        )

    if "artifact_type_chart_extent_check" not in flat:
        problems.append(
            "migration must name the check constraint artifact_type_chart_extent_check"
        )
    else:
        column_stmt = re.search(
            r"ALTER\s+TABLE\s+artifact_type\s+ADD\s+COLUMN.*?;", sql, re.S | re.I
        )
        column_flat = (
            re.sub(r"\s+", " ", column_stmt.group(0)) if column_stmt else ""
        )
        if not has(column_flat, r"artifact_type_chart_extent_check\s+CHECK", re.I):
            problems.append(
                "artifact_type_chart_extent_check must be a CHECK constraint"
            )
        if not has(column_flat, r"artifact_kind\s*=\s*'diagram'", re.I):
            problems.append(
                "artifact_type_chart_extent_check must allow chart_extent only on artifact_kind = 'diagram'"
            )
        if not has(column_flat, r"chart_extent IN \('core', 'extension'\)", re.I):
            problems.append(
                "artifact_type_chart_extent_check must restrict chart_extent to core or extension"
            )
        if not has(column_flat, r"chart_extent IS NULL", re.I):
            problems.append(
                "artifact_type_chart_extent_check must allow NULL chart_extent"
            )
        if not has(
            column_flat,
            r"artifact_type_chart_extent_check\s+CHECK\s*\(\s*chart_extent IS NULL "
            r"OR\s*\(artifact_kind = 'diagram' AND chart_extent IN \('core', 'extension'\)\)\s*\)",
            re.I,
        ):
            if (
                has(column_flat, r"artifact_kind\s*=\s*'diagram'", re.I)
                and has(column_flat, r"chart_extent IN \('core', 'extension'\)", re.I)
                and has(column_flat, r"chart_extent IS NULL", re.I)
            ):
                problems.append(
                    "artifact_type_chart_extent_check expression drifted from the diagram-only core/extension check"
                )

    lower = flat.lower()
    no_force = lower.find("alter table artifact_type no force row level security")
    update = lower.find("update artifact_type")
    force = lower.rfind("alter table artifact_type force row level security")
    if no_force < 0:
        problems.append("backfill must run under NO FORCE ROW LEVEL SECURITY")
    if force < 0:
        problems.append("migration must restore FORCE ROW LEVEL SECURITY")
    if update < 0:
        problems.append("migration must backfill chart_extent with an UPDATE")
    if no_force >= 0 and update >= 0 and force >= 0 and not (no_force < update < force):
        problems.append(
            "NO FORCE must wrap the backfill UPDATE before FORCE is restored"
        )

    upd = re.search(
        r"UPDATE\s+artifact_type\s+AS\s+t\s+SET\s+chart_extent\s*=\s*v\.chart_extent\s+"
        r"FROM\s*\(VALUES(.*?)\)\s*AS\s+v\s*\(key,\s*chart_extent\)",
        sql,
        re.S | re.I,
    )
    if not upd:
        problems.append(
            "migration must backfill chart_extent from a VALUES (key, chart_extent) mapping"
        )
    else:
        values = upd.group(1)
        pairs = re.findall(
            r"\(\s*'([a-z0-9_]+)'\s*,\s*'(core|extension)'\s*\)", values
        )
        mapping = {}
        for key, extent in pairs:
            if key in mapping:
                problems.append(f"backfill repeats key {key}")
            mapping[key] = extent
        unknown = sorted(set(mapping) - set(EXPECTED_EXTENTS))
        if unknown:
            problems.append(
                "backfill classifies unevidenced/non-chart key(s): " + ", ".join(unknown)
            )
        missing = sorted(set(EXPECTED_EXTENTS) - set(mapping))
        if missing:
            problems.append(
                "backfill is missing chart diagram key(s): " + ", ".join(missing)
            )
        for key, expected in sorted(EXPECTED_EXTENTS.items()):
            if key in mapping and mapping[key] != expected:
                problems.append(
                    f"backfill extent for {key} must be {expected} (it is a {expected} diagram)"
                )
        tail = sql[upd.end() :]
        if not has(tail, r"t\.chart_extent\s+IS\s+NULL", re.I):
            problems.append(
                "backfill must be idempotent (WHERE t.chart_extent IS NULL)"
            )
        if not has(tail, r"t\.artifact_kind\s*=\s*'diagram'", re.I):
            problems.append(
                "backfill must touch only diagram rows (t.artifact_kind = 'diagram')"
            )
    return problems


def seed_problems(store):
    problems = []
    start = store.find("pub async fn seed_standard_tx(")
    end = store.find("/// A reusable artefact type to create", start)
    seed = store[start:end] if start >= 0 and end > start else ""
    if not seed:
        return ["architecture.rs has no seed_standard_tx"]
    row_re = re.compile(
        r"\(\s*\"([^\"]+)\",\s*\"([^\"]+)\",\s*\"([^\"]+)\",\s*\"([^\"]+)\",\s*"
        r"\"([^\"]+)\",\s*(true|false),\s*(None|Some\(\"[^\"]+\"\))\s*,?\s*\)"
    )
    rows = row_re.findall(seed)
    if len(rows) != 64:
        problems.append(
            f"seed_standard_tx must carry 64 rows with chart_extent (found {len(rows)})"
        )
    seen = {}
    for key, _name, kind, _phase, _plateau, _mandatory, raw_extent in rows:
        if key in seen:
            problems.append(f"seed_standard_tx repeats key {key}")
        seen[key] = (kind, raw_extent)
    if len(rows) == 64:
        for key in CORE_DIAGRAM_KEYS + EXTENSION_DIAGRAM_KEYS:
            expected = EXPECTED_EXTENTS[key]
            if key not in seen:
                problems.append(f"seed_standard_tx is missing expected extent for {key}")
                continue
            kind, raw_extent = seen[key]
            if kind != "diagram":
                problems.append(f"seed_standard_tx {key} must be a diagram")
            if raw_extent != f'Some("{expected}")':
                problems.append(
                    f"seed_standard_tx extent for {key} must be {expected} "
                    f"(it is a {expected} diagram)"
                )
        for key in UNMEASURED_DIAGRAM_KEYS:
            if key not in seen:
                problems.append(f"seed_standard_tx is missing unmeasured diagram {key}")
            else:
                kind, raw_extent = seen[key]
                if kind != "diagram" or raw_extent != "None":
                    problems.append(
                        f"seed_standard_tx {key} must stay unmeasured (NULL)"
                    )
        for key, (kind, raw_extent) in seen.items():
            if key in EXPECTED_EXTENTS or key in UNMEASURED_DIAGRAM_KEYS:
                continue
            if kind == "diagram":
                problems.append(
                    f"seed_standard_tx unmeasured diagram {key} must stay NULL"
                )
            elif raw_extent != "None":
                problems.append(
                    f"seed_standard_tx non-diagram {key} must carry no chart_extent"
                )
        core = sum(1 for _k, (kind, raw) in seen.items() if raw == 'Some("core")')
        extension = sum(
            1 for _k, (kind, raw) in seen.items() if raw == 'Some("extension")'
        )
        if (core, extension) != (13, 6):
            problems.append(
                f"seed_standard_tx extent counts must be (13 core, 6 extension), got ({core}, {extension})"
            )
    if not (
        "chart_extent" in seed
        and "$9" in seed
        and ".bind(*chart_extent)" in seed
    ):
        problems.append("seed_standard_tx INSERT must write chart_extent")
    return problems


def store_problems(store):
    problems = []
    tc = re.search(r"const TYPE_COLUMNS: &str =\s*(.*?);", store, re.S)
    if not tc or "chart_extent" not in tc.group(1):
        problems.append(
            "TYPE_COLUMNS must include chart_extent so standard reads expose it"
        )
    record = block(store, "pub struct ArtifactTypeRecord")
    if "pub chart_extent: Option<String>" not in record:
        problems.append("ArtifactTypeRecord must carry chart_extent: Option<String>")
    new_type = block(store, "pub struct NewArtifactType")
    if "pub chart_extent: Option<String>" not in new_type:
        problems.append("NewArtifactType must carry chart_extent: Option<String>")
    start = store.find("pub async fn create_type_tx(")
    end = store.find("/// List the seeded standard.", start)
    create = store[start:end] if start >= 0 and end > start else ""
    if "validate_chart_extent(&new.artifact_kind, new.chart_extent.as_deref())" not in create:
        problems.append("create_type_tx must validate chart_extent with validate_chart_extent")
    if ".bind(new.chart_extent.as_deref())" not in create or "chart_extent)" not in create:
        problems.append("create_type_tx must insert chart_extent")
    if "ChartExtentInvalid" not in store:
        problems.append("ArchitectureRule must carry ChartExtentInvalid")
    if "unsafe" in store:
        problems.append("architecture.rs must not use unsafe")
    return problems


def helper_problems(helper):
    problems = []
    if not helper.strip():
        return ["crates/store/src/artifact_type_extent.rs is empty"]
    if "unsafe" in helper:
        problems.append("artifact_type_extent.rs must not use unsafe")
    if not has(
        helper,
        r'pub const CHART_EXTENTS: \[&str; 2\] = \["core", "extension"\];',
    ):
        problems.append(
            'CHART_EXTENTS must be exactly ["core", "extension"]'
        )
    if "pub fn validate_chart_extent" not in helper:
        problems.append("artifact_type_extent.rs must define validate_chart_extent")
    body = block(helper, "pub fn validate_chart_extent")
    if "artifact_kind != \"diagram\"" not in body:
        problems.append(
            "validate_chart_extent must allow an extent only on a diagram"
        )
    if "!is_chart_extent(extent)" not in body:
        problems.append(
            "validate_chart_extent must check core/extension membership"
        )
    return problems


def actions_problems(actions):
    problems = []
    out = block(actions, "pub struct ArtifactTypeOut")
    if "pub chart_extent: Option<String>" not in out:
        problems.append("ArtifactTypeOut must expose chart_extent")
    type_out = block(actions, "fn type_out(")
    if "chart_extent: record.chart_extent.clone()" not in type_out:
        problems.append("type_out must copy chart_extent from ArtifactTypeRecord")
    inp = block(actions, "pub struct TypeCreateIn")
    if "pub chart_extent: Option<String>" not in inp:
        problems.append("TypeCreateIn must accept chart_extent")
    create = block(actions, "async fn architecture_types_create(")
    if (
        "store::artifact_type_extent::validate_chart_extent(&kind, chart_extent.as_deref())"
        not in create
    ):
        problems.append(
            "architecture_types_create must validate chart_extent with validate_chart_extent"
        )
    if 'invalid("chart_extent", "invalid_value"' not in create:
        problems.append(
            "architecture_types_create must refuse an invalid chart_extent as 422 chart_extent invalid_value"
        )
    if "chart_extent," not in create:
        problems.append("architecture_types_create must pass chart_extent to NewArtifactType")
    profile = block(actions, "async fn architecture_profile_get(")
    if "standard.iter().map(type_out)" not in profile:
        problems.append(
            "profile_get must map standard rows through type_out (exposing chart_extent)"
        )
    if (
        "ArchitectureRule::ChartExtentInvalid(detail)" not in actions
        or 'invalid("chart_extent", "invalid_value", detail)' not in actions
    ):
        problems.append(
            "ArchitectureRule::ChartExtentInvalid must map to 422 chart_extent invalid_value"
        )
    return problems


def tests_problems(tests, all_rs):
    problems = []
    for name in (
        "the_standard_records_the_togaf_chart_extent",
        "types_create_validates_the_chart_extent",
        "the_database_refuses_an_invalid_chart_extent",
    ):
        if f"async fn {name}" not in tests:
            problems.append(f"tests must include {name}")
    for needle in (
        '"chart_extent"',
        "artifact_type_chart_extent_check",
        'Some("core")',
        'Some("extension")',
        "(13, 6, 45)",
        "value_stream_stages",
        "principle_derivation",
    ):
        if needle not in tests:
            problems.append(f"tests must assert {needle}")
    if "@verify=EXTENT.2" not in tests or "@verify=EXTENT.1" not in tests:
        problems.append("tests must carry the @verify=EXTENT.2 and EXTENT.1 tags")
    if "mod architecture_artifact_type;" not in all_rs:
        problems.append(
            "crates/actions/tests/all.rs must wire architecture_artifact_type"
        )
    return problems


def normalize_doc(text):
    unquoted = re.sub(r"(?m)^\s*>\s?", "", text)
    plain = unquoted.replace("**", "")
    return re.sub(r"\s+", " ", plain)


def doc_problems(doc, taxonomy, deck):
    problems = []
    if "0263_artifact_type_chart_extent.sql" not in doc:
        problems.append(
            "evidence note must name migrations/0263_artifact_type_chart_extent.sql"
        )
    if "migration 0263" not in doc.lower():
        problems.append("evidence note must name migration 0263")
    if "live-pending" not in doc.lower():
        problems.append("evidence note must keep the live parts live-pending")
    if has(doc, r"live-verified|live verified|status:\s*\**verified", re.I):
        problems.append(
            "evidence note must not upgrade live-pending to live-verified"
        )
    if "As a programme architect" not in doc or "so that" not in doc:
        problems.append("evidence note must carry the BDD user story")
    if "Scenario:" not in doc or any(
        f"@verify={tag}" not in doc for tag in ("EXTENT.1", "EXTENT.2", "EXTENT.3")
    ):
        problems.append(
            "evidence note must carry the Gherkin scenarios EXTENT.1-EXTENT.3"
        )
    flat = normalize_doc(doc)
    if (
        "The TOGAF chart's four groups are catalogues, matrices, core diagrams and extension diagrams."
        not in flat
    ):
        problems.append(
            "evidence note must quote the recorded taxonomy chart groups sentence"
        )
    if "chart's core/extension distinction is not a separate column today" not in flat:
        problems.append("evidence note must quote the recorded taxonomy gap")
    if (
        "TOGAF artifact reference" not in flat
        or "core diagrams and extension diagrams" not in flat
        or "Slide 58" not in flat
    ):
        problems.append("evidence note must quote the Slide 58 chart summary")
    if (
        "TOGAF-ADM-Non-Agentic-English-Reviewed.pptx" not in doc
        or "01-deck-togaf-adm-non-agentic.md" not in doc
    ):
        problems.append("evidence note must name the committed chart source")
    if (
        "value_stream_stages" not in doc
        or "unmeasured" not in doc.lower()
        or "Value Stream Stages Catalog" not in doc
    ):
        problems.append(
            "evidence note must record the unmeasured diagram reason (value_stream_stages)"
        )
    if "13 core + 6 extension + 45 NULL" not in doc:
        problems.append(
            "evidence note must state the 13 core + 6 extension + 45 NULL counts"
        )
    if (
        "Total 64 seeded rows: 13 core + 6 extension + 45 NULL (20 unmeasured diagrams + 25 non-diagrams)."
        not in doc
    ):
        problems.append(
            "evidence note must state the 64-row counts (20 unmeasured diagrams + 25 non-diagrams)"
        )
    if "artifact-taxonomy-and-metadata.md" not in doc or "95–99" not in doc:
        problems.append(
            "evidence note must name the peer doc lines 95–99 to update"
        )
    for token in (
        "approved_by",
        "approval_id",
        "approver:",
        "owner:",
        "status: approved",
        "status: approved",
    ):
        if token.lower() in doc.lower():
            problems.append(
                f"evidence note must not write an approval/owner row ({token})"
            )
    if (
        "The TOGAF chart's four groups are **catalogues**, **matrices**, **core diagrams**"
        not in taxonomy
    ):
        problems.append("taxonomy doc must contain the recorded chart groups sentence")
    if "core diagrams and extension diagrams" not in deck:
        problems.append(
            "committed deck summary must contain the Slide 58 chart description"
        )
    return problems


def base_errors(data):
    if TAG == "EXTENT.1":
        return migration_problems(data[MIGRATION])
    if TAG == "EXTENT.2":
        return (
            seed_problems(data[STORE])
            + store_problems(data[STORE])
            + helper_problems(data[HELPER])
            + actions_problems(data[ACTIONS])
            + tests_problems(data[TESTS], data[ALL])
        )
    return doc_problems(data[DOC], data[TAXONOMY], data[DECK])


def replace_in(key, old, new):
    def mutate(data):
        if old not in data[key]:
            raise AssertionError(f"fixture pattern not found in {key}: {old!r}")
        data[key] = data[key].replace(old, new)

    return mutate


def regex_in(key, pattern, repl, flags=re.S):
    def mutate(data):
        mutated, count = re.subn(pattern, repl, data[key], flags=flags)
        if count == 0:
            raise AssertionError(
                f"fixture pattern not found in {key}: {pattern!r}"
            )
        data[key] = mutated

    return mutate


def check_fixtures(fixtures):
    data = dict(texts)
    problems = []
    refused = 0
    for name, needle, mutate in fixtures:
        mutated = copy.deepcopy(data)
        try:
            mutate(mutated)
        except AssertionError as exc:
            problems.append(f"negative fixture {name!r} could not be applied: {exc}")
            continue
        errs = base_errors(mutated)
        if not errs:
            problems.append(f"negative fixture {name!r} was accepted")
        elif not any(needle in error for error in errs):
            problems.append(
                f"negative fixture {name!r} failed for the wrong reason "
                f"(expected {needle!r}, got {errs[:3]})"
            )
        else:
            refused += 1
    return problems, refused


texts = {}
errors = []
for rel in REQUIRED_FILES[TAG]:
    text = read_text(rel, errors)
    if not rel.startswith("migrations/") and not text.strip() and not any(
        rel in error for error in errors
    ):
        errors.append(f"{rel} is empty")
    texts[rel] = text

if errors:
    for error in errors:
        print(f"FAIL: {TAG} {error}")
    raise SystemExit(1)

base = base_errors(texts)
if base:
    for error in base:
        print(f"FAIL: {TAG} {error}")
    raise SystemExit(1)

if TAG == "EXTENT.1":
    fixtures = [
        (
            "check values weakened",
            "restrict chart_extent to core or extension",
            replace_in(
                MIGRATION,
                "chart_extent IN ('core', 'extension')",
                "chart_extent IN ('core', 'outer')",
            ),
        ),
        (
            "diagram guard dropped",
            "artifact_kind = 'diagram'",
            replace_in(
                MIGRATION,
                "artifact_kind = 'diagram' AND ",
                "",
            ),
        ),
        (
            "NO FORCE dropped",
            "NO FORCE ROW LEVEL SECURITY",
            replace_in(
                MIGRATION,
                "ALTER TABLE artifact_type NO FORCE ROW LEVEL SECURITY;",
                "",
            ),
        ),
        (
            "FORCE restore dropped",
            "FORCE ROW LEVEL SECURITY",
            replace_in(
                MIGRATION,
                "ALTER TABLE artifact_type FORCE ROW LEVEL SECURITY;",
                "",
            ),
        ),
        (
            "destructive DROP added",
            "expand-only",
            regex_in(MIGRATION, r"\Z", "\nDROP TABLE artifact_type;\n"),
        ),
        (
            "unevidenced key classified",
            "unevidenced",
            replace_in(
                MIGRATION,
                "('processing',                      'extension')",
                "('processing', 'extension'), ('principle_derivation', 'core')",
            ),
        ),
        (
            "ADD COLUMN not idempotent",
            "idempotent",
            replace_in(
                MIGRATION,
                "ADD COLUMN IF NOT EXISTS chart_extent",
                "ADD COLUMN chart_extent",
            ),
        ),
        (
            "backfill overwrite guard dropped",
            "idempotent",
            replace_in(
                MIGRATION,
                "AND t.chart_extent IS NULL;",
                ";",
            ),
        ),
        (
            "NOT NULL default added",
            "nullable",
            replace_in(
                MIGRATION,
                "chart_extent text",
                "chart_extent text NOT NULL DEFAULT 'core'",
            ),
        ),
    ]
    summary = (
        "migration 0263 adds the nullable diagram-only chart_extent column with named "
        "artifact_type_chart_extent_check, backfills 13 core + 6 extension diagrams under NO "
        "FORCE and restores FORCE, leaves 20 unclassified diagrams and all non-diagrams NULL, "
        "and is expand-only and idempotent"
    )
elif TAG == "EXTENT.2":
    fixtures = [
        (
            "seed extent changed",
            "solution_concept must be core",
            regex_in(
                STORE,
                r'("solution_concept",\s*"Solution Concept Diagram",\s*"diagram",\s*"a",\s*'
                r'"psa",\s*true,\s*)Some\("core"\)',
                r'\1Some("extension")',
            ),
        ),
        (
            "unmeasured diagram classified",
            "value_stream_stages must stay unmeasured",
            regex_in(
                STORE,
                r'("value_stream_stages",\s*"Value Stream Stages Diagram",\s*"diagram",\s*'
                r'"b",\s*"hld",\s*false,\s*)None',
                r'\1Some("core")',
            ),
        ),
        (
            "seed INSERT bind dropped",
            "INSERT must write chart_extent",
            replace_in(STORE, ".bind(*chart_extent)", ""),
        ),
        (
            "TYPE_COLUMNS field dropped",
            "TYPE_COLUMNS",
            replace_in(STORE, ', chart_extent";', '";'),
        ),
        (
            "helper diagram guard dropped",
            "only on a diagram",
            replace_in(HELPER, 'if artifact_kind != "diagram" {', "if false {"),
        ),
        (
            "helper extents weakened",
            "CHART_EXTENTS",
            replace_in(HELPER, '["core", "extension"]', '["core", "outer"]'),
        ),
        (
            "ArtifactTypeOut field dropped",
            "ArtifactTypeOut must expose chart_extent",
            regex_in(
                ACTIONS,
                r"(pub struct ArtifactTypeOut \{.*?)pub chart_extent: Option<String>,",
                r"\1",
            ),
        ),
        (
            "action validation dropped",
            "validate_chart_extent",
            replace_in(
                ACTIONS,
                "store::artifact_type_extent::validate_chart_extent(&kind, chart_extent.as_deref())",
                "Ok::<(), ()>(())",
            ),
        ),
        (
            "test DB constraint assertion dropped",
            "artifact_type_chart_extent_check",
            replace_in(TESTS, "artifact_type_chart_extent_check", "other_constraint"),
        ),
        (
            "test wiring dropped",
            "wire architecture_artifact_type",
            replace_in(
                ALL,
                '#[path = "architecture_artifact_type.rs"]\nmod architecture_artifact_type;',
                "// test module removed",
            ),
        ),
    ]
    summary = (
        "seed_standard_tx carries grounded chart_extent on all 64 rows (13 core, 6 extension, "
        "45 NULL), store read/validation helper and create_type_tx expose and validate the "
        "column, profile_get/types_create return and refuse invalid extent, and the wired "
        "actions test asserts the mapping and DB check"
    )
else:
    fixtures = [
        (
            "migration filename removed",
            "0263_artifact_type_chart_extent.sql",
            replace_in(
                DOC,
                "0263_artifact_type_chart_extent.sql",
                "removed.sql",
            ),
        ),
        (
            "live-pending upgraded",
            "live-pending",
            replace_in(DOC, "live-pending", "live-verified"),
        ),
        (
            "taxonomy quote removed",
            "quote the recorded taxonomy",
            replace_in(
                DOC,
                "The TOGAF chart's four groups are **catalogues**",
                "The chart groups are",
            ),
        ),
        (
            "Gherkin tag removed",
            "Gherkin",
            replace_in(DOC, "@verify=EXTENT.2", "@verify=REMOVED"),
        ),
        (
            "approval row added",
            "approval/owner row",
            regex_in(DOC, r"\Z", "\napproved_by: alice\n"),
        ),
        (
            "unmeasured reason removed",
            "unmeasured diagram reason",
            replace_in(DOC, "Value Stream Stages Catalog", "Value Stream Catalog"),
        ),
        (
            "peer doc lines removed",
            "peer doc lines",
            replace_in(DOC, "95–99", "removed"),
        ),
        (
            "BDD story removed",
            "BDD user story",
            replace_in(DOC, "As a programme architect", "Programme architect"),
        ),
        (
            "extent counts reverted to the pre-0275 47-row figures",
            "64-row counts",
            replace_in(
                DOC,
                "Total 64 seeded rows: 13 core + 6 extension + 45 NULL (20 unmeasured diagrams + 25 non-diagrams).",
                "Total 47 seeded rows: 13 core + 6 extension + 28 NULL (5 unmeasured diagrams + 23 non-diagrams).",
            ),
        ),
    ]
    summary = (
        "evidence note quotes the committed taxonomy gap and Slide 58 chart summary, names "
        "migration 0263 and peer doc lines, records unmeasured diagrams and counts, keeps live "
        "parts live-pending and writes no owner or approval row"
    )

problems, refused = check_fixtures(fixtures)
if problems:
    for problem in problems:
        print(f"FAIL: {TAG} {problem}")
    raise SystemExit(1)

print(f"ok: {TAG} {summary}; {refused} negative fixtures refused")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  EXTENT.1 | EXTENT.2 | EXTENT.3) run_check "$scenario" ;;
  "")
    run_check EXTENT.1
    run_check EXTENT.2
    run_check EXTENT.3
    ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_artifact_type_extent.sh EXTENT.1|EXTENT.2|EXTENT.3" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_artifact_type_extent: FAIL" >&2
  exit 1
fi
