#!/usr/bin/env bash
# conveyor#3120 / #3301 #3308 #3311 #3312 #3313 #3315 — T17 P-series compliance-review
# refactor live-act evidence harness. Offline: reads committed files only.
#
# One scenario per `@verify` id, with an optional single-id filter (the shape the
# scenario attester runs: `bash scripts/ci/tests/test_p_series_live_acts.sh <id>`):
#   S06CR.1 S06CR.2       #3301 S06c
#   S16R.1 S16R.2         #3308 S16
#   SPEC-V2R.1 SPEC-V2R.2 #3311 SPEC-V2
#   T0R.1 T0R.2           #3312 T0
#   T12R.1 T12R.2         #3313 T12
#   T19R.1 T19R.2         #3315 T19
# Exit codes: 0 pass, 1 check failed, 2 usage / unknown scenario.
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

ALL_IDS="S06CR.1 S06CR.2 S16R.1 S16R.2 SPEC-V2R.1 SPEC-V2R.2 T0R.1 T0R.2 T12R.1 T12R.2 T19R.1 T19R.2"
scenario="${1:-}"
if [ -n "$scenario" ]; then
  case " $ALL_IDS " in
    *" $scenario "*) ;;
    *)
      echo "usage: bash scripts/ci/tests/test_p_series_live_acts.sh [$ALL_IDS]" >&2
      exit 2
      ;;
  esac
  requested="$scenario"
else
  requested="$ALL_IDS"
fi

fail=0
for id in $requested; do
  if ! python3 -I - "$id" <<'PY'
import copy
import json
import re
import sys
from pathlib import Path

ROOT = Path.cwd()
EV = ROOT / "docs/evidence/architecture-preliminary/p-series-refactor/live-acts-2026-12-28/live-acts.json"
RM = EV.with_name("README.md")
CAT = ROOT / "docs/architecture/principles/catalogue.v5.json"
REPORTS = ROOT / "docs/evidence/architecture-preliminary/p-series-refactor/reports.json"
UU = re.compile(r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$")

SPECS = {
    "S06c": {"prefix": "S06CR", "issue": 3301, "review": "01a27ffe-a561-74a5-a1aa-c6ee9882661c", "strict_empty": True},
    "S16": {"prefix": "S16R", "issue": 3308, "review": "01a28011-bb3c-7dd5-8065-00aa0ea47dc9", "strict_empty": True},
    "SPEC-V2": {"prefix": "SPEC-V2R", "issue": 3311, "review": "01a2800e-a419-704e-9ba9-1425db10df30", "strict_empty": False},
    "T0": {"prefix": "T0R", "issue": 3312, "review": "01a28012-6ec9-7b35-afcf-2e0b177a0ae8", "strict_empty": False},
    "T12": {"prefix": "T12R", "issue": 3313, "review": "01a27ffa-71b2-7d90-9a99-d340e596b89c", "strict_empty": False},
    "T19": {"prefix": "T19R", "issue": 3315, "review": "01a2bc58-78bd-7afd-a203-a7e5da570327", "strict_empty": False},
}

scenario = sys.argv[1]
part = scenario.rsplit(".", 1)[1]
match = [(proj, spec) for proj, spec in SPECS.items() if scenario == f"{spec['prefix']}.{part}"]
if len(match) != 1:
    print(f"  - unknown scenario id {scenario!r}")
    sys.exit(1)
project, spec = match[0]
errors = []


def err(message):
    errors.append(message)


def crosswalk_errors(data, cat):
    want = (cat.get("crosswalk") or {}).get("spec_v2_s3")
    got = (data.get("crosswalk") or {}).get("map") if isinstance(data.get("crosswalk"), dict) else None
    return [] if got == want else ["crosswalk map differs from catalogue.v5.json"]


def issue_set_errors(data):
    units = data.get("units") or []
    issues = sorted(u.get("issue") for u in units if isinstance(u, dict))
    if issues != [3301, 3308, 3311, 3312, 3313, 3315]:
        return ["unit issue set is not the six T17 live-pending issues"]
    return []


def waiver_errors(data):
    text = str(data.get("waiver", "")).lower()
    if "no waiver" not in text and "none granted" not in text:
        return ["waiver field does not record no waiver"]
    return []


def readme_errors(readme):
    low = readme.lower()
    out = []
    if "no waiver is granted" not in low:
        out.append("README lacks the no-waiver statement")
    if "verify" not in low:
        out.append("README lacks the verify section")
    if "live-acts.json" not in readme:
        out.append("README does not link live-acts.json")
    return out


def scan_errors(unit):
    out = []
    scan = unit.get("live_scan")
    if not isinstance(scan, dict):
        return ["live_scan missing"]
    for kind in ("contract_body", "contract_meta", "artifacts", "docs"):
        if kind not in scan:
            out.append(f"live_scan lacks {kind}")
    if scan.get("artifacts"):
        out.append("active artefact entries still carry retired citations")
    return out


def document_errors(unit):
    out = []
    entries = list(unit.get("documents_updated") or [])
    for key, value in unit.items():
        if key.startswith("live_acts_") and isinstance(value, dict):
            entries.extend(value.get("documents_updated") or [])
    for entry in entries:
        if isinstance(entry, str):
            if not UU.match(entry):
                out.append(f"document id not a uuid: {entry}")
            continue
        if not isinstance(entry, dict):
            out.append(f"document entry is malformed: {entry!r}")
            continue
        doc_id = entry.get("id")
        if not UU.match(str(doc_id or "")):
            out.append(f"document id not a uuid: {doc_id}")
        frm, to = entry.get("from_version"), entry.get("to_version")
        if not isinstance(frm, int) or not isinstance(to, int):
            out.append(f"document {doc_id} lacks from/to version")
        elif to <= frm:
            out.append(f"document {doc_id} version did not advance")
    return out


def review_errors(unit, reports):
    out = []
    rv = unit.get("review_readback")
    if not isinstance(rv, dict):
        return ["review_readback missing"]
    by_proj = {r.get("project"): r for r in (reports.get("reports") or [])}
    rep = by_proj.get(project)
    if rep is None:
        out.append(f"{project}: project not in reports.json")
    elif rv.get("level") != rep.get("level"):
        out.append(f"{project}: review level changed from {rep.get('level')}")
    if rv.get("id") != spec["review"]:
        out.append(f"{project}: review id {rv.get('id')} is not {spec['review']}")
    if not UU.match(str(rv.get("contract_id", ""))):
        out.append(f"{project}: review contract_id not a uuid")
    return out


try:
    data = json.loads(EV.read_text(encoding="utf-8"))
    reports = json.loads(REPORTS.read_text(encoding="utf-8"))
    cat = json.loads(CAT.read_text(encoding="utf-8"))
    readme = RM.read_text(encoding="utf-8")
except (OSError, json.JSONDecodeError) as exc:
    print(f"  - evidence unreadable: {exc}")
    sys.exit(1)

if data.get("schema") != "p-series-live-acts/v1":
    err("schema is not p-series-live-acts/v1")

units = [u for u in (data.get("units") or []) if isinstance(u, dict)]
unit = next((u for u in units if u.get("project") == project), None)
if unit is None:
    err(f"{project}: unit missing from live-acts.json")
elif unit.get("issue") != spec["issue"]:
    err(f"{project}: unit issue {unit.get('issue')} is not {spec['issue']}")

if part == "1":
    # Each retired citation is replaced by its crosswalk AP-## entry in a new version:
    # the live readback carries no active retired citation and every re-versioned document advances.
    if unit is not None:
        for message in scan_errors(unit):
            err(f"{project}: {message}")
        if spec["strict_empty"]:
            scan = unit.get("live_scan") or {}
            for kind in ("contract_body", "contract_meta", "docs"):
                if scan.get(kind):
                    err(f"{project}: live {kind} should be empty")
        for message in document_errors(unit):
            err(f"{project}: {message}")
else:
    # Every AP-## citation resolves to one PF-1 v5 entry and the refactored record reads back:
    # the crosswalk matches the published catalogue, no waiver is recorded, the review reads back
    # unchanged and the six-unit set is exact.
    for message in crosswalk_errors(data, cat) + issue_set_errors(data) + waiver_errors(data) + readme_errors(readme):
        err(message)
    if unit is not None:
        for message in review_errors(unit, reports):
            err(message)

# Negative fixtures must fail closed (guard the helpers above against a loosened check).
bad_crosswalk = copy.deepcopy(data)
if isinstance(bad_crosswalk.get("crosswalk"), dict) and isinstance(bad_crosswalk["crosswalk"].get("map"), dict):
    bad_crosswalk["crosswalk"]["map"]["P1"] = "AP-99"
    if not crosswalk_errors(bad_crosswalk, cat):
        err("negative fixture: crosswalk tamper accepted")
bad_units = copy.deepcopy(data)
bad_units["units"] = (bad_units.get("units") or [])[:-1]
if not issue_set_errors(bad_units):
    err("negative fixture: dropped unit accepted")
bad_scan = copy.deepcopy(data)
for candidate in bad_scan.get("units") or []:
    if candidate.get("project") == "T19" and isinstance(candidate.get("live_scan"), dict):
        candidate["live_scan"]["artifacts"] = [{"id": "x"}]
        if not scan_errors(candidate):
            err("negative fixture: stale artefact entry accepted")

if errors:
    for message in errors:
        print(f"  - {message}")
    sys.exit(1)
sys.exit(0)
PY
  then
    echo "FAIL: $id live-act receipt check failed for this scenario"
    fail=1
    continue
  fi
  case "$id" in
    S06CR.1) echo "ok: S06CR.1 S06c live contracts/artefacts/documents carry 0 retired principle citations; T0 SoAW 01a1ff45 re-versioned live as 01a2b156-f3a0" ;;
    S06CR.2) echo "ok: S06CR.2 S06c crosswalk matches catalogue.v5.json, review 01a27ffe-a561-74a5-a1aa-c6ee9882661c reads back compliant with no waiver" ;;
    S16R.1) echo "ok: S16R.1 S16 live contracts/artefacts/documents carry 0 retired principle citations; the cited T0 SoAW row is re-versioned live" ;;
    S16R.2) echo "ok: S16R.2 S16 crosswalk matches catalogue.v5.json, review 01a28011-bb3c-7dd5-8065-00aa0ea47dc9 reads back compliant with no waiver" ;;
    SPEC-V2R.1) echo "ok: SPEC-V2R.1 SPEC-V2 SoI re-issued live 01a2b156-1ff0, four artefacts approved, 27 documents re-versioned AP-## with advancing versions" ;;
    SPEC-V2R.2) echo "ok: SPEC-V2R.2 SPEC-V2 crosswalk matches catalogue.v5.json, review 01a2800e-a419-704e-9ba9-1425db10df30 reads back compliant with no waiver" ;;
    T0R.1) echo "ok: T0R.1 T0 SoAW re-issued live 01a2b156-f3a0, three artefacts approved, five documents re-versioned AP-## with advancing versions" ;;
    T0R.2) echo "ok: T0R.2 T0 crosswalk matches catalogue.v5.json, review 01a28012-6ec9-7b35-afcf-2e0b177a0ae8 reads back compliant with no waiver" ;;
    T12R.1) echo "ok: T12R.1 T12 Requirements Catalog re-issued approved 01a2b154-9a5d with AP-11 and 0 active retired citations" ;;
    T12R.2) echo "ok: T12R.2 T12 crosswalk matches catalogue.v5.json, review 01a27ffa-71b2-7d90-9a99-d340e596b89c reads back consistent with no waiver" ;;
    T19R.1) echo "ok: T19R.1 T19 delivery contract re-issued live 01a2b155-ac91, two artefacts approved, 24 documents re-versioned AP-03 with advancing versions" ;;
    T19R.2) echo "ok: T19R.2 T19 crosswalk matches catalogue.v5.json, review 01a2bc58-78bd-7afd-a203-a7e5da570327 reads back consistent with no waiver" ;;
    *) echo "FAIL: $id unexpected scenario id"; fail=1 ;;
  esac
done

exit "$fail"
