#!/usr/bin/env bash
# gate_evidence_refresh.sh — the T16/T2/T4 content-bound gate evidence is present and checks green
# (conveyor#3122; scenarios GEV.1–GEV.3).
#
#   bash scripts/ci/tests/gate_evidence_refresh.sh GEV.1|GEV.2|GEV.3|all
#
# @verify=GEV.1 — docs/evidence/rework/T16-sop-gate.json is a gate-evidence/v1 record with a
#   successful run (exit 0, named tests passed, content-bound digests) and
#   python3 scripts/check-t16-sop-gate.py --check exits 0.
# @verify=GEV.2 — docs/evidence/rework/T2-gate.json is a gate-evidence/v1 record with a
#   successful run (exit 0, named tests passed, content-bound digests) and
#   python3 scripts/check-t2-decision-ladder-gate.py --check exits 0.
# @verify=GEV.3 — docs/evidence/rework/T4-coach-gate.json is a gate-evidence/v1 record with a
#   successful run (exit 0, named tests passed, content-bound digests) and
#   python3 scripts/check-t4-coach-gate.py --check exits 0.
#
# Offline only: it validates the committed records and runs the checks' --check paths (no cargo,
# no GitHub, no live service). A fresh gate-evidence.yml run is not claimed unless one ran.
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root" || exit 1

want="${1:-all}"
case "$want" in
  all|GEV.1|GEV.2|GEV.3) ;;
  *) echo "usage: bash scripts/ci/tests/gate_evidence_refresh.sh [GEV.1|GEV.2|GEV.3|all]" >&2; exit 2 ;;
esac

pass=0
fail=0
ok() { pass=$((pass + 1)); echo "ok: $*"; }
bad() { fail=$((fail + 1)); echo "FAIL: $*" >&2; }

evidence_shape_ok() { # <json> <slice> <gate>
  python3 -I - "$1" "$2" "$3" <<'PY'
import datetime
import json
import re
import sys
from pathlib import Path

path, slice_name, gate_name = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
if not path.is_file() or path.stat().st_size == 0:
    raise SystemExit(f"FAIL: {path} is missing or empty")
try:
    doc = json.loads(path.read_text(encoding="utf-8"))
except ValueError as error:
    raise SystemExit(f"FAIL: {path} is not valid JSON: {error}")
errors = []
if doc.get("schema") != "gate-evidence/v1":
    errors.append(f"schema is {doc.get('schema')!r}")
if doc.get("slice") != slice_name:
    errors.append(f"slice is {doc.get('slice')!r}, expected {slice_name!r}")
if doc.get("gate") != gate_name:
    errors.append(f"gate is {doc.get('gate')!r}, expected {gate_name!r}")
commit = doc.get("commit")
if not isinstance(commit, str) or not re.fullmatch(r"[0-9a-f]{40}", commit):
    errors.append(f"commit is {commit!r}, expected a 40-hex sha")
if doc.get("exit") != 0:
    errors.append(f"exit is {doc.get('exit')!r}, expected 0")
tests = doc.get("tests_passed")
if not isinstance(tests, list) or not tests:
    errors.append("tests_passed is missing or empty")
else:
    filters = doc.get("filters")
    if isinstance(filters, list) and filters:
        names = {str(item).rsplit("::", 1)[-1] for item in filters}
        missing = sorted(names - {str(item).rsplit("::", 1)[-1] for item in tests})
        if missing:
            errors.append("tests_passed lacks named test(s): " + ", ".join(missing))
digest = doc.get("output_digest")
if not isinstance(digest, str) or not re.fullmatch(r"(?:sha256:)?[0-9a-f]{64}", digest):
    errors.append(f"output_digest is {digest!r}, expected a sha256 hex digest")
ran_at = doc.get("ran_at")
try:
    parsed = datetime.datetime.fromisoformat(str(ran_at).replace("Z", "+00:00"))
    if parsed.tzinfo is None:
        errors.append("ran_at has no timezone")
except ValueError:
    errors.append(f"ran_at is not an ISO timestamp: {ran_at!r}")
if errors:
    print("; ".join(errors), file=sys.stderr)
    sys.exit(1)
PY
}

check_scenario() { # <id> <slice> <gate> <json> <check-script>
  local id="$1" slice="$2" gate="$3" json="$4" check="$5"
  local rc=0
  if evidence_shape_ok "$json" "$slice" "$gate"; then
    if out="$(python3 -I "$check" --check 2>&1)"; then
      ok "$id $json is a successful gate-evidence/v1 record and $check --check exits 0: $out"
    else
      rc=1
      bad "$id $check --check failed: $out"
    fi
  else
    rc=1
    bad "$id $json failed the gate-evidence/v1 provenance check"
  fi

  # Negative control: a non-zero exit or missing passing test must be refused by the shape check.
  local tmp
  tmp="$(mktemp "${TMPDIR:-/tmp}/gate-evidence-${id}.XXXXXX")"
  python3 -I - "$json" "$tmp" <<'PY'
import json
import sys
from pathlib import Path

doc = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
doc["exit"] = 1
doc["tests_passed"] = []
Path(sys.argv[2]).write_text(json.dumps(doc), encoding="utf-8")
PY
  if evidence_shape_ok "$tmp" "$slice" "$gate" >/dev/null 2>&1; then
    bad "$id the shape check accepted a record with exit 1 and no passed tests"
    rc=1
  else
    ok "$id a record with exit 1 and no passed tests is refused"
  fi
  rm -f "$tmp"
  return "$rc"
}

rc=0
case "$want" in
  all|GEV.1)
    check_scenario GEV.1 T16 sop docs/evidence/rework/T16-sop-gate.json scripts/check-t16-sop-gate.py || rc=1
    ;;
esac
case "$want" in
  all|GEV.2)
    check_scenario GEV.2 T2 decision-ladder docs/evidence/rework/T2-gate.json scripts/check-t2-decision-ladder-gate.py || rc=1
    ;;
esac
case "$want" in
  all|GEV.3)
    check_scenario GEV.3 T4 coach docs/evidence/rework/T4-coach-gate.json scripts/check-t4-coach-gate.py || rc=1
    ;;
esac

echo "gate_evidence_refresh: $pass passed, $fail failed"
[ "$fail" -eq 0 ] || rc=1
exit "$rc"
