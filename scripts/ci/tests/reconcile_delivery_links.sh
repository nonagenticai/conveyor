#!/usr/bin/env bash
# Fixture matrix for the delivery-link reconciliation (conveyor#1477). Four claims, offline:
#   DL.1 a closed unit with no Closes-linked PR is classified WITH its evidence;
#   DL.2 an unclassifiable unit is unknown AND names the searches performed;
#   DL.3 a failed run at the merge commit is red, naming the job; a cancelled run is superseded;
#   DL.4 a window absence is queried exactly by head_sha over ALL events: a run (including a
#        merge_group run at the merge commit) is green, no run is unverifiable.
# No network, no clock: the exact lookup is a fixture (`runs_by_sha.json`); the live half is the
# reconciler run that writes the committed record.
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
    "event": "push",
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
# names the run and the failed job, and a later green run is the `fixed-later` evidence. A run
# concluded `cancelled` is a superseded main push, NOT red, and names the later run.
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
    "number": 704,
    "title": "the cancelled push merge",
    "mergedAt": "2026-12-02T12:00:00Z",
    "mergeCommit": {"oid": "6666666666666666666666666666666666666666"},
    "body": "",
    "headRefName": "issue/704"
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
    "event": "push",
    "created_at": "2026-12-02T00:10:00Z",
    "html_url": "https://example.invalid/5002"
  },
  {
    "id": 5006,
    "head_sha": "6666666666666666666666666666666666666666",
    "conclusion": "cancelled",
    "name": "ci",
    "event": "push",
    "created_at": "2026-12-02T12:10:00Z",
    "html_url": "https://example.invalid/5006"
  },
  {
    "id": 5003,
    "head_sha": "3333333333333333333333333333333333333333",
    "conclusion": "success",
    "name": "ci",
    "event": "push",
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
assert red["class"] == "fixed-later", red
assert "green ci run 5003 at 3333333333333333333333333333333333333333" in red["reason"], red["reason"]
assert "not proof that the failed job itself was fixed" in red["reason"], red["reason"]
assert red["run_event"] == "push", red
assert red["failed_jobs"] == [{"name": "checks-shard (2)", "conclusion": "failure"}], red["failed_jobs"]
cancelled = entries[704]
assert cancelled["verdict"] == "superseded", cancelled
assert cancelled["verdict"] != "red", cancelled
assert cancelled["class"] == "superseded", cancelled
assert cancelled["run"] == 5006, cancelled
assert cancelled["run_event"] == "push", cancelled
assert cancelled["failed_jobs"] == [], cancelled
assert cancelled["reason"].startswith("superseded"), cancelled["reason"]
assert "5003" in cancelled["reason"], cancelled["reason"]
assert "3333333333333333333333333333333333333333" in cancelled["reason"], cancelled["reason"]
assert entries[702]["verdict"] == "green", entries[702]
assert record["summary"]["prs_red"] == 1, record["summary"]
assert record["summary"]["prs_superseded"] == 1, record["summary"]
assert record["summary"]["prs_green"] == 1, record["summary"]
assert record["summary"]["prs_unverifiable"] == 0, record["summary"]
assert "0 exact lookups" in record["method"], record["method"]
PY
  then
    ok "DL.3 a failed job is red and named; a cancelled run is superseded and names the later run"
  else
    bad "DL.3 the red verdict, the failed job or the superseded cancellation is wrong"
  fi
else
  bad "DL.3 the reconciler did not write a record"
fi

# DL.4 — the merge commit is not in the runs-list window. The exact all-events head_sha query
# resolves a push run (703), a merge_group-only queue merge (704), a post-merge push FAILURE that
# outranks a green merge_group run at the same sha (706), a cancelled push superseded by the next
# merge's run (707), and observes no ci run for 705 (missing/unverifiable, never green). PR 708's
# push success is 707's superseding evidence. A successful non-`ci` run at PR 705's sha proves the
# fixture list applies the same `ci` filter as the live list sweep.
# @verify=DL.4
D4="$tmp/dl4"
new_fixtures "$D4"
printf '%s\n' '[]' >"$D4/issues.json"
cat >"$D4/pulls.json" <<'EOF'
[
  {
    "number": 703,
    "title": "the merge resolved by the exact lookup",
    "mergedAt": "2026-12-02T00:00:00Z",
    "mergeCommit": {"oid": "4444444444444444444444444444444444444444"},
    "body": "",
    "headRefName": "issue/703"
  },
  {
    "number": 705,
    "title": "the merge with no run at all",
    "mergedAt": "2026-12-02T01:00:00Z",
    "mergeCommit": {"oid": "7777777777777777777777777777777777777777"},
    "body": "",
    "headRefName": "issue/705"
  },
  {
    "number": 706,
    "title": "the merge whose post-merge push failed after a green merge_group run",
    "mergedAt": "2026-12-02T02:00:00Z",
    "mergeCommit": {"oid": "8888888888888888888888888888888888888888"},
    "body": "",
    "headRefName": "issue/706"
  },
  {
    "number": 704,
    "title": "the merge-queue merge carrying only its merge_group run",
    "mergedAt": "2026-12-02T02:30:00Z",
    "mergeCommit": {"oid": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"},
    "body": "",
    "headRefName": "issue/704"
  },
  {
    "number": 707,
    "title": "the merge whose push run was superseded while merge_group passed",
    "mergedAt": "2026-12-02T03:00:00Z",
    "mergeCommit": {"oid": "9999999999999999999999999999999999999999"},
    "body": "",
    "headRefName": "issue/707"
  },
  {
    "number": 708,
    "title": "the later merge whose push run superseded 707's",
    "mergedAt": "2026-12-02T04:00:00Z",
    "mergeCommit": {"oid": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},
    "body": "",
    "headRefName": "issue/708"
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
    "event": "push",
    "created_at": "2026-12-02T00:10:00Z",
    "html_url": "https://example.invalid/5004"
  },
  {
    "id": 5010,
    "head_sha": "7777777777777777777777777777777777777777",
    "conclusion": "success",
    "name": "design-pack",
    "event": "push",
    "created_at": "2026-12-02T01:10:00Z",
    "html_url": "https://example.invalid/5010"
  }
]
EOF
cat >"$D4/runs_by_sha.json" <<'EOF'
{
  "4444444444444444444444444444444444444444": {
    "workflow_runs": [
      {
        "id": 5007,
        "head_sha": "4444444444444444444444444444444444444444",
        "conclusion": "success",
        "name": "ci",
        "event": "push",
        "created_at": "2026-12-02T00:20:00Z",
        "html_url": "https://example.invalid/5007"
      }
    ]
  },
  "8888888888888888888888888888888888888888": {
    "workflow_runs": [
      {
        "id": 5008,
        "head_sha": "8888888888888888888888888888888888888888",
        "conclusion": "success",
        "name": "ci",
        "event": "merge_group",
        "created_at": "2026-12-02T02:20:00Z",
        "html_url": "https://example.invalid/5008"
      },
      {
        "id": 5009,
        "head_sha": "8888888888888888888888888888888888888888",
        "conclusion": "failure",
        "name": "ci",
        "event": "push",
        "created_at": "2026-12-02T02:30:00Z",
        "html_url": "https://example.invalid/5009"
      }
    ]
  },
  "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb": {
    "workflow_runs": [
      {
        "id": 5015,
        "head_sha": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        "conclusion": "success",
        "name": "ci",
        "event": "merge_group",
        "created_at": "2026-12-02T02:40:00Z",
        "html_url": "https://example.invalid/5015"
      }
    ]
  },
  "9999999999999999999999999999999999999999": {
    "workflow_runs": [
      {
        "id": 5011,
        "head_sha": "9999999999999999999999999999999999999999",
        "conclusion": "success",
        "name": "ci",
        "event": "merge_group",
        "created_at": "2026-12-02T03:10:00Z",
        "html_url": "https://example.invalid/5011"
      },
      {
        "id": 5012,
        "head_sha": "9999999999999999999999999999999999999999",
        "conclusion": "cancelled",
        "name": "ci",
        "event": "push",
        "created_at": "2026-12-02T03:20:00Z",
        "html_url": "https://example.invalid/5012"
      }
    ]
  },
  "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa": {
    "workflow_runs": [
      {
        "id": 5014,
        "head_sha": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "conclusion": "success",
        "name": "ci",
        "event": "push",
        "created_at": "2026-12-02T04:10:00Z",
        "html_url": "https://example.invalid/5014"
      }
    ]
  }
}
EOF
printf '%s\n' '{}' >"$D4/jobs.json"
D4OUT="$tmp/dl4.json"
if $P --fixtures "$D4" --sha "$SHA" --audited-at "$AT" --out "$D4OUT" >/dev/null 2>&1; then
  if python3 - "$D4OUT" <<'PY'
import json, sys
record = json.load(open(sys.argv[1], encoding="utf-8"))
entries = {entry["pr"]: entry for entry in record["post_merge_runs"]}
green = entries[703]
assert green["verdict"] == "green", green
assert green["class"] == "verified", green
assert green["run"] == 5007, green
assert green["run_event"] == "push", green
assert green["run"] is not None, green
missing = entries[705]
assert missing["verdict"] == "missing", missing
assert missing["verdict"] != "green", missing
assert missing["class"] == "unverifiable", missing
assert missing["run"] is None, missing
assert missing["run_event"] is None, missing
assert missing["failed_jobs"] == [], missing
assert missing["reason"] == (
    "no ci run exists for merge commit 7777777777777777777777777777777777777777 "
    "(queried by head_sha, all events); GitHub retains workflow runs 90 days"
), missing["reason"]
# A post-merge push failure is a red merge even though a merge_group run at the same sha passed
# before the merge: the post-merge run decides whenever one exists.
post_merge = entries[706]
assert post_merge["verdict"] == "red", post_merge
assert post_merge["run"] == 5009, post_merge
assert post_merge["run_event"] == "push", post_merge
# A queue merge that carries only its merge_group run is green on that run.
merge_group = entries[704]
assert merge_group["verdict"] == "green", merge_group
assert merge_group["class"] == "verified", merge_group
assert merge_group["run"] == 5015, merge_group
assert merge_group["run_event"] == "merge_group", merge_group
# A cancelled push is superseded, and the next merge's earlier-created green run is named.
superseded = entries[707]
assert superseded["verdict"] == "superseded", superseded
assert superseded["run"] == 5012, superseded
assert superseded["run_event"] == "push", superseded
assert "5014" in superseded["reason"], superseded["reason"]
later = entries[708]
assert later["verdict"] == "green", later
assert later["run"] == 5014, later
assert record["summary"]["prs_merged"] == 6, record["summary"]
assert record["summary"]["prs_green"] == 3, record["summary"]
assert record["summary"]["prs_red"] == 1, record["summary"]
assert record["summary"]["prs_superseded"] == 1, record["summary"]
assert record["summary"]["prs_unverifiable"] == 1, record["summary"]
assert "6 exact lookups" in record["method"], record["method"]
PY
  then
    ok "DL.4 the exact head_sha lookup is green, and an observed absence is unverifiable"
  else
    bad "DL.4 the exact-lookup verdict or its reason is wrong"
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
