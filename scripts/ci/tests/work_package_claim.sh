#!/usr/bin/env bash
# Offline harness for the work-package claim path (ADR 0043): the work-package claim
# instrument, the three repo hooks that accept `wp/<project-key>-<wp8>-<slug>` branches and
# PRs, the board workflow's create-event condition, the lane count and the session docs.
#
# Deterministic and offline: fixed anchor and sequencing fixtures in a temp dir, pinned hook
# verdicts via `WP_CLAIM_JSON` / `DOR_VERDICT_JSON` / `CONVEYOR_PR_ISSUES_JSON` /
# `WIP_LANE_COUNT`; no network, no git writes, no clock.
#
# Usage: bash scripts/ci/tests/work_package_claim.sh [WPC.1..WPC.6|WPID.8]
#
# @verify=WPC.1 a wp/ branch resolves to its open work-package anchor; a missing or closed anchor is refused
# @verify=WPID.8 a wp8 that several work packages share is refused with their full ids until one is named
# @verify=WPC.2 the sequencing gate refuses a work package outside the active tranche's accepted scope baseline
# @verify=WPC.3 the PR hook allows a wp/ head closing its anchor, refuses a task-owned PR, and keeps legacy issue/
# @verify=WPC.4 a wp/ branch claim runs the work-package readiness check and counts at the WIP cap
# @verify=WPC.5 the docs and skills state the work-package claim protocol
# @verify=WPC.6 the legacy issue/ head, claim and cap rules still work and the guard suite carries the wp/ cases
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

runs() {
  [ -z "$only" ] && return 0
  [ "$1" = "$only" ] && return 0
  case "$1" in
    "$only"[a-z]) return 0 ;;
  esac
  return 1
}

# ---- fixtures -------------------------------------------------------------------------------
cat >"$tmp/anchors.json" <<'JSON'
[
  {"number": 3861, "state": "OPEN",
   "labels": [{"name": "work-package"}, {"name": "ARCH-BIZ"},
              {"name": "wp:b9e20b7d-9223-5649-b4a8-8c8900d7ae4c"}]},
  {"number": 3862, "state": "OPEN",
   "labels": [{"name": "work-package"}, {"name": "ARCH-BIZ"},
              {"name": "wp:aaaaaaaa-0000-0000-0000-000000000000"}]},
  {"number": 3900, "state": "CLOSED",
   "labels": [{"name": "work-package"}, {"name": "T0"},
              {"name": "wp:01234567-0000-0000-0000-000000000000"}]}
]
JSON

# No tranche in state authorised|in_review: the sequencing gate is not in force.
cat >"$tmp/seq-planned.json" <<'JSON'
{
  "tranches": [{"number": 0, "state": "planned"}],
  "projects": [{"id": "p1", "key": "ARCH-BIZ", "meta": {"tranche": 0}}],
  "wbs_nodes": [
    {"id": "b9e20b7d-9223-5649-b4a8-8c8900d7ae4c", "project_id": "p1", "kind": "work_package", "status": "open"},
    {"id": "aaaaaaaa-0000-0000-0000-000000000000", "project_id": "p1", "kind": "work_package", "status": "open"}
  ],
  "project_baselines": [],
  "wbs_dependencies": [],
  "dependencies": {"edges": []}
}
JSON

# Exactly one authorised tranche, with an accepted frozen scope baseline holding only b9e20b7d.
cat >"$tmp/seq-authorised.json" <<'JSON'
{
  "tranches": [{"number": 0, "state": "authorised", "authorised_at": "2026-12-27T00:00:00Z"}],
  "projects": [{"id": "p1", "key": "ARCH-BIZ", "meta": {"tranche": 0}}],
  "wbs_nodes": [
    {"id": "b9e20b7d-9223-5649-b4a8-8c8900d7ae4c", "project_id": "p1", "kind": "work_package", "status": "open"},
    {"id": "aaaaaaaa-0000-0000-0000-000000000000", "project_id": "p1", "kind": "work_package", "status": "open"}
  ],
  "project_baselines": [
    {"id": "b1", "project_id": "p1", "kind": "scope", "approved_by": "owner",
     "snapshot": {"frozen": true, "wbs": [{"id": "b9e20b7d-9223-5649-b4a8-8c8900d7ae4c"}]}}
  ],
  "wbs_dependencies": [],
  "dependencies": {"edges": []}
}
JSON

WPC="python3 scripts/ci/work_package_claim.py"

# ---- WPC.1 the claim instrument resolves a wp/ branch to its open anchor --------------------
if runs WPC.1; then
  w1_fail=0
  out="$($WPC --ref wp/ARCH-BIZ-b9e20b7d-example --anchors "$tmp/anchors.json" \
    --sequencing "$tmp/seq-planned.json" --json)"
  rc=$?
  [ "$rc" -eq 0 ] || w1_fail=1
  printf '%s' "$out" | grep -q '"ready": true' || w1_fail=1
  printf '%s' "$out" | grep -q '"anchor": 3861' || w1_fail=1
  out="$($WPC --ref wp/ARCH-BIZ-deadbeef-example --anchors "$tmp/anchors.json" \
    --sequencing "$tmp/seq-planned.json" --json)"
  rc=$?
  [ "$rc" -eq 1 ] || w1_fail=1
  printf '%s' "$out" | grep -q 'no work-package anchor issue' || w1_fail=1
  out="$($WPC --ref wp/T0-01234567-example --anchors "$tmp/anchors.json" \
    --sequencing "$tmp/seq-planned.json" --json)"
  rc=$?
  [ "$rc" -eq 1 ] || w1_fail=1
  printf '%s' "$out" | grep -q 'closed' || w1_fail=1
  if [ "$w1_fail" -eq 0 ]; then ok WPC.1; else bad WPC.1; fi
fi

# ---- WPID.8 the wp8 of the branch fits several work packages ----------------------------------
if runs WPID.8; then
  w8_fail=0
  first=b9e20b7d-9223-5649-b4a8-8c8900d7ae4c
  second=b9e20b7d-1111-4111-8111-111111111111
  for state in OPEN CLOSED; do
    cat >"$tmp/anchors-shared.json" <<JSON
[
  {"number": 3863, "state": "$state",
   "labels": [{"name": "work-package"}, {"name": "ARCH-BIZ"}, {"name": "wp:$second"}]},
  {"number": 3861, "state": "OPEN",
   "labels": [{"name": "work-package"}, {"name": "ARCH-BIZ"}, {"name": "wp:$first"}]},
  {"number": 3864, "state": "OPEN",
   "labels": [{"name": "work-package"}, {"name": "OTHER"},
              {"name": "wp:b9e20b7d-2222-4222-8222-222222222222"}]}
]
JSON
    claim() {
      out="$($WPC --anchors "$tmp/anchors-shared.json" --sequencing "$tmp/seq-planned.json" --json "$@")"
      rc=$?
    }
    claim --ref wp/ARCH-BIZ-b9e20b7d-example
    { [ "$rc" -eq 1 ] && [[ "$out" == *"wp:$first (#3861)"* ]] && [[ "$out" == *"wp:$second (#3863)"* ]] \
      && [[ "$out" == *'"wp_id": null'* ]]; } || { w8_fail=1; echo "shared wp8, second $state: rc=$rc $out"; }
    claim --ref wp/ARCH-BIZ-b9e20b7d-example --wp "$first"
    { [ "$rc" -eq 0 ] && [[ "$out" == *'"anchor": 3861'* ]] && [[ "$out" == *"\"wp_id\": \"$first\""* ]]; } \
      || { w8_fail=1; echo "named work package, second $state: rc=$rc $out"; }
    # Another project's work package with the same wp8 is not in question.
    claim --ref wp/OTHER-b9e20b7d-example
    { [ "$rc" -eq 0 ] && [[ "$out" == *'"anchor": 3864'* ]]; } \
      || { w8_fail=1; echo "other project: rc=$rc $out"; }
  done
  claim --ref wp/ARCH-BIZ-b9e20b7d-example --wp b9e20b7d-3333-4333-8333-333333333333
  { [ "$rc" -eq 1 ] && [[ "$out" == *'no work-package anchor issue'* ]]; } \
    || { w8_fail=1; echo "unknown work package: rc=$rc $out"; }
  if [ "$w8_fail" -eq 0 ]; then ok WPID.8; else bad WPID.8; fi
fi

# ---- WPC.2 the sequencing gate when a unique authorised tranche is in force -----------------
if runs WPC.2; then
  w2_fail=0
  out="$($WPC --ref wp/ARCH-BIZ-b9e20b7d-example --anchors "$tmp/anchors.json" \
    --sequencing "$tmp/seq-authorised.json" --json)"
  rc=$?
  [ "$rc" -eq 0 ] || w2_fail=1
  printf '%s' "$out" | grep -q '"ready": true' || w2_fail=1
  out="$($WPC --ref wp/ARCH-BIZ-aaaaaaaa-example --anchors "$tmp/anchors.json" \
    --sequencing "$tmp/seq-authorised.json" --json)"
  rc=$?
  [ "$rc" -eq 1 ] || w2_fail=1
  printf '%s' "$out" | grep -q 'accepted scope baseline' || w2_fail=1
  if [ "$w2_fail" -eq 0 ]; then ok WPC.2; else bad WPC.2; fi
fi

# ---- shared python helpers for the hook cases -----------------------------------------------
cat >"$tmp/hook_cases.py" <<'PY'
"""Drive the repo hooks through decide() with pinned verdicts (offline, no gh)."""
import importlib.util
import json
import os
import sys

root = os.getcwd()
hooks = os.path.join(root, ".claude", "hooks")


def load(name, filename):
    spec = importlib.util.spec_from_file_location(name, os.path.join(hooks, filename))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def set_env(key, value):
    if value is None:
        os.environ.pop(key, None)
    else:
        os.environ[key] = value


BODY = (
    "Closes #{closes}\n\n"
    "## User story\nAs a delivery session, I want the gate to refuse, so that the queue stays green.\n\n"
    "## Acceptance criteria\n```gherkin\nFeature: a judged body\n```\n\n"
    "## Definition of ready\n- [ ] **Independent** - one file\n\n"
    "## Definition of done\n| Scenario | Evidence |\n|---|---|\n"
    "## Programme\n\n| Work package | wp:b9e20b7d-9223-5649-b4a8-8c8900d7ae4c |\n"
)
ISSUES = json.dumps(
    {
        "39": {"labels": ["unit"], "state": "OPEN"},
        "4000": {"labels": ["work-package", "ARCH-BIZ", "wp:b9e20b7d-9223-5649-b4a8-8c8900d7ae4c"], "state": "OPEN"},
        "4001": {"labels": ["task", "wp:b9e20b7d-9223-5649-b4a8-8c8900d7ae4c"], "state": "OPEN"},
    }
)


def pr_case(guard, head, closes, base=None):
    os.environ["CONVEYOR_PR_ISSUES_JSON"] = ISSUES
    # ADR 0044: a wp/ PR targets its project branch; pass --base as gh pr create would.
    base_flag = f" --base {base}" if base else ""
    command = f"gh pr create --head {head}{base_flag} --body '{BODY.format(closes=closes)}'"
    ok, _ = guard.decide(command, root)
    return ok


def wp_pr_cases():
    guard = load("block_unissued_pr", "block-unissued-pr.py")
    failures = []
    if not pr_case(guard, "wp/ARCH-BIZ-b9e20b7d-example", 4000, base="project/ARCH-BIZ"):
        failures.append("wp anchor allowed")
    if not pr_case(guard, "wp/ARCH-BIZ-b9e20b7d-example", "4000\nCloses #4001", base="project/ARCH-BIZ"):
        failures.append("wp anchor + task allowed")
    if pr_case(guard, "wp/ARCH-BIZ-b9e20b7d-example", 4001, base="project/ARCH-BIZ"):
        failures.append("wp task-only refused")
    if pr_case(guard, "wp/ARCH-BIZ-b9e20b7d-example", 39, base="project/ARCH-BIZ"):
        failures.append("wp non-anchor refused")
    if pr_case(guard, "wp/ARCH-BIZ-deadbeef-example", 4000, base="project/ARCH-BIZ"):
        failures.append("wp wp8 mismatch refused")
    if pr_case(guard, "issue/4001-x", 4001):
        failures.append("legacy task head refused")
    if not pr_case(guard, "issue/39-x", 39):
        failures.append("legacy issue allowed")
    if pr_case(guard, "lane/x", 39):
        failures.append("legacy lane refused")
    return failures


def wp_claim_cases():
    guard = load("block_unready_claim", "block-unready-claim.py")
    failures = []
    not_ready = json.dumps({"schema": "work-package-claim/v1", "ready": False, "gaps": ["no work-package anchor issue"]})
    ready = json.dumps({"schema": "work-package-claim/v1", "ready": True, "gaps": []})
    os.environ["DOR_OVERRIDE_LOG"] = os.path.join(os.environ["TMPDIR_FOR_CASES"], "dor.log")
    os.environ["WP_CLAIM_JSON"] = not_ready
    ok, _ = guard.decide("git switch -c wp/ARCH-BIZ-b9e20b7d-example", root)
    if ok:
        failures.append("wp not-ready denied")
    ok, _ = guard.decide('DOR_OVERRIDE="owner said so" git switch -c wp/ARCH-BIZ-b9e20b7d-example', root)
    if not ok:
        failures.append("wp override allowed")
    os.environ["WP_CLAIM_JSON"] = ready
    ok, _ = guard.decide("git switch -c wp/ARCH-BIZ-b9e20b7d-example", root)
    if not ok:
        failures.append("wp ready allowed")
    os.environ.pop("WP_CLAIM_JSON", None)
    return failures


def wp_cap_cases():
    guard = load("block_over_cap_lane", "block-over-cap-lane.py")
    failures = []
    os.environ["WIP_LANE_COUNT"] = str(guard.LANE_CAP)
    ok, _ = guard.decide("git switch -c wp/ARCH-BIZ-b9e20b7d-example", root)
    if ok:
        failures.append("wp at cap denied")
    os.environ["WIP_LANE_COUNT"] = str(guard.LANE_CAP - 1)
    ok, _ = guard.decide("git switch -c wp/ARCH-BIZ-b9e20b7d-example", root)
    if not ok:
        failures.append("wp below cap allowed")
    os.environ.pop("WIP_LANE_COUNT", None)
    return failures


def legacy_cases():
    failures = []
    pr = load("block_unissued_pr", "block-unissued-pr.py")
    if not pr_case(pr, "issue/39-x", 39):
        failures.append("legacy issue PR allowed")
    claim = load("block_unready_claim", "block-unready-claim.py")
    os.environ["DOR_OVERRIDE_LOG"] = os.path.join(os.environ["TMPDIR_FOR_CASES"], "dor.log")
    os.environ["DOR_VERDICT_JSON"] = json.dumps({"ready": False, "gaps": ["missing section"]})
    ok, _ = claim.decide("git switch -c issue/1927-x", root)
    if ok:
        failures.append("legacy unready claim denied")
    os.environ["DOR_VERDICT_JSON"] = json.dumps({"ready": True, "gaps": []})
    ok, _ = claim.decide("git switch -c issue/1927-x", root)
    if not ok:
        failures.append("legacy ready claim allowed")
    os.environ.pop("DOR_VERDICT_JSON", None)
    cap = load("block_over_cap_lane", "block-over-cap-lane.py")
    os.environ["WIP_LANE_COUNT"] = str(cap.LANE_CAP)
    ok, _ = cap.decide("git switch -c issue/1927-next", root)
    if ok:
        failures.append("legacy at cap denied")
    os.environ["WIP_LANE_COUNT"] = str(cap.LANE_CAP - 1)
    ok, _ = cap.decide("git switch -c issue/1927-next", root)
    if not ok:
        failures.append("legacy below cap allowed")
    os.environ.pop("WIP_LANE_COUNT", None)
    return failures


mode = sys.argv[1]
fn = {"pr": wp_pr_cases, "claim": wp_claim_cases, "cap": wp_cap_cases, "legacy": legacy_cases}[mode]
problems = fn()
if problems:
    print("PROBLEMS: " + "; ".join(problems))
    sys.exit(1)
sys.exit(0)
PY
export TMPDIR_FOR_CASES="$tmp"

# ---- WPC.3 the PR hook: wp anchor allowed, task refused, legacy kept -------------------------
if runs WPC.3; then
  if python3 "$tmp/hook_cases.py" pr >/dev/null; then ok WPC.3; else bad WPC.3; fi
fi

# ---- WPC.4 the wp/ claim through the readiness check and the WIP cap -------------------------
if runs WPC.4; then
  w4_fail=0
  python3 "$tmp/hook_cases.py" claim >/dev/null || w4_fail=1
  python3 "$tmp/hook_cases.py" cap >/dev/null || w4_fail=1
  # board.py --lane-count counts a wp/ branch as a lane (wp_lane_refs). The board workflow
  # that fired the branch-claim step for wp/ refs was cut in conveyor#4369.
  python3 - <<'PY' || w4_fail=1
import os
import sys
sys.path.insert(0, os.getcwd() + "/scripts/ci")
import board
refs = board.wp_lane_refs(
    ["wp/ARCH-BIZ-b9e20b7d-example", "issue/1-x", "automation/x"],
    [{"head": "wp/T0-01234567-example", "closes": []}],
)
assert refs == ["wp/ARCH-BIZ-b9e20b7d-example", "wp/T0-01234567-example"], refs
PY
  if [ "$w4_fail" -eq 0 ]; then ok WPC.4; else bad WPC.4; fi
fi

# ---- WPC.5 the docs and skills state the work-package claim protocol -------------------------
if runs WPC.5; then
  w5_fail=0
  for doc in CLAUDE.md docs/plans/03-DELIVERY.md .claude/skills/issue-pickup/SKILL.md \
             .claude/skills/issue-deliver/SKILL.md .claude/skills/conveyor-ci-flow/SKILL.md; do
    [ -f "$doc" ] || { w5_fail=1; continue; }
    grep -q 'wp/<project-key>-<wp8>-<slug>' "$doc" || w5_fail=1
    grep -q 'work-package' "$doc" || w5_fail=1
    grep -q 'wp:<uuid>' "$doc" || w5_fail=1
  done
  grep -q 'Closes #<anchor>' CLAUDE.md || w5_fail=1
  grep -q 'one PR' docs/plans/03-DELIVERY.md || w5_fail=1
  grep -q 'issue/<n>-<slug>' CLAUDE.md || w5_fail=1
  if [ "$w5_fail" -eq 0 ]; then ok WPC.5; else bad WPC.5; fi
fi

# ---- WPC.6 legacy issue/ still works and the guard suite carries the wp/ cases ---------------
if runs WPC.6; then
  w6_fail=0
  python3 "$tmp/hook_cases.py" legacy >/dev/null || w6_fail=1
  grep -q 'pr-wp-anchor-allow' .claude/hooks/tests/test-guards.py || w6_fail=1
  grep -q 'wp-unready-switch-deny' .claude/hooks/tests/test-guards.py || w6_fail=1
  grep -q 'wp-lane-' .claude/hooks/tests/test-guards.py || w6_fail=1
  if [ "$w6_fail" -eq 0 ]; then ok WPC.6; else bad WPC.6; fi
fi

if [ -n "$only" ] && ! runs "$only"; then
  echo "unknown scenario: $only" >&2
  exit 2
fi
exit "$fail"
