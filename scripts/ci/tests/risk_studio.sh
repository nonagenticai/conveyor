#!/usr/bin/env bash
# conveyor#2965 — the studio Risk page and Claude session record acceptance harness.
#
# RISK.4: the public Risk destination in v2.js renders the risk dashboard from the published
# snapshot's msp.register_items (kind=risk) and msp.wbs_nodes; the design-pack browser check holds
# the snapshot fixture (the full render proof runs in the design-pack job), and the architecture
# UI map covers the destination.
# RISK.5: the tracked Claude session record under docs/evidence/sessions is in build-docs.py's
# in-scope Evidence set as evidence/sessions/2026-12-17-risk-management-redesign.html, and the
# browser documents check pins its Evidence index assertion (the full index check runs in the
# design-pack job).
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/risk_studio.sh
# Prints `ok: RISK.4 ...` / `ok: RISK.5 ...` for scenario_attest harness matching.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

pass=0
fail=0
ok() { pass=$((pass + 1)); printf 'ok: %s — %s\n' "$1" "$2"; }
no() { fail=$((fail + 1)); printf 'FAIL: %s — %s\n' "$1" "$2"; }
check() { # $1=id $2=name $3...
  local id="$1" name="$2"
  shift 2
  if "$@" >/dev/null 2>&1; then ok "$id" "$name"; else no "$id" "$name"; fi
}

# ── RISK.4 — the studio Risk page renders from the published snapshot ─────────────────────
check RISK.4 "v2.js registers the public Risk destination and its renderer" bash -c '
  node --check docs/design/v2.js &&
  grep -q "risk: riskPage" docs/design/v2.js &&
  grep -q "\"risk\"," docs/design/v2.js &&
  grep -q "N(\"risk\", \"Risk\"" docs/design/v2.js &&
  grep -q "risk: \"Risk\"" docs/design/v2.js &&
  grep -q "\"risk\"," docs/design/studio.js
'

check RISK.4 "riskPage reads msp.register_items and msp.wbs_nodes with honest empty states" bash -c '
  grep -q "function riskPage" docs/design/v2.js &&
  grep -q "list(M.register_items).filter((row) => row && row.kind === \"risk\")" docs/design/v2.js &&
  grep -q "const wbsNodes = list(M.wbs_nodes)" docs/design/v2.js &&
  grep -q "risk-heatmap" docs/design/v2.js &&
  grep -q "Risk totals" docs/design/v2.js &&
  grep -q "No risk rows are published in this snapshot" docs/design/v2.js
'

check RISK.4 "the design-pack browser check pins the Risk snapshot fixture and tag" bash -c '
  node --check docs/design/scripts/check-v2.cjs &&
  grep -q "verify=RISK[.]4" docs/design/scripts/check-v2.cjs &&
  grep -q "RISK.4 totals count the snapshot" docs/design/scripts/check-v2.cjs &&
  grep -q "RISK.4 the inherent 5×5 heatmap counts the scored risks" docs/design/scripts/check-v2.cjs &&
  grep -q "RISK.4 linked mitigation work-package progress counts done and open nodes" docs/design/scripts/check-v2.cjs
'

check RISK.4 "the architecture UI map covers the Risk destination" bash -c '
  node --check docs/design/architecture.js &&
  grep -q "\[\"Risk\", \"risk\"" docs/design/architecture.js
'

# ── RISK.5 — the Claude session record is indexed as evidence ─────────────────────────────
check RISK.5 "the tracked session record exists under docs/evidence/sessions" bash -c '
  test -s docs/evidence/sessions/2026-12-17-risk-management-redesign.md &&
  grep -q "^# Risk management redesign" docs/evidence/sessions/2026-12-17-risk-management-redesign.md
'

if python3 - <<'PY'
import importlib.util
import pathlib

root = pathlib.Path.cwd()
spec = importlib.util.spec_from_file_location(
    "build_docs", root / "docs" / "design" / "scripts" / "build-docs.py"
)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
source = "docs/evidence/sessions/2026-12-17-risk-management-redesign.md"
sources = module.in_scope(module.git_files())
assert source in sources, "the session record is not in build-docs in_scope"
assert module.output_rel(source) == "evidence/sessions/2026-12-17-risk-management-redesign.html"
assert module.section(source) == "Evidence", "the session record is not in the Evidence section"
PY
then
  ok RISK.5 "build-docs in_scope indexes the session record under Evidence"
else
  no RISK.5 "build-docs in_scope indexes the session record under Evidence"
fi

check RISK.5 "the documents browser check pins the session record Evidence assertion" bash -c '
  node --check docs/design/scripts/check-v2-delivery.cjs &&
  grep -q "verify=RISK[.]5" docs/design/scripts/check-v2-delivery.cjs &&
  grep -q "docs/evidence/sessions/2026-12-17-risk-management-redesign.md" docs/design/scripts/check-v2-delivery.cjs
'

if [ -f docs/design/docs/documents.json ]; then
  if python3 - <<'PY'
import json
documents = json.load(open("docs/design/docs/documents.json", encoding="utf-8")).get("documents", [])
match = [
    row
    for row in documents
    if row.get("source") == "docs/evidence/sessions/2026-12-17-risk-management-redesign.md"
]
assert len(match) == 1, "the session record is absent or duplicated in the materialised index"
assert match[0].get("section") == "Evidence", match[0]
assert match[0].get("path") == "docs/evidence/sessions/2026-12-17-risk-management-redesign.html"
PY
  then
    ok RISK.5 "the materialised documents index carries the record under Evidence"
  else
    no RISK.5 "the materialised documents index carries the record under Evidence"
  fi
fi

if [ "$fail" -ne 0 ]; then
  printf 'risk_studio: %d passed, %d failed\n' "$pass" "$fail"
  exit 1
fi
printf 'risk_studio: %d passed, 0 failed\n' "$pass"
