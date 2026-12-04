#!/usr/bin/env bash
# Fixture matrix for the BDD-gap census (conveyor#1474). Three claims, offline:
#   1. the four classes reconcile to the closed set, and a drifted report is refused;
#   2. exactly one backfill record per repairable unit, naming what it lacks and its evidence;
#   3. the review input never counts a no-story/no-scenario unit as compliant.
# No network, no git, no clock: the live half is the three acceptance commands at the PR head.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

P="python3 scripts/ci/classify-bdd-gaps.py"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# A miniature tree so a Verify path can resolve, and the fixture population.
mkdir -p "$tmp/tree/scripts/ci/tests"
: >"$tmp/tree/scripts/ci/tests/example_test.sh"

cat >"$tmp/fixture.json" <<'EOF'
{
  "issues": [
    {
      "number": 1,
      "body": "## User story\nAs a delivery session, I want the census, so that the record is true.\n\n### P1\n\n@verify=x.1\nScenario: one\n  Given a unit\n  When it is classified\n  Then it is compliant\n"
    },
    {"number": 2, "body": "No story and no Gherkin on this unit.", "pulls": [10]},
    {"number": 3, "body": "No story and no Gherkin, and no PR either.", "pulls": []},
    {"number": 4, "body": "## User story\nAs a session, I want a story, so that only the story is missing.\n", "pulls": []},
    {
      "number": 11,
      "body": "## User story\nAs a unit, I want full fields, so that proof-refused still wins.\n\n@verify=x.11\nScenario: eleven\n  Given a unit\n  When it is classified\n  Then proof-refused precedes compliant\n",
      "pulls": [12]
    }
  ],
  "certified_refused": {"11": ["verifyParts"]}
}
EOF

report="$tmp/report.json"
review="$tmp/review.json"

# ── bdd-gap.1 — the classes reconcile to the closed set ────────────────────────────────────
if out=$($P --report --fixture "$tmp/fixture.json" --root "$tmp/tree" \
    --report-path "$report" --review-input-path "$review" --now 2026-12-04T00:00:00Z 2>&1); then
  ok "the report is written from the fixture population"
else
  bad "the report was not written: $out"
fi

python3 - "$report" <<'PY'
import json, sys
report = json.load(open(sys.argv[1], encoding="utf-8"))
counts = report["counts"]
assert counts == {"compliant": 1, "repairable": 1, "unverifiable": 2, "proof-refused": 1}, counts
assert sum(counts.values()) == report["population"]["count"] == 5, (counts, report["population"])
classes = {row["number"]: row["class"] for row in report["units"]}
assert classes == {1: "compliant", 2: "repairable", 3: "unverifiable", 4: "unverifiable", 11: "proof-refused"}, classes
PY
if [ "$?" -eq 0 ]; then
  ok "one class per unit; the four counts sum to the closed total; proof-refused precedes compliant"
else
  bad "the report's classes or counts disagree with the fixture"
fi

if out=$($P --check --fixture "$tmp/fixture.json" --root "$tmp/tree" --report-path "$report" 2>&1); then
  ok "the committed report reconciles to the population"
else
  bad "the committed report did not reconcile: $out"
fi

python3 - "$report" "$tmp/drifted.json" <<'PY'
import json, sys
report = json.load(open(sys.argv[1], encoding="utf-8"))
report["units"] = [row for row in report["units"] if row["number"] != 3]
json.dump(report, open(sys.argv[2], "w", encoding="utf-8"), indent=2, sort_keys=True)
PY
rc=0
out=$($P --check --fixture "$tmp/fixture.json" --root "$tmp/tree" --report-path "$tmp/drifted.json" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"#3"* ]]; then
  ok "a report missing a closed unit is refused and names it"
else
  bad "a drifted report expected exit 1 naming #3, got exit $rc: $out"
fi

# ── bdd-gap.2 — one backfill record per repairable unit ────────────────────────────────────
if out=$($P --backfill --dry-run --fixture "$tmp/fixture.json" --root "$tmp/tree" 2>&1); then
  markers=$(printf '%s' "$out" | grep -c '<!-- bdd-backfill -->' || true)
  if [ "$markers" -eq 1 ] && [[ "$out" == *"conveyor#2"* ]] && [[ "$out" == *"User story"* ]] \
      && [[ "$out" == *"#10"* ]]; then
    ok "the one repairable unit carries one record naming its missing fields and its PR"
  else
    bad "expected one record for #2 naming User story and #10, got: $out"
  fi
else
  bad "the backfill dry run failed: $out"
fi

# ── bdd-gap.3 — the review input never counts a no-story unit as compliant ─────────────────
if out=$($P --report --check --report-path "$report" --review-input-path "$review" 2>&1); then
  if [[ "$out" == *"1 compliant of 5"* ]]; then
    ok "the review input counts one compliant unit of five, with the gap counts beside the total"
  else
    bad "the review check passed but did not report the expected counts: $out"
  fi
else
  bad "the review input was refused: $out"
fi

python3 - "$review" "$tmp/bad-review.json" <<'PY'
import json, sys
review = json.load(open(sys.argv[1], encoding="utf-8"))
review["compliant"] = 2
review["compliant_units"] = [1, 4]
json.dump(review, open(sys.argv[2], "w", encoding="utf-8"), indent=2, sort_keys=True)
PY
rc=0
out=$($P --report --check --report-path "$report" --review-input-path "$tmp/bad-review.json" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"#4"* ]]; then
  ok "a story-only unit counted compliant is refused and named"
else
  bad "a no-scenario unit counted compliant expected exit 1 naming #4, got exit $rc: $out"
fi

if [ "$fail" -ne 0 ]; then
  echo "classify_bdd_gaps: FAILED"
  exit 1
fi
echo "classify_bdd_gaps: all fixtures passed"
