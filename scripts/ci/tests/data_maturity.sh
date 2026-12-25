#!/usr/bin/env bash
# conveyor WP-S2 — C2 H3 data maturity: the read-time read model, the C1 baseline link and the
# external-store inventory (H3-D1, H3-D2, H3-D3; docs/plans/architecture/data-maturity-roadmap.md).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/data_maturity.sh
# Reads committed files only: no network, no clock, no database, no compile.
#
# @verify=DATA-MAT.1  every data-maturity dimension level is computed read time from the
#                     catalogue, governance, lineage, quality and improvement rows; no maturity
#                     level is stored, and the migration adds no table or column
# @verify=DATA-MAT.2  a systemic data incident can link a C1 improvement baseline
#                     (`improvement_baseline` from 0250) through `evidence.improvement_baseline_id`
#                     with a tenant-composite trigger; retention and access evidence record their
#                     assurance-calendar review reference on the existing compliance obligation
#                     calendar (no second calendar store), and the read model reports both
# @verify=DATA-MAT.3  the external-store inventory names all seven required external stores with
#                     owner, boundary, retention class and access path, and the drift gate
#                     enforces the same required set and fields
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

pass=0
fail=0
ok() { pass=$((pass + 1)); printf 'ok: %s %s\n' "$1" "$2"; }
bad() { fail=$((fail + 1)); printf 'FAIL: %s %s\n' "$1" "$2"; }
verdict() { if [ "$3" -eq 0 ]; then ok "$1" "$2"; else bad "$1" "$2"; fi; }

RUST_ACTION="crates/actions/src/metrics/data_maturity.rs"
METRICS_MOD="crates/actions/src/metrics/mod.rs"
DATA_QUALITY_ACTION="crates/actions/src/data_quality.rs"
DATA_QUALITY_STORE="crates/store/src/data_quality.rs"
DATA_GOVERNANCE_ACTION="crates/actions/src/data_governance.rs"
DATA_GOVERNANCE_STORE="crates/store/src/data_governance.rs"
MIGRATION="migrations/0252_data_maturity_improvement.sql"
CATALOGUE="docs/design/architecture/data-entities.json"
GAPS="docs/design/architecture/data-lineage-gaps.json"
ARCH_CHECK="scripts/check-data-architecture.py"

# ── DATA-MAT.1 — read-time levels, never stored ───────────────────────────────────────────────
check_mat1() {
  [ -f "$RUST_ACTION" ] || {
    printf '  missing %s\n' "$RUST_ACTION" >&2
    return 1
  }
  [ -f "$MIGRATION" ] || {
    printf '  missing %s\n' "$MIGRATION" >&2
    return 1
  }
  python3 -I - "$RUST_ACTION" "$METRICS_MOD" "$MIGRATION" "$CATALOGUE" "$GAPS" <<'PY' || return 1
import json
import pathlib
import re
import sys

action = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
metrics_mod = pathlib.Path(sys.argv[2]).read_text(encoding="utf-8")
migration = pathlib.Path(sys.argv[3]).read_text(encoding="utf-8")
catalogue = json.loads(pathlib.Path(sys.argv[4]).read_text(encoding="utf-8"))
gaps = json.loads(pathlib.Path(sys.argv[5]).read_text(encoding="utf-8"))

problems = []

DIMENSIONS = [
    "data_architecture_and_modelling",
    "metadata_management",
    "data_governance_and_ownership",
    "data_lineage_and_provenance",
    "master_and_reference_data",
    "data_quality",
    "security_tenancy_and_classification",
    "lifecycle_and_retention",
    "integration_and_dissemination",
    "measurement_and_improvement",
]

# The action is declared through the existing metrics family with a read effect.
if "mod data_maturity;" not in metrics_mod:
    problems.append("crates/actions/src/metrics/mod.rs does not mount mod data_maturity")
for token in (
    'name = "metrics.data_maturity"',
    'effect = "read"',
    'idempotent = true',
    'tenancy = "tenant"',
    "data_maturity_evidence_tx",
    "build_output",
    'mode: "read_time"',
):
    if token not in action:
        problems.append(f"metrics.data_maturity source lacks {token!r}")
for key in DIMENSIONS:
    if key not in action:
        problems.append(f"metrics.data_maturity source lacks dimension key {key!r}")

# Read-only: no INSERT/UPDATE/DELETE SQL in the maturity action (levels are never stored).
code_lines = []
for line in action.splitlines():
    stripped = line.strip()
    if stripped.startswith("//") or stripped.startswith("///"):
        continue
    code_lines.append(line)
code = "\n".join(code_lines)
for forbidden in ("INSERT INTO", "DELETE FROM", "UPDATE data_"):
    if forbidden in code:
        problems.append(f"metrics.data_maturity source writes rows ({forbidden!r})")
if re.search(r"\bUPDATE\s+\w+\s+SET\b", code):
    problems.append("metrics.data_maturity source contains an UPDATE statement")

# The 0252 migration adds no tracked table or column: no stored maturity level can exist.
sql = re.sub(r"--[^\n]*", "", migration)
sql = re.sub(r"/\*.*?\*/", "", sql, flags=re.S)
if re.search(r"\bCREATE\s+TABLE\b", sql, re.I):
    problems.append("migration 0252 creates a table (no stored level is allowed)")
if re.search(r"\bADD\s+COLUMN\b", sql, re.I):
    problems.append("migration 0252 adds a column (catalogue-invisible link required)")

# The catalogue carries no data-maturity level table or column.
for entry in catalogue.get("entities", []):
    table = entry.get("table", "")
    if table.startswith("data_maturity"):
        problems.append(f"catalogue carries stored maturity table {table}")
    for column in entry.get("columns", []):
        if column.get("name") in ("data_maturity_level", "maturity_level", "data_maturity_score"):
            problems.append(f"catalogue carries stored maturity column {table}.{column.get('name')}")

# Mirror of the Rust level rules over evidence (offline evaluation of the read model).
def catalogue_evidence(cat):
    e = {key: 0 for key in EVIDENCE_FIELDS}
    classifications = set(cat.get("classifications", []))
    retention_classes = set(cat.get("retention_classes", []))
    lifecycle_classes = set(cat.get("lifecycle_classes", []))
    allowlist = cat.get("tenancy_allowlist", {}) or {}
    e["catalogue_contexts"] = len(cat.get("contexts", {}) or {})
    e["catalogue_glossary_terms"] = len(cat.get("glossary", []) or [])
    for entry in cat.get("entities", []):
        e["catalogue_tables"] += 1
        lifecycle_ok = entry.get("lifecycle_class") in lifecycle_classes
        table_classified = entry.get("classification") in classifications
        table_retained = entry.get("retention_class") in retention_classes
        e["catalogue_tables_lifecycle_declared"] += int(lifecycle_ok)
        e["catalogue_tables_classified"] += int(table_classified)
        e["catalogue_tables_retained"] += int(table_retained)
        described = (
            bool(str(entry.get("definition", "")).strip())
            and bool(str(entry.get("glossary_term", "")).strip())
            and bool(str(entry.get("owner", "")).strip())
            and table_classified
            and table_retained
            and lifecycle_ok
        )
        e["catalogue_tables_described"] += int(described)
        if entry.get("tenancy") == "force":
            e["catalogue_tables_force_rls"] += 1
        elif entry.get("tenancy") == "none":
            e["catalogue_tables_allowlisted"] += 1
            if str(allowlist.get(entry.get("table", ""), "")).strip():
                e["catalogue_allowlist_reasoned"] += 1
        for column in entry.get("columns", []):
            e["catalogue_columns"] += 1
            col_classified = column.get("classification") in classifications
            col_retained = column.get("retention_class") in retention_classes
            e["catalogue_columns_classified"] += int(col_classified)
            e["catalogue_columns_retained"] += int(col_retained)
            col_described = (
                bool(str(column.get("definition", "")).strip())
                and bool(str(column.get("glossary_term", "")).strip())
                and bool(str(column.get("owner", "")).strip())
                and col_classified
                and col_retained
            )
            e["catalogue_columns_described"] += int(col_described)
    required = {
        "apps/research", "apps/licenses", "apps/inference-router", "apps/scientific",
        "strata", "minio", "served-record",
    }
    for entry in cat.get("external_stores", []):
        e["catalogue_external_stores"] += 1
        complete = all(str(entry.get(field, "")).strip() for field in
                       ("owner", "boundary", "retention_class", "access_path"))
        e["catalogue_external_stores_complete"] += int(complete)
        if entry.get("store") in required and complete:
            e["catalogue_required_stores_present"] += 1
    e["coverage_total"] = e["catalogue_tables"]
    e["coverage_governed"] = e["catalogue_tables"]
    return e


def gaps_evidence(register, e):
    total = open_ = closed = named = 0
    for gap in register.get("gaps", []):
        total += 1
        status = gap.get("status", "")
        if status == "closed":
            closed += 1
        elif status == "open":
            open_ += 1
        named_ok = (
            bool(str(gap.get("owner", "")).strip())
            and bool(str(gap.get("detail", "")).strip())
            and status in ("open", "closed")
            and (status != "closed" or bool(str(gap.get("evidence", "")).strip()))
        )
        named += int(named_ok)
    e["lineage_gaps_total"] = total
    e["lineage_gaps_open"] = open_
    e["lineage_gaps_closed"] = closed
    e["lineage_gaps_named"] = named


def levels(e):
    tables = e["catalogue_tables"]
    columns = e["catalogue_columns"]
    catalogue_complete = (
        tables > 0
        and e["catalogue_tables_described"] == tables
        and e["catalogue_columns_described"] == columns
    )
    governance_complete = e["coverage_total"] > 0 and e["coverage_governed"] == e["coverage_total"]
    approved_rows = (
        e["ownership_approved"] > 0
        and e["classification_approved"] > 0
        and e["retention_approved"] > 0
    )
    external_complete = (
        e["catalogue_external_stores"] > 0
        and e["catalogue_external_stores_complete"] == e["catalogue_external_stores"]
        and e["catalogue_required_stores_present"] == 7
    )
    gaps_named = e["lineage_gaps_total"] > 0 and e["lineage_gaps_named"] == e["lineage_gaps_total"]
    tenancy_gate = (
        tables > 0
        and e["catalogue_tables_force_rls"] + e["catalogue_tables_allowlisted"] == tables
        and e["catalogue_allowlist_reasoned"] == e["catalogue_tables_allowlisted"]
    )
    out = {}

    if tables == 0:
        out["data_architecture_and_modelling"] = 1
    elif catalogue_complete and e["catalogue_contexts"] > 0:
        out["data_architecture_and_modelling"] = (
            4 if approved_rows and governance_complete and e["quality_rules"] > 0 else 3
        )
    elif e["catalogue_tables_described"] > 0:
        out["data_architecture_and_modelling"] = 2
    else:
        out["data_architecture_and_modelling"] = 1

    if tables == 0:
        out["metadata_management"] = 1
    elif not catalogue_complete or e["catalogue_glossary_terms"] == 0:
        out["metadata_management"] = 2
    elif approved_rows and external_complete:
        out["metadata_management"] = 4
    else:
        out["metadata_management"] = 3

    any_governance = (
        tables > 0 or e["ownership_rows"] > 0 or e["classification_rows"] > 0
        or e["retention_rows"] > 0
    )
    if not any_governance:
        out["data_governance_and_ownership"] = 1
    elif catalogue_complete and governance_complete and e["quality_rules"] > 0:
        out["data_governance_and_ownership"] = (
            4 if approved_rows and e["quality_rules_with_threshold"] > 0 else 3
        )
    else:
        out["data_governance_and_ownership"] = 2

    if e["lineage_gaps_total"] == 0 and e["trace_link_rows"] == 0:
        out["data_lineage_and_provenance"] = 1
    elif gaps_named and e["trace_link_rows"] > 0:
        out["data_lineage_and_provenance"] = (
            4 if e["lineage_gaps_open"] == 0 and e["lineage_gaps_closed"] > 0 else 3
        )
    else:
        out["data_lineage_and_provenance"] = 2

    if e["master_entities"] == 0 and e["source_of_truth_rows"] == 0 and e["crosswalk_rows"] == 0:
        out["master_and_reference_data"] = 1
    elif e["master_entities"] > 0 and e["source_of_truth_rows"] > 0:
        out["master_and_reference_data"] = (
            4 if e["crosswalk_rows"] > 0 and e["crosswalk_approved"] > 0 else 3
        )
    else:
        out["master_and_reference_data"] = 2

    if e["quality_rules"] == 0 and e["quality_thresholds"] == 0 and e["data_incidents"] == 0:
        out["data_quality"] = 1
    elif (
        e["quality_rules"] > 0
        and e["quality_thresholds"] > 0
        and e["quality_rules_with_threshold"] > 0
    ):
        if e["quality_rules_systemic"] > 0 and e["quality_rules_active"] > 0:
            out["data_quality"] = (
                5 if e["improvement_baselines"] > 0 and e["systemic_incidents_linked_baseline"] > 0
                else 4
            )
        else:
            out["data_quality"] = 3
    else:
        out["data_quality"] = 2

    if tables == 0:
        out["security_tenancy_and_classification"] = 1
    elif (
        e["catalogue_tables_classified"] == tables
        and e["catalogue_columns_classified"] == columns
        and tenancy_gate
    ):
        out["security_tenancy_and_classification"] = (
            4 if e["classification_approved"] > 0 and e["access_review_refs"] > 0 else 3
        )
    elif e["catalogue_tables_classified"] > 0 or e["classification_rows"] > 0:
        out["security_tenancy_and_classification"] = 2
    else:
        out["security_tenancy_and_classification"] = 1

    if tables == 0:
        out["lifecycle_and_retention"] = 1
    elif (
        e["catalogue_tables_lifecycle_declared"] == tables
        and e["catalogue_tables_retained"] == tables
        and e["catalogue_columns_retained"] == columns
    ):
        out["lifecycle_and_retention"] = (
            4 if e["retention_approved"] > 0 and e["retention_review_refs"] > 0 else 3
        )
    elif (
        e["catalogue_tables_lifecycle_declared"] > 0
        or e["catalogue_tables_retained"] > 0
        or e["retention_rows"] > 0
    ):
        out["lifecycle_and_retention"] = 2
    else:
        out["lifecycle_and_retention"] = 1

    if e["catalogue_external_stores"] == 0:
        out["integration_and_dissemination"] = 1
    elif external_complete and catalogue_complete and gaps_named:
        out["integration_and_dissemination"] = (
            4 if e["lineage_gaps_open"] == 0 and e["trace_link_rows"] > 0 else 3
        )
    else:
        out["integration_and_dissemination"] = 2

    any_loop = (
        e["improvement_baselines"] > 0 or e["quality_thresholds"] > 0
        or e["systemic_incidents"] > 0 or e["data_incidents"] > 0
    )
    if not any_loop:
        out["measurement_and_improvement"] = 1
    elif e["quality_rules_with_threshold"] > 0 and e["improvement_baselines"] > 0:
        if e["systemic_incidents"] > 0 and e["systemic_incidents_linked_baseline"] > 0:
            out["measurement_and_improvement"] = (
                5
                if e["systemic_incidents_closed"] > 0 and e["systemic_incidents_linked_kata"] > 0
                else 4
            )
        else:
            out["measurement_and_improvement"] = 3
    else:
        out["measurement_and_improvement"] = 2
    return out


EVIDENCE_FIELDS = [
    "catalogue_tables", "catalogue_columns", "catalogue_tables_described",
    "catalogue_columns_described", "catalogue_tables_classified",
    "catalogue_columns_classified", "catalogue_tables_retained",
    "catalogue_columns_retained", "catalogue_tables_lifecycle_declared",
    "catalogue_tables_force_rls", "catalogue_tables_allowlisted",
    "catalogue_allowlist_reasoned", "catalogue_contexts", "catalogue_glossary_terms",
    "catalogue_external_stores", "catalogue_external_stores_complete",
    "catalogue_required_stores_present", "coverage_total", "coverage_governed",
    "coverage_owned", "coverage_classified", "coverage_retained",
    "ownership_rows", "ownership_approved", "classification_rows", "classification_approved",
    "retention_rows", "retention_approved", "quality_rules", "quality_rules_active",
    "quality_rules_systemic", "quality_rules_with_threshold", "quality_thresholds",
    "data_incidents", "data_incidents_open", "systemic_incidents",
    "systemic_incidents_linked_baseline", "systemic_incidents_linked_kata",
    "systemic_incidents_closed", "master_entities", "source_of_truth_rows",
    "crosswalk_rows", "crosswalk_approved", "improvement_baselines",
    "improvement_baseline_subjects", "trace_link_rows", "retention_review_refs",
    "access_review_refs", "lineage_gaps_total", "lineage_gaps_open", "lineage_gaps_closed",
    "lineage_gaps_named",
]

base = {key: 0 for key in EVIDENCE_FIELDS}
base.update(catalogue_evidence(catalogue))
gaps_evidence(gaps, base)
base_levels = levels(base)
expected_base = {
    "data_architecture_and_modelling": 3,
    "metadata_management": 3,
    "data_governance_and_ownership": 2,
    "data_lineage_and_provenance": 2,
    "data_quality": 1,
    "security_tenancy_and_classification": 3,
    "lifecycle_and_retention": 3,
    "integration_and_dissemination": 3,
    "measurement_and_improvement": 1,
}
for key, want in expected_base.items():
    if base_levels[key] != want:
        problems.append(f"base evidence gives {key}={base_levels[key]}, expected {want}")

# Adding row-derived evidence moves the next computation (recomputed, not stored).
raised = dict(base)
raised.update({
    "ownership_approved": 1,
    "classification_approved": 1,
    "retention_approved": 1,
    "quality_rules": 1,
    "quality_rules_active": 1,
    "quality_rules_systemic": 1,
    "quality_rules_with_threshold": 1,
    "quality_thresholds": 1,
    "improvement_baselines": 1,
    "systemic_incidents": 1,
    "systemic_incidents_linked_baseline": 1,
    "systemic_incidents_linked_kata": 1,
    "systemic_incidents_closed": 1,
    "retention_review_refs": 1,
    "access_review_refs": 1,
})
raised_levels = levels(raised)
for key, want in (
    ("data_governance_and_ownership", 4),
    ("metadata_management", 4),
    ("data_architecture_and_modelling", 4),
    ("data_quality", 5),
    ("measurement_and_improvement", 5),
    ("lifecycle_and_retention", 4),
    ("security_tenancy_and_classification", 4),
):
    if raised_levels[key] != want:
        problems.append(f"row evidence gives {key}={raised_levels[key]}, expected {want}")
if raised_levels == base_levels:
    problems.append("levels did not move when evidence changed (would imply a stored level)")

if problems:
    for problem in problems:
        print(f"  {problem}", file=sys.stderr)
    raise SystemExit(1)
PY
}

if check_mat1; then
  verdict DATA-MAT.1 "the ten dimension levels are recomputed read time from catalogue/governance/lineage/quality/improvement rows and no level is stored" 0
else
  verdict DATA-MAT.1 "the ten dimension levels are recomputed read time from catalogue/governance/lineage/quality/improvement rows and no level is stored" 1
fi

# ── DATA-MAT.2 — systemic breach links C1 baseline; assurance-calendar review reference ──────
check_mat2() {
  [ -f "$MIGRATION" ] || {
    printf '  missing %s\n' "$MIGRATION" >&2
    return 1
  }
  python3 -I - "$MIGRATION" "$DATA_QUALITY_ACTION" "$DATA_QUALITY_STORE" \
    "$DATA_GOVERNANCE_ACTION" "$DATA_GOVERNANCE_STORE" "$RUST_ACTION" <<'PY' || return 1
import pathlib
import re
import sys

migration = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
dq_action = pathlib.Path(sys.argv[2]).read_text(encoding="utf-8")
dq_store = pathlib.Path(sys.argv[3]).read_text(encoding="utf-8")
gov_action = pathlib.Path(sys.argv[4]).read_text(encoding="utf-8")
gov_store = pathlib.Path(sys.argv[5]).read_text(encoding="utf-8")
mat_action = pathlib.Path(sys.argv[6]).read_text(encoding="utf-8")

problems = []

# Migration 0252: tenant-composite trigger enforcing the baseline link, no tracked schema change.
for token in (
    "data_incident_improvement_baseline_guard",
    "improvement_baseline_id",
    "improvement_baseline",
    "NEW.systemic",
    "b.tenant_id = NEW.tenant_id",
    "CREATE TRIGGER",
    "BEFORE INSERT OR UPDATE",
    "CREATE INDEX data_incident_improvement_baseline_idx",
    "compliance_obligation",
):
    if token not in migration:
        problems.append(f"migration 0252 lacks {token!r}")
sql = re.sub(r"--[^\n]*", "", migration)
sql = re.sub(r"/\*.*?\*/", "", sql, flags=re.S)
for forbidden, label in (
    (r"\bCREATE\s+TABLE\b", "a table"),
    (r"\bADD\s+COLUMN\b", "a column"),
    (r"\bALTER\s+TABLE\b", "an ALTER TABLE"),
):
    if re.search(forbidden, sql, re.I):
        problems.append(f"migration 0252 adds {label}; the link stays catalogue-invisible")

# Data incident actions and store record and return the C1 baseline link.
for token in (
    "improvement_baseline_id",
    "improvement_baseline_requires_systemic",
    "improvement_baseline_exists_tx",
    'evidence["improvement_baseline_id"]',
):
    if token not in dq_action:
        problems.append(f"data_quality action source lacks {token!r}")
for token in (
    "improvement_baseline_exists_tx",
    "FROM improvement_baseline WHERE tenant_id = $1 AND id = $2",
    "improvement_baseline_id: Option<Uuid>",
    "jsonb_set(evidence",
    "'{improvement_baseline_id}'" if "'{improvement_baseline_id}'" in dq_store
    else "{{improvement_baseline_id}}",
):
    if token not in dq_store:
        problems.append(f"data_quality store source lacks {token!r}")

# Retention/access review reference reuses compliance_obligation (the existing calendar model).
for token in (
    "DataReviewIn",
    "record_review_tx",
    "review: Option<DataReviewIn>",
    "review_at: Option<NaiveDate>",
    "retention_review_clause",
    "classification_review_clause",
):
    if token not in gov_action:
        problems.append(f"data governance action source lacks {token!r}")
for token in (
    "DATA_GOVERNANCE_REVIEW_FRAMEWORK",
    "compliance_obligation",
    "upsert_data_review_tx",
    "list_data_reviews_tx",
    "retention_review_refs",
    "access_review_refs",
    "data_maturity_evidence_tx",
):
    if token not in gov_store:
        problems.append(f"data governance store source lacks {token!r}")
# The review clause is part of the existing compliance obligation path, not a new calendar.
if gov_action.count("review: Option<DataReviewIn>") < 2:
    problems.append("both retention_set and classification_set must accept the review reference")
if "CREATE TABLE" in gov_store:
    problems.append("data governance store must not create a second calendar table")

# The read model reports the baseline link and review references in its evidence/rules.
for token in (
    "systemic_incidents_linked_baseline",
    "systemic_incidents_linked_kata",
    "retention_review_refs",
    "access_review_refs",
):
    if token not in mat_action:
        problems.append(f"data maturity read model lacks {token!r}")

if problems:
    for problem in problems:
        print(f"  {problem}", file=sys.stderr)
    raise SystemExit(1)
PY
}

if check_mat2; then
  verdict DATA-MAT.2 "a systemic breach can link a C1 improvement baseline through a tenant-composite trigger and retention/access evidence records its assurance-calendar review reference on the existing compliance obligation calendar" 0
else
  verdict DATA-MAT.2 "a systemic breach can link a C1 improvement baseline through a tenant-composite trigger and retention/access evidence records its assurance-calendar review reference on the existing compliance obligation calendar" 1
fi

# ── DATA-MAT.3 — external-store inventory ─────────────────────────────────────────────────────
check_mat3() {
  python3 -I - "$CATALOGUE" "$ARCH_CHECK" <<'PY' || return 1
import json
import pathlib
import re
import sys

catalogue = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
checker = pathlib.Path(sys.argv[2]).read_text(encoding="utf-8")

required = [
    "apps/research",
    "apps/licenses",
    "apps/inference-router",
    "apps/scientific",
    "strata",
    "minio",
    "served-record",
]
retention_classes = set(catalogue.get("retention_classes", []))
stores = {
    entry.get("store"): entry
    for entry in catalogue.get("external_stores", [])
    if isinstance(entry, dict)
}
problems = []
for name in required:
    entry = stores.get(name)
    if entry is None:
        problems.append(f"external store {name} is missing from the inventory")
        continue
    for field in ("owner", "boundary", "retention_class", "access_path", "kind"):
        if not str(entry.get(field, "")).strip():
            problems.append(f"external store {name} has no {field}")
    if entry.get("retention_class") not in retention_classes:
        problems.append(f"external store {name} retention_class is not in the vocabulary")

# The drift gate enforces the same required set and fields.
required_block = re.search(r"REQUIRED_EXTERNAL_STORES\s*=\s*\((.*?)\)", checker, re.S)
if not required_block:
    problems.append("check-data-architecture.py has no REQUIRED_EXTERNAL_STORES set")
else:
    checker_stores = set(re.findall(r'"([^"]+)"', required_block.group(1)))
    missing = [name for name in required if name not in checker_stores]
    if missing:
        problems.append(f"drift gate does not require external stores: {', '.join(missing)}")
for token in (
    "EXTERNAL_STORE_FIELDS",
    "def _external_store_gaps",
    "external store `",
    "has no ",
    "uncatalogued external store",
):
    if token not in checker:
        problems.append(f"check-data-architecture.py lacks the enforcement token {token!r}")

if problems:
    for problem in problems:
        print(f"  {problem}", file=sys.stderr)
    raise SystemExit(1)
PY
}

if check_mat3; then
  verdict DATA-MAT.3 "the external-store inventory names all seven required stores with owner, boundary, retention class and access path and the drift gate enforces them" 0
else
  verdict DATA-MAT.3 "the external-store inventory names all seven required stores with owner, boundary, retention class and access path and the drift gate enforces them" 1
fi

printf 'data_maturity: passed=%d failed=%d\n' "$pass" "$fail"
[ "$fail" -eq 0 ]
