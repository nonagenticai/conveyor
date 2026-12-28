#!/usr/bin/env bash
# claims_open_owner.sh — the executed per-scenario proof for the claims open-owner unit (#3043).
#
# Usage:
#   bash scripts/ci/tests/claims_open_owner.sh          # all four scenarios
#   bash scripts/ci/tests/claims_open_owner.sh CLM.1    # one scenario
#
# Offline only: no gh, no network, no cargo. Every scenario reads the committed ledger and
# registry or builds its own temporary fixture and cleans it up. Each id prints
# `ok: <ID> ...` on pass and `FAIL: <ID> ...` on fail; the exit is 0 only when every requested
# scenario passed.
#
# @verify=CLM.1
# @verify=CLM.2
# @verify=CLM.3
# @verify=CLM.4
set -uo pipefail

ROOT="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd))"
cd "$ROOT" || exit 1

clm1() {
  python3 -I - "$ROOT" <<'PY'
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
rows = json.loads((root / "docs/evidence/claims.json").read_text())["rows"]
programme_path = root / "docs/design/data/programme.json"
embedded = {}
if programme_path.is_file():
    programme = json.loads(programme_path.read_text())
    embedded = programme.get("issue_registry") if isinstance(programme, dict) else {}
issues = {
    issue["number"]: issue
    for issue in (embedded.get("issues") or []) if isinstance(embedded, dict)
}
if not issues:
    print("issue registry absent from the snapshot; owner-issue state check skipped")
    sys.exit(0)
problems = []
non_proven = 0
for row in rows:
    if row.get("verdict") == "PROVEN":
        continue
    non_proven += 1
    owner = row.get("remediation_issue")
    digits = str(owner or "").strip().lstrip("#")
    if not digits.isdigit():
        problems.append(f"{row['id']} ({row.get('verdict')}): owner {owner!r} is not an issue")
        continue
    issue = issues.get(int(digits))
    if issue is None:
        problems.append(f"{row['id']} ({row.get('verdict')}): #{digits} is absent")
        continue
    if issue.get("state") != "OPEN":
        problems.append(
            f"{row['id']} ({row.get('verdict')}): #{digits} is {issue.get('state')}, not OPEN"
        )
        continue
    labels = {label.get("name") for label in issue.get("labels", []) if isinstance(label, dict)}
    if "unit" not in labels:
        problems.append(f"{row['id']} ({row.get('verdict')}): #{digits} carries no unit label")
if problems:
    print("non-PROVEN rows without an OPEN unit owner: " + "; ".join(problems[:10]))
    sys.exit(1)
print(f"{non_proven} non-PROVEN rows name an OPEN unit")
PY
  [ $? -eq 0 ] || return 1
  local log
  log="$(mktemp "${TMPDIR:-/tmp}/claims-open-owner-clm1.XXXXXX")"
  python3 -I scripts/verify-claims.py --check >"$log" 2>&1
  local rc=$?
  if [ "$rc" -ne 0 ]; then
    echo "verify-claims.py --check exited $rc: $(tail -3 "$log")"
    rm -f "$log"
    return 1
  fi
  rm -f "$log"
  echo "verify-claims.py --check exits 0"
}

clm2() {
  python3 -I - "$ROOT" <<'PY'
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
rows = json.loads((root / "docs/evidence/claims.json").read_text())["rows"]
programme_path = root / "docs/design/data/programme.json"
embedded = {}
if programme_path.is_file():
    programme = json.loads(programme_path.read_text())
    embedded = programme.get("issue_registry") if isinstance(programme, dict) else {}
issues = {
    issue["number"]: issue
    for issue in (embedded.get("issues") or []) if isinstance(embedded, dict)
}
if not issues:
    print("issue registry absent from the snapshot; owner-issue state check skipped")
    sys.exit(0)
by_id = {row["id"]: row for row in rows}
previously_unowned = [
    "action:billing.rollup",
    "output:01a27fd3-ea47-702b-a669-4e90a0d4cece",
    "output:01a27fd3-ff39-747c-874b-47912450a826",
    "output:01a28035-292c-7495-88e3-1b82011fcc70",
    "output:01a28035-41d1-748e-83a5-3c533295e31b",
    "output:01a2805c-4921-7115-aadb-dc4df00bef40",
    "output:01a2805c-caac-71c1-aecd-fb392fe1c02e",
    "output:01a2805c-cb90-71a3-af89-fcafe30108d1",
    "output:01a2805c-cd38-74f1-8c9f-2dff6052bfd7",
    "output:01a2805d-360a-7101-b472-7e11289d2838",
    "output:01a2805d-37da-7364-b105-602144a782bb",
    "output:01a2805d-3ad1-73f7-b5fa-5e2045eee896",
    "output:01a2805d-a156-7537-a50b-f697406c75e0",
    "output:01a2805d-a3df-73bc-83a0-e92646ae4f3e",
    "output:01a2805d-a508-7423-8694-6e8ac027d2ca",
    "output:01a2805e-0682-7448-8be8-550106653aff",
    "output:01a2805e-0882-7686-80cb-6cfee3416f95",
    "output:01a2805e-0aab-75d7-868e-a91a892073a1",
    "output:01a2805e-6655-77ed-8e08-1a831e7bb4d6",
    "output:01a2805e-6952-716e-8476-4df93c2a3094",
    "output:01a2805e-6a7e-7493-95c3-010267a50dec",
    "output:01a2805e-ca3c-753d-b989-1b9b98aacecb",
    "output:01a2805e-cab1-712d-9970-042cc31e848a",
    "output:01a2805e-ce25-77d9-8320-41218ff5883b",
    "output:01a2805f-30fe-7075-bf5e-b7719a2f966f",
    "output:01a2805f-3580-7105-bb98-6cf7751f8ae1",
    "output:01a2805f-362f-7209-b174-a14d0fae153f",
    "output:01a2805f-9931-719e-ac7d-0f419cd11cd3",
    "output:01a2805f-9e91-776d-933d-fc58a9edc61d",
    "output:01a2805f-a146-77dc-bc5f-7a481525ce2f",
    "output:01a2805f-ffc2-7690-aea2-dbeefefb9970",
    "output:01a28060-007c-72f8-8862-455aeeb9d655",
    "output:01a28060-7448-71fe-b38f-a960c797eea9",
    "output:01a280f5-d951-77c6-aa99-975879d8164f",
    "output:01a280f6-2936-74f9-ab9c-86e625cb4c07",
    "output:01a280f6-71e7-75cc-9a28-98ebaa93b4f0",
    "output:01a280f6-b8ad-7472-87db-f36f3f5d96f9",
    "screen:governance",
    "screen:proofs",
    "screen:risk",
]
unowned = [
    row["id"]
    for row in rows
    if row.get("verdict") != "PROVEN"
    and row.get("remediation_issue") in (None, "")
]
problems = []
if unowned:
    problems.append(f"{len(unowned)} non-PROVEN rows carry no owner: {unowned[:5]}")
if len(previously_unowned) != 40:
    problems.append(f"fixture carries {len(previously_unowned)} ids, expected 40")
for row_id in previously_unowned:
    row = by_id.get(row_id)
    if row is None:
        problems.append(f"{row_id}: row is absent from the ledger")
        continue
    if row.get("verdict") == "PROVEN":
        # The gap closed under a live probe (e.g. #3070's screen sweep): proven rows need no owner.
        continue
    owner = row.get("remediation_issue")
    digits = str(owner or "").strip().lstrip("#")
    if not digits.isdigit():
        problems.append(f"{row_id}: owner {owner!r} is not an issue")
        continue
    issue = issues.get(int(digits))
    if issue is None or issue.get("state") != "OPEN":
        problems.append(
            f"{row_id}: owner #{digits} resolves to "
            f"{'absent' if issue is None else issue.get('state')}"
        )
if problems:
    print("; ".join(problems[:10]))
    sys.exit(1)
print("0 non-PROVEN unowned rows; 40 previously-unowned rows are PROVEN or name an OPEN unit")
PY
}

clm3() {
  python3 -I - "$ROOT" <<'PY'
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
rows = json.loads((root / "docs/evidence/claims.json").read_text())["rows"]
former = [
    "01a27f49-15d6-731d-b22f-454e49f22774",
    "01a27f49-db3b-7574-a8a8-4c7085b77ff3",
    "01a27f4a-06c9-70b7-a3f0-101ca41d0e92",
]
test_authors = {"conveyor-e2e", "FR Test"}
problems = []
false_rows = [row["id"] for row in rows if row.get("verdict") == "FALSE"]
if false_rows:
    problems.append(f"{len(false_rows)} FALSE row(s): {false_rows[:5]}")
fr_test = []
for row in rows:
    if row.get("kind") != "output":
        continue
    author = ((row.get("evidence") or {}).get("detail") or {}).get("author")
    if author == "FR Test":
        fr_test.append(row["id"])
if fr_test:
    problems.append(f"{len(fr_test)} output row(s) authored by FR Test: {fr_test[:5]}")
successors: dict[str, list[dict]] = {}
for row in rows:
    source = (row.get("reauth") or {}).get("source_document_id")
    if source in former:
        successors.setdefault(source, []).append(row)
for source in former:
    found = successors.get(source, [])
    if not found:
        problems.append(f"{source}: no successor row carries reauth.source_document_id")
        continue
    for row in found:
        detail = (row.get("evidence") or {}).get("detail") or {}
        author = detail.get("author")
        # U3.3: a page observation under a resolved gate proves the page, not the claim.
        if row.get("verdict") != "UNPROVEN":
            problems.append(f"{source}: successor {row['id']} is {row.get('verdict')}, not UNPROVEN")
        if row.get("remediation_issue") != "#2997":
            problems.append(
                f"{source}: successor {row['id']} remediation_issue is {row.get('remediation_issue')!r}"
            )
        if "page existence proves the page" not in str(row.get("reason") or ""):
            problems.append(f"{source}: successor {row['id']} reason does not name page existence")
        if detail.get("gate_resolved") is not True:
            problems.append(
                f"{source}: successor {row['id']} gate_resolved is {detail.get('gate_resolved')!r}"
            )
        if not author or author in test_authors:
            problems.append(f"{source}: successor {row['id']} author is {author!r}")
uncategorised = next(
    (row for row in rows if row.get("id") == "output-category:uncategorised"), None
)
if uncategorised is None:
    problems.append("output-category:uncategorised row is absent")
elif uncategorised.get("verdict") != "UNPROVEN":
    problems.append(
        f"output-category:uncategorised is {uncategorised.get('verdict')}, not UNPROVEN"
    )
elif "not PROVEN" not in str(uncategorised.get("reason") or ""):
    problems.append("output-category:uncategorised reason does not name its unproven sample")
if problems:
    print("; ".join(problems[:10]))
    sys.exit(1)
print(
    "no FALSE rows, no FR Test author; 3 reauth successors UNPROVEN on page existence; "
    "uncategorised UNPROVEN within its sample"
)
PY
}

clm4() {
  python3 -I - "$ROOT" <<'PY'
import importlib.util, json, pathlib, shutil, subprocess, sys, tempfile
repo = pathlib.Path(sys.argv[1])
checker = repo / "scripts" / "ci" / "check-claims-feed.py"
spec = importlib.util.spec_from_file_location("build_coverage_3043", repo / "scripts" / "build-coverage.py")
builder = importlib.util.module_from_spec(spec)
spec.loader.exec_module(builder)

selftest = subprocess.run(
    [sys.executable, "-I", str(checker), "--self-test"],
    cwd=repo,
    capture_output=True,
    text=True,
)
if selftest.returncode != 0:
    print(
        f"check-claims-feed.py --self-test exited {selftest.returncode}: "
        f"{(selftest.stdout + selftest.stderr)[-300:]}"
    )
    sys.exit(1)
if "a CLOSED or absent recorded issue is refused" not in selftest.stdout:
    print("check-claims-feed.py --self-test missed the closed/absent refusal phrase")
    sys.exit(1)


def fixture(row_id: str, kind: str, owner: str | None, mapping: dict, issues: list[dict]) -> tuple[pathlib.Path, subprocess.CompletedProcess]:
    tmp = pathlib.Path(tempfile.mkdtemp(prefix="claims-open-owner-"))
    try:
        (tmp / "docs/evidence").mkdir(parents=True)
        (tmp / "docs/design/data").mkdir(parents=True)
        (tmp / "scripts/claims").mkdir(parents=True)
        rows = [
            {
                "id": row_id,
                "kind": kind,
                "subject": "fixture",
                "title": "fixture",
                "category": "fixture",
                "verdict": "UNPROVEN",
                "reason": "fixture gap",
                "remediation_issue": owner,
            }
        ]
        (tmp / "docs/evidence/claims.json").write_text(
            json.dumps({"schema": "claims/v1", "rows": rows})
        )
        (tmp / "docs/design/data/programme.json").write_text(
            json.dumps({"issue_registry": {"issues": issues}})
        )
        (tmp / "scripts/claims/remediation-map.json").write_text(
            json.dumps(
                {
                    "version": 1,
                    "by_kind": mapping,
                    "by_kind_verdict": {},
                }
            )
        )
        feed = builder.claims_feed(tmp)
        (tmp / "docs/design/data/coverage.json").write_text(
            json.dumps({"claims": feed})
        )
        result = subprocess.run(
            [sys.executable, "-I", str(checker), "--root", str(tmp)],
            cwd=repo,
            capture_output=True,
            text=True,
        )
        return tmp, result
    except Exception:
        shutil.rmtree(tmp, ignore_errors=True)
        raise


open_issue = {"number": 2414, "state": "OPEN", "labels": [{"name": "unit"}]}
closed_issue = {"number": 9998, "state": "CLOSED", "labels": [{"name": "unit"}]}
class_open = {"number": 9997, "state": "OPEN", "labels": [{"name": "unit"}]}
problems = []

# positive: UNPROVEN row owned by an OPEN unit -> exit 0.
tmp, result = fixture("output:ok", "output", "#2414", {"output": "#2414"}, [open_issue])
try:
    if result.returncode != 0:
        problems.append(
            f"positive fixture exited {result.returncode}: {(result.stdout + result.stderr)[-200:]}"
        )
finally:
    shutil.rmtree(tmp, ignore_errors=True)

# closed: row owned by CLOSED #9998 while its class default #9997 is OPEN -> refused.
tmp, result = fixture(
    "action:closed",
    "action",
    "#9998",
    {"action": "#9997"},
    [open_issue, closed_issue, class_open],
)
try:
    text = result.stdout + result.stderr
    if result.returncode == 0:
        problems.append("closed fixture exited 0; expected refusal")
    else:
        for token in ("action:closed", "#9998", "CLOSED"):
            if token not in text:
                problems.append(f"closed fixture refusal did not name {token}: {text[-200:]}")
finally:
    shutil.rmtree(tmp, ignore_errors=True)

# absent: #7777 is not in the snapshot issue_registry -> refused naming the row and the issue.
tmp, result = fixture("output:gone", "output", "#7777", {"output": "#2414"}, [open_issue])
try:
    text = result.stdout + result.stderr
    if result.returncode == 0:
        problems.append("absent fixture exited 0; expected refusal")
    else:
        for token in ("output:gone", "#7777"):
            if token not in text:
                problems.append(f"absent fixture refusal did not name {token}: {text[-200:]}")
finally:
    shutil.rmtree(tmp, ignore_errors=True)

if problems:
    print("; ".join(problems))
    sys.exit(1)
print("check-claims-feed self-test OK; positive fixture rc 0; closed and absent fixtures refused, named")
PY
}

run_id() {
  local id="$1" rc=0 log
  log="$(mktemp "${TMPDIR:-/tmp}/claims-open-owner.XXXXXX")"
  case "$id" in
    CLM.1) clm1 >"$log" 2>&1 || rc=$? ;;
    CLM.2) clm2 >"$log" 2>&1 || rc=$? ;;
    CLM.3) clm3 >"$log" 2>&1 || rc=$? ;;
    CLM.4) clm4 >"$log" 2>&1 || rc=$? ;;
  esac
  if [ "$rc" -eq 0 ]; then
    echo "ok: $id $(head -1 "$log")"
  else
    echo "FAIL: $id — $(tail -3 "$log" | tr '\n' ' ')"
  fi
  rm -f "$log"
  return "$rc"
}

if [ -n "${1:-}" ]; then
  case "$1" in
    CLM.1|CLM.2|CLM.3|CLM.4) run_id "$1"; exit $? ;;
    *) echo "FAIL: $1 — unknown scenario (expected CLM.1..CLM.4)"; exit 1 ;;
  esac
fi

overall=0
for id in CLM.1 CLM.2 CLM.3 CLM.4; do
  run_id "$id" || overall=1
done
exit "$overall"
