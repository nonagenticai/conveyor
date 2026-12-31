#!/usr/bin/env bash
# Offline contract for the 2026-12-28 snapshot refresh (conveyor#4325, live-record bundle
# ecc8e60520, 2,261 documents / 406 contracts / 84 projects).
#
# @verify=RREFRESH.P1 the snapshot-refresh pin names the live bundle and its manifest sha256
# @verify=RREFRESH.P2 the claims ledger, receipts and shortcut register carry the new snapshot
# @verify=RREFRESH.P3 the study evidence and page §5 state the new measure
# @verify=RREFRESH.P4 the freshness checker and the study re-measure pass at the installed bundle
#
# Offline: reads the committed pin, evidence, claims, receipts and the page; P4 reads the
# installed bundle (docs/design/data/snapshot.js) that the design-pack job materialises from the pin.
# Usage: bash scripts/ci/tests/snapshot_refresh_2026_12_28.sh [RREFRESH.P1|RREFRESH.P2|RREFRESH.P3|RREFRESH.P4]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|RREFRESH.P1|RREFRESH.P2|RREFRESH.P3|RREFRESH.P4) ;;
  *) echo "snapshot_refresh_2026_12_28.sh: unknown scenario $only (want RREFRESH.P1..P4)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

PIN="docs/evidence/design-pack-snapshot-pin.json"
EVIDENCE="docs/evidence/study-snapshot-2026-12-28"
PAGE="docs/design/Program_Architecture_and_Benefits_Realization.md"

if wants RREFRESH.P1; then
  if python3 -I - "$PIN" "$EVIDENCE/figures.json" <<'PY'
import json, re, sys
pin = json.load(open(sys.argv[1], encoding="utf-8"))
d = json.load(open(sys.argv[2], encoding="utf-8"))
sources = d.get("source_files", {})
ok = (
    pin.get("schema") == "design-pack-snapshot-pin/v1"
    and pin.get("bundle_commit") == "ecc8e6052034d362e815164f99bd0fcddf58b6c0"
    and pin.get("bundle_manifest_sha256") == "cf9b3b7a3e7b997a3ca8fa41a418d3994616dba7cdc869ba110ac7f86cb38262"
    and pin.get("outputs") == 2261
    and pin.get("generated_at") == "2026-12-27T08:55:44.640130+00:00"
    and pin.get("issue") == "#4325"
    and d.get("manifest", {}).get("generated_at") == pin.get("generated_at")
    and d.get("manifest", {}).get("git_sha") == "0233ef455da561b144e34d4ec137709d4d5d0cf8"
    and d.get("manifest", {}).get("migration", {}).get("version") == 331
    and len(sources) == 4
    and set(sources) == {"programme.json", "msp.json", "architecture.json", "artefacts.json"}
    and all(re.fullmatch(r"[0-9a-f]{64}", str(v)) for v in sources.values())
)
sys.exit(0 if ok else 1)
PY
  then
    ok "RREFRESH.P1 the pin names the live bundle ecc8e60520 (2,261 outputs, manifest sha256 cf9b3b7a, generated_at 2026-12-27T08:55:44Z) and the evidence manifest matches"
  else
    bad "RREFRESH.P1 the snapshot-refresh pin or the evidence manifest does not name the live bundle"
  fi
fi

if wants RREFRESH.P2; then
  if python3 -I - "$EVIDENCE/figures.json" <<'PY'
import json, pathlib, sys
figures = json.load(open(sys.argv[1], encoding="utf-8"))["figures"]
claims = json.load(open("docs/evidence/claims.json", encoding="utf-8"))
outs = [r for r in claims["rows"] if r.get("kind") == "output"]
problems = []
if len(outs) != 2261:
    problems.append(f"claims output rows {len(outs)} != 2261")
if figures["artefacts"]["documents"] != len(outs):
    problems.append("study documents != claims outputs")
reg = json.load(open("docs/evidence/choice-analysis/shortcut-register.json", encoding="utf-8"))
if (reg.get("metrics") or {}).get("documents") != 2261:
    problems.append(f"shortcut register documents {(reg.get('metrics') or {}).get('documents')!r} != 2261")
for key in ("T1", "T2", "T6", "T7", "T10", "T13", "T14", "T15", "T16", "T20", "T12"):
    receipt_path = pathlib.Path(f"docs/evidence/rework/{key}.json")
    if not receipt_path.is_file():
        problems.append(f"receipt {key}.json absent")
        continue
    receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
    if (receipt.get("snapshot") or {}).get("git_sha") != "0233ef455da561b144e34d4ec137709d4d5d0cf8":
        problems.append(f"receipt {key}.json snapshot {(receipt.get('snapshot') or {}).get('git_sha')!r} is not 0233ef455d")
if problems:
    print("; ".join(problems), file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then
    ok "RREFRESH.P2 the claims ledger carries 2,261 outputs, the receipts name snapshot 0233ef455d and the shortcut register matches"
  else
    bad "RREFRESH.P2 the claims ledger, the receipts or the shortcut register do not carry the new snapshot"
  fi
fi

if wants RREFRESH.P3; then
  missing=""
  for needle in \
    "measured 2026-12-28" \
    "2,261 of 2,261 documents" \
    "406 architecture contracts: 155 live and 170 superseded" \
    "84 projects" \
    "0 closed, 79 active" \
    "23 unassigned projects" \
    "study-snapshot-2026-12-28/figures.json"; do
    grep -qF "$needle" "$PAGE" || missing="$missing '$needle'"
  done
  while IFS= read -r key; do
    [ -n "$key" ] || continue
    grep -qF "$key" "$PAGE" || missing="$missing 'project $key'"
  done < <(python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); [print(k) for k in d["figures"]["contracts"]["projects_without_live_contract_keys"]]' "$EVIDENCE/figures.json")
  if [ -z "$missing" ]; then
    ok "RREFRESH.P3 the study page §5 states 2,261 of 2,261 documents, 406 contracts (155 live, 170 superseded), 84 projects (0 closed, 79 active), 23 unassigned and names every project without a live contract"
  else
    bad "RREFRESH.P3 the study page lags the 2026-12-28 evidence:$missing"
  fi
fi

if wants RREFRESH.P4; then
  if [ ! -f docs/design/data/snapshot.js ]; then
    bad "RREFRESH.P4 docs/design/data/snapshot.js is absent (install the pinned bundle: scripts/ci/install-design-pack-pin.sh)"
  elif python3 -I scripts/ci/check-study-freshness.py --snapshot docs/design/data/snapshot.js >/dev/null 2>&1 \
      && bash scripts/ci/tests/study_remeasure.sh >/dev/null 2>&1; then
    ok "RREFRESH.P4 check-study-freshness.py --snapshot and study_remeasure.sh exit 0 at the installed bundle"
  else
    bad "RREFRESH.P4 the freshness checker or study_remeasure.sh failed at the installed bundle"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
