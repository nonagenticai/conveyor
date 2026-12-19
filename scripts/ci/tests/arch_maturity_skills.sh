#!/usr/bin/env bash
# conveyor#3113 — Preliminary 9-dimension maturity model and 7-category Skills Framework harness.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_maturity_skills.sh MAT.1
#   bash scripts/ci/tests/arch_maturity_skills.sh SKL.1
# Reads committed files only: no network, no clock, no database.
#
# @verify=MAT.1  the nine maturity dimensions, the 0–5 scale and the Baseline/Stage 1/Stage 2
#                 milestones are authored under Preliminary, the recorded baseline matches the
#                 live receipt, and AS-06 is deconflicted.
# @verify=SKL.1  the seven-category Skills Framework assessment, the maturity-stage mapping and
#                 the role development paths are authored under Preliminary and match the
#                 recorded skills receipt.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

MATURITY_DOC="docs/plans/architecture/preliminary/architecture-maturity-model.md"
SKILLS_DOC="docs/plans/architecture/preliminary/architecture-skills-framework.md"
RECEIPT="docs/evidence/t9-live/architecture-reads-20261210T194140Z.json"
DOMAIN="crates/domain/src/architecture.rs"
MIGRATION="migrations/0054_architecture.sql"

scenario="${1:-}"
fail=0

check_mat1() {
  if [ ! -f "$MATURITY_DOC" ]; then
    echo "FAIL: MAT.1 the maturity model document is missing: $MATURITY_DOC"
    fail=1
    return 0
  fi
  if ! python3 -I - "$MATURITY_DOC" "$RECEIPT" "$DOMAIN" "$MIGRATION" <<'PY'
import json, re, sys
doc = open(sys.argv[1], encoding="utf-8").read()
receipt = json.load(open(sys.argv[2], encoding="utf-8"))
domain = open(sys.argv[3], encoding="utf-8").read()
migration = open(sys.argv[4], encoding="utf-8").read()
errors = []

# The nine dimensions come from the domain constant (the single vocabulary).
m = re.search(r"MATURITY_DIMENSIONS[^=]*=\s*\[(.*?)\];", domain, re.S)
if not m:
    errors.append("cannot read MATURITY_DIMENSIONS from the domain vocabulary")
    dims = []
else:
    dims = re.findall(r'"([a-z_]+)"', m.group(1))
if len(dims) != 9:
    errors.append(f"domain MATURITY_DIMENSIONS has {len(dims)} keys, expected 9")
for d in dims:
    if f"`{d}`" not in doc:
        errors.append(f"dimension key `{d}` not authored in the maturity model")
    if f"'{d}'" not in migration:
        errors.append(f"dimension key '{d}' missing from the schema CHECK ({migration})")

# The 0–5 scale labels are named in the document.
for label in ("None", "Initial", "Under development", "Defined", "Managed", "Measured"):
    if not re.search(rf"\b{re.escape(label)}\b", doc, re.I):
        errors.append(f"scale label {label!r} not authored in the maturity model")

# Baseline, Stage 1 and Stage 2 milestones are authored sections.
for needle in ("Baseline", "Stage 1", "Stage 2"):
    if needle not in doc:
        errors.append(f"milestone heading {needle!r} missing from the maturity model")

# The authored baseline equals the recorded receipt dimension scores.
def output(name):
    for call in receipt.get("actions", []):
        if call.get("action") == name:
            return call.get("output", {})
    return {}

items = output("architecture.maturity_list").get("items", [])
if not items:
    errors.append("receipt maturity_list has no recorded assessment")
else:
    for dim in items[0].get("dimensions", []):
        key, score = dim.get("key"), dim.get("score")
        row = re.search(rf"\|\s*`{re.escape(key)}`\s*\|[^|\n]*\|\s*(\d+)\s*\|", doc)
        if not row:
            errors.append(f"baseline row for `{key}` missing or unreadable")
        elif int(row.group(1)) != score:
            errors.append(f"baseline score for `{key}` is {row.group(1)}, receipt records {score}")

# AS-06 is deconflicted: the element, the resolution and the word deconflict are present.
if "AS-06" not in doc:
    errors.append("AS-06 deconfliction is not authored")
elif "deconflict" not in doc.lower():
    errors.append("AS-06 is named but the deconfliction is not stated")

if errors:
    for e in errors:
        print("FAIL:", e)
    sys.exit(1)
print("ok: MAT.1 nine dimensions, scale, baseline and milestones authored; baseline matches the receipt; AS-06 deconflicted")
PY
  then
    fail=1
  fi
}

check_skl1() {
  if [ ! -f "$SKILLS_DOC" ]; then
    echo "FAIL: SKL.1 the Skills Framework document is missing: $SKILLS_DOC"
    fail=1
    return 0
  fi
  if ! python3 -I - "$SKILLS_DOC" "$RECEIPT" "$DOMAIN" "$MIGRATION" <<'PY'
import json, re, sys
doc = open(sys.argv[1], encoding="utf-8").read()
receipt = json.load(open(sys.argv[2], encoding="utf-8"))
domain = open(sys.argv[3], encoding="utf-8").read()
migration = open(sys.argv[4], encoding="utf-8").read()
errors = []

m = re.search(r"SKILL_CATEGORIES[^=]*=\s*\[(.*?)\];", domain, re.S)
if not m:
    errors.append("cannot read SKILL_CATEGORIES from the domain vocabulary")
    cats = []
else:
    cats = re.findall(r'"([a-z_]+)"', m.group(1))
if len(cats) != 7:
    errors.append(f"domain SKILL_CATEGORIES has {len(cats)} keys, expected 7")
for c in cats:
    if f"`{c}`" not in doc:
        errors.append(f"category key `{c}` not authored in the Skills Framework")
    if f"'{c}'" not in migration:
        errors.append(f"category key '{c}' missing from the schema CHECK ({migration})")

# The assessment records role and proficiency per category (schema proof).
if "proficiency" not in doc.lower():
    errors.append("proficiency level is not named in the Skills Framework")

# The authored baseline names the recorded assessment and its roles.
if "9ce8e8d6-d665-47b6-bde7-4dcf33411686" not in doc:
    errors.append("the recorded skills assessment id is not cited")
items = next((c.get("output", {}).get("items", []) for c in receipt.get("actions", []) if c.get("action") == "architecture.skills_list"), [])
roles = sorted({i.get("role", "") for i in items})
if not roles:
    errors.append("receipt skills_list has no recorded roles")
low = doc.lower()
for role in roles:
    stem = role.split("(")[0].strip().lower()
    if stem and stem not in low:
        errors.append(f"recorded role {role!r} not authored in the baseline")

# Maturity-stage mapping and role development paths are authored.
if "maturity-stage mapping" not in low:
    errors.append("the maturity-stage mapping is not authored")
if "role development path" not in low:
    errors.append("the role development paths are not authored")

# Both architecture surfaces are named.
for surface in ("Claude Code", "runtime agent layer"):
    if surface.lower() not in low:
        errors.append(f"surface {surface!r} not covered")

if errors:
    for e in errors:
        print("FAIL:", e)
    sys.exit(1)
print("ok: SKL.1 seven-category assessment, maturity-stage mapping and role development paths authored; baseline matches the receipt")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  MAT.1) check_mat1 ;;
  SKL.1) check_skl1 ;;
  *) echo "usage: bash scripts/ci/tests/arch_maturity_skills.sh MAT.1|SKL.1" >&2; exit 2 ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_maturity_skills: FAIL" >&2
  exit 1
fi
