#!/usr/bin/env bash
# conveyor#3150 — WP-7: C-U0 capability definition reconciliation (SPEC §8.2/D79, the checked
# projections, the catalogue decision record and the framework map re-point).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_capability_reconcile.sh CU0.1
#   bash scripts/ci/tests/arch_capability_reconcile.sh CU0.2
#   bash scripts/ci/tests/arch_capability_reconcile.sh CU0.3
#   bash scripts/ci/tests/arch_capability_reconcile.sh CU0.4
#   bash scripts/ci/tests/arch_capability_reconcile.sh CU0.5
# Reads committed docs, seed JSON, scripts, migrations and Rust test sources only: no network,
# no clock, no database, no cargo compile. Rust test edits (`framework_targets.rs`,
# `safe_work_items.rs`) are checked statically as source; their compile/runtime verdict belongs
# to preflight/CI, never to this harness.
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=CU0.1 SPEC §8.2 and D79 state one definition (`capability`) and two usages, and no
#                 claim that `business_capability` is the capability catalogue remains; the
#                 legacy table may be named only as awaiting its DU4 #3165 drop.
# @verify=CU0.2 capability-model.md is marked a projection of the live catalogue, carries
#                 the post-#4163 catalogue C-01…C-24 (24 defined; 24 active once C-U1 #3147
#                 lands, C-11 opened with M3 on 2026-12-27, C-23 Research, C-24 HR staffing)
#                 and no `business_capabilities.*` reference.
# @verify=CU0.3 guard over the unchanged capability-catalogue decision record: it carries
#                 C-01…C-22, the two re-scopes, the five new capabilities, seven default domains
#                 (tenant-editable) and the corrected 9→7 mapping (`operations` →
#                 `organisation_governance`).
# @verify=CU0.4 programme-architecture.md §4 and SPEC §0.2 name the seven L1 capability domains
#                 as seeded platform defaults and the five §0.2 items as programme delivery areas.
# @verify=CU0.5 the framework map, its test and the data-architecture check re-point to
#                 `capability`; `context_for` resolves each documented table and the legacy
#                 `business_capability` rollback table without KeyError; no test or script still
#                 requires the dropped table (Rust source checked statically; compile/runtime
#                 pending preflight).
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


def section(text, start, end):
    i = text.find(start)
    if i < 0:
        return ""
    j = text.find(end, i + len(start))
    return text[i:j] if j >= 0 else text[i:]


# ── CU0.1 ────────────────────────────────────────────────────────────────────────────────
def spec_errors(text):
    errs = []
    s82 = section(text, "### 8.2 SAFe 6.0", "### 8.3 ")
    d79_lines = [line for line in text.splitlines() if line.startswith("| **D79** |")]
    d79 = d79_lines[0] if d79_lines else ""
    if not s82:
        errs.append("docs/SPEC_V2.md §8.2 section is missing")
    if not d79:
        errs.append("D79 row is missing")
    for label, block in (("§8.2", s82), ("D79", d79)):
        if not block:
            continue
        low = block.lower()
        if "one capability definition" not in low and "one definition" not in low:
            errs.append(f"{label} does not state one definition (`capability`)")
        if "two usages" not in low:
            errs.append(f"{label} does not state two usages")
        if "two capabilities, two tables" in low:
            errs.append(f"{label} still claims two capabilities, two tables")
        for pattern, message in (
            (r"`?business_capabilit(?:y|ies)`?\s+is\s+the\s+capability\s+catalogue", "claims business_capability is the capability catalogue"),
            (r"`?business_capabilit(?:y|ies)`?\s+is\s+(?:a\s+)?separate\s+table", "claims a separate capability table"),
            (r"the\s+business\s+capability\s+is\s+`?business_capability`?", "names business_capability as the business capability"),
            (r"business_capabilities\.", "references the retired business_capabilities.* actions"),
        ):
            if re.search(pattern, low):
                errs.append(f"{label} {message}")
        if "business_capability" in block:
            # Permitted only as the legacy rollback table awaiting DU4 #3165; it is not a catalogue.
            if not ("du4" in low and "#3165" in block):
                errs.append(f"{label} names business_capability without the DU4 (#3165) drop context")
            if not re.search(r"not\s+(?:a|the)\s+capability\s+catalogue", low):
                errs.append(f"{label} names business_capability without saying it is not a capability catalogue")
    table_rows = [line for line in s82.splitlines() if re.match(r"\|\s*Business capability\s*\|", line)]
    if not table_rows:
        errs.append("§8.2 has no Business capability concept row")
    else:
        row = table_rows[0]
        if "capability" not in row:
            errs.append("§8.2 Business capability row does not name the capability aggregate")
        if "business_capability" in row:
            errs.append("§8.2 Business capability row still names business_capability")
    return errs


# ── CU0.2 ────────────────────────────────────────────────────────────────────────────────
ALL_C = {f"C-{n:02d}" for n in range(1, 25)}
DECISION_C = {f"C-{n:02d}" for n in range(1, 23)}
BASE_C = {f"C-{n:02d}" for n in range(1, 18)}


def capability_model_errors(text):
    errs = []
    low = text.lower()
    if "projection of the live capability catalogue" not in low:
        errs.append("capability-model.md is not marked a projection of the live capability catalogue")
    catalogue = section(text, "## 2. ", "## 3. ")
    rows = set(re.findall(r"^\|\s*\*\*(C-\d\d)\*\*\s*\|", catalogue, re.M))
    missing = sorted(ALL_C - rows)
    extra = sorted(rows - ALL_C)
    if missing:
        errs.append(f"capability-model.md §2 catalogue omits ids: {missing}")
    if extra:
        errs.append(f"capability-model.md §2 catalogue carries unknown ids: {extra}")
    if "24 defined" not in low:
        errs.append("capability-model.md does not state 24 defined")
    if "24 active" not in low or "#3147" not in low:
        errs.append("capability-model.md does not state the 24 active target (once C-U1 #3147 lands)")
    if re.search(r"24\s+active\s+in\s+the\s+database", low):
        errs.append("capability-model.md states 24 active in the database as present live state")
    if "c-11" not in low or "opened with m3" not in low:
        errs.append("capability-model.md does not record C-11 opened with M3 on 2026-12-27")
    c11_rows = [line for line in catalogue.splitlines() if re.match(r"^\|\s*\*\*C-11\*\*\s*\|", line)]
    if not c11_rows or "DEFERRED" in c11_rows[0]:
        errs.append("the C-11 catalogue row is missing or still carries DEFERRED")
    for cid in ("C-23", "C-24"):
        if cid not in rows:
            errs.append(f"capability-model.md §2 catalogue omits {cid}")
    if "business_capabilit" in text:
        errs.append("capability-model.md still references business_capability/business_capabilities")
    matrix = section(text, "## 4. ", "## 5. ")
    parsed = set(re.findall(r"^\|\s*\*\*(C-\d\d)\*\*\s*\|", matrix, re.M))
    if BASE_C - parsed:
        errs.append(f"capability-model.md §4 resource matrix lost base capabilities: {sorted(BASE_C - parsed)}")
    return errs


# ── CU0.3 ────────────────────────────────────────────────────────────────────────────────
DOMAINS = (
    "strategy_architecture",
    "programme_benefits",
    "organisation_governance",
    "delivery_operations",
    "market_content",
    "measurement_data",
    "platform_tools",
)


def decision_errors(text):
    errs = []
    rows = set(re.findall(r"^\|\s*\*\*(C-\d\d)\*\*\s*\|", text, re.M))
    missing = sorted(DECISION_C - rows)
    if missing:
        errs.append(f"the decision record omits catalogue rows: {missing}")
    low = text.lower()
    if not (re.search(r"re-scope[^\n]{0,80}c-01", low) or re.search(r"c-01[^\n]{0,100}re-?scoped", low)):
        errs.append("C-01 is not recorded as re-scoped")
    if not (re.search(r"re-scope[^\n]{0,120}c-02", low) or re.search(r"c-02[^\n]{0,120}re-?scoped", low)):
        errs.append("C-02 is not recorded as re-scoped")
    lines = text.splitlines()
    for n in range(18, 23):
        cid = f"C-{n:02d}"
        if not any(cid in line and "NEW" in line for line in lines):
            errs.append(f"{cid} is not recorded as a new capability")
    for code in DOMAINS:
        if code not in text:
            errs.append(f"the seven default domains omit {code}")
    if "seeded" not in low or "default" not in low:
        errs.append("the decision record does not call the seven domains seeded defaults")
    if "tenant-editable" not in low:
        errs.append("the decision record does not state the domains are tenant-editable")
    norm = re.sub(r"\s+", " ", text.replace("*", "").replace("`", ""))
    if "9 → 7" not in norm:
        errs.append("the decision record does not state the 9 → 7 domain migration")
    for mapping in (
        "operations → organisation_governance",
        "content, website, marketing, sales_crm → market_content",
        "fulfilment → delivery_operations",
        "conversation → platform_tools",
        "research, money → measurement_data",
    ):
        if mapping not in norm:
            errs.append(f"the corrected 9→7 mapping omits {mapping!r}")
    return errs


# ── CU0.4 ────────────────────────────────────────────────────────────────────────────────
DELIVERY_AREAS = (
    "Organisational management",
    "Software delivery",
    "Marketing and sales",
    "Content, web and media",
    "Measurement and improvement",
)


def delivery_area_errors(spec_text, programme_text):
    errs = []
    s02 = section(spec_text, "### 0.2 ", "### 0.3 ")
    p4 = section(programme_text, "## 4. ", "## 5. ")
    for label, block in (("SPEC §0.2", s02), ("programme-architecture §4", p4)):
        if not block:
            errs.append(f"{label} is missing")
            continue
        low = block.lower()
        for code in DOMAINS:
            if code not in block:
                errs.append(f"{label} does not name the L1 capability domain {code}")
        if "seeded" not in low or "default" not in low:
            errs.append(f"{label} does not name the seven domains as seeded platform defaults")
        if "programme delivery areas" not in low:
            errs.append(f"{label} does not name the five items as programme delivery areas")
        if re.search(r"21\s+active\s+in\s+the\s+database", low):
            errs.append(f"{label} states 21 active in the database as present live state")
        if "#3147" not in block:
            errs.append(f"{label} does not scope the 21-active catalogue to C-U1 (#3147)")
        for area in DELIVERY_AREAS:
            if area not in block:
                errs.append(f"{label} does not name the delivery area {area!r}")
    return errs


# ── CU0.5 ────────────────────────────────────────────────────────────────────────────────
def migrations_sql():
    parts = []
    directory = ROOT / "migrations"
    files = sorted(directory.glob("*.sql")) if directory.is_dir() else []
    if not files:
        error("no migrations found")
    for path in files:
        text = path.read_text(encoding="utf-8", errors="ignore")
        for line in text.splitlines():
            parts.append(line.split("--", 1)[0].lower())
    return "\n".join(parts)


def creates_table(sql, table):
    for statement in (f"create table {table}", f"create table if not exists {table}"):
        from_index = 0
        while True:
            position = sql.find(statement, from_index)
            if position < 0:
                break
            end = position + len(statement)
            nxt = sql[end : end + 1]
            if not nxt or not (nxt.isalnum() or nxt == "_"):
                return True
            from_index = end
    return False


def concept_errors(standard, framework_text, sql):
    errs = []
    standards = standard.get("standards") or {}
    concepts = standards.get("concepts") or []
    if not isinstance(concepts, list):
        return ["standards.concepts is not a list"]
    keys = {c.get("key") for c in concepts if isinstance(c, dict)}
    bc = [c for c in concepts if isinstance(c, dict) and c.get("key") == "business_capability"]
    if len(bc) != 1:
        errs.append(f"the concept map carries {len(bc)} business_capability entries, expected 1")
    else:
        concept = bc[0]
        implementation = concept.get("implementation") or {}
        table = implementation.get("table")
        if table != "capability":
            errs.append(f"business_capability concept implementation table is {table!r}, expected 'capability'")
        if concept.get("status") != "implemented":
            errs.append(f"business_capability concept status is {concept.get('status')!r}, expected 'implemented'")
    for concept in concepts:
        if not isinstance(concept, dict) or concept.get("status") != "implemented":
            continue
        table = (concept.get("implementation") or {}).get("table")
        if table == "business_capability":
            errs.append(f"concept {concept.get('key')} still requires the dropped business_capability table")
        if isinstance(table, str) and not creates_table(sql, table.lower()):
            errs.append(f"concept {concept.get('key')} claims table {table!r}, which no migration creates")
    match = re.search(r"const REQUIRED_CONCEPTS: \[&str; \d+\] = \[(.*?)\];", framework_text, re.S)
    if not match:
        errs.append("framework_targets.rs REQUIRED_CONCEPTS was not found")
    else:
        required = set(re.findall(r'"([^"]+)"', match.group(1)))
        missing = sorted(required - keys)
        if missing:
            errs.append(f"REQUIRED_CONCEPTS names concepts absent from the map: {missing}")
    if 'Some("business_capability")' not in framework_text:
        errs.append("framework_targets.rs no longer names the business_capability concept")
    if 'Some("capability")' not in framework_text:
        errs.append("framework_targets.rs does not assert the business_capability concept resolves to capability")
    return errs


def safe_work_items_errors(text):
    errs = []
    if "obj_description('business_capability'::regclass" in text:
        errs.append("safe_work_items.rs still queries the dropped business_capability table")
    if "obj_description('capability'::regclass" not in text:
        errs.append("safe_work_items.rs does not read the merged capability table comment")
    if "capability_table_comment_disambiguates" not in text:
        errs.append("safe_work_items.rs lost the capability table comment test")
    if "One capability definition" not in text:
        errs.append("safe_work_items.rs does not assert the one capability definition comment")
    if "business meaning" not in text or "action coverage" not in text:
        errs.append("safe_work_items.rs does not assert the two capability usages")
    return errs


def context_behaviour_errors(source):
    errs = []
    namespace = {
        "__name__": "check_data_architecture_probe",
        "__file__": str(ROOT / "scripts/check-data-architecture.py"),
    }
    try:
        exec(compile(source, "check-data-architecture.py", "exec"), namespace)
        context_for = namespace["context_for"]
        contexts = namespace["CONTEXTS"]
    except Exception as exc:
        return [f"check-data-architecture.py cannot be evaluated: {exc!r}"]
    expected = {
        "capability": "inference",
        "capability_agent": "inference",
        "capability_domain": "inference",
        "capability_relation": "inference",
        "business_capability": "delivery",
        "value_stream": "delivery",
        "team": "delivery",
        "tranche_team": "delivery",
        "epic": "delivery",
        "feature": "delivery",
        "pi_objective": "delivery",
        "pi_risk": "delivery",
        "pi_confidence_vote": "delivery",
        "strategic_theme": "delivery",
        "value_stream_budget": "delivery",
        "nonfunctional_requirement": "delivery",
        "card": "work",
        "document": "knowledge",
        "tool": "inference",
    }
    try:
        catalogue = json.loads(
            (ROOT / "docs/design/architecture/data-entities.json").read_text(encoding="utf-8")
        )
        by_table = {entity["table"]: entity["context"] for entity in catalogue.get("entities", [])}
    except Exception:
        by_table = {}
    for table, want in expected.items():
        try:
            got = context_for(table)
        except Exception as exc:
            errs.append(f"context_for({table!r}) raises {exc!r}")
            continue
        if got not in contexts:
            errs.append(f"context_for({table!r}) returned unknown context {got!r}")
        if got != want:
            errs.append(f"context_for({table!r}) is {got!r}, expected {want!r}")
        if table in by_table and got != by_table[table]:
            errs.append(
                f"context_for({table!r}) is {got!r}, catalogue context is {by_table[table]!r}"
            )
    return errs


def data_arch_errors(text):
    errs = []
    if "^business_capability$" in text:
        errs.append("check-data-architecture.py still matches ^business_capability$ as a capability rule")
    if re.search(r"business_capabilities\.", text):
        errs.append("check-data-architecture.py references business_capabilities.*")
    errs.extend(context_behaviour_errors(text))
    return errs


if tag == "CU0.1":
    spec = read("docs/SPEC_V2.md")
    for problem in spec_errors(spec):
        error(problem)
    mutated = spec.replace(
        "### 8.2 SAFe 6.0 as the programme cadence",
        "### 8.2 SAFe 6.0 as the programme cadence\n\n**Two capabilities, two tables.** The business capability is `business_capability`.",
        1,
    )
    if mutated == spec:
        error("negative fixture could not seed the old two-tables claim into §8.2")
    elif not spec_errors(mutated):
        error("negative fixture: spec_errors accepted the old business_capability table claim")
    mutated = spec.replace(
        "**One capability definition, two usages.**",
        "**One capability definition, two usages.** `business_capability` is the capability catalogue.",
        1,
    )
    if mutated == spec:
        error("negative fixture could not seed the business_capability-is-catalogue claim")
    elif not spec_errors(mutated):
        error("negative fixture: spec_errors accepted a claim that business_capability is the capability catalogue")
    mutated = spec.replace("; it is not a capability catalogue", "", 1)
    if mutated != spec and not spec_errors(mutated):
        error("negative fixture: spec_errors accepted a legacy business_capability mention without the disclaimer")

elif tag == "CU0.2":
    model = read("docs/plans/architecture/capability-model.md")
    for problem in capability_model_errors(model):
        error(problem)
    mutated = model.replace("**C-22**", "**X-22**", 1)
    if mutated == model:
        error("negative fixture could not remove C-22 from capability-model.md")
    elif not capability_model_errors(mutated):
        error("negative fixture: capability_model_errors accepted a model missing C-22")
    mutated = re.sub(r"(?m)^\| \*\*C-03\*\* \| Project delivery \|.*\n", "", model, count=1)
    if mutated == model:
        error("negative fixture could not drop the C-03 base row from the §2 catalogue")
    elif not capability_model_errors(mutated):
        error("negative fixture: capability_model_errors accepted a §2 catalogue missing the base row C-03")
    mutated = model.replace("| **C-11** | Sales |", "| **C-11** | Sales — **DEFERRED** |", 1)
    if mutated == model:
        error("negative fixture could not mark C-11 DEFERRED in capability-model.md")
    elif not capability_model_errors(mutated):
        error("negative fixture: capability_model_errors accepted a §2 catalogue with C-11 DEFERRED")
    mutated = model + "\n`business_capabilities.list`\n"
    if not capability_model_errors(mutated):
        error("negative fixture: capability_model_errors accepted a business_capabilities.* reference")

elif tag == "CU0.3":
    decision = read(
        "docs/conveyor-strategy-architecture-2026-12-19/00-decisions/02-capability-catalogue-decision.md"
    )
    for problem in decision_errors(decision):
        error(problem)
    mutated = decision.replace(
        "**operations → `organisation_governance`**",
        "**operations → `platform_tools`**",
        1,
    )
    if mutated == decision:
        error("negative fixture could not alter the operations→organisation_governance mapping")
    elif not decision_errors(mutated):
        error("negative fixture: decision_errors accepted a wrong operations domain mapping")

elif tag == "CU0.4":
    spec = read("docs/SPEC_V2.md")
    programme = read("docs/plans/architecture/programme-architecture.md")
    for problem in delivery_area_errors(spec, programme):
        error(problem)
    mutated = spec.replace("`platform_tools`", "`tools_removed`", 1)
    if mutated == spec:
        error("negative fixture could not remove an L1 domain from SPEC §0.2")
    elif not delivery_area_errors(mutated, programme):
        error("negative fixture: delivery_area_errors accepted a missing L1 capability domain")
    mutated = programme.replace("programme delivery areas", "capability domains", 1)
    if mutated == programme:
        error("negative fixture could not relabel the delivery areas in programme-architecture §4")
    elif not delivery_area_errors(spec, mutated):
        error("negative fixture: delivery_area_errors accepted §0.2 items called capability domains")

elif tag == "CU0.5":
    try:
        standard = json.loads(read("seed/output-standard.json"))
    except json.JSONDecodeError as exc:
        error(f"seed/output-standard.json is not valid JSON: {exc}")
        standard = {}
    framework = read("crates/actions/tests/framework_targets.rs")
    safe_test = read("crates/actions/tests/safe_work_items.rs")
    check_script = read("scripts/check-data-architecture.py")
    sql = migrations_sql()
    for problem in concept_errors(standard, framework, sql):
        error(problem)
    for problem in safe_work_items_errors(safe_test):
        error(problem)
    for problem in data_arch_errors(check_script):
        error(problem)

    code, out = run([sys.executable, "-I", "scripts/check-output-standard.py"])
    if code != 0:
        error(f"check-output-standard.py exited {code}: {out.strip()[:300]}")
    code, out = run([sys.executable, "-I", "scripts/check-data-architecture.py", "--check"])
    if code != 0:
        error(f"check-data-architecture.py --check exited {code}: {out.strip()[:300]}")

    # Negative fixtures: tampered sources must be refused by the same static checks.
    if standard:
        bad = copy.deepcopy(standard)
        for concept in bad.get("standards", {}).get("concepts", []):
            if concept.get("key") == "business_capability":
                concept.setdefault("implementation", {})["table"] = "business_capability"
        if not concept_errors(bad, framework, sql):
            error("negative fixture: concept_errors accepted a concept resolved to business_capability")
    if not safe_work_items_errors(
        safe_test
        + "\n// sqlx::query_scalar(\"SELECT obj_description('business_capability'::regclass, 'pg_class')\")\n"
    ):
        error("negative fixture: safe_work_items_errors accepted a business_capability table query")
    if not data_arch_errors(check_script + "\n# ^business_capability$\n"):
        error("negative fixture: data_arch_errors accepted the old business_capability rule")
    broken = check_script.replace('    "business_capability": "delivery",\n', "", 1)
    if broken == check_script:
        error("negative fixture could not remove the legacy business_capability override")
    elif not data_arch_errors(broken):
        error("negative fixture: data_arch_errors accepted a script where business_capability raises KeyError")
    broken = check_script.replace("^capability|^work_package_memory$", "^work_package_memory$", 1)
    if broken != check_script and not data_arch_errors(broken):
        error("negative fixture: data_arch_errors accepted a script where capability matches no rule")

else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    sys.exit(1)

if tag == "CU0.1":
    print(
        "ok: CU0.1 SPEC §8.2 and D79 state one capability definition with two usages; "
        "the legacy business_capability table is named only as awaiting its DU4 #3165 drop"
    )
elif tag == "CU0.2":
    print(
        "ok: CU0.2 capability-model.md is a projection of the live catalogue, its §2 carries "
        "the post-#4163 catalogue C-01…C-24 (24 defined; 24 active once C-U1 #3147 lands, "
        "C-11 opened with M3 on 2026-12-27, C-23 Research, C-24 HR staffing) and no "
        "business_capabilities.* reference"
    )
elif tag == "CU0.3":
    print(
        "ok: CU0.3 guard over the unchanged decision record: it carries C-01…C-22, the two "
        "re-scopes, the five new capabilities, seven tenant-editable default domains and the "
        "corrected 9→7 mapping"
    )
elif tag == "CU0.4":
    print(
        "ok: CU0.4 programme-architecture §4 and SPEC §0.2 name the seven L1 capability domains "
        "as seeded platform defaults and the five §0.2 items as programme delivery areas"
    )
else:
    print(
        "ok: CU0.5 the framework map, its test and the data-architecture check re-point to capability; "
        "context_for resolves every documented table and the legacy business_capability table; "
        "no test or script still requires the dropped table "
        "(Rust source checked statically; compile/runtime pending preflight)"
    )
PY
  then
    fail=1
  fi
}

case "$scenario" in
  CU0.1 | CU0.2 | CU0.3 | CU0.4 | CU0.5) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_capability_reconcile.sh CU0.1|CU0.2|CU0.3|CU0.4|CU0.5" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_capability_reconcile: FAIL" >&2
  exit 1
fi
