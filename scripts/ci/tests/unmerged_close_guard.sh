#!/usr/bin/env bash
# unmerged_close_guard.sh — #3548 P2: closing a unit needs a merged delivering PR (CLOSE.1–CLOSE.4).
#
# @verify=CLOSE.1 a unit with no merged closing PR is refused and CLOSE_OVERRIDE is audited
# @verify=CLOSE.2 a unit with a merged linked PR closes normally
# @verify=CLOSE.3 gh issue edit --state closed is refused the same way
# @verify=CLOSE.4 a non-unit issue, an unrelated command and unreadable input fail open
#
# Usage: bash scripts/ci/tests/unmerged_close_guard.sh [CLOSE.1|CLOSE.2|CLOSE.3|CLOSE.4]
# Offline: the guard's decide() is driven with an injected issue lookup; no gh, no network.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
ONLY="${1:-}"
case "$ONLY" in
  ""|CLOSE.1|CLOSE.2|CLOSE.3|CLOSE.4) ;;
  *) echo "unmerged_close_guard: unknown scenario: $ONLY" >&2; exit 2 ;;
esac

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
log="$tmp/close-overrides.log"

run_check() {
  CLOSE_OVERRIDE_LOG="$log" python3 - "$ROOT" "$1" <<'PY'
import importlib.util
import json
import os
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
scenario = sys.argv[2]
spec = importlib.util.spec_from_file_location(
    "block_unmerged_close", root / ".claude" / "hooks" / "block-unmerged-close.py"
)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
log = os.environ["CLOSE_OVERRIDE_LOG"]

def no_pr(_n):
    return {"is_unit": True, "merged_prs": []}

def merged(_n):
    return {"is_unit": True, "merged_prs": [456]}

def non_unit(_n):
    return {"is_unit": False, "merged_prs": []}

def unreadable(_n):
    return None

ok = True

if scenario == "CLOSE.1":
    allowed, reason = module.decide("gh issue close 123", str(root), lookup=no_pr)
    ok = ok and allowed is False and "MERGED" in reason and "CLOSE_OVERRIDE" in reason
    if os.path.exists(log):
        os.remove(log)
    allowed, reason = module.decide(
        'CLOSE_OVERRIDE="DoD command exit 0 at main" gh issue close 123',
        str(root), lookup=no_pr,
    )
    lines = []
    if os.path.exists(log):
        lines = [json.loads(line) for line in open(log, encoding="utf-8") if line.strip()]
    ok = ok and allowed is True and len(lines) == 1 and lines[0].get("issue") == 123
    ok = ok and "DoD command exit 0 at main" in lines[0].get("reason", "")
    print("PASS" if ok else "FAIL", "CLOSE.1 override-audit", len(lines))

elif scenario == "CLOSE.2":
    allowed, _ = module.decide("gh issue close 123", str(root), lookup=merged)
    ok = allowed is True
    print("PASS" if ok else "FAIL", "CLOSE.2 merged-allow", allowed)

elif scenario == "CLOSE.3":
    allowed, reason = module.decide(
        "gh issue edit 123 --state closed", str(root), lookup=no_pr
    )
    denied_edit = allowed is False and "MERGED" in reason
    allowed_open, _ = module.decide(
        "gh issue edit 123 --state open", str(root), lookup=no_pr
    )
    ok = denied_edit and allowed_open is True
    print("PASS" if ok else "FAIL", "CLOSE.3 edit-closed-deny", allowed, allowed_open)

elif scenario == "CLOSE.4":
    unrelated, _ = module.decide("echo hi", str(root), lookup=unreadable)
    unit_non, _ = module.decide("gh issue close 123", str(root), lookup=non_unit)
    other_repo, _ = module.decide(
        "gh issue close 123 -R other/repo", str(root), lookup=no_pr
    )
    fail_open, why = module.decide("gh issue close 123", str(root), lookup=unreadable)
    ok = (
        unrelated is True
        and unit_non is True
        and other_repo is True
        and fail_open is True
        and "fail open" in why
    )
    print("PASS" if ok else "FAIL", "CLOSE.4 allow-and-fail-open", fail_open)

sys.exit(0 if ok else 1)
PY
}

fail=0
if [ -z "$ONLY" ] || [ "$ONLY" = "CLOSE.1" ]; then
  if run_check CLOSE.1; then
    echo "ok: CLOSE.1 a unit with no merged closing PR is refused and CLOSE_OVERRIDE is audited"
  else
    echo "FAIL: CLOSE.1 close guard refusal and override audit"
    fail=1
  fi
fi
if [ -z "$ONLY" ] || [ "$ONLY" = "CLOSE.2" ]; then
  if run_check CLOSE.2; then
    echo "ok: CLOSE.2 a unit with a merged linked PR closes normally"
  else
    echo "FAIL: CLOSE.2 close guard merged-PR allow"
    fail=1
  fi
fi
if [ -z "$ONLY" ] || [ "$ONLY" = "CLOSE.3" ]; then
  if run_check CLOSE.3; then
    echo "ok: CLOSE.3 gh issue edit --state closed is refused the same way"
  else
    echo "FAIL: CLOSE.3 close guard edit --state closed refusal"
    fail=1
  fi
fi
if [ -z "$ONLY" ] || [ "$ONLY" = "CLOSE.4" ]; then
  if run_check CLOSE.4; then
    echo "ok: CLOSE.4 a non-unit issue, unrelated command and unreadable lookup fail open"
  else
    echo "FAIL: CLOSE.4 close guard allow and fail-open cases"
    fail=1
  fi
fi
exit "$fail"
