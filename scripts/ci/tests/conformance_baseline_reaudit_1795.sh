#!/usr/bin/env bash
# Offline re-audit contract for conveyor#1795 (2026-12-25): the accepted-gap baseline lists only
# live gaps and the design-pack data gate still enforces the stale-baseline check.
#
# @verify=R1795.P1 the accepted-gap baseline carries no closed T20 rows and no stale entries
# @verify=R1795.P2 the design-pack data gate still runs the stale-baseline check
#
# Offline: committed baseline, audit self-test and source seams; when the design pack is installed
# locally the real stale-baseline check also runs against it. No network.
# Usage: bash scripts/ci/tests/conformance_baseline_reaudit_1795.sh [R1795.P1|R1795.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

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
b = json.load(open(sys.argv[1], encoding="utf-8"))
entries = b.get("entries")
ok = (
    b.get("version") == 1
    and b.get("standard") == "governance/conformance.json"
    and isinstance(entries, list)
    and entries == []
    and b.get("accepted_at") == "2026-12-07T13:44:11.252110+00:00"
    and b.get("approver") == "the programme owner"
    and bool(b.get("accepted_by"))
    and bool(b.get("acceptance_ref"))
    and bool(b.get("delegation_ref"))
    and isinstance(b.get("snapshot"), dict)
    and bool(b["snapshot"].get("git_sha"))
    and bool(b["snapshot"].get("manifest_sha256"))
)
# No closed T20 row may survive in any shape.
for row in entries:
    text = json.dumps(row)
    if "T20" in text and ("contract_missing" in text or "mandatory_artefacts" in text):
        ok = False
sys.exit(0 if ok else 1)
PY
  then
    ok "R1795.P1 the accepted-gap baseline carries no closed T20 rows and 0 entries, with its acceptance metadata intact"
  else
    bad "R1795.P1 the accepted-gap baseline is missing metadata or still carries entries"
  fi
  if python3 -I scripts/audit-programme-conformance.py --self-test >/dev/null 2>&1 \
      && python3 -I scripts/audit-programme-conformance.py --check-standard >/dev/null 2>&1; then
    ok "R1795.P1 the conformance audit self-test and standard check pass"
  else
    bad "R1795.P1 the conformance audit self-test or standard check failed"
  fi
  if [ -f docs/design/data/conformance.json ]; then
    out=$(python3 -I scripts/audit-programme-conformance.py --snapshot docs/design/data \
      --stale-baseline-check --baseline docs/evidence/conformance-baseline.json 2>&1)
    if [ "$out" = "audit-programme-conformance: baseline current (0 entries)" ]; then
      ok "R1795.P1 the stale-baseline check against the installed pack reports 0 entries current"
    else
      bad "R1795.P1 the stale-baseline check against the installed pack failed: $out"
    fi
  else
    ok "R1795.P1 the stale-baseline check against the installed pack is skipped here (no docs/design/data); recorded in docs/evidence/conformance-baseline-reaudit/2026-12-25/README.md"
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
