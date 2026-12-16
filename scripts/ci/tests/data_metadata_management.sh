#!/usr/bin/env bash
# conveyor#2781 — the metadata catalogue v2, lifecycle classes and external-store inventory harness.
#
# One scenario per `@verify` id:
#   @verify=DATA-META.1  a column added without a definition is refused by the catalogue check
#   @verify=DATA-META.2  the glossary carries one definition per term and --write preserves
#                         authored fields byte-identically; a duplicate glossary term is refused
#   @verify=DATA-META.3  a declared lifecycle class that contradicts the columns is refused; the
#                         outbox and evidence ledgers carry their declared append-only classes
#   @verify=DATA-META.4  the external-store inventory names every external store with owner,
#                         boundary, retention class and access path; a store missing its owner
#                         (and an uncatalogued store) is refused by name
#   @verify=DATA-META.5  the catalogue and glossary reads are served `data.*` operations in the
#                         OpenAPI lock and the action registry the web application reads through
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/data_metadata_management.sh
# Exits non-zero when any scenario fails. The harness reads committed files and copies them
# into throwaway fixtures; no network, no clock, no database. The scenario attestation runs it
# at the PR head and reads `ok: <id>` lines.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

pass=0
fail=0
ok() { pass=$((pass + 1)); printf 'ok: %s %s\n' "$1" "$2"; }
no() { fail=$((fail + 1)); printf 'FAIL: %s %s\n' "$1" "$2"; }
verdict() { if [ "$3" -eq 0 ]; then ok "$1" "$2"; else no "$1" "$2"; fi; }

CHECK="$ROOT/scripts/check-data-architecture.py"
CATALOGUE="$ROOT/docs/design/architecture/data-entities.json"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/data-metadata-management.XXXXXX")"
cleanup() { rm -rf "$TMP"; }
trap cleanup EXIT

make_fixture() {
  local dest="$1"
  mkdir -p "$dest/docs/design/architecture" "$dest/docs/design" "$dest/.github/workflows"
  cp -R "$ROOT/migrations" "$dest/migrations"
  cp "$ROOT/docs/design/architecture/data-entities.json" "$dest/docs/design/architecture/"
  cp "$ROOT/docs/design/architecture/data-architecture.md" "$dest/docs/design/architecture/"
  cp -R "$ROOT/docs/design/architecture/diagrams" "$dest/docs/design/architecture/"
  cp "$ROOT/docs/design/architecture.js" "$dest/docs/design/"
  cp "$ROOT/.github/workflows/ci-public.yml" "$dest/.github/workflows/"
}

# run_check_root ROOT — capture output in OUT and status in RC (no pipeline masking).
run_check_root() {
  local dir="$1"
  OUT="$(python3 -I "$CHECK" --check --root "$dir" 2>&1)"
  RC=$?
}

# ── P1 — the column dictionary and glossary ───────────────────────────────────────────────────
# @verify=DATA-META.1
check_meta1() {
  local fx="$TMP/meta1"
  make_fixture "$fx"
  # the unmodified fixture is clean before the new column is added
  run_check_root "$fx"
  if [ "$RC" -ne 0 ]; then
    printf '  fixture baseline check failed (exit %s):\n%s\n' "$RC" "$OUT" >&2
    return 1
  fi
  cat >"$fx/migrations/0999_metadata_fixture.sql" <<'SQL'
ALTER TABLE tenant ADD COLUMN undescribed_fixture_col text;
SQL
  run_check_root "$fx"
  if [ "$RC" -eq 0 ]; then
    printf '  adding an undescribed column was accepted\n' >&2
    return 1
  fi
  case "$OUT" in
    *"undescribed column \`tenant.undescribed_fixture_col\`"*) ;;
    *)
      printf '  refusal did not name tenant.undescribed_fixture_col:\n%s\n' "$OUT" >&2
      return 1
      ;;
  esac
  return 0
}
if check_meta1; then verdict DATA-META.1 "a column added without a definition is refused by the catalogue check" 0; else verdict DATA-META.1 "a column added without a definition is refused by the catalogue check" 1; fi

# @verify=DATA-META.2
check_meta2() {
  local fx="$TMP/meta2"
  make_fixture "$fx"
  local cat="$fx/docs/design/architecture/data-entities.json"
  local before after1 after2
  before="$(python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$cat")" || return 1
  if ! python3 -I "$CHECK" --write --root "$fx" >/dev/null 2>&1; then
    printf '  first --write failed\n' >&2
    return 1
  fi
  after1="$(python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$cat")" || return 1
  if ! python3 -I "$CHECK" --write --root "$fx" >/dev/null 2>&1; then
    printf '  second --write failed\n' >&2
    return 1
  fi
  after2="$(python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$cat")" || return 1
  if [ "$before" != "$after1" ] || [ "$after1" != "$after2" ]; then
    printf '  --write changed the catalogue bytes: before=%s after1=%s after2=%s\n' "$before" "$after1" "$after2" >&2
    return 1
  fi
  local term
  term="$(python3 -I - "$cat" <<'PY'
import json, sys
path = sys.argv[1]
data = json.load(open(path, encoding="utf-8"))
glossary = data.get("glossary") or []
if not glossary:
    print("NO_TERM")
    raise SystemExit(0)
first = glossary[0]
glossary.append(dict(first))
with open(path, "w", encoding="utf-8") as handle:
    json.dump(data, handle, indent=2)
    handle.write("\n")
print(first.get("term", ""))
PY
)" || return 1
  if [ -z "$term" ] || [ "$term" = "NO_TERM" ]; then
    printf '  glossary is empty; cannot test duplicate refusal\n' >&2
    return 1
  fi
  run_check_root "$fx"
  if [ "$RC" -eq 0 ]; then
    printf '  duplicate glossary term was accepted\n' >&2
    return 1
  fi
  case "$OUT" in
    *"duplicate glossary term \`$term\`"*) ;;
    *)
      printf '  duplicate glossary term %s was not named:\n%s\n' "$term" "$OUT" >&2
      return 1
      ;;
  esac
  return 0
}
if check_meta2; then verdict DATA-META.2 "the glossary carries one definition per term and preserves authored definitions across --write" 0; else verdict DATA-META.2 "the glossary carries one definition per term and preserves authored definitions across --write" 1; fi

# ── P2 — declared lifecycle class verified ────────────────────────────────────────────────────
# @verify=DATA-META.3
check_meta3() {
  # the catalogue at the PR head declares the outbox and evidence ledgers append-only
  python3 -I - "$CATALOGUE" <<'PY' || return 1
import json, sys
data = json.load(open(sys.argv[1], encoding="utf-8"))
by_table = {entry["table"]: entry for entry in data.get("entities", [])}
ledgers = [
    "event", "audit_event", "action_invocation", "approval_decision", "trace_link",
    "card_ledger", "tool_call", "gate_refusal", "knowledge_retrieval", "inference_call",
    "eval_trace", "runner_run", "runner_artefact", "message", "quality_evaluation",
    "coach_remedy", "kata_get", "kata_measurement", "kata_revert", "kata_adoption",
    "development_step", "development_closure", "proof",
]
missing = [
    table for table in ledgers
    if table not in by_table or by_table[table].get("lifecycle_class") != "append-only"
]
if missing:
    print("  not declared append-only:", ", ".join(missing), file=sys.stderr)
    raise SystemExit(1)
PY
  local fx="$TMP/meta3"
  make_fixture "$fx"
  python3 -I - "$fx/docs/design/architecture/data-entities.json" <<'PY' || return 1
import json, sys
path = sys.argv[1]
data = json.load(open(path, encoding="utf-8"))
for entry in data["entities"]:
    if entry["table"] == "tenant":
        entry["lifecycle_class"] = "append-only"
        entry.pop("lifecycle_exceptions", None)
with open(path, "w", encoding="utf-8") as handle:
    json.dump(data, handle, indent=2)
    handle.write("\n")
PY
  run_check_root "$fx"
  if [ "$RC" -eq 0 ]; then
    printf '  a contradicting append-only lifecycle class was accepted\n' >&2
    return 1
  fi
  case "$OUT" in
    *"\`tenant\` is declared append-only"*updated_at*|*updated_at*"\`tenant\` is declared append-only"*) ;;
    *)
      printf '  refusal did not name the table and the contradicting column:\n%s\n' "$OUT" >&2
      return 1
      ;;
  esac
  return 0
}
if check_meta3; then verdict DATA-META.3 "a declared lifecycle class that contradicts the columns is refused" 0; else verdict DATA-META.3 "a declared lifecycle class that contradicts the columns is refused" 1; fi

# ── P3 — external-store inventory in the catalogue ────────────────────────────────────────────
# @verify=DATA-META.4
check_meta4() {
  python3 -I - "$CATALOGUE" <<'PY' || return 1
import json, sys
data = json.load(open(sys.argv[1], encoding="utf-8"))
stores = {entry.get("store"): entry for entry in data.get("external_stores", []) if isinstance(entry, dict)}
required = ["apps/research", "apps/licenses", "apps/inference-router", "apps/scientific",
            "strata", "minio", "served-record"]
problems = []
for name in required:
    entry = stores.get(name)
    if entry is None:
        problems.append(f"missing store {name}")
        continue
    for field in ("owner", "boundary", "retention_class", "access_path"):
        if not str(entry.get(field, "")).strip():
            problems.append(f"{name} has no {field}")
if problems:
    print("  external-store inventory gaps:", "; ".join(problems), file=sys.stderr)
    raise SystemExit(1)
PY
  local fx="$TMP/meta4"
  make_fixture "$fx"
  python3 -I - "$fx/docs/design/architecture/data-entities.json" <<'PY' || return 1
import json, sys
path = sys.argv[1]
data = json.load(open(path, encoding="utf-8"))
for entry in data["external_stores"]:
    if entry["store"] == "strata":
        entry["owner"] = ""
with open(path, "w", encoding="utf-8") as handle:
    json.dump(data, handle, indent=2)
    handle.write("\n")
PY
  run_check_root "$fx"
  if [ "$RC" -eq 0 ]; then
    printf '  a store entry with no owner was accepted\n' >&2
    return 1
  fi
  case "$OUT" in
    *"external store \`strata\` has no owner"*) ;;
    *)
      printf '  refusal did not name the store and the missing owner:\n%s\n' "$OUT" >&2
      return 1
      ;;
  esac
  local fx2="$TMP/meta4-extra"
  make_fixture "$fx2"
  mkdir -p "$fx2/apps/uncatalogued/migrations"
  printf 'CREATE TABLE probe (id uuid PRIMARY KEY);\n' >"$fx2/apps/uncatalogued/migrations/0001_probe.sql"
  run_check_root "$fx2"
  if [ "$RC" -eq 0 ]; then
    printf '  an uncatalogued external store was accepted\n' >&2
    return 1
  fi
  case "$OUT" in
    *"uncatalogued external store \`apps/uncatalogued\`"*) ;;
    *)
      printf '  refusal did not name the uncatalogued store:\n%s\n' "$OUT" >&2
      return 1
      ;;
  esac
  return 0
}
if check_meta4; then verdict DATA-META.4 "the inventory names every external store with an owner and access path" 0; else verdict DATA-META.4 "the inventory names every external store with an owner and access path" 1; fi

# ── P4 — the served application surface ───────────────────────────────────────────────────────
# @verify=DATA-META.5
check_meta5() {
  python3 -I - "$ROOT/served-spec.lock.json" "$ROOT/docs/design/data/actions.json" \
    "$ROOT/apps/web/src/api.rs" <<'PY' || return 1
import json
import sys

lock_path, actions_path, api_client_path = sys.argv[1:4]
required = ["data.catalog_get", "data.catalog_list", "data.glossary_get", "data.glossary_list"]
operations = json.load(open(lock_path, encoding="utf-8")).get("operations", {})
missing_ops = [
    f"POST /api/actions/{name}/invocations"
    for name in required
    if f"POST /api/actions/{name}/invocations" not in operations
]
if missing_ops:
    print("  served OpenAPI lock is missing:", ", ".join(missing_ops), file=sys.stderr)
    raise SystemExit(1)
registry = json.load(open(actions_path, encoding="utf-8")).get("actions", [])
missing_actions = [name for name in required if name not in registry]
if missing_actions:
    print("  action registry dump is missing:", ", ".join(missing_actions), file=sys.stderr)
    raise SystemExit(1)
api_client = open(api_client_path, encoding="utf-8").read()
if "/api/actions" not in api_client or "/api/actions/{name}/invocations" not in api_client:
    print("  the web application does not read its actions through the registry", file=sys.stderr)
    raise SystemExit(1)
if "/api/data/" in api_client:
    print("  the web application names a private data endpoint", file=sys.stderr)
    raise SystemExit(1)
PY
  return 0
}
if check_meta5; then verdict DATA-META.5 "the catalogue and glossary reads are served operations for the application" 0; else verdict DATA-META.5 "the catalogue and glossary reads are served operations for the application" 1; fi

printf 'data-metadata-management: %d passed, %d failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]
