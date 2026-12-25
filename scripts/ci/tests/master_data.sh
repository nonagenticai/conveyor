#!/usr/bin/env bash
# conveyor#2784 — the master entity register, source-of-truth matrix and cross-system identity
# crosswalk.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/master_data.sh
# Reads committed files and fixtures only: no network, no clock, no database.
#
# @verify=DATA-MDM.1 every master entity resolves with canonical key, natural key and one system
# @verify=DATA-MDM.2 an entity declaring two systems of record is refused by name
# @verify=DATA-MDM.3 a crosswalk lookup returns system, external id, source and approval state
# @verify=DATA-MDM.4 an unresolved duplicate identity is reported and no copied row is stored
# @verify=DATA-MDM.5 the master and crosswalk reads are served data.* operations
# @verify=DATA-MDM.6 the crosswalk write is a served data.* write action guarding pinned
#                    references and human approval
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

CHECK="python3 -I scripts/check-master-data.py"
DATA="docs/design/architecture/master-data.json"
MIGRATION="migrations/0206_master_data.sql"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/master-data.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

pass=0
fail=0
ok() { pass=$((pass + 1)); echo "ok: $1"; }
bad() { fail=$((fail + 1)); echo "FAIL: $1"; }

# ── DATA-MDM.1 — the master entity register and source-of-truth matrix ─────────────────────
if $CHECK --read-model >"$TMP/read-model.json" 2>"$TMP/read-model.err"; then
  if python3 -I - "$TMP/read-model.json" <<'PY'
import json, sys
model = json.load(open(sys.argv[1], encoding="utf-8"))
required = [
    "tenant", "app_user", "industry", "department", "position", "job_catalogue",
    "job_release", "portfolio", "programme", "project", "capability", "job_binding",
    "tool", "toolkit", "document", "gate_kind", "catalogue_entry", "commercial_price",
    "dependency_registry",
]
missing = [name for name in required if name not in model.get("entities", {})]
if missing:
    print("missing master entities:", missing)
    sys.exit(1)
for family in ("tenancy", "identity", "organisation", "programme", "capability", "tool",
               "document", "reference_vocabulary"):
    if not model.get("families", {}).get(family):
        print("missing master entity family:", family)
        sys.exit(1)
for name, entry in model["entities"].items():
    for field in ("canonical_key", "natural_key", "system_of_record", "owner"):
        if not str(entry.get(field, "")).strip():
            print(f"entity {name} lacks {field}")
            sys.exit(1)
    if not isinstance(entry["system_of_record"], str):
        print(f"entity {name} names more than one system of record")
        sys.exit(1)
rows = model.get("source_of_truth_matrix", [])
if len(rows) < 10:
    print(f"source-of-truth matrix has only {len(rows)} rows")
    sys.exit(1)
for row in rows:
    if not row.get("concern") or not row.get("system_of_record") or not row.get("consumer"):
        print("incomplete source-of-truth matrix row:", row)
        sys.exit(1)
PY
  then
    ok "DATA-MDM.1 the master-data read model resolves every master entity with one system of record"
  else
    bad "DATA-MDM.1 the master-data read model did not resolve every master entity"
  fi
else
  cat "$TMP/read-model.err"
  bad "DATA-MDM.1 computing the master-data read model failed"
fi

# The register, matrix and crosswalk are also rows in the record schema, not prose only.
if [ -f "$MIGRATION" ] \
  && grep -q 'CREATE TABLE master_entity' "$MIGRATION" \
  && grep -q 'CREATE TABLE source_of_truth_matrix' "$MIGRATION" \
  && grep -q 'CREATE TABLE identity_crosswalk' "$MIGRATION" \
  && grep -q 'master_entity_one_system' "$MIGRATION" \
  && grep -q 'ALTER TABLE identity_crosswalk FORCE ROW LEVEL SECURITY' "$MIGRATION" \
  && python3 scripts/check-migration-ledger.py --check >/dev/null 2>&1; then
  ok "DATA-MDM.1 the register, matrix and crosswalk are enforced rows in migration 0187"
else
  bad "DATA-MDM.1 the register, matrix or crosswalk schema is absent or the ledger disagrees"
fi

# ── DATA-MDM.2 — an entity declared with two systems of record is refused ───────────────────
mkdir -p "$TMP/case2"
python3 -I - "$DATA" "$TMP/case2/two-systems.json" <<'PY'
import json, sys
data = json.load(open(sys.argv[1], encoding="utf-8"))
for row in data["entities"]:
    if row["entity"] == "project":
        row["system_of_record"] = ["conveyor", "github"]
open(sys.argv[2], "w", encoding="utf-8").write(json.dumps(data))
PY
out="$($CHECK --check --data "$TMP/case2/two-systems.json" 2>&1)"
rc=$?
if [ "$rc" -ne 0 ] \
  && printf '%s\n' "$out" | grep -q "project" \
  && printf '%s\n' "$out" | grep -q "conveyor" \
  && printf '%s\n' "$out" | grep -q "github"; then
  ok "DATA-MDM.2 an entity naming two systems of record is refused naming the entity and both systems"
else
  echo "$out"
  bad "DATA-MDM.2 the two-system-of-record fixture was not refused by name"
fi

python3 -I - "$DATA" "$TMP/case2/conflicting-matrix.json" <<'PY'
import json, sys
data = json.load(open(sys.argv[1], encoding="utf-8"))
data["source_of_truth_matrix"].append({
    "concern": "fixture conflicting concern",
    "entity": "project",
    "system_of_record": "github",
    "consumer": "fixture",
})
open(sys.argv[2], "w", encoding="utf-8").write(json.dumps(data))
PY
out="$($CHECK --check --data "$TMP/case2/conflicting-matrix.json" 2>&1)"
rc=$?
if [ "$rc" -ne 0 ] \
  && printf '%s\n' "$out" | grep -q "project" \
  && printf '%s\n' "$out" | grep -q "conveyor" \
  && printf '%s\n' "$out" | grep -q "github"; then
  ok "DATA-MDM.2 a matrix row declaring a second system of record is refused"
else
  echo "$out"
  bad "DATA-MDM.2 the conflicting source-of-truth matrix row was not refused"
fi

# ── DATA-MDM.3 — a crosswalk lookup returns the external identity with source and approval ──
mkdir -p "$TMP/case3"
python3 -I - "$DATA" "$TMP/case3/crosswalk.json" <<'PY'
import json, sys
data = json.load(open(sys.argv[1], encoding="utf-8"))
data["crosswalk"]["entries"] = [
    {
        "entity": "capability",
        "record_id": "cap-software",
        "system": "strata",
        "external_id": "pack:software:delivery@4",
        "source": "capability_knowledge.pack_ref",
        "match_rule": "pinned_reference",
        "approval_state": "approved",
        "approved_by": "owner",
        "approved_at": "2026-12-15T00:00:00Z",
    },
    {
        "entity": "project",
        "record_id": "proj-conveyor",
        "system": "github",
        "external_id": "nonagenticai/conveyor#2784",
        "source": "development_project.issue_ref",
        "match_rule": "repo_issue_ref",
        "approval_state": "pending",
    },
]
open(sys.argv[2], "w", encoding="utf-8").write(json.dumps(data))
PY
if $CHECK --lookup --entity capability --record-id cap-software --data "$TMP/case3/crosswalk.json" >"$TMP/case3/strata.json" 2>"$TMP/case3/strata.err" \
  && $CHECK --lookup --entity project --record-id proj-conveyor --data "$TMP/case3/crosswalk.json" >"$TMP/case3/github.json" 2>"$TMP/case3/github.err" \
  && python3 -I - "$TMP/case3/strata.json" "$TMP/case3/github.json" <<'PY'
import json, sys
strata = json.load(open(sys.argv[1], encoding="utf-8"))
github = json.load(open(sys.argv[2], encoding="utf-8"))
checks = [
    strata.get("system") == "strata",
    strata.get("external_id") == "pack:software:delivery@4",
    strata.get("source") == "capability_knowledge.pack_ref",
    strata.get("approval_state") == "approved",
    github.get("system") == "github",
    github.get("external_id") == "nonagenticai/conveyor#2784",
    github.get("source") == "development_project.issue_ref",
    github.get("approval_state") == "pending",
]
if not all(checks):
    print("lookup mismatch:", strata, github)
    sys.exit(1)
PY
then
  ok "DATA-MDM.3 crosswalk lookup returns system, external id, source and approval state"
else
  cat "$TMP/case3/strata.err" "$TMP/case3/github.err" 2>/dev/null || true
  bad "DATA-MDM.3 the crosswalk lookup did not return the external identity with source and approval"
fi

# ── DATA-MDM.4 — duplicate unresolved identity reported, never merged, no copy stored ───────
mkdir -p "$TMP/case4"
python3 -I - "$DATA" "$TMP/case4/duplicate.json" <<'PY'
import json, sys
data = json.load(open(sys.argv[1], encoding="utf-8"))
data["crosswalk"]["entries"] = [
    {
        "entity": "document",
        "record_id": "doc-a",
        "system": "strata",
        "external_id": "store:shared-7",
        "source": "document.external_ref",
        "match_rule": "pinned_reference",
        "approval_state": "pending",
    },
    {
        "entity": "document",
        "record_id": "doc-b",
        "system": "strata",
        "external_id": "store:shared-7",
        "source": "document.external_ref",
        "match_rule": "pinned_reference",
        "approval_state": "pending",
    },
]
open(sys.argv[2], "w", encoding="utf-8").write(json.dumps(data))
PY
before="$(python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$TMP/case4/duplicate.json")"
listing_before="$(ls -1 "$TMP/case4")"
out="$($CHECK --reconcile --data "$TMP/case4/duplicate.json" 2>&1)"
rc=$?
after="$(python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$TMP/case4/duplicate.json")"
listing_after="$(ls -1 "$TMP/case4")"
if [ "$rc" -ne 0 ] \
  && printf '%s\n' "$out" | grep -q "unresolved" \
  && printf '%s\n' "$out" | grep -q "strata" \
  && printf '%s\n' "$out" | grep -q "store:shared-7" \
  && printf '%s\n' "$out" | grep -q "document:doc-a" \
  && printf '%s\n' "$out" | grep -q "document:doc-b" \
  && [ "$before" = "$after" ] \
  && [ "$listing_before" = "$listing_after" ]; then
  ok "DATA-MDM.4 an unresolved duplicate identity is reported by name and never merged or copied"
else
  echo "$out"
  bad "DATA-MDM.4 the unresolved duplicate was not reported, merged or stored"
fi

python3 -I - "$DATA" "$TMP/case4/copied-row.json" <<'PY'
import json, sys
data = json.load(open(sys.argv[1], encoding="utf-8"))
data["crosswalk"]["entries"] = [
    {
        "entity": "document",
        "record_id": "doc-a",
        "system": "github",
        "external_id": "nonagenticai/conveyor#1",
        "source": "document.external_ref",
        "match_rule": "repo_issue_ref",
        "approval_state": "pending",
        "row": {"id": "copied external row"},
    }
]
open(sys.argv[2], "w", encoding="utf-8").write(json.dumps(data))
PY
out="$($CHECK --check --data "$TMP/case4/copied-row.json" 2>&1)"
rc=$?
if [ "$rc" -ne 0 ] && printf '%s\n' "$out" | grep -q "copied row is refused"; then
  ok "DATA-MDM.4 a crosswalk entry carrying a copied external row is refused"
else
  echo "$out"
  bad "DATA-MDM.4 the copied-row fixture was not refused"
fi

# ── DATA-MDM.5 — the master and crosswalk reads are served data.* operations ────────────────
if python3 -I - <<'PY'
import json, pathlib, re, sys
lock = json.load(open("served-spec.lock.json", encoding="utf-8"))["operations"]
expected = [
    "POST /api/actions/data.master_list/invocations",
    "POST /api/actions/data.crosswalk_get/invocations",
]
for key in expected:
    value = lock.get(key)
    if not isinstance(value, str) or not re.fullmatch(r"[0-9a-f]{64}", value):
        print("missing or malformed served-spec operation:", key)
        sys.exit(1)
dump = json.load(open("docs/design/data/actions.json", encoding="utf-8"))["actions"]
for name in ("data.master_list", "data.crosswalk_get"):
    if name not in dump:
        print("missing registered action:", name)
        sys.exit(1)
source = pathlib.Path("crates/actions/src/data_master.rs").read_text(encoding="utf-8")
for name in ("data.master_list", "data.crosswalk_get"):
    if f'name = "{name}"' not in source:
        print("action declaration absent:", name)
        sys.exit(1)
for token in ('kind = "internal"', 'effect = "read"', 'scopes = ["documents:read"]'):
    if token not in source:
        print("action declaration lacks", token)
        sys.exit(1)
if "http://" in source or "https://" in source or "/api/" in source:
    print("master-data actions must not add a private endpoint")
    sys.exit(1)
registry = pathlib.Path("crates/actions/tests/registry.rs").read_text(encoding="utf-8")
for name in ("data.crosswalk_get", "data.master_list"):
    if f'"{name}"' not in registry:
        print("registry mirror lacks", name)
        sys.exit(1)
store_path = pathlib.Path("crates/store/src/master_data.rs")
if not store_path.exists():
    print("store read seam absent")
    sys.exit(1)
store = store_path.read_text(encoding="utf-8")
for table in ("master_entity", "source_of_truth_matrix", "identity_crosswalk"):
    if table not in store:
        print("store read seam does not read", table)
        sys.exit(1)
PY
then
  ok "DATA-MDM.5 the master and crosswalk reads are served data.* operations for the Data governance destination"
else
  bad "DATA-MDM.5 the master or crosswalk read is not served"
fi

# ── DATA-MDM.6 — the crosswalk write action guards pinned references and human approval ─────
# A copied payload is refused by the authored checker (negative fixture), and the action and
# store expose no payload path: the action input is closed with `deny_unknown_fields`, the
# store setter takes the pinned-reference fields only, and approval/merge is human-gated.
mkdir -p "$TMP/case6"
python3 -I - "$DATA" "$TMP/case6/copied-payload.json" <<'PY'
import json, sys
data = json.load(open(sys.argv[1], encoding="utf-8"))
data["crosswalk"]["entries"] = [
    {
        "entity": "document",
        "record_id": "doc-a",
        "system": "strata",
        "external_id": "pack:doc:a@1",
        "source": "document.content_hash",
        "match_rule": "content_hash",
        "approval_state": "pending",
        "payload": {"id": "copied external row"},
    }
]
open(sys.argv[2], "w", encoding="utf-8").write(json.dumps(data))
PY
out="$($CHECK --check --data "$TMP/case6/copied-payload.json" 2>&1)"
rc=$?
if [ "$rc" -ne 0 ] \
  && printf '%s\n' "$out" | grep -q "copied row is refused" \
  && printf '%s\n' "$out" | grep -q "payload"; then
  if python3 -I - <<'PY'
import pathlib, re, sys

action = pathlib.Path("crates/actions/src/data_master.rs").read_text(encoding="utf-8")
store = pathlib.Path("crates/store/src/master_data.rs").read_text(encoding="utf-8")
tests = pathlib.Path("crates/actions/tests/data_governance.rs").read_text(encoding="utf-8")

problems = []
name = 'name = "data.crosswalk_set"'
if name not in action:
    problems.append(f"action declaration {name} is absent")
for token in (
    'effect = "write"',
    'scopes = ["governance:write"]',
    'idempotent = true',
    'kind = "internal"',
    'tenancy = "tenant"',
):
    if token not in action:
        problems.append(f"data.crosswalk_set declaration lacks {token}")
handler = re.search(r"async fn data_crosswalk_set\b(.*?)\n}\n", action, re.S)
if handler is None:
    problems.append("data_crosswalk_set handler is absent")
else:
    body = handler.group(1)
    for token in (
        "crosswalk_human_approval_required",
        "approved_by",
        "approved_at",
        "merged_into",
        "a new crosswalk entry is created pending",
        "must not set approved_by or approved_at",
    ):
        if token not in body:
            problems.append(f"data_crosswalk_set handler lacks the guard {token!r}")
closed = re.search(
    r"#\[serde\(deny_unknown_fields\)\]\s*pub struct CrosswalkSetIn\s*\{(.*?)\n\}",
    action,
    re.S,
)
if closed is None:
    problems.append("CrosswalkSetIn is not closed with deny_unknown_fields")
else:
    fields = closed.group(1)
    for forbidden in ("payload", "external_row", "copied_row", "snapshot"):
        if re.search(rf"\bpub\s+{forbidden}\b", fields):
            problems.append(f"CrosswalkSetIn declares a copied-row carrier {forbidden!r}")
for token in (
    "pub async fn get_crosswalk_entry_tx",
    "pub async fn set_crosswalk_tx",
    "pub struct SetCrosswalk",
    "CROSSWALK_SYSTEMS",
    "CROSSWALK_MATCH_RULES",
    "UnknownEntity",
):
    if token not in store:
        problems.append(f"master_data store lacks {token}")
if "payload" in re.search(r"pub struct SetCrosswalk\b(.*?)\n\}", store, re.S).group(1):
    problems.append("SetCrosswalk accepts a payload field")
if 'data.crosswalk_set' not in tests or 'unknown_field' not in tests:
    problems.append("the data governance action tests do not cover data.crosswalk_set")
if "http://" in action or "https://" in action or "/api/" in action:
    problems.append("data.crosswalk_set must not add a private endpoint")
if problems:
    for problem in problems:
        print(problem)
    sys.exit(1)
PY
  then
    ok "DATA-MDM.6 the crosswalk write action is served, closed to copied payloads and human-approved"
  else
    bad "DATA-MDM.6 the crosswalk write action guards are absent or drifted"
  fi
else
  echo "$out"
  bad "DATA-MDM.6 the copied-payload negative fixture was not refused"
fi

echo "master_data: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
