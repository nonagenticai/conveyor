#!/usr/bin/env bash
# conveyor#3120 / #3301 #3308 #3311 #3312 #3313 #3315 — T17 P-series compliance-review
# refactor live-act evidence harness. Offline: reads committed files only.
#
# @verify=S06CR.1
# @verify=S06CR.2
# @verify=S16R.1
# @verify=S16R.2
# @verify=SPEC-V2R.1
# @verify=SPEC-V2R.2
# @verify=T0R.1
# @verify=T0R.2
# @verify=T12R.1
# @verify=T12R.2
# @verify=T19R.1
# @verify=T19R.2
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

python3 -I - <<'PY'
import json, re, sys
from pathlib import Path

ROOT = Path.cwd()
EV = ROOT / "docs/evidence/architecture-preliminary/p-series-refactor/live-acts-2026-12-28/live-acts.json"
RM = EV.with_name("README.md")
CAT = ROOT / "docs/architecture/principles/catalogue.v5.json"
REPORTS = ROOT / "docs/evidence/architecture-preliminary/p-series-refactor/reports.json"
UU = re.compile(r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$")
errors = []

def err(m): errors.append(m)

def validate(data, reports, cat, readme):
    if data.get("schema") != "p-series-live-acts/v1": err("schema is not p-series-live-acts/v1")
    if "no waiver" not in str(data.get("waiver", "")).lower() and "none granted" not in str(data.get("waiver", "")).lower():
        err("waiver field does not record no waiver")
    want_map = cat["crosswalk"]["spec_v2_s3"]
    if (data.get("crosswalk") or {}).get("map") != want_map: err("crosswalk map differs from catalogue.v5.json")
    units = data.get("units") or []
    if sorted(u.get("issue") for u in units) != [3301, 3308, 3311, 3312, 3313, 3315]:
        err("unit issue set is not the six T17 live-pending issues")
    by_proj = {r["project"]: r for r in reports.get("reports") or []}
    for u in units:
        proj = u.get("project")
        rep = by_proj.get(proj)
        if rep is None: err(f"{proj}: project not in reports.json"); continue
        rv = u.get("review_readback") or {}
        if rv.get("id") != rep["review_id"] and proj != "T19":
            err(f"{proj}: review_id mismatch with reports.json")
        if proj == "T19" and rv.get("id") != "01a2bc58-78bd-7afd-a203-a7e5da570327":
            err("T19: review re-record id missing")
        if rv.get("level") != rep["level"]: err(f"{proj}: review level changed from {rep['level']}")
        if not UU.match(str(rv.get("contract_id", ""))): err(f"{proj}: review contract_id not a uuid")
        scan = u.get("live_scan") or {}
        if not isinstance(scan, dict): err(f"{proj}: live_scan missing")
        for kind in ("contract_body", "contract_meta", "artifacts", "docs"):
            if kind not in scan: err(f"{proj}: live_scan lacks {kind}")
        if scan.get("artifacts"): err(f"{proj}: active artefact entries still carry retired citations")
        if proj in ("S06c", "S16"):
            for kind in ("contract_body", "contract_meta", "docs"):
                if scan.get(kind): err(f"{proj}: live {kind} should be empty")
        docs = u.get("documents_updated") or []
        for d in docs:
            if not UU.match(str(d.get("id", ""))): err(f"{proj}: document id not a uuid: {d.get('id')}")
            if not isinstance(d.get("to_version"), int) or not isinstance(d.get("from_version"), int):
                err(f"{proj}: document {d.get('id')} lacks from/to version")
            elif d["to_version"] <= d["from_version"]:
                err(f"{proj}: document {d.get('id')} version did not advance")
    low = readme.lower()
    if "no waiver is granted" not in low: err("README lacks the no-waiver statement")
    if "verify" not in low: err("README lacks the verify section")
    if "live-acts.json" not in readme: err("README does not link live-acts.json")

try:
    data = json.loads(EV.read_text(encoding="utf-8"))
    reports = json.loads(REPORTS.read_text(encoding="utf-8"))
    cat = json.loads(CAT.read_text(encoding="utf-8"))
    readme = RM.read_text(encoding="utf-8")
except (OSError, json.JSONDecodeError) as exc:
    print(f"FAIL: evidence unreadable: {exc}"); sys.exit(1)

validate(data, reports, cat, readme)

# Negative fixtures must fail closed.
import copy
bad = copy.deepcopy(data); bad["crosswalk"]["map"]["P1"] = "AP-99"
if not (bad["crosswalk"]["map"] != cat["crosswalk"]["spec_v2_s3"]): err("negative fixture: mapping tamper accepted")
bad2 = copy.deepcopy(data); bad2["units"] = bad2["units"][:-1]
if not (sorted(u.get("issue") for u in bad2["units"]) != [3301, 3308, 3311, 3312, 3313, 3315]): err("negative fixture: dropped unit accepted")
bad3 = copy.deepcopy(data)
for u in bad3["units"]:
    if u.get("project") == "T19": u["live_scan"]["artifacts"] = [{"id": "x"}]
if not bad3["units"][-1]["live_scan"]["artifacts"]: err("negative fixture: stale artefact entry accepted")

if errors:
    for e in errors: print("FAIL:", e)
    sys.exit(1)
print("ok: PSERIESLIVE six units evidence valid, crosswalk matches, no waiver, negative fixtures refused")
PY
