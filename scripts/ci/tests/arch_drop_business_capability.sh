#!/usr/bin/env bash
# conveyor#3165 — DU4 contract migration: drop the retired duplicate `business_capability` table
# after one release with no reader, re-point the framework map/checks to `capability`, and record
# the non-additive rollback plan (migrations/README.md: backward_compatible=false + restore_path).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_drop_business_capability.sh DU4.1
#   bash scripts/ci/tests/arch_drop_business_capability.sh DU4.2
#   bash scripts/ci/tests/arch_drop_business_capability.sh DU4.3
#
# Reads committed files and runs the offline static checkers only: no network, no clock, no
# database, no cargo compile. The migration's runtime effect and the Rust integration tests'
# verdict belong to preflight/CI; live migration execution is live-pending (owner decision:
# prepare locally now).
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=DU4.1 the contract migration `migrations/0275_drop_business_capability.sql` is a clean
#                 `DROP TABLE business_capability;`, the `migrate.rs` ledger carries
#                 `(274, "drop business capability")`, no code reads the table at HEAD, and the
#                 data catalogue regenerates without `business_capability` (308 -> 307 tables,
#                 3811 -> 3799 columns; the issue's 295 is stale); the evidence pack records the
#                 measured before/after state and marks live execution live-pending.
# @verify=DU4.2 the SAFe concept map (`seed/output-standard.json` concept `business_capability`),
#                 `framework_targets.rs`, `safe_work_items.rs` and `check-data-architecture.py`
#                 resolve business capability to `capability`, assert the drop, and no test or
#                 script still requires the dropped table.
# @verify=DU4.3 the prepared deploy rollback plan for the drop migration records
#                 `backward_compatible=false` with a non-empty `restore_path` (schema
#                 generation before 0274 through the gated ops restore path), records
#                 `schema_restore_required`, and invents no live deploy.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import copy
import json
import re
import subprocess
import sys
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

MIGRATION_REL = "migrations/0275_drop_business_capability.sql"
MIGRATE_RS_REL = "crates/store/src/migrate.rs"
CATALOGUE_REL = "docs/design/architecture/data-entities.json"
DOC_REL = "docs/design/architecture/data-architecture.md"
FRAMEWORK_REL = "crates/actions/tests/framework_targets.rs"
SAFE_TEST_REL = "crates/actions/tests/safe_work_items.rs"
CHECK_SCRIPT_REL = "scripts/check-data-architecture.py"
OUTPUT_STANDARD_REL = "seed/output-standard.json"
EVIDENCE_REL = "docs/evidence/architecture-buildout/du4-drop-business-capability/evidence.json"
ROLLBACK_REL = "docs/evidence/architecture-buildout/du4-drop-business-capability/rollback-plan.json"
README_REL = "docs/evidence/architecture-buildout/du4-drop-business-capability/README.md"


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(path):
    try:
        return (ROOT / path).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{path} is unreadable: {exc}")
        return ""


def run(args):
    completed = subprocess.run(args, cwd=str(ROOT), capture_output=True, text=True)
    return completed.returncode, (completed.stdout or "") + (completed.stderr or "")


def strip_sql_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return "\n".join(re.sub(r"--.*$", "", line) for line in text.splitlines())


def strip_rs_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return "\n".join(re.sub(r"//.*$", "", line) for line in text.splitlines())


def json_load(path):
    text = read(path)
    if not text:
        return None
    try:
        return json.loads(text)
    except json.JSONDecodeError as exc:
        error(f"{path} is not valid JSON: {exc}")
        return None


# ── DU4.1 checks ────────────────────────────────────────────────────────────────────────────
SQL_READ_RE = re.compile(
    r"\b(?:FROM|JOIN|INTO|UPDATE|TABLE)\s+business_capability\b", re.I
)
DROP_TABLE_RE = re.compile(
    r"\bDROP\s+TABLE\s+(?:IF\s+EXISTS\s+)?(?:[a-z_][a-z0-9_]*\.)?business_capability\b",
    re.I,
)


def migration_file_errors(text):
    errs = []
    clean = strip_sql_comments(text)
    statements = [re.sub(r"\s+", " ", part).strip() for part in clean.split(";") if part.strip()]
    if [s.upper() for s in statements] != ["DROP TABLE BUSINESS_CAPABILITY"]:
        errs.append(
            f"migration must be a clean single `DROP TABLE business_capability;` statement, got {statements!r}"
        )
    if re.search(r"\bCASCADE\b", clean, re.I):
        errs.append("migration uses CASCADE; the drop must be a clean DROP TABLE without CASCADE")
    dropped = [p.name for p in sorted((ROOT / "migrations").glob("*.sql")) if DROP_TABLE_RE.search(strip_sql_comments(p.read_text(encoding="utf-8", errors="ignore")))]
    if dropped != ["0275_drop_business_capability.sql"]:
        errs.append(f"migrations dropping business_capability are {dropped}, expected only 0274")
    m0145 = read("migrations/0145_safe_work_items.sql")
    m0187 = read("migrations/0187_capability_merge.sql")
    if "CREATE TABLE business_capability" not in m0145:
        errs.append("0145_safe_work_items.sql no longer creates business_capability (applied migration edited?)")
    if "FROM business_capability" not in m0187:
        errs.append("0187_capability_merge.sql no longer copies business_capability rows (applied migration edited?)")
    if "retained unchanged for one release" not in re.sub(r"\s+", " ", m0187):
        errs.append("0187_capability_merge.sql lost the one-release retention note")
    for path in sorted((ROOT / "migrations").glob("*.sql")):
        if path.name in {
            "0145_safe_work_items.sql",
            "0187_capability_merge.sql",
            "0275_drop_business_capability.sql",
        }:
            continue
        clean_other = strip_sql_comments(path.read_text(encoding="utf-8", errors="ignore"))
        if re.search(r"\bREFERENCES\s+business_capability\b", clean_other, re.I):
            errs.append(f"{path.name} has an FK referencing business_capability; DROP TABLE without CASCADE would fail")
    return errs


def ledger_errors(text):
    errs = []
    if not re.search(r'\(274,\s*"drop business capability"\.to_owned\(\)\)', text):
        errs.append('crates/store/src/migrate.rs ledger is missing (274, "drop business capability")')
    return errs


def sql_reader_sources():
    sources = []
    for base in ("crates", "apps"):
        directory = ROOT / base
        if not directory.is_dir():
            continue
        for path in sorted(directory.rglob("*.rs")):
            sources.append((path, strip_rs_comments(path.read_text(encoding="utf-8", errors="ignore"))))
    scripts = ROOT / "scripts"
    if scripts.is_dir():
        for path in sorted(scripts.rglob("*")):
            if not path.is_file() or path.suffix not in {".py", ".sh", ".rs"}:
                continue
            rel = str(path.relative_to(ROOT))
            if rel.startswith("scripts/ci/tests/") or rel.startswith("scripts/claims/logs/"):
                continue
            sources.append((path, path.read_text(encoding="utf-8", errors="ignore")))
    seed = ROOT / "seed"
    if seed.is_dir():
        for path in sorted(seed.rglob("*.json")):
            sources.append((path, path.read_text(encoding="utf-8", errors="ignore")))
    return sources


def sql_reader_hits(sources):
    hits = []
    for path, text in sources:
        for lineno, line in enumerate(text.splitlines(), 1):
            if SQL_READ_RE.search(line):
                hits.append(f"{path}:{lineno}: {line.strip()[:120]}")
    return hits


def catalogue_errors(entities, doc_text):
    errs = []
    tables = {entry.get("table") for entry in entities if isinstance(entry, dict)}
    if "business_capability" in tables:
        errs.append("the data catalogue still lists business_capability after the contract drop")
    for entry in entities:
        if not isinstance(entry, dict):
            continue
        for rel in entry.get("relationships") or []:
            if isinstance(rel, dict) and rel.get("to") == "business_capability":
                errs.append(f"catalogue entity {entry.get('table')} still has a relationship to business_capability")
    start = doc_text.find("<!-- BEGIN GENERATED: physical-catalogue")
    end = doc_text.find("<!-- END GENERATED: physical-catalogue")
    block = doc_text[start:end] if start >= 0 and end >= 0 else ""
    if not block:
        errs.append("data-architecture.md has no generated physical-catalogue block")
    else:
        match = re.search(r"(\d+) tables in", block)
        if not match or int(match.group(1)) != len(entities):
            errs.append(
                f"data-architecture.md generated table count {match.group(1) if match else 'missing'} != catalogue {len(entities)}"
            )
        if "| `business_capability` |" in block:
            errs.append("data-architecture.md generated catalogue still lists business_capability")
    return errs


def evidence_catalogue_errors(evidence):
    errs = []
    cat = (evidence or {}).get("catalogue") or {}
    before = cat.get("entities_before")
    after = cat.get("entities_after")
    if before != 308:
        errs.append(f"evidence catalogue.entities_before is {before!r}, expected 308 (measured)")
    if after != 307:
        errs.append(f"evidence catalogue.entities_after is {after!r}, expected 307 (measured; issue's 295 is stale)")
    if before != 308 or after != 307:
        pass
    elif before - after != 1:
        errs.append("evidence catalogue does not record a one-table drop (308 -> 307)")
    if cat.get("columns_before") != 3811 or cat.get("columns_after") != 3799:
        errs.append(
            f"evidence catalogue columns {cat.get('columns_before')!r}->{cat.get('columns_after')!r}, expected 3811->3799"
        )
    if cat.get("business_capability_present_after") is not False:
        errs.append("evidence catalogue does not record business_capability absent after the drop")
    return errs


def live_claim_errors(evidence, rollback, readme):
    errs = []
    if not isinstance(evidence, dict):
        return ["evidence.json is not a JSON object"]
    if evidence.get("status") != "prepared-live-pending":
        errs.append(f"evidence status is {evidence.get('status')!r}, expected prepared-live-pending")
    live = evidence.get("live") or {}
    for key in ("migration_executed", "deploy_executed", "restore_drill_executed"):
        if live.get(key) is not False:
            errs.append(f"evidence live.{key} is {live.get(key)!r}; must be false (local-only, live-pending)")
    if live.get("status") != "live-pending":
        errs.append(f"evidence live.status is {live.get('status')!r}, expected live-pending")
    if isinstance(rollback, dict):
        if rollback.get("deploy_executed") is not False:
            errs.append("rollback-plan.json claims a deploy executed; no live deploy is invented")
        if rollback.get("tested") is not False:
            errs.append("rollback-plan.json claims tested=true; no live restore drill executed")
    combined = json.dumps({"evidence": evidence, "rollback": rollback})
    if re.search(r'"(?:live_)?migration_executed"\s*:\s*true', combined, re.I):
        errs.append("evidence/rollback JSON invents a live migration execution")
    if re.search(r'"(?:live_)?deploy_executed"\s*:\s*true', combined, re.I):
        errs.append("evidence/rollback JSON invents a live deploy execution")
    low = (readme or "").lower()
    if "live-pending" not in low:
        errs.append("evidence README does not mark the live state live-pending")
    for bad_claim in (
        "migration was executed live",
        "migration applied to production",
        "deployed to the cluster",
        "live deploy completed",
        "executed on production",
    ):
        if bad_claim in low:
            errs.append(f"evidence README invents a live claim: {bad_claim!r}")
    return errs


# ── DU4.2 checks ────────────────────────────────────────────────────────────────────────────
def concept_errors(standard):
    errs = []
    concepts = ((standard or {}).get("standards") or {}).get("concepts")
    if not isinstance(concepts, list):
        return ["seed/output-standard.json standards.concepts is not a list"]
    matches = [c for c in concepts if isinstance(c, dict) and c.get("key") == "business_capability"]
    if len(matches) != 1:
        errs.append(f"concept map has {len(matches)} business_capability entries, expected 1")
    else:
        concept = matches[0]
        table = (concept.get("implementation") or {}).get("table")
        if concept.get("status") != "implemented":
            errs.append(f"business_capability concept status is {concept.get('status')!r}, expected implemented")
        if table != "capability":
            errs.append(f"business_capability concept resolves to {table!r}, expected 'capability'")
    for concept in concepts:
        if not isinstance(concept, dict) or concept.get("status") != "implemented":
            continue
        table = (concept.get("implementation") or {}).get("table")
        if table == "business_capability":
            errs.append(f"concept {concept.get('key')} still requires the dropped business_capability table")
    return errs


def framework_errors(text):
    errs = []
    match = re.search(r"const REQUIRED_CONCEPTS: \[&str; \d+\] = \[(.*?)\];", text, re.S)
    if not match:
        errs.append("framework_targets.rs REQUIRED_CONCEPTS was not found")
    elif '"business_capability"' not in match.group(1):
        errs.append("framework_targets.rs REQUIRED_CONCEPTS no longer carries the business_capability concept")
    if not re.search(r'Some\("capability"\)', text):
        errs.append("framework_targets.rs does not assert the business_capability concept resolves to capability")
    if not re.search(
        r'business_capability\["implementation"\]\["table"\]\s*\.as_str\(\),\s*Some\("capability"\)',
        text,
        re.S,
    ):
        errs.append("framework_targets.rs does not assert implementation.table == capability for business_capability")
    if not re.search(r'drops_table\(&sql,\s*"business_capability"\)', text, re.S):
        errs.append("framework_targets.rs does not assert the business_capability table is dropped by a migration")
    return errs


def safe_test_errors(text):
    errs = []
    if "obj_description('business_capability'::regclass" in text:
        errs.append("safe_work_items.rs still queries the dropped business_capability table comment")
    if "obj_description('capability'::regclass" not in text:
        errs.append("safe_work_items.rs does not read the merged capability table comment")
    if "capability_table_comment_disambiguates" not in text:
        errs.append("safe_work_items.rs lost the capability_table_comment_disambiguates test")
    if "One capability definition" not in text:
        errs.append("safe_work_items.rs does not assert the one capability definition comment")
    if "business meaning" not in text or "action coverage" not in text:
        errs.append("safe_work_items.rs does not assert the two capability usages")
    if not re.search(r"to_regclass\('business_capability'\)", text):
        errs.append("safe_work_items.rs does not assert business_capability is absent (to_regclass)")
    stripped = strip_rs_comments(text)
    if re.search(r"\b(?:FROM|JOIN|INTO|UPDATE)\s+business_capability\b", stripped, re.I):
        errs.append("safe_work_items.rs still reads or writes business_capability")
    return errs


def check_script_errors(text):
    errs = []
    if "^business_capability$" in text:
        errs.append("check-data-architecture.py still matches ^business_capability$ as a table rule")
    if re.search(r"\bbusiness_capabilities\.", text):
        errs.append("check-data-architecture.py references business_capabilities.*")
    namespace = {
        "__name__": "check_data_architecture_probe",
        "__file__": str(ROOT / CHECK_SCRIPT_REL),
    }
    try:
        exec(compile(text, CHECK_SCRIPT_REL, "exec"), namespace)
        context_for = namespace["context_for"]
        contexts = namespace["CONTEXTS"]
        if context_for("capability") != "inference":
            errs.append(f"context_for('capability') is {context_for('capability')!r}, expected 'inference'")
        legacy = context_for("business_capability")
        if legacy not in contexts:
            errs.append(f"context_for('business_capability') returned unknown context {legacy!r}")
    except Exception as exc:
        errs.append(f"check-data-architecture.py context_for probe failed: {exc!r}")
    return errs


# ── DU4.3 checks ────────────────────────────────────────────────────────────────────────────
def rollback_errors(rollback, readme, evidence):
    errs = []
    if not isinstance(rollback, dict):
        return ["rollback-plan.json is not a JSON object"]
    if rollback.get("migration") != MIGRATION_REL:
        errs.append(f"rollback plan migration is {rollback.get('migration')!r}, expected {MIGRATION_REL!r}")
    if rollback.get("migration_version") != 274:
        errs.append(f"rollback plan migration_version is {rollback.get('migration_version')!r}, expected 274")
    if rollback.get("backward_compatible") is not False:
        errs.append("rollback plan must record backward_compatible=false for the non-additive drop")
    restore = rollback.get("restore_path")
    if not isinstance(restore, str) or not restore.strip():
        errs.append("rollback plan must name a non-empty restore_path when backward_compatible is false")
    else:
        low = restore.lower()
        if "restore" not in low or "schema generation" not in low or "0274" not in low:
            errs.append("restore_path must restore the database to the schema generation before 0274")
        if "gated ops" not in low:
            errs.append("restore_path must name the gated ops restore path (migrations/README.md)")
    if rollback.get("boundary") != "schema_restore_required":
        errs.append(f"rollback plan boundary is {rollback.get('boundary')!r}, expected schema_restore_required")
    if rollback.get("deploy_executed") is not False:
        errs.append("rollback plan claims deploy_executed=true; no live deploy is invented")
    if rollback.get("status") != "prepared-live-pending":
        errs.append(f"rollback plan status is {rollback.get('status')!r}, expected prepared-live-pending")
    if rollback.get("live_status") != "live-pending":
        errs.append(f"rollback plan live_status is {rollback.get('live_status')!r}, expected live-pending")
    plan_text = str(rollback.get("deployed_plan") or "").lower()
    if "no live deploy plan is invented" not in plan_text:
        errs.append("rollback plan must state that no live deploy plan is invented")
    section = (evidence or {}).get("rollback_plan") or {}
    if section.get("backward_compatible") is not False:
        errs.append("evidence rollback_plan.backward_compatible is not false")
    if section.get("restore_path_present") is not True:
        errs.append("evidence rollback_plan.restore_path_present is not true")
    if section.get("deploy_executed") is not False:
        errs.append("evidence rollback_plan.deploy_executed is not false")
    low = (readme or "").lower()
    if "backward_compatible" not in low or "false" not in low:
        errs.append("evidence README does not record backward_compatible=false")
    if "restore_path" not in low:
        errs.append("evidence README does not record restore_path")
    if "0274" not in (readme or ""):
        errs.append("evidence README does not name migration 0274")
    return errs


if tag == "DU4.1":
    migration = read(MIGRATION_REL)
    if not migration:
        error("migration file is missing")
    else:
        for problem in migration_file_errors(migration):
            error(problem)
    migrate_rs = read(MIGRATE_RS_REL)
    if migrate_rs:
        for problem in ledger_errors(migrate_rs):
            error(problem)
    code, out = run([sys.executable, "scripts/check-migration-ledger.py", "--check"])
    if code != 0:
        error(f"check-migration-ledger.py --check exited {code}: {out.strip()[:300]}")
    catalogue = json_load(CATALOGUE_REL)
    doc_text = read(DOC_REL)
    if catalogue is not None:
        entities = catalogue.get("entities") or []
        for problem in catalogue_errors(entities, doc_text):
            error(problem)
    evidence = json_load(EVIDENCE_REL)
    if evidence is not None:
        for problem in evidence_catalogue_errors(evidence):
            error(problem)
    hits = sql_reader_hits(sql_reader_sources())
    for hit in hits:
        error(f"code still reads/writes business_capability: {hit}")
    code, out = run([sys.executable, "scripts/check-data-architecture.py", "--check"])
    if code != 0:
        error(f"check-data-architecture.py --check exited {code}: {out.strip()[:300]}")
    rollback = json_load(ROLLBACK_REL)
    readme = read(README_REL)
    for problem in live_claim_errors(evidence, rollback, readme):
        error(problem)

    # Negative fixtures.
    if migration and migration_file_errors(migration + "\nDROP TABLE business_capability CASCADE;"):
        pass
    else:
        error("negative fixture: migration_file_errors accepted a CASCADE/second drop")
    if migration and migration_file_errors(migration.replace("DROP TABLE business_capability;", "")):
        pass
    else:
        error("negative fixture: migration_file_errors accepted an empty migration")
    if not ledger_errors(migrate_rs.replace('(274, "drop business capability".to_owned()),', "")):
        error("negative fixture: ledger_errors accepted a ledger without the 274 entry")
    tampered = copy.deepcopy(catalogue or {})
    tampered.setdefault("entities", []).append(
        {"table": "business_capability", "context": "delivery", "relationships": []}
    )
    if not catalogue_errors(tampered["entities"], doc_text):
        error("negative fixture: catalogue_errors accepted a catalogue that still lists business_capability")
    if not sql_reader_hits([(Path("fixture.rs"), 'sqlx::query("SELECT * FROM business_capability")')]):
        error("negative fixture: sql_reader_hits missed a SELECT FROM business_capability reader")
    if evidence is not None:
        bad = copy.deepcopy(evidence)
        bad.setdefault("live", {})["migration_executed"] = True
        if not live_claim_errors(bad, rollback, readme):
            error("negative fixture: live_claim_errors accepted a claimed live migration execution")

elif tag == "DU4.2":
    standard = json_load(OUTPUT_STANDARD_REL)
    if standard is not None:
        for problem in concept_errors(standard):
            error(problem)
    framework = read(FRAMEWORK_REL)
    if framework:
        for problem in framework_errors(framework):
            error(problem)
    safe = read(SAFE_TEST_REL)
    if safe:
        for problem in safe_test_errors(safe):
            error(problem)
    check_script = read(CHECK_SCRIPT_REL)
    if check_script:
        for problem in check_script_errors(check_script):
            error(problem)
    code, out = run([sys.executable, "scripts/check-data-architecture.py", "--check"])
    if code != 0:
        error(f"check-data-architecture.py --check exited {code}: {out.strip()[:300]}")

    # Negative fixtures.
    if standard is not None:
        bad = copy.deepcopy(standard)
        for concept in bad.get("standards", {}).get("concepts", []):
            if isinstance(concept, dict) and concept.get("key") == "business_capability":
                concept.setdefault("implementation", {})["table"] = "business_capability"
        if not concept_errors(bad):
            error("negative fixture: concept_errors accepted business_capability resolved to the dropped table")
    if not framework_errors(framework.replace("drops_table(&sql, \"business_capability\")", "false")):
        error("negative fixture: framework_errors accepted a framework test without the drop assertion")
    if not safe_test_errors(
        safe + "\nsqlx::query_scalar(\"SELECT obj_description('business_capability'::regclass, 'pg_class')\");\n"
    ):
        error("negative fixture: safe_test_errors accepted a query on the dropped table")
    if not check_script_errors(check_script + '\n    (r"^business_capability$", "inference"),\n'):
        error("negative fixture: check_script_errors accepted the old ^business_capability$ rule")

elif tag == "DU4.3":
    rollback = json_load(ROLLBACK_REL)
    evidence = json_load(EVIDENCE_REL)
    readme = read(README_REL)
    if rollback is not None:
        for problem in rollback_errors(rollback, readme, evidence):
            error(problem)
    if evidence is not None:
        for problem in live_claim_errors(evidence, rollback, readme):
            error(problem)
    if not readme:
        error("evidence README is missing")
    else:
        for needle in (
            "migrations/0275_drop_business_capability.sql",
            "backward_compatible",
            "restore_path",
            "live-pending",
        ):
            if needle not in readme:
                error(f"evidence README does not carry {needle!r}")

    # Negative fixtures.
    if isinstance(rollback, dict):
        bad = copy.deepcopy(rollback)
        bad.pop("restore_path", None)
        if not rollback_errors(bad, readme, evidence):
            error("negative fixture: rollback_errors accepted backward_compatible=false without restore_path")
        bad = copy.deepcopy(rollback)
        bad["restore_path"] = "   "
        if not rollback_errors(bad, readme, evidence):
            error("negative fixture: rollback_errors accepted an empty restore_path")
        bad = copy.deepcopy(rollback)
        bad["backward_compatible"] = True
        if not rollback_errors(bad, readme, evidence):
            error("negative fixture: rollback_errors accepted backward_compatible=true for the drop")
        bad = copy.deepcopy(rollback)
        bad["migration"] = "migrations/0228_drop_business_capability.sql"
        if not rollback_errors(bad, readme, evidence):
            error("negative fixture: rollback_errors accepted a stale migration filename")
        bad = copy.deepcopy(rollback)
        bad["deploy_executed"] = True
        if not rollback_errors(bad, readme, evidence):
            error("negative fixture: rollback_errors accepted a claimed live deploy")
    if not live_claim_errors(evidence, rollback, readme + "\nthe migration was executed live\n"):
        error("negative fixture: live_claim_errors accepted an invented live claim in the README")

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    raise SystemExit(1)

if tag == "DU4.1":
    print(
        "ok: DU4.1 migration 0274 drops business_capability (clean DROP TABLE), ledger 274 green, "
        "no code reader, catalogue 308->307 tables (3811->3799 columns), live execution live-pending"
    )
elif tag == "DU4.2":
    print(
        "ok: DU4.2 framework map and checks resolve business_capability to capability and assert the drop; "
        "no test or script requires the dropped table"
    )
else:
    print(
        "ok: DU4.3 rollback plan for migration 0274 records backward_compatible=false with restore_path "
        "and schema_restore_required; no live deploy invented"
    )
PY
  then
    fail=1
  fi
}

case "$scenario" in
  DU4.1 | DU4.2 | DU4.3) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_drop_business_capability.sh {DU4.1|DU4.2|DU4.3}" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "FAIL: $scenario" >&2
  exit 1
fi
exit 0
