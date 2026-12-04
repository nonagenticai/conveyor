#!/usr/bin/env bash
# Fixture matrix for the delivery-link reconciliation (conveyor#1477). Four claims, offline:
#   DL.1 a closed unit with no Closes-linked PR is classified WITH its evidence;
#   DL.2 an unclassifiable unit is unknown AND names the searches performed;
#   DL.3 a red run at the merge commit is recorded red, naming the failed job;
#   DL.4 a missing run is unverifiable — the retention reason — and never green.
# No network, no clock: the live half is the reconciler run that writes the committed record.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

P="python3 -I scripts/ci/reconcile_delivery_links.py"
SHA=3f1e2d3c4b5a69788796a5b4c3d2e1f001122334
AT=2026-12-04T00:00:00Z
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# The reconciler's own assertions (classification, join, record shape).
if out=$($P --self-test 2>&1); then
  ok "self-test: $out"
else
  bad "self-test failed: $out"
fi

new_fixtures() {
  local dir="$1"
  mkdir -p "$dir"
  printf '%s\n' '{"adopted": {}, "comment": "no adopted deliveries in this fixture"}' >"$dir/adopted.json"
}

# DL.1/DL.2 — two closed units with no closing reference: one is superseded by a named issue,
# the other has no signal at all. The fixture lists them out of order to prove the sort.
# @verify=DL.1
D1="$tmp/dl1"
new_fixtures "$D1"
cat >"$D1/issues.json" <<'EOF'
[
  {
    "number": 902,
    "title": "record: T9 — one project work package",
    "stateReason": "COMPLETED",
    "closedAt": "2026-12-03T17:14:04Z",
    "body": "",
    "closedByPullRequestsReferences": [],
    "comments": []
  },
  {
    "number": 900,
    "title": "unit: a thing that was absorbed",
    "stateReason": "COMPLETED",
    "closedAt": "2026-12-03T17:13:00Z",
    "body": "",
    "closedByPullRequestsReferences": [],
    "comments": [
      {"body": "Superseded by #901: the live register absorbed the survivors.", "createdAt": "2026-12-03T17:13:00Z"}
    ]
  }
]
EOF
cat >"$D1/pulls.json" <<'EOF'
[
  {
    "number": 700,
    "title": "the green merge",
    "mergedAt": "2026-12-01T00:00:00Z",
    "mergeCommit": {"oid": "1111111111111111111111111111111111111111"},
    "body": "Closes #900",
    "headRefName": "issue/700"
  }
]
EOF
cat >"$D1/runs.json" <<'EOF'
[
  {
    "id": 5001,
    "head_sha": "1111111111111111111111111111111111111111",
    "conclusion": "success",
    "name": "ci",
    "created_at": "2026-12-01T00:10:00Z",
    "html_url": "https://example.invalid/5001"
  }
]
EOF
cat >"$D1/jobs.json" <<'EOF'
{"5001": {"total_count": 2, "jobs": [
  {"name": "classify", "conclusion": "success"},
  {"name": "checks-shard (1)", "conclusion": "success"}
]}}
EOF
D1OUT="$tmp/dl1.json"
if $P --fixtures "$D1" --sha "$SHA" --audited-at "$AT" --out "$D1OUT" >/dev/null 2>&1; then
  if python3 - "$D1OUT" <<'PY'
import json, sys
record = json.load(open(sys.argv[1], encoding="utf-8"))
assert record["schema"] == "conveyor-delivery-links/v1", record["schema"]
assert record["audited_sha"] == "3f1e2d3c4b5a69788796a5b4c3d2e1f001122334", record["audited_sha"]
assert record["audited_at"] == "2026-12-04T00:00:00Z", record["audited_at"]
units = record["unlinked_units"]
assert [unit["issue"] for unit in units] == [900, 902], units
by_issue = {unit["issue"]: unit for unit in units}
assert by_issue[900]["class"] == "supersede", by_issue[900]
assert by_issue[900]["evidence"], by_issue[900]
assert any("#901" in line for line in by_issue[900]["evidence"]), by_issue[900]["evidence"]
assert by_issue[900]["searches"], by_issue[900]
assert by_issue[902]["class"] == "record", by_issue[902]
assert by_issue[902]["evidence"], by_issue[902]
assert record["summary"]["units_closed"] == 2, record["summary"]
assert record["summary"]["units_unlinked"] == 2, record["summary"]
assert record["summary"]["prs_green"] == 1, record["summary"]
assert record["post_merge_runs"][0]["verdict"] == "green", record["post_merge_runs"][0]
PY
  then
    ok "DL.1 a unit is classified with the issue that justifies it"
  else
    bad "DL.1 the classification or its evidence is missing"
  fi
else
  bad "DL.1 the reconciler did not write a record"
fi

# DL.2 — the unclassifiable unit is unknown, with the searches named, and no invented evidence.
# @verify=DL.2
D2="$tmp/dl2"
new_fixtures "$D2"
cat >"$D2/issues.json" <<'EOF'
[
  {
    "number": 901,
    "title": "unit with no absorbing signal",
    "stateReason": "COMPLETED",
    "closedAt": "2026-12-03T17:15:00Z",
    "body": "A brief with no closure note.",
    "closedByPullRequestsReferences": [],
    "comments": []
  }
]
EOF
printf '%s\n' '[]' >"$D2/pulls.json"
printf '%s\n' '[]' >"$D2/runs.json"
printf '%s\n' '{}' >"$D2/jobs.json"
D2OUT="$tmp/dl2.json"
if $P --fixtures "$D2" --sha "$SHA" --audited-at "$AT" --out "$D2OUT" >/dev/null 2>&1; then
  if python3 - "$D2OUT" <<'PY'
import json, sys
record = json.load(open(sys.argv[1], encoding="utf-8"))
unit = record["unlinked_units"][0]
assert unit["issue"] == 901, unit
assert unit["class"] == "unknown", unit
assert unit["evidence"] == [], unit["evidence"]
searches = unit["searches"]
assert searches, unit
assert any("adopted.json" in line for line in searches), searches
assert any("duplicate" in line for line in searches), searches
assert any("closedByPullRequestsReferences" in line for line in searches), searches
assert sum(record["summary"][key] for key in ("prs_green", "prs_red", "prs_unverifiable")) == 0
PY
  then
    ok "DL.2 an unclassifiable unit is unknown and names its searches"
  else
    bad "DL.2 the unknown class or its searches are missing"
  fi
else
  bad "DL.2 the reconciler did not write a record"
fi

# DL.3 — the merge commit is joined EXACTLY to a push run whose shard failed; the record is red,
# names the run and the failed job, and a later merge makes the class `superseded`.
# @verify=DL.3
D3="$tmp/dl3"
new_fixtures "$D3"
printf '%s\n' '[]' >"$D3/issues.json"
cat >"$D3/pulls.json" <<'EOF'
[
  {
    "number": 702,
    "title": "the later green merge",
    "mergedAt": "2026-12-03T00:00:00Z",
    "mergeCommit": {"oid": "3333333333333333333333333333333333333333"},
    "body": "",
    "headRefName": "issue/702"
  },
  {
    "number": 701,
    "title": "the red merge",
    "mergedAt": "2026-12-02T00:00:00Z",
    "mergeCommit": {"oid": "2222222222222222222222222222222222222222"},
    "body": "",
    "headRefName": "issue/701"
  }
]
EOF
cat >"$D3/runs.json" <<'EOF'
[
  {
    "id": 5002,
    "head_sha": "2222222222222222222222222222222222222222",
    "conclusion": "failure",
    "name": "ci",
    "created_at": "2026-12-02T00:10:00Z",
    "html_url": "https://example.invalid/5002"
  },
  {
    "id": 5003,
    "head_sha": "3333333333333333333333333333333333333333",
    "conclusion": "success",
    "name": "ci",
    "created_at": "2026-12-03T00:10:00Z",
    "html_url": "https://example.invalid/5003"
  }
]
EOF
cat >"$D3/jobs.json" <<'EOF'
{"5002": {"total_count": 3, "jobs": [
  {"name": "classify", "conclusion": "success"},
  {"name": "checks-shard (2)", "conclusion": "failure"},
  {"name": "image", "conclusion": "skipped"}
]}}
EOF
D3OUT="$tmp/dl3.json"
if $P --fixtures "$D3" --sha "$SHA" --audited-at "$AT" --out "$D3OUT" >/dev/null 2>&1; then
  if python3 - "$D3OUT" <<'PY'
import json, sys
record = json.load(open(sys.argv[1], encoding="utf-8"))
entries = {entry["pr"]: entry for entry in record["post_merge_runs"]}
red = entries[701]
assert red["verdict"] == "red", red
assert red["run"] == 5002, red
assert red["merge_commit"] == "2222222222222222222222222222222222222222", red
assert red["class"] == "superseded", red
assert red["reason"].startswith("superseded"), red["reason"]
assert red["failed_jobs"] == [{"name": "checks-shard (2)", "conclusion": "failure"}], red["failed_jobs"]
assert entries[702]["verdict"] == "green", entries[702]
assert record["summary"]["prs_red"] == 1, record["summary"]
assert record["summary"]["prs_green"] == 1, record["summary"]
PY
  then
    ok "DL.3 a red shard at the merge commit is red and names the job and the run"
  else
    bad "DL.3 the red verdict, the run or the failed job is not recorded"
  fi
else
  bad "DL.3 the reconciler did not write a record"
fi

# DL.4 — no run has the merge commit: the verdict is missing, the class unverifiable with the
# retention reason, and it can never be green.
# @verify=DL.4
D4="$tmp/dl4"
new_fixtures "$D4"
printf '%s\n' '[]' >"$D4/issues.json"
cat >"$D4/pulls.json" <<'EOF'
[
  {
    "number": 703,
    "title": "the merge with no surviving run",
    "mergedAt": "2026-12-02T00:00:00Z",
    "mergeCommit": {"oid": "4444444444444444444444444444444444444444"},
    "body": "",
    "headRefName": "issue/703"
  }
]
EOF
cat >"$D4/runs.json" <<'EOF'
[
  {
    "id": 5004,
    "head_sha": "5555555555555555555555555555555555555555",
    "conclusion": "success",
    "name": "ci",
    "created_at": "2026-12-02T00:10:00Z",
    "html_url": "https://example.invalid/5004"
  }
]
EOF
printf '%s\n' '{}' >"$D4/jobs.json"
D4OUT="$tmp/dl4.json"
if $P --fixtures "$D4" --sha "$SHA" --audited-at "$AT" --out "$D4OUT" >/dev/null 2>&1; then
  if python3 - "$D4OUT" <<'PY'
import json, sys
record = json.load(open(sys.argv[1], encoding="utf-8"))
entry = record["post_merge_runs"][0]
assert entry["pr"] == 703, entry
assert entry["verdict"] == "missing", entry
assert entry["verdict"] != "green", entry
assert entry["class"] == "unverifiable", entry
assert entry["run"] is None, entry
assert entry["failed_jobs"] == [], entry
assert entry["reason"] == "no run at the merge commit; GitHub retains workflow runs 90 days", entry
assert record["summary"]["prs_unverifiable"] == 1, record["summary"]
assert record["summary"]["prs_green"] == 0, record["summary"]
PY
  then
    ok "DL.4 a missing run is unverifiable with the retention reason, never green"
  else
    bad "DL.4 a missing run was not recorded unverifiable"
  fi
else
  bad "DL.4 the reconciler did not write a record"
fi

# Byte-stability: the same pinned inputs produce the same bytes and the file ends in a newline.
D1AGAIN="$tmp/dl1-again.json"
$P --fixtures "$D1" --sha "$SHA" --audited-at "$AT" --out "$D1AGAIN" >/dev/null 2>&1
if python3 - "$D1OUT" "$D1AGAIN" <<'PY'
import sys
first = open(sys.argv[1], "rb").read()
second = open(sys.argv[2], "rb").read()
assert first == second, "the record is not byte-stable"
assert first.endswith(b"\n"), "the record does not end in a newline"
PY
then
  ok "the record is byte-stable under pinned provenance and ends in a newline"
else
  bad "two identical runs produced different records"
fi

if [ "$fail" -ne 0 ]; then
  echo "reconcile_delivery_links: FAILED"
  exit 1
fi
echo "reconcile_delivery_links: all fixtures passed"
