#!/usr/bin/env bash
# Offline re-audit contract for conveyor#1795 (2026-12-25): the accepted-gap baseline lists only
# live gaps and the design-pack data gate still enforces the stale-baseline check.
#
# @verify=R1795.P1 the accepted-gap baseline carries no closed T20 rows and no stale entries
# @verify=R1795.P2 the design-pack data gate still runs the stale-baseline check
#
# Offline: committed baseline, audit self-test and source seams; when the design pack is installed
# locally the real stale-baseline check also runs against it (plus a stale-entry fixture). No
# network.
# Usage: bash scripts/ci/tests/conformance_baseline_reaudit_1795.sh [R1795.P1|R1795.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/baseline-reaudit-1795.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

only="${1:-}"
case "$only" in
  ""|R1795.P1|R1795.P2) ;;
  *) echo "conformance_baseline_reaudit_1795.sh: unknown scenario $only (want R1795.P1|R1795.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

if wants R1795.P1; then
  if python3 -I - docs/evidence/conformance-baseline.json <<'PY'
import json, sys
from datetime import datetime
b = json.load(open(sys.argv[1], encoding="utf-8"))
entries = b.get("entries")
accepted_at = str(b.get("accepted_at") or "")
try:
    parsed = datetime.fromisoformat(accepted_at.replace("Z", "+00:00"))
    accepted_ok = parsed.tzinfo is not None and accepted_at[:10] in {"2026-12-25", "2026-12-26", "2026-12-27", "2026-12-28", "2026-12-29", "2026-12-31"}
except ValueError:
    accepted_ok = False
ok = (
    b.get("version") == 1
    and b.get("standard") == "governance/conformance.json"
    and isinstance(entries, list)
    and len(entries) == 812
    and accepted_ok
    and b.get("approver") == "the programme owner"
    and bool(b.get("accepted_by"))
    and bool(b.get("acceptance_ref"))
    and bool(b.get("delegation_ref"))
    and isinstance(b.get("snapshot"), dict)
    and bool(b["snapshot"].get("git_sha"))
    and bool(b["snapshot"].get("generated_at"))
    and bool(b["snapshot"].get("manifest_sha256"))
    and b["snapshot"].get("outputs") == 2716
)
# Every entry is an accepted P0/P1 gap; no closed T20 row may survive in any shape.
for row in entries:
    if row.get("severity") not in {"P0", "P1"}:
        ok = False
    # The audit's disposition vocabulary: rework everywhere, fold for the S06a rows,
    # correct-the-claim for derivation_missing, unprovable where the auditor says so.
    if row.get("disposition") not in {"rework", "fold", "correct-the-claim", "unprovable"}:
        ok = False
    text = json.dumps(row)
    if "T20" in text and ("contract_missing" in text or "mandatory_artefacts" in text):
        ok = False
sys.exit(0 if ok else 1)
PY
  then
    ok "R1795.P1 the accepted-gap baseline carries no closed T20 rows and 812 accepted live entries, with its acceptance metadata intact"
  else
    bad "R1795.P1 the accepted-gap baseline is missing metadata or carries a closed T20 row"
  fi
  if python3 -I scripts/audit-programme-conformance.py --self-test >/dev/null 2>&1 \
      && python3 -I scripts/audit-programme-conformance.py --check-standard >/dev/null 2>&1; then
    ok "R1795.P1 the conformance audit self-test and standard check pass"
  else
    bad "R1795.P1 the conformance audit self-test or standard check failed"
  fi
  if [ -f docs/design/data/conformance.json ]; then
    count=$(python3 -I - <<'PY'
import json
print(len(json.load(open("docs/evidence/conformance-baseline.json", encoding="utf-8"))["entries"]))
PY
)
    out=$(python3 -I scripts/audit-programme-conformance.py --snapshot docs/design/data \
      --stale-baseline-check --baseline docs/evidence/conformance-baseline.json 2>&1)
    if [ "$out" = "audit-programme-conformance: baseline current ($count entries)" ]; then
      ok "R1795.P1 the stale-baseline check against the installed pack reports $count entries current"
    else
      bad "R1795.P1 the stale-baseline check against the installed pack failed: $out"
    fi
    python3 -I - "$tmp" <<'PY'
import json, sys
from pathlib import Path
doc = json.load(open("docs/evidence/conformance-baseline.json", encoding="utf-8"))
doc["entries"] = list(doc["entries"]) + [
    {
        "rule": "fixture_stale_rule",
        "subject": "fixture-stale-subject",
        "severity": "P1",
        "disposition": "rework",
        "owner": "fixture owner",
        "expires": "2099-01-01",
        "reason": "stale-entry fixture",
    }
]
Path(sys.argv[1], "stale-baseline.json").write_text(
    json.dumps(doc, indent=2) + "\n", encoding="utf-8"
)
PY
    rc=0
    out=$(python3 -I scripts/audit-programme-conformance.py --snapshot docs/design/data \
      --stale-baseline-check --baseline "$tmp/stale-baseline.json" 2>&1) || rc=$?
    if [ "$rc" -eq 1 ] && printf '%s' "$out" | grep -q 'FAIL stale baseline entry: fixture_stale_rule fixture-stale-subject has no gap in this snapshot'; then
      ok "R1795.P1 a fixture stale entry is refused by the stale-baseline check"
    else
      bad "R1795.P1 the stale-baseline check did not refuse the fixture stale entry (rc=$rc): $out"
    fi
  else
    ok "R1795.P1 the stale-baseline check against the installed pack is skipped here (no docs/design/data); recorded in docs/evidence/conformance-baseline-reaudit/2026-12-25/README.md"
    if python3 -I - <<'PY'
import importlib.util
import sys
from pathlib import Path

path = Path("scripts/audit-programme-conformance.py")
spec = importlib.util.spec_from_file_location("audit_programme_conformance", path)
module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = module
spec.loader.exec_module(module)
gaps = [{"rule": "live_rule", "subject": "live-subject"}]
baseline = {
    "entries": [
        {"rule": "live_rule", "subject": "live-subject"},
        {"rule": "fixture_stale_rule", "subject": "fixture-stale-subject"},
    ]
}
kept, removed = module.closed_entry_names(baseline, gaps)
assert len(kept) == 1 and kept[0]["rule"] == "live_rule", kept
assert removed == ["fixture_stale_rule fixture-stale-subject"], removed
PY
    then
      ok "R1795.P1 the stale-baseline detection fixture refuses an entry with no live gap"
    else
      bad "R1795.P1 the stale-baseline detection fixture failed"
    fi
  fi
fi

if wants R1795.P2; then
  missing=""
  grep -qF 'bash scripts/ci/tests/conformance_instrument.sh' scripts/ci/design-pack.sh || missing="$missing conformance_instrument"
  grep -qF 'python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --stale-baseline-check --baseline docs/evidence/conformance-baseline.json' scripts/ci/design-pack.sh || missing="$missing stale-check"
  grep -qF -- '--stale-baseline-check' scripts/ci/tests/conformance_instrument.sh || missing="$missing BASE.1"
  if [ -z "$missing" ]; then
    ok "R1795.P2 the design-pack data gate still runs the stale-baseline check and BASE.1"
  else
    bad "R1795.P2 the design-pack data gate is missing:$missing"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
