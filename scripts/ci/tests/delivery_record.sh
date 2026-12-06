#!/usr/bin/env bash
# conveyor#1579 — the delivery record carries the unit corpus, one contract baseline, one rule.
#
# P1.1 the render emits the corpus and every row names its issue, lane, PR and merge (the
#      collector's own self-test now carries those assertions; the publish merge has its own).
# P2.1 the standard and the corpus name one contract baseline, and the forward-only rule holds
#      with #930 as the recorded exception.
# P3.1 the unit rule and the work-package rule are one statement, and a package delivered on one
#      lane is one unit (a second lane for the package is flagged by the model).
#
# P1.2 is the published pack read; it is live and publish-gated, so this test prints its skip
# rather than claiming it.
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"
pass=0
fail=0
chk() {
  if [ "$2" = "$3" ]; then
    pass=$((pass + 1))
  else
    fail=$((fail + 1))
    echo "FAIL [$1] want='$3' got='$2'"
  fi
}
run() {
  local label="$1"
  shift
  local out rc
  out=$("$@" 2>&1)
  rc=$?
  chk "$label" "$rc" "0"
  if [ "$rc" -ne 0 ]; then
    printf '%s\n' "$out" | tail -n 5
  fi
}

# ── P1.1 — the corpus is emitted with its references ─────────────────────────────────
# @verify=DRECORD-P1.1
run "P1.1 render emits delivery.json and every row names issue/lane/PR/merge" \
  python3 -I scripts/proof/collect_units.py --self-test
run "P1.1 the publish merge ships the newest corpus, refuses an empty or unreferenced one" \
  python3 -I scripts/proof/merge-delivery-corpus.py --self-test

# ── P1.2 — the published pack (live, publish-gated) ──────────────────────────────────
# @verify=DRECORD-P1.2 — the offline half is the skip below; the read runs after a publish
echo "skip: P1.2 the published delivery.corpus — read after the next publish (live, publish-gated)"

# ── P2.1 — one contract baseline, forward-only with #930 exempt ─────────────────────
# @verify=DRECORD-P2.1
out=$(python3 -I - <<'PY' 2>&1
import datetime
import pathlib
import re
import sys

sys.path.insert(0, "scripts/ci")
import issue_contract

seven = pathlib.Path("docs/plans/07-BDD-DELIVERY.md").read_text()
dates = re.findall(r"Contract baseline: (\d{4}-\d{2}-\d{2})", seven)
assert dates == [issue_contract.STORY_SINCE.isoformat()], dates

three = pathlib.Path("docs/plans/03-DELIVERY.md").read_text()
assert "contract baseline, 2026-11-28" in three, "03-DELIVERY does not name the baseline"
assert "no second baseline" in three, "03-DELIVERY does not rule out a second baseline"

day = datetime.date
assert issue_contract.story_required(day(2026, 11, 27), 611) is False
assert issue_contract.story_required(day(2026, 11, 28), 611) is True
assert issue_contract.story_required(day(2026, 11, 28), 930) is False, "the #930 exception is gone"
assert issue_contract.story_required(day(2026, 11, 29), 930) is False, "the #930 exception expired"
PY
)
chk "P2.1 the standard and the corpus name one baseline; #930 is the recorded exception" "$?" "0"
if [ -n "$out" ]; then printf '%s\n' "$out" | tail -n 5; fi

# ── P3.1 — one rule for a unit and a work package ───────────────────────────────────
# @verify=DRECORD-P3.1
out=$(python3 -I - <<'PY' 2>&1
import pathlib
import sys

sys.path.insert(0, "scripts/proof")
import collect_units

text = pathlib.Path("docs/plans/03-DELIVERY.md").read_text()
assert "One rule covers both." in text, "the reconciled statement is absent"
low = text.lower()
for needle in (
    "one lane and exactly one pr",
    "absorbed",
    "never gets its own branch or pr",
    "one plan = one issue",
):
    assert needle in low, needle

BODY = (
    "## User story\n\n"
    "As a delivery lead, I want a package, so that it lands.\n\n"
    "## Absorbed units\n\n- [x] #98\n- [x] #99\n\n"
    "## Parts and acceptance criteria\n\n### P1\n\n"
    "@verify=P1.1\nScenario: one\n  Given a part\n  When it is built\n  Then it works\n\n"
    "Verify: `true`\n"
)


def snapshot(extra_lane: bool) -> dict:
    issues = [
        {
            "number": 100,
            "state": "closed",
            "created_at": "2026-12-03T00:00:00Z",
            "labels": ["unit"],
            "body": BODY,
            "title": "package",
        }
    ]
    for number in (98, 99):
        issues.append(
            {
                "number": number,
                "state": "closed",
                "created_at": "2026-12-02T00:00:00Z",
                "labels": ["unit"],
                "body": "## Parts and acceptance criteria\n\n### P1\nVerify: `true`\n",
                "title": f"absorbed {number}",
            }
        )
    pulls = [
        {
            "number": 101,
            "merged_at": "2026-12-04T00:00:00Z",
            "merge_commit_sha": "a" * 40,
            "draft": False,
            "head": {"ref": "issue/100-package", "sha": "s101"},
            "base": {"ref": "main"},
            "user": "agent[bot]",
            "body": "Closes #100",
        }
    ]
    if extra_lane:
        pulls.append(
            {
                "number": 102,
                "merged_at": "2026-12-04T01:00:00Z",
                "merge_commit_sha": "b" * 40,
                "draft": False,
                "head": {"ref": "issue/98-absorbed", "sha": "s102"},
                "base": {"ref": "main"},
                "user": "agent[bot]",
                "body": "Closes #100",
            }
        )
    return {
        "schema": collect_units.COLLECTOR_VERSION,
        "repo": "x/y",
        "baseline": "2026-11-11",
        "collected_at": "2026-12-06T00:00:00+00:00",
        "commit": "deadbeef",
        "spec_sha256": "a" * 64,
        "model_sha256": "b" * 64,
        "collector_sha256": "c" * 64,
        "live_heads": [],
        "issues": issues,
        "pulls": pulls,
        "ci_runs": {},
        "artifacts": {"issues": "a" * 64, "pulls": "b" * 64, "heads": "c" * 64},
    }


corpus = collect_units.build_units(snapshot(extra_lane=False), adopted={})
assert [unit["issue_number"] for unit in corpus["units"]] == [100], corpus["units"]
classes = [finding["class"] for finding in collect_units.classify_findings(corpus)]
assert "multi-lane" not in classes, classes

violating = collect_units.build_units(snapshot(extra_lane=True), adopted={})
classes = [finding["class"] for finding in collect_units.classify_findings(violating)]
assert "multi-lane" in classes, "a second lane for the package was not flagged"
PY
)
chk "P3.1 one statement; a package on one lane is one unit, a second lane is flagged" "$?" "0"
if [ -n "$out" ]; then printf '%s\n' "$out" | tail -n 5; fi

echo "delivery_record test: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
