#!/usr/bin/env bash
# conveyor#2782 — data ownership, classification and retention governance harness.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/data_governance.sh
# Reads committed files and fixtures only: no network, no clock, no database.
#
# @verify=DATA-GOV.1  the governance coverage read model counts every governed catalogued
#                      table and names any table missing an owner, classification or retention
# @verify=DATA-GOV.2  a retention class/policy with no enforcing path is refused naming the
#                      policy and the missing enforcing path
# @verify=DATA-GOV.5  the governance gate refuses an ungoverned catalogued table by name and
#                      passes a fully governed fixture table
#
# The quality scenarios (DATA-GOV.3/DATA-GOV.4) live in data_governance_quality.sh when that
# slice has merged; this one entrypoint runs them when present. Additional scenario functions
# can be added here without changing the entrypoint.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

CHECK="python3 -I scripts/check-data-governance.py"
DATA="docs/design/architecture/data-governance.json"
CATALOGUE="docs/design/architecture/data-entities.json"
MIGRATION="migrations/0201_data_governance.sql"
FIX="scripts/ci/tests/fixtures/data-governance"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/data-governance.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

pass=0
fail=0
ok() { pass=$((pass + 1)); printf 'ok: %s %s\n' "$1" "$2"; }
no() { fail=$((fail + 1)); printf 'FAIL: %s %s\n' "$1" "$2"; }
verdict() { if [ "$3" -eq 0 ]; then ok "$1" "$2"; else no "$1" "$2"; fi; }

# ── DATA-GOV.1 — the governance coverage read model over the catalogued tables ─────────────
check_gov1() {
  $CHECK --read-model >"$TMP/read-model.json" 2>"$TMP/read-model.err" || {
    cat "$TMP/read-model.err"
    return 1
  }
  python3 -I - "$TMP/read-model.json" "$CATALOGUE" <<'PY'
import json, sys
model = json.load(open(sys.argv[1], encoding="utf-8"))
catalogue = json.load(open(sys.argv[2], encoding="utf-8"))
entities = catalogue.get("entities", [])
cov = model.get("coverage", {})
if cov.get("total") != len(entities):
    print("coverage total", cov.get("total"), "!= catalogued tables", len(entities))
    sys.exit(1)
if cov.get("governed") != len(entities) or cov.get("missing"):
    print("coverage is not complete:", cov)
    sys.exit(1)
if not (cov.get("owned") == cov.get("classified") == cov.get("retained") == len(entities)):
    print("coverage counts disagree:", cov)
    sys.exit(1)
if not model.get("classifications") or not model.get("retention_classes"):
    print("read model lacks a closed vocabulary:", model)
    sys.exit(1)
PY
  [ $? -eq 0 ] || return 1

  # The same read model over a fixture with ungoverned tables names each table and field.
  $CHECK --read-model --data "$FIX/governance.json" --catalogue "$FIX/catalogue-missing.json" \
    >"$TMP/missing-model.json" 2>"$TMP/missing-model.err" || {
    cat "$TMP/missing-model.err"
    return 1
  }
  python3 -I - "$TMP/missing-model.json" <<'PY'
import json, sys
model = json.load(open(sys.argv[1], encoding="utf-8"))
cov = model.get("coverage", {})
expected_missing = {
    "missing_owner_fixture": ["owner"],
    "missing_classification_fixture": ["classification"],
    "missing_retention_fixture": ["retention_class"],
    "ungoverned_fixture": ["owner", "classification", "retention_class"],
}
missing = {item["table"]: sorted(item["missing"]) for item in cov.get("missing", [])}
if cov.get("total") != 5 or cov.get("governed") != 1:
    print("fixture coverage counts wrong:", cov)
    sys.exit(1)
for table, fields in expected_missing.items():
    if missing.get(table) != sorted(fields):
        print(f"table {table} missing {missing.get(table)}, expected {fields}")
        sys.exit(1)
if "governed_fixture" in missing:
    print("the fully governed fixture table was named missing")
    sys.exit(1)
PY
  [ $? -eq 0 ] || return 1

  # The governance schema is enforced rows in migration 0201 and matches the ledger.
  [ -f "$MIGRATION" ] \
    && grep -q 'CREATE TABLE data_asset_ownership' "$MIGRATION" \
    && grep -q 'CREATE TABLE data_classification (' "$MIGRATION" \
    && grep -q 'CREATE TABLE data_retention_policy' "$MIGRATION" \
    && grep -q 'CREATE TABLE data_classification_class' "$MIGRATION" \
    && grep -q 'CREATE TABLE data_retention_class' "$MIGRATION" \
    && grep -q 'ALTER TABLE data_asset_ownership FORCE ROW LEVEL SECURITY' "$MIGRATION" \
    && grep -q 'ALTER TABLE data_classification FORCE ROW LEVEL SECURITY' "$MIGRATION" \
    && grep -q 'ALTER TABLE data_retention_policy FORCE ROW LEVEL SECURITY' "$MIGRATION" \
    && grep -q 'approval_state' "$MIGRATION" \
    && python3 scripts/check-migration-ledger.py --check >/dev/null 2>&1
  return $?
}
if check_gov1; then
  verdict DATA-GOV.1 "the governance coverage read model counts governed tables and names every missing table" 0
else
  verdict DATA-GOV.1 "the governance coverage read model counts governed tables and names every missing table" 1
fi

# ── DATA-GOV.2 — a retention policy with no enforcing path is refused ───────────────────────
check_gov2() {
  local out rc
  out="$($CHECK --check --data "$FIX/governance-no-enforcing-path.json" \
    --catalogue "$FIX/catalogue-governed.json" 2>&1)"
  rc=$?
  if [ "$rc" -eq 0 ]; then
    printf '  a retention policy with an empty enforcing_path was accepted\n' >&2
    return 1
  fi
  case "$out" in
    *"retention.fixture-no-path"*) ;;
    *)
      printf '  refusal did not name the policy:\n%s\n' "$out" >&2
      return 1
      ;;
  esac
  case "$out" in
    *"enforcing_path"*) ;;
    *)
      printf '  refusal did not name the missing enforcing_path:\n%s\n' "$out" >&2
      return 1
      ;;
  esac

  # A policy row with the field absent altogether is refused the same way.
  python3 -I - "$FIX/governance.json" "$TMP/no-path-key.json" <<'PY'
import json, sys
data = json.load(open(sys.argv[1], encoding="utf-8"))
data["retention_policies"].append({
    "policy": "retention.fixture-missing-key",
    "subject_kind": "knowledge_class",
    "subject_name": "fixture_knowledge_class",
    "retention_class": "operational",
    "evidence": "apps/server/tests/prune.rs",
    "approval_state": "approved",
    "approved_by": "fixture-owner",
    "approved_at": "2026-12-16T00:00:00Z",
})
open(sys.argv[2], "w", encoding="utf-8").write(json.dumps(data))
PY
  out="$($CHECK --check --data "$TMP/no-path-key.json" \
    --catalogue "$FIX/catalogue-governed.json" 2>&1)"
  rc=$?
  if [ "$rc" -eq 0 ] \
    || ! printf '%s\n' "$out" | grep -q "retention.fixture-missing-key" \
    || ! printf '%s\n' "$out" | grep -q "enforcing_path"; then
    printf '  a retention policy missing the enforcing_path key was not refused by name:\n%s\n' "$out" >&2
    return 1
  fi

  # The live governance rows all carry an enforcing path and pass the gate.
  $CHECK --check >/dev/null 2>"$TMP/live-check.err" || {
    cat "$TMP/live-check.err"
    return 1
  }
  return 0
}
if check_gov2; then
  verdict DATA-GOV.2 "a retention class/policy without an enforcing path is refused naming the policy and enforcing_path" 0
else
  verdict DATA-GOV.2 "a retention class/policy without an enforcing path is refused naming the policy and enforcing_path" 1
fi

# ── DATA-GOV.5 — the gate refuses an ungoverned catalogued table and passes a governed one ──
check_gov5() {
  local out rc
  out="$($CHECK --check --data "$FIX/governance.json" \
    --catalogue "$FIX/catalogue-missing.json" 2>&1)"
  rc=$?
  if [ "$rc" -eq 0 ]; then
    printf '  a catalogued table with no governance was accepted\n' >&2
    return 1
  fi
  case "$out" in
    *"ungoverned_fixture"*) ;;
    *)
      printf '  refusal did not name ungoverned_fixture:\n%s\n' "$out" >&2
      return 1
      ;;
  esac
  for table in missing_owner_fixture missing_classification_fixture missing_retention_fixture; do
    case "$out" in
      *"$table"*) ;;
      *)
        printf '  refusal did not name %s:\n%s\n' "$table" "$out" >&2
        return 1
        ;;
    esac
  done

  # The fully governed fixture table resolves and passes.
  out="$($CHECK --check --data "$FIX/governance.json" \
    --catalogue "$FIX/catalogue-governed.json" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    printf '  a fully governed fixture table was refused:\n%s\n' "$out" >&2
    return 1
  fi
  case "$out" in
    *"1 tables, 1 governed"*) ;;
    *)
      printf '  governed fixture check did not count the table:\n%s\n' "$out" >&2
      return 1
      ;;
  esac

  # The committed catalogue and governance rows at the PR head pass.
  $CHECK --check >/dev/null 2>"$TMP/gov5.err" || {
    cat "$TMP/gov5.err"
    return 1
  }
  return 0
}
if check_gov5; then
  verdict DATA-GOV.5 "the governance gate refuses an ungoverned catalogued table by name and passes a governed fixture table" 0
else
  verdict DATA-GOV.5 "the governance gate refuses an ungoverned catalogued table by name and passes a governed fixture table" 1
fi

# ── quality scenarios (DATA-GOV.3/DATA-GOV.4) merged by the sibling slice ────────────────────
QUALITY="scripts/ci/tests/data_governance_quality.sh"
if [ -f "$QUALITY" ]; then
  if bash "$QUALITY"; then
    :
  else
    fail=$((fail + 1))
    printf 'FAIL: quality data governance scenarios (DATA-GOV.3/4) reported failures\n'
  fi
fi

# ── DATA-GOV.6 — the governance actions are served operations ────────────────────────────────
# @verify=DATA-GOV.6  the ownership, classification, retention, quality and incident actions are
#         served data.* operations in the action registry and the OpenAPI lock, and the #2796
#         Data governance destination invokes them when the screen is present
check_gov6() {
  python3 -I - <<'PY'
import json
import pathlib
import sys

actions = set(json.loads(pathlib.Path("docs/design/data/actions.json").read_text())["actions"])
operations = json.loads(pathlib.Path("served-spec.lock.json").read_text())["operations"]
required = [
    "data.ownership_set", "data.ownership_list",
    "data.classification_set", "data.classification_list",
    "data.retention_set", "data.retention_list",
    "data.quality_rule_set", "data.quality_rule_list", "data.quality_rule_measure",
    "data.incident_open", "data.incident_close", "data.incident_list",
]
missing_actions = [name for name in required if name not in actions]
missing_ops = [
    name for name in required
    if f"POST /api/actions/{name}/invocations" not in operations
]
if missing_actions:
    print("actions.json lacks governance operations:", ", ".join(missing_actions))
if missing_ops:
    print("served-spec.lock.json lacks governance operations:", ", ".join(missing_ops))
if missing_actions or missing_ops:
    sys.exit(1)
screen = pathlib.Path("apps/web/src/screens/data_governance.rs")
if screen.is_file():
    text = screen.read_text(encoding="utf-8")
    reads = [
        "data.ownership_list", "data.classification_list", "data.retention_list",
        "data.quality_rule_list", "data.quality_rule_measure", "data.incident_list",
    ]
    absent = [name for name in reads if f'"{name}"' not in text]
    if absent:
        print("the #2796 Data governance screen does not invoke:", ", ".join(absent))
        sys.exit(1)
PY
}
if check_gov6; then
  verdict DATA-GOV.6 "the governance actions are served data.* operations in the registry and the OpenAPI lock and the #2796 destination invokes them" 0
else
  verdict DATA-GOV.6 "the governance actions are served data.* operations in the registry and the OpenAPI lock and the #2796 destination invokes them" 1
fi

printf 'data_governance: passed=%d failed=%d\n' "$pass" "$fail"
[ "$fail" -eq 0 ]
