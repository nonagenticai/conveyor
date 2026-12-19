#!/usr/bin/env bash
# conveyor#3114 — TOGAF artifact taxonomy and mandatory metadata standard harness (Table B #6).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/togaf_taxonomy_metadata.sh META.1
#   bash scripts/ci/tests/togaf_taxonomy_metadata.sh META.2
# Reads committed files only: no network, no clock, no database.
#
# @verify=META.1  the full TOGAF artifact chart (catalogs, matrices, core and extension diagrams)
#                  is the required artefact inventory referenced by C-02/C-U3 — every seeded
#                  artifact_type key is in the authored taxonomy.
# @verify=META.2  the artefact unit enforces the common and artifact-specific metadata fields
#                  from the adopted standard — the fields are authored and the enforcement
#                  (schema CHECKs, store approval rules, existing tests) is present.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

DOC="docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md"
STANDARD_SRC="crates/store/src/architecture.rs"
MIGRATION="migrations/0054_architecture.sql"
ACTIONS_SRC="crates/actions/src/architecture.rs"
ARTIFACT_TESTS="crates/api/tests/architecture_artifacts.rs"

scenario="${1:-}"
fail=0

check_meta1() {
  if [ ! -f "$DOC" ]; then
    echo "FAIL: META.1 the taxonomy document is missing: $DOC"
    fail=1
    return 0
  fi
  if ! python3 -I - "$DOC" "$STANDARD_SRC" <<'PY'
import re, sys
doc = open(sys.argv[1], encoding="utf-8").read()
src = open(sys.argv[2], encoding="utf-8").read()
low = doc.lower()
errors = []

# Every seeded artifact_type key is authored in the taxonomy.
i = src.find("pub async fn seed_standard_tx")
j = src.find("];", i)
block = src[i:j] if i >= 0 else ""
keys = re.findall(r'\(\s*"([^"]+)",\s*"[^"]+",\s*"[^"]+",\s*"[^"]+",\s*"[^"]+",\s*(?:true|false)', block, re.S)
if len(keys) != 38:
    errors.append(f"seed_standard_tx yielded {len(keys)} keys, expected 38")
for k in keys:
    if f"`{k}`" not in doc:
        errors.append(f"seeded artifact_type key `{k}` is not in the authored taxonomy")

# The chart groups and the required-inventory reference are authored.
for word in ("catalogues", "matrices", "diagrams", "core diagrams", "extension diagrams"):
    if word not in low:
        errors.append(f"chart group {word!r} is not authored")
for word in ("required artefact inventory", "C-02", "C-U3", "TOGAF"):
    if word.lower() not in low:
        errors.append(f"required-inventory reference {word!r} is not authored")

# The standard is the seeded artifact_type source, not a second list.
if "seed_standard_tx" not in doc:
    errors.append("the seeded standard source (seed_standard_tx) is not named")

if errors:
    for e in errors:
        print("FAIL:", e)
    sys.exit(1)
print("ok: META.1 the TOGAF artifact chart is the required artefact inventory referenced by C-02/C-U3; all 38 seeded types authored")
PY
  then
    fail=1
  fi
}

check_meta2() {
  if [ ! -f "$DOC" ]; then
    echo "FAIL: META.2 the metadata standard document is missing: $DOC"
    fail=1
    return 0
  fi
  if ! python3 -I - "$DOC" "$STANDARD_SRC" "$MIGRATION" "$ACTIONS_SRC" "$ARTIFACT_TESTS" <<'PY'
import sys
doc = open(sys.argv[1], encoding="utf-8").read()
store = open(sys.argv[2], encoding="utf-8").read()
migration = open(sys.argv[3], encoding="utf-8").read()
actions = open(sys.argv[4], encoding="utf-8").read()
tests = open(sys.argv[5], encoding="utf-8").read()
low = doc.lower()
errors = []

# The standard's common and type-specific metadata fields are authored.
for field in ("title", "status", "version", "author", "reviewer", "purpose", "stakeholders",
              "scope", "document", "contract", "viewpoint", "axes", "entries", "artifact_type_id"):
    if field.lower() not in low:
        errors.append(f"metadata field {field!r} is not authored")

# Enforced in the schema.
for needle in ("architecture_artifact_title_not_blank", "artifact_kind IN", "phase_code IN",
               "plateau IN"):
    if needle not in migration:
        errors.append(f"schema enforcement missing from the migration: {needle!r}")

# Enforced in the store at approval: type required, diagram document + viewpoint, entries.
for needle in ("ArtifactTypeRequired", "ensure_artifact_complete_tx", '"document_id"',
               '"meta.viewpoint"', '"entries"'):
    if needle not in store:
        errors.append(f"store enforcement missing from {sys.argv[2]}: {needle!r}")

# The create action requires the project and the type.
if "an artefact must name the project it belongs to" not in actions:
    errors.append("the create action does not require project_id")
if "an artefact must name its artifact_type" not in actions:
    errors.append("the create action does not require artifact_type_id")

# Existing tests prove the enforcement.
for needle in ("a_diagram_without_a_viewpoint_is_refused", "a_catalog_is_queryable_rows"):
    if needle not in tests:
        errors.append(f"enforcement test missing from {sys.argv[5]}: {needle!r}")

if errors:
    for e in errors:
        print("FAIL:", e)
    sys.exit(1)
print("ok: META.2 the metadata standard is authored and enforced by the artefact unit (schema, store, actions, tests)")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  META.1) check_meta1 ;;
  META.2) check_meta2 ;;
  *) echo "usage: bash scripts/ci/tests/togaf_taxonomy_metadata.sh META.1|META.2" >&2; exit 2 ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "togaf_taxonomy_metadata: FAIL" >&2
  exit 1
fi
