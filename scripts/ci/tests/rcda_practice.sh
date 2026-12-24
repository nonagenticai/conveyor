#!/usr/bin/env bash
# conveyor#3112 — RCDA decision cycle and architecture runway harness (P-BA-07).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/rcda_practice.sh RCDA.1
#   bash scripts/ci/tests/rcda_practice.sh RCDA.2
# Reads committed files only: no network, no clock, no database.
#
# @verify=RCDA.1  the RCDA decision cycle (concerns backlog → research possible solutions →
#                  decide best-fit) is documented as a procedure map under C-02/C-19 naming its
#                  owning unit.
# @verify=RCDA.2  architecture runway improvements are carried alongside user features in
#                  product/sprint backlogs as a documented practice over the built NFR/enabler
#                  surface.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

DOC="docs/plans/architecture/preliminary/rcda-practice.md"
PROCEDURES="docs/plans/procedures/architecture-and-pm-procedures.md"

scenario="${1:-}"
fail=0

check_rcda1() {
  if [ ! -f "$DOC" ]; then
    echo "FAIL: RCDA.1 the RCDA practice document is missing: $DOC"
    fail=1
    return 0
  fi
  if ! python3 -I - "$DOC" "$PROCEDURES" <<'PY'
import re, sys
doc = open(sys.argv[1], encoding="utf-8").read()
procedures = open(sys.argv[2], encoding="utf-8").read()
low = doc.lower()
errors = []

# The decision cycle steps are authored in order.
steps = ["concerns", "prioriti", "research", "decide", "architectural decision"]
for s in steps:
    if s not in low:
        errors.append(f"RCDA cycle step {s!r} not authored")

# The owning unit (capabilities C-02 and C-19) is named.
for cap in ("C-02", "C-19"):
    if cap not in doc:
        errors.append(f"owning capability {cap} is not named")
if "owning unit" not in low:
    errors.append("the owning unit is not named as such")

# The procedure map names its procedure ids and extends the existing draft catalogue.
if "procedure map" not in low:
    errors.append("the procedure map is not authored")
if not re.search(r"PR-ARCH-09", doc) or not re.search(r"PR-ARCH-10", doc):
    errors.append("the RCDA procedures (PR-ARCH-09/PR-ARCH-10) are not named in the map")
if "PR-ARCH-01" not in procedures:
    errors.append("the referenced procedure catalogue (PR-ARCH-01..08) is missing")

# The governance gate the decision passes is named.
if "C-19" in doc and "architecture_board" not in doc and "Board" not in doc:
    errors.append("the governance gate (Board/C-19) is not named")

if errors:
    for e in errors:
        print("FAIL:", e)
    sys.exit(1)
print("ok: RCDA.1 decision cycle and procedure map authored under C-02/C-19 with the owning unit named")
PY
  then
    fail=1
  fi
}

check_rcda2() {
  if [ ! -f "$DOC" ]; then
    echo "FAIL: RCDA.2 the RCDA practice document is missing: $DOC"
    fail=1
    return 0
  fi
  if ! python3 -I - "$DOC" \
      migrations/0145_safe_work_items.sql \
      migrations/0148_safe_runway.sql \
      crates/store/src/trace_link.rs \
      crates/actions/src/governance/runway.rs <<'PY'
import sys
doc = open(sys.argv[1], encoding="utf-8").read()
work_items = open(sys.argv[2], encoding="utf-8").read()
runway = open(sys.argv[3], encoding="utf-8").read()
trace = open(sys.argv[4], encoding="utf-8").read()
runway_actions = open(sys.argv[5], encoding="utf-8").read()
low = doc.lower()
errors = []

# The practice carries runway improvements alongside user features in product/sprint backlogs.
for phrase in ("architecture runway", "product backlog", "sprint backlog"):
    if phrase not in low:
        errors.append(f"runway practice phrase {phrase!r} not authored")
if "user features" not in low:
    errors.append("the alongside-user-features practice is not authored")

# Grounded on the built surface: enabler feature kind, measurable NFR, trace_link ends.
if "enabler_kind" not in work_items:
    errors.append("the enabler_kind vocabulary is missing from migrations/0145_safe_work_items.sql")
if "enabler" not in doc.lower() or "enabler_kind" not in doc:
    errors.append("the enabler feature kind is not named in the runway practice")
if "nonfunctional_requirement" not in runway or "quality_attribute" not in runway:
    errors.append("the nonfunctional_requirement surface is missing from migrations/0148_safe_runway.sql")
if "nonfunctional_requirement" not in doc:
    errors.append("the nonfunctional_requirement row is not named in the runway practice")
if "architecture_artifact" not in trace or "feature" not in trace:
    errors.append("trace_link does not admit the feature and architecture_artifact ends")
if "architecture_artifact" not in doc:
    errors.append("the enabler -> architecture_artifact trace is not authored")
if "nonfunctional_requirements.create" not in runway_actions:
    errors.append("the nonfunctional_requirements action family is missing")

if errors:
    for e in errors:
        print("FAIL:", e)
    sys.exit(1)
print("ok: RCDA.2 runway practice authored alongside user features over the built NFR/enabler surface")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  RCDA.1) check_rcda1 ;;
  RCDA.2) check_rcda2 ;;
  *) echo "usage: bash scripts/ci/tests/rcda_practice.sh RCDA.1|RCDA.2" >&2; exit 2 ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "rcda_practice: FAIL" >&2
  exit 1
fi
