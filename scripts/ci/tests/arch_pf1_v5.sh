#!/usr/bin/env bash
# conveyor#3146 — PF-1 v5 principles catalogue, AP-01…AP-33, its checked SPEC §3 projection,
# re-issue receipt, decision crosswalk and repo-wide citation re-key / lint.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_pf1_v5.sh PU1.1
#   bash scripts/ci/tests/arch_pf1_v5.sh PU1.2
#   bash scripts/ci/tests/arch_pf1_v5.sh PU1.3
#   bash scripts/ci/tests/arch_pf1_v5.sh PU1.4
#   bash scripts/ci/tests/arch_pf1_v5.sh PU1.5
# Reads committed files only: no network, no clock, no database.
#
# @verify=PU1.1  the committed catalogue.v5.json snapshot and the docs/SPEC_V2.md §3 projection
#                agree on every AP-01…AP-33 id, short name, statement and enforcement, and the
#                snapshot names the artefact id, version and 33 entry uids.
# @verify=PU1.2  every AP-## entry has non-empty statement, rationale, implications, category,
#                origin, enforcement, a derivation link to benefits B1–B6 and a realization
#                evidence path that exists at HEAD.
# @verify=PU1.3  the v5 re-issue receipt and measurement record v5 approved and project-scoped
#                with entries AP-01…AP-33 superseding v4 01a26a20-e88e-71d6-87b4-8aaacace8015,
#                and the v4 receipt assertions still pass.
# @verify=PU1.4  one recorded SPEC §15.1 decision (D100) names AP-01…AP-33, the v5 artefact and
#                the old-to-new crosswalk (the retired old-v5, SPEC, PF-1 v4 and data
#                principle id series to the new AP ids), with adoption date 2026-12-19.
# @verify=PU1.5  legacy principle citations are re-keyed and scripts/ci/check-principles.py
#                refuses any remaining legacy citation or unresolved AP-## naming file:line, while
#                the snapshot, SPEC §3, the P0 model/views and the crosswalk agree.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

SNAP="docs/architecture/principles/catalogue.v5.json"
SPEC="docs/SPEC_V2.md"
MODEL="docs/architecture/p0/models/preliminary_psa.archimate.json"
MEASURE="docs/evidence/architecture-links/principles-v5-reissue.measure.json"
RECEIPT="docs/evidence/architecture-links/principles-v5-reissue.md"

scenario="${1:-}"
fail=0

check_pu1_1() {
  if ! python3 -I scripts/ci/check-principles.py >/tmp/arch_pf1_v5_check.out 2>&1; then
    echo "FAIL: PU1.1 check-principles.py failed"
    cat /tmp/arch_pf1_v5_check.out
    fail=1
    return 0
  fi
  if ! python3 -I - "$SNAP" "$SPEC" <<'PY'
import json, sys
snap = json.load(open(sys.argv[1], encoding="utf-8"))
errors = []
ids = [f"AP-{i:02d}" for i in range(1, 34)]
art = snap.get("artifact", {})
if (art.get("catalogue_version") != 5 or art.get("artifact_version") != 1
        or art.get("artifact_kind") != "principles_catalog"):
    errors.append("the snapshot does not name the live principles_catalog v5 artefact (artifact_version 1)")
if art.get("id") != "01a29265-dc42-7a32-9421-fda93f18518e":
    errors.append("the snapshot does not name the live v5 artefact id")
if art.get("document_id") != "01a2757c-9199-7578-9358-31365340f499":
    errors.append("the snapshot does not name the live document id")
entries = snap.get("entries") or []
if [e.get("id") for e in entries] != ids:
    errors.append("the snapshot entries are not AP-01…AP-33")
uids = [e.get("uid") for e in entries]
if len(uids) != 33 or len(set(uids)) != 33 or any(not str(u or "").strip() for u in uids):
    errors.append("the snapshot does not carry 33 distinct entry uids")
spec_lines = open(sys.argv[2], encoding="utf-8").read().splitlines()
start = next((i for i, l in enumerate(spec_lines) if l.startswith("## 3.")), None)
end = next((i for i, l in enumerate(spec_lines) if i > (start or 0) and l.startswith("## 4.")), None)
if start is None or end is None:
    errors.append("docs/SPEC_V2.md §3 is missing")
    rows = []
else:
    rows = []
    for idx in range(start, end):
        line = spec_lines[idx]
        if line.startswith("| AP-"):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            if len(cells) != 4:
                errors.append(f"SPEC_V2.md:{idx+1}: §3 row is not 4 columns")
            else:
                rows.append(tuple(cells))
if len(rows) != 33 or [r[0] for r in rows] != ids:
    errors.append(f"SPEC_V2.md §3 projects {len(rows)} AP rows, want AP-01…AP-33")
else:
    for row, entry in zip(rows, entries):
        want = (entry["id"], entry["short_name"], entry["statement"], entry["enforcement"])
        if row != want:
            errors.append(f"SPEC_V2.md §3 row {row[0]} differs from the snapshot")
if errors:
    for e in errors:
        print("FAIL: PU1.1", e)
    raise SystemExit(1)
print("ok: PU1.1 snapshot and SPEC §3 agree on AP-01…AP-33; artefact id, version and 33 entry uids present")
PY
  then
    fail=1
  fi
}

check_pu1_2() {
  if ! python3 -I - "$SNAP" <<'PY'
import hashlib, json, os, sys
snap = json.load(open(sys.argv[1], encoding="utf-8"))
errors = []
required = ("short_name", "statement", "rationale", "implications", "category", "origin", "enforcement")
for entry in snap.get("entries") or []:
    eid = entry.get("id", "?")
    for field in required:
        if not str(entry.get(field) or "").strip():
            errors.append(f"{eid} has no {field}")
    deriv = entry.get("derivation")
    if not isinstance(deriv, list) or not deriv or not all(
        isinstance(d, dict) and d.get("benefit") in {f"B{i}" for i in range(1, 7)} for d in deriv
    ):
        errors.append(f"{eid} has no derivation link to benefits B1–B6")
    realization = entry.get("realization")
    if not isinstance(realization, list) or not realization:
        errors.append(f"{eid} has no realization evidence path")
    else:
        for item in realization:
            path = item.get("evidence") if isinstance(item, dict) else None
            if not path or not os.path.exists(path):
                errors.append(f"{eid} realization evidence path {path!r} does not exist at HEAD")
    body = {k: v for k, v in entry.items() if k != "body_sha256"}
    canon = json.dumps(body, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    if entry.get("body_sha256") != hashlib.sha256(canon.encode()).hexdigest():
        errors.append(f"{eid} body_sha256 mismatch")
core = {"artifact": snap.get("artifact"), "crosswalk": snap.get("crosswalk"), "entries": snap.get("entries")}
canon = json.dumps(core, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
if snap.get("snapshot_sha256") != hashlib.sha256(canon.encode()).hexdigest():
    errors.append("snapshot_sha256 mismatch")
if errors:
    for e in errors:
        print("FAIL: PU1.2", e)
    raise SystemExit(1)
print("ok: PU1.2 every AP-## entry is complete with derivation to B1–B6 and realization evidence at HEAD")
PY
  then
    fail=1
  fi
}

check_pu1_3() {
  for f in "$MEASURE" "$RECEIPT"; do
    if [ ! -f "$f" ]; then
      echo "FAIL: PU1.3 missing $f"
      fail=1
      return 0
    fi
  done
  if ! bash scripts/ci/tests/architecture_reissue_evidence.sh >/tmp/arch_pf1_v5_reissue.out 2>&1; then
    echo "FAIL: PU1.3 architecture_reissue_evidence.sh failed"
    tail -20 /tmp/arch_pf1_v5_reissue.out
    fail=1
    return 0
  fi
  if ! python3 -I - "$MEASURE" "$RECEIPT" "$SNAP" <<'PY'
import json, sys
m = json.load(open(sys.argv[1], encoding="utf-8"))
receipt = open(sys.argv[2], encoding="utf-8").read()
snap = json.load(open(sys.argv[3], encoding="utf-8"))
errors = []
if m.get("v5", {}).get("status") != "approved":
    errors.append("v5 is not approved")
if m.get("v5", {}).get("project_id") != "01a1d039-0d39-79ce-84b6-1173b94bc67f":
    errors.append("v5 is not project-scoped to PLATFORM")
ids = [f"AP-{i:02d}" for i in range(1, 34)]
if m.get("v5", {}).get("entries") != 33 or m.get("v5", {}).get("entries_axis") != ids:
    errors.append("v5 does not carry entries AP-01…AP-33")
v5 = m.get("v5", {}).get("id")
if m.get("v4", {}).get("id") != "01a26a20-e88e-71d6-87b4-8aaacace8015":
    errors.append("the superseded v4 is not named")
if m.get("v5", {}).get("artifact_version") != 1 or m.get("v5", {}).get("row_version") != 2:
    errors.append("v5 live row facts (artifact_version 1, row_version 2) are not recorded")
if m.get("v5", {}).get("document_id") != "01a2757c-9199-7578-9358-31365340f499":
    errors.append("v5 document_id is not the live published principles page")
if m.get("v4", {}).get("status") != "superseded" or m.get("v4", {}).get("superseded_by_id") != v5:
    errors.append("v5 does not supersede v4 without editing it")
if m.get("v4", {}).get("version") != 4:
    errors.append("v4 live row version 4 is not recorded")
if snap.get("artifact", {}).get("id") != v5:
    errors.append("the snapshot artefact id differs from the receipt v5")
if m.get("v5", {}).get("snapshot_sha256") != snap.get("snapshot_sha256"):
    errors.append("the receipt does not pin the committed snapshot hash")
for token in (v5, "01a26a20-e88e-71d6-87b4-8aaacace8015", "AP-01", "AP-33", "01a1d039-0d39-79ce-84b6-1173b94bc67f", "TRUE"):
    if token and token not in receipt:
        errors.append(f"the receipt does not name {token}")
if errors:
    for e in errors:
        print("FAIL: PU1.3", e)
    raise SystemExit(1)
print("ok: PU1.3 v5 receipt is approved, project-scoped, AP-01…AP-33, supersedes v4; v4 receipt test still passes")
PY
  then
    fail=1
  fi
}

check_pu1_4() {
  if ! python3 -I - "$SPEC" "$SNAP" <<'PY'
import json, re, sys
spec = open(sys.argv[1], encoding="utf-8").read()
snap = json.load(open(sys.argv[2], encoding="utf-8"))
errors = []
d100 = next((l for l in spec.splitlines() if l.startswith("| **D100** |")), None)
if d100 is None:
    errors.append("docs/SPEC_V2.md §15.1 has no D100 decision row")
else:
    for token in ("AP-01…AP-33", snap["artifact"]["id"], "2026-12-19", "old-to-new crosswalk", "superseding v4"):
        if token not in d100:
            errors.append(f"D100 row does not name {token!r}")
block = re.search(r"<!-- principles-crosswalk:start -->(.*?)<!-- principles-crosswalk:end -->", spec, re.S)
if not block:
    errors.append("docs/SPEC_V2.md §15.1 has no recorded crosswalk block")
else:
    text = block.group(1)
    for token in ("Adopted 2026-12-19", snap["artifact"]["id"], "01a26a20-e88e-71d6-87b4-8aaacace8015"):
        if token not in text:
            errors.append(f"the crosswalk block does not name {token!r}")
    cw = snap["crosswalk"]
    for group in ("proposed_v5_ap", "spec_v2_s3", "pf1_v4", "data_principles_dp", "data_phase_c", "data_review", "design_fixture"):
        for old, new in cw[group].items():
            if f"{old}→{new}" not in text:
                errors.append(f"the crosswalk block omits {group} {old}→{new}")
    if cw["spec_v2_s3"]["P1"] != "AP-11" or cw["pf1_v4"]["P1"] != "AP-11":
        errors.append("the SPEC and PF-1 v4 first-entry aliases do not both resolve to AP-11")
if errors:
    for e in errors:
        print("FAIL: PU1.4", e)
    raise SystemExit(1)
print("ok: PU1.4 D100 records AP-01…AP-33, the v5 artefact and the full old-to-new crosswalk (adoption 2026-12-19)")
PY
  then
    fail=1
  fi
}

check_pu1_5() {
  if ! python3 -I scripts/ci/check-principles.py >/tmp/arch_pf1_v5_check.out 2>&1; then
    echo "FAIL: PU1.5 check-principles.py failed over the repository"
    cat /tmp/arch_pf1_v5_check.out
    fail=1
    return 0
  fi
  tmp="$(mktemp -d "${TMPDIR:-/tmp}/arch-pf1-v5.XXXXXX")"
  # Minimal root: the snapshot, SPEC, P0 model/bindings and symlinks for the evidence paths;
  # then seed an unresolved legacy citation and an unresolved AP id.
  mkdir -p "$tmp/docs/architecture/principles" "$tmp/docs/architecture/p0/models" "$tmp/docs/architecture/p0/artefacts"
  cp "$SNAP" "$tmp/$SNAP"
  cp "$SPEC" "$tmp/$SPEC"
  cp "$MODEL" "$tmp/$MODEL"
  cp docs/architecture/p0/manifest.json "$tmp/docs/architecture/p0/manifest.json"
  cp docs/architecture/p0/artefacts/principle_derivation.json "$tmp/docs/architecture/p0/artefacts/principle_derivation.json"
  cp docs/architecture/p0/artefacts/principle_realization.json "$tmp/docs/architecture/p0/artefacts/principle_realization.json"
  for d in crates scripts migrations seed; do ln -s "$ROOT/$d" "$tmp/$d"; done
  for d in plans design decisions; do ln -s "$ROOT/docs/$d" "$tmp/docs/$d"; done
  bad_p="P""4"; bad_dp="DP""-2"; bad_ap="AP""-99"
  printf 'A legacy SPEC %s citation and %s data citation and principle %s remain.\n' "$bad_p" "$bad_dp" "$bad_ap" >"$tmp/docs/bad-citation.md"
  rc=0
  out="$(python3 -I scripts/ci/check-principles.py --root "$tmp" 2>&1)" || rc=$?
  rm -rf "$tmp"
  if [ "$rc" -eq 0 ]; then
    echo "FAIL: PU1.5 check-principles.py accepted an unresolved legacy citation"
    fail=1
    return 0
  fi
  for needle in "docs/bad-citation.md:1" "$bad_p" "$bad_dp" "$bad_ap"; do
    if ! printf '%s\n' "$out" | grep -q -- "$needle"; then
      echo "FAIL: PU1.5 check-principles.py did not name $needle with file:line"
      printf '%s\n' "$out" | head -20
      fail=1
      return 0
    fi
  done
  if ! python3 -I - "$SNAP" "$MODEL" <<'PY'
import json, sys
snap = json.load(open(sys.argv[1], encoding="utf-8"))
model = json.load(open(sys.argv[2], encoding="utf-8"))
errors = []
cw = snap["crosswalk"]
if cw["spec_v2_s3"]["P1"] != "AP-11" or cw["pf1_v4"]["P1"] != "AP-11":
    errors.append("the SPEC and PF-1 v4 first-entry crosswalk aliases do not resolve to AP-11")
entries = snap["entries"]
keys = {f"ap-{i:02d}" for i in range(1, 34)}
els = {e["key"] for e in model["elements"] if e.get("kind") == "principle"}
if els != keys:
    errors.append("the P0 model does not carry the 33 ap-## principle elements")
if [e["id"] for e in entries] != [f"AP-{i:02d}" for i in range(1, 34)]:
    errors.append("the snapshot entries do not agree on AP-01…AP-33")
if errors:
    for e in errors:
        print("FAIL: PU1.5", e)
    raise SystemExit(1)
print("ok: PU1.5 legacy citations are re-keyed and the lint refuses unresolved legacy/AP citations with file:line")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  PU1.1) check_pu1_1 ;;
  PU1.2) check_pu1_2 ;;
  PU1.3) check_pu1_3 ;;
  PU1.4) check_pu1_4 ;;
  PU1.5) check_pu1_5 ;;
  *) echo "usage: bash scripts/ci/tests/arch_pf1_v5.sh PU1.1|PU1.2|PU1.3|PU1.4|PU1.5" >&2; exit 2 ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_pf1_v5: FAIL" >&2
  exit 1
fi
