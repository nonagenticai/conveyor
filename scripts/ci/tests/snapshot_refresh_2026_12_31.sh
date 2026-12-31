#!/usr/bin/env bash
# Offline contract for the 2026-12-31 snapshot refresh (conveyor#4400, live-record bundle
# d93d77a9e1, 2,716 documents / 435 contracts / 87 projects, record generated 2026-12-30T07:19Z).
#
# @verify=RREFRESH2.P1 the snapshot-refresh pin names the live bundle and its manifest sha256
# @verify=RREFRESH2.P2 the claims ledger, receipts and shortcut register carry the new snapshot
# @verify=RREFRESH2.P3 the study evidence and page §5 state the new measure
# @verify=RREFRESH2.P4 the freshness checker and the study re-measure pass at the installed bundle
#
# Offline: reads the committed pin, evidence, claims, receipts and the page; P4 reads the
# installed bundle (docs/design/data/snapshot.js) that the design-pack job materialises from the pin.
# A checkout with no installed pack (scenario-attest runs this harness in one) reads the same file
# from the pinned bundle commit, which resolve-design-pack-data.sh verifies against the pin.
# Usage: bash scripts/ci/tests/snapshot_refresh_2026_12_31.sh [RREFRESH2.P1|RREFRESH2.P2|RREFRESH2.P3|RREFRESH2.P4]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|RREFRESH2.P1|RREFRESH2.P2|RREFRESH2.P3|RREFRESH2.P4) ;;
  *) echo "snapshot_refresh_2026_12_31.sh: unknown scenario $only (want RREFRESH2.P1..P4)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

PIN="docs/evidence/design-pack-snapshot-pin.json"
EVIDENCE="docs/evidence/study-snapshot-2026-12-31"
PAGE="docs/design/Program_Architecture_and_Benefits_Realization.md"

if wants RREFRESH2.P1; then
  if python3 -I - "$PIN" "$EVIDENCE/figures.json" <<'PY'
import json, re, sys
pin = json.load(open(sys.argv[1], encoding="utf-8"))
d = json.load(open(sys.argv[2], encoding="utf-8"))
sources = d.get("source_files", {})
ok = (
    pin.get("schema") == "design-pack-snapshot-pin/v1"
    and pin.get("bundle_commit") == "d93d77a9e1c328090da903cdc2de3097879631e2"
    and pin.get("bundle_manifest_sha256") == "60df5797027877b48307f06df172b7fc11d82cbce2831bb36e0583829e478a14"
    and pin.get("outputs") == 2716
    and pin.get("generated_at") == "2026-12-30T07:19:56.067332+00:00"
    and pin.get("issue") == "#4400"
    and d.get("manifest", {}).get("generated_at") == pin.get("generated_at")
    and d.get("manifest", {}).get("git_sha") == "8d5494d8dd919e56a472a8fb45180325251dfb4c"
    and d.get("manifest", {}).get("migration", {}).get("version") == 332
    and len(sources) == 4
    and set(sources) == {"programme.json", "msp.json", "architecture.json", "artefacts.json"}
    and all(re.fullmatch(r"[0-9a-f]{64}", str(v)) for v in sources.values())
)
sys.exit(0 if ok else 1)
PY
  then
    ok "RREFRESH2.P1 the pin names the live bundle d93d77a9e1 (2,716 outputs, manifest sha256 60df5797, generated_at 2026-12-30T07:19:56Z) and the evidence manifest matches"
  else
    bad "RREFRESH2.P1 the snapshot-refresh pin or the evidence manifest does not name the live bundle"
  fi
fi

if wants RREFRESH2.P2; then
  if python3 -I - "$EVIDENCE/figures.json" <<'PY'
import json, pathlib, sys
figures = json.load(open(sys.argv[1], encoding="utf-8"))["figures"]
claims = json.load(open("docs/evidence/claims.json", encoding="utf-8"))
outs = [r for r in claims["rows"] if r.get("kind") == "output"]
problems = []
if len(outs) != 2716:
    problems.append(f"claims output rows {len(outs)} != 2716")
if figures["artefacts"]["documents"] != len(outs):
    problems.append("study documents != claims outputs")
reg = json.load(open("docs/evidence/choice-analysis/shortcut-register.json", encoding="utf-8"))
if (reg.get("metrics") or {}).get("documents") != 2716:
    problems.append(f"shortcut register documents {(reg.get('metrics') or {}).get('documents')!r} != 2716")
for key in ("T1", "T2", "T6", "T7", "T10", "T13", "T14", "T15", "T16", "T20", "T12"):
    receipt_path = pathlib.Path(f"docs/evidence/rework/{key}.json")
    if not receipt_path.is_file():
        problems.append(f"receipt {key}.json absent")
        continue
    receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
    if (receipt.get("snapshot") or {}).get("git_sha") != "8d5494d8dd919e56a472a8fb45180325251dfb4c":
        problems.append(f"receipt {key}.json snapshot {(receipt.get('snapshot') or {}).get('git_sha')!r} is not 8d5494d8dd")
if problems:
    print("; ".join(problems), file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then
    ok "RREFRESH2.P2 the claims ledger carries 2,716 outputs, the receipts name snapshot 8d5494d8dd and the shortcut register matches"
  else
    bad "RREFRESH2.P2 the claims ledger, the receipts or the shortcut register do not carry the new snapshot"
  fi
fi

if wants RREFRESH2.P3; then
  missing=""
  for needle in \
    "measured 2026-12-31" \
    "2,716 of 2,716 documents" \
    "435 architecture contracts: 180 live and 174 superseded" \
    "87 projects" \
    "5 closed, 76 active" \
    "26 unassigned projects" \
    "study-snapshot-2026-12-31/figures.json"; do
    grep -qF "$needle" "$PAGE" || missing="$missing '$needle'"
  done
  while IFS= read -r key; do
    [ -n "$key" ] || continue
    grep -qF "$key" "$PAGE" || missing="$missing 'project $key'"
  done < <(python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); [print(k) for k in d["figures"]["contracts"]["projects_without_live_contract_keys"]]' "$EVIDENCE/figures.json")
  if [ -z "$missing" ]; then
    ok "RREFRESH2.P3 the study page §5 states 2,716 of 2,716 documents, 435 contracts (180 live, 174 superseded), 87 projects (5 closed, 76 active), 26 unassigned and names every project without a live contract"
  else
    bad "RREFRESH2.P3 the study page lags the 2026-12-31 evidence:$missing"
  fi
fi

if wants RREFRESH2.P4; then
  snapshot="docs/design/data/snapshot.js"
  if [ ! -f "$snapshot" ]; then
    snapshot="$(mktemp "${TMPDIR:-/tmp}/snapshot-refresh.XXXXXX")"
    trap 'rm -f "$snapshot"' EXIT
    bundle="$(bash scripts/ci/resolve-design-pack-data.sh)" || bundle=""
    if [ -n "$bundle" ]; then
      git show "$bundle:docs/design/data/snapshot.js" >"$snapshot" || : >"$snapshot"
    fi
  fi
  if [ ! -s "$snapshot" ]; then
    bad "RREFRESH2.P4 docs/design/data/snapshot.js is absent and the pinned bundle does not resolve (scripts/ci/install-design-pack-pin.sh)"
  elif python3 -I scripts/ci/check-study-freshness.py --snapshot "$snapshot" >/dev/null 2>&1 \
      && bash scripts/ci/tests/study_remeasure.sh >/dev/null 2>&1; then
    ok "RREFRESH2.P4 check-study-freshness.py --snapshot and study_remeasure.sh exit 0 at the installed bundle"
  else
    bad "RREFRESH2.P4 check-study-freshness.py --snapshot or study_remeasure.sh failed at the installed bundle"
  fi
fi

exit "$fail"
