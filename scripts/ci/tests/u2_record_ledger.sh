#!/usr/bin/env bash
# U2REC.* — the post-reset U2 record landing (conveyor#3840).
#
# @verify=U2REC.1 the claims ledger carries the post-reset outputs and checks clean
# @verify=U2REC.2 the progress dossier states the reset snapshot and the closure ledger checks clean
# @verify=U2REC.3 the project acceptance receipts carry the reset snapshot and the baseline is re-accepted for it
# @verify=U2REC.4 the pin, study snapshot, page and shortcut register agree on the reset snapshot
# @verify=U2REC.5 the ten reopened seed rows read active and the baseline is re-accepted for the reset snapshot
#
# Usage: bash scripts/ci/tests/u2_record_ledger.sh U2REC.1|U2REC.2|U2REC.3|U2REC.4|U2REC.5
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

ID="${1:-}"
case "$ID" in
  U2REC.1|U2REC.2|U2REC.3|U2REC.4|U2REC.5) ;;
  *) echo "usage: $0 U2REC.1..U2REC.5" >&2; exit 2 ;;
esac

fail() { echo "FAIL: $ID $1" >&2; exit 1; }

if [ "$ID" = "U2REC.1" ]; then
  python3 -I - <<'PY' || fail "the claims ledger is not the post-reset record"
import json, sys
from collections import Counter
doc = json.loads(open("docs/evidence/claims.json", encoding="utf-8").read())
if doc.get("schema") != "claims/v1":
    sys.exit(f"schema is {doc.get('schema')!r}")
rows = doc.get("rows") or []
if len(rows) != 3977:
    sys.exit(f"expected 3977 rows, found {len(rows)}")
verdicts = Counter(row.get("verdict") for row in rows)
if verdicts != Counter({"UNPROVEN": 2983, "PROVEN": 991, "HONEST-EMPTY": 2, "MISSING": 1}):
    sys.exit(f"verdict counts are {dict(verdicts)}")
kinds = Counter(row.get("kind") for row in rows)
if kinds.get("output") != 2260:
    sys.exit(f"expected 2260 output rows, found {kinds.get('output')}")
proven_projects = [row for row in rows if row.get("kind") == "project" and row.get("verdict") == "PROVEN"]
if proven_projects:
    sys.exit(f"{len(proven_projects)} project row(s) are still PROVEN after the reset")
print("ok: claims ledger carries 3977 rows, 2260 outputs and 0 PROVEN projects")
PY
  out="$(python3 -I scripts/verify-claims.py --check 2>&1)" || { printf '%s\n' "$out" | tail -5 >&2; fail "verify-claims.py --check exited non-zero"; }
  echo "ok: U2REC.1 $out"
  exit 0
fi

if [ "$ID" = "U2REC.2" ]; then
  python3 -I - <<'PY' || fail "the progress dossier does not state the post-reset snapshot"
import pathlib, sys
text = pathlib.Path("docs/plans/PROGRAMME-PROGRESS.md").read_text(encoding="utf-8")
needles = [
    "2026-12-27T06:18:36.529657+00:00",
    "84 published snapshot projects of 75 seed rows",
    "**18** (0–17): 14 `planned` · 4 `retired`",
    "**2,260**",
    "**3,977 rows**",
]
missing = [needle for needle in needles if needle not in text]
if missing:
    sys.exit("missing " + repr(missing))
print("ok: progress dossier states the post-reset snapshot")
PY
  out="$(python3 -I scripts/closure-open-items.py --check 2>&1)" || { printf '%s\n' "$out" | tail -5 >&2; fail "closure-open-items.py --check exited non-zero"; }
  echo "ok: U2REC.2 $out"
  exit 0
fi

if [ "$ID" = "U2REC.3" ]; then
  python3 -I - <<'PY' || fail "the project acceptance receipts do not carry the reset snapshot"
import glob, json, pathlib, sys
SHA = "4b68fda4a15a798e24dd338f5e65003be9a9d7b0"
STAMP = "2026-12-27T06:18:36.529657+00:00"
receipts = []
green = []
for path in sorted(glob.glob("docs/evidence/rework/*.json")):
    doc = json.loads(pathlib.Path(path).read_text(encoding="utf-8"))
    if doc.get("schema") != "project-acceptance/v1":
        continue
    receipts.append(path)
    snap = doc.get("snapshot") or {}
    if snap.get("git_sha") != SHA or snap.get("generated_at") != STAMP:
        sys.exit(f"{path} names snapshot {snap.get('git_sha')}/{snap.get('generated_at')}")
    if doc.get("verdict") == "green":
        green.append(path)
if len(receipts) != 75:
    sys.exit(f"expected 75 project receipts, found {len(receipts)}")
# T20 is the one green receipt at the reset snapshot: #4158 landed the approved frozen scope
# baseline and the scope-coverage acceptance. Every other receipt stays red after the reset.
if green != ["docs/evidence/rework/T20.json"]:
    sys.exit(f"expected only T20 green at the reset snapshot, got: {green[:5]}")
base = json.loads(pathlib.Path("docs/evidence/conformance-baseline.json").read_text(encoding="utf-8"))
if (base.get("snapshot") or {}).get("git_sha") != "4b68fda4a15a798e24dd338f5e65003be9a9d7b0":
    sys.exit("the conformance baseline was not re-accepted for the post-reset snapshot")
print("ok: 75 receipts carry the reset snapshot; T20 is the one green receipt and the rest are red")
PY
  echo "ok: U2REC.3 the receipts carry the reset snapshot; the conformance baseline is re-accepted for it"
  exit 0
fi

if [ "$ID" = "U2REC.4" ]; then
  python3 -I - <<'PY' || fail "the pin, study snapshot, page or shortcut register disagree with the reset snapshot"
import json, pathlib, sys
pin = json.loads(pathlib.Path("docs/evidence/design-pack-snapshot-pin.json").read_text(encoding="utf-8"))
if pin.get("outputs") != 2260 or pin.get("generated_at") != "2026-12-27T06:18:36.529657+00:00":
    sys.exit(f"pin is {pin.get('outputs')} outputs at {pin.get('generated_at')}")
fig = json.loads(pathlib.Path("docs/evidence/study-snapshot-2026-12-27/figures.json").read_text(encoding="utf-8"))
f = fig.get("figures") or {}
problems = []
if (fig.get("manifest") or {}).get("generated_at") != "2026-12-27T06:18:36.529657+00:00":
    problems.append("study manifest stamp")
if (fig.get("manifest") or {}).get("git_sha") != "4b68fda4a15a798e24dd338f5e65003be9a9d7b0":
    problems.append("study manifest git_sha")
if len(fig.get("source_files") or {}) != 4:
    problems.append("study source hashes")
if (f.get("artefacts") or {}).get("documents") != 2260:
    problems.append("study documents")
if (f.get("projects") or {}).get("total") != 84 or ((f.get("projects") or {}).get("status") or {}).get("active") != 79:
    problems.append("study projects")
if (f.get("tranches") or {}).get("states") != {"planned": 14, "retired": 4}:
    problems.append("study tranche states")
reg = json.loads(pathlib.Path("docs/evidence/choice-analysis/shortcut-register.json").read_text(encoding="utf-8"))
metrics = reg.get("metrics") or {}
if metrics.get("documents") != 2260 or metrics.get("projects") != 84:
    problems.append("shortcut register metrics")
page = pathlib.Path("docs/design/Program_Architecture_and_Benefits_Realization.md").read_text(encoding="utf-8")
for needle in (
    "2,260 of 2,260 documents",
    "84 projects",
    "14 planned and 4 retired",
    "334 architecture contracts: 155 live and 170 superseded",
    "study-snapshot-2026-12-27/figures.json",
):
    if needle not in page:
        problems.append(f"page misses {needle!r}")
if problems:
    sys.exit("; ".join(problems))
print("ok: pin, study figures, page and shortcut register agree on the reset snapshot")
PY
  if [ -f docs/design/data/snapshot.js ]; then
    out="$(python3 -I scripts/ci/check-study-freshness.py --snapshot docs/design/data/snapshot.js 2>&1)" \
      || { printf '%s\n' "$out" | tail -5 >&2; fail "check-study-freshness.py --snapshot refused"; }
  fi
  out="$(bash scripts/ci/tests/study_remeasure.sh 2>&1)" || { printf '%s\n' "$out" | tail -10 >&2; fail "study_remeasure.sh exited non-zero"; }
  echo "ok: U2REC.4 pin, study snapshot, page and shortcut register follow the reset snapshot"
  exit 0
fi

if [ "$ID" = "U2REC.5" ]; then
  python3 -I - <<'PY' || fail "the seed does not mirror the reopened projects"
import collections, json, pathlib, sys
seed = json.loads(pathlib.Path("seed/programme.json").read_text(encoding="utf-8"))
projects = seed.get("projects") or []
if len(projects) != 75:
    sys.exit(f"seed carries {len(projects)} projects, expected 75")
by_key = {row.get("key"): row.get("status") for row in projects}
reopened = ["A1", "GEMBA-WALK", "M1", "S00", "S01", "T19F", "T2", "T4", "T6", "T8"]
wrong = {key: by_key.get(key) for key in reopened if by_key.get(key) != "active"}
if wrong:
    sys.exit(f"reopened seed rows not active: {wrong}")
counts = collections.Counter(row.get("status") for row in projects)
if counts != collections.Counter({"closed": 39, "active": 31, "draft": 2, "paused": 2, "archived": 1}):
    sys.exit(f"seed status counts moved unexpectedly: {dict(counts)}")
for key in ("S06", "S18", "T18", "PLATFORM"):
    if by_key.get(key) != "closed":
        sys.exit(f"unchanged seed row {key} reads {by_key.get(key)!r}, expected closed")
base = json.loads(pathlib.Path("docs/evidence/conformance-baseline.json").read_text(encoding="utf-8"))
if (base.get("snapshot") or {}).get("git_sha") != "4b68fda4a15a798e24dd338f5e65003be9a9d7b0":
    sys.exit("the conformance baseline was not re-accepted for the post-reset snapshot")
print("ok: ten reopened seed rows read active, the rest unchanged, baseline re-accepted for the reset snapshot")
PY
  echo "ok: U2REC.5 seed mirrors the ten reopened projects and the conformance baseline is re-accepted for the reset snapshot"
  exit 0
fi
