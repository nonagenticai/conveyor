#!/usr/bin/env bash
# #3488/#3495: the PR `walk-game-touch` job runs the game's shell specs that prove the touch
# HUD, the Campus guide heading and the building-map landmark walk — not only the
# `@verify=GEMBA-TOUCH.*` titles. The map-landmark test carries no @verify tag, so a grep of
# GEMBA-TOUCH alone never ran it pre-merge.
#
# @verify=GATEFIX.16.1 walk-game-touch E2E_GREP selects the GEMBA-TOUCH specs and the building-map shell specs
#
# Offline: reads the workflow and exercises the grep as a Playwright RegExp. Seconds, no browser.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

for arg in "$@"; do
  case "$arg" in
    GATEFIX.16.1) ;;
    *) echo "walk_game_touch_grep: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

python3 -I - <<'PY'
import re
import sys
from pathlib import Path

problems: list[str] = []
text = Path(".github/workflows/ci-public.yml").read_text(encoding="utf-8")
job = re.search(r"(?ms)^  walk-game-touch:\n(.*?)(?=^  \S|\Z)", text)
if job is None:
    print("FAIL: ci-public.yml has no walk-game-touch job")
    sys.exit(1)
block = job.group(1)
if "persist-credentials: false" not in block:
    problems.append("walk-game-touch lost its checkout configuration")
m = re.search(r'(?m)^\s+E2E_GREP:\s*"([^"]+)"\s*$', block)
if m is None:
    problems.append("walk-game-touch has no quoted E2E_GREP")
else:
    grep = m.group(1)
    rx = re.compile(grep)
    must_match = (
        "@verify=GEMBA-TOUCH.1 walk and look independently, cancel, then tap and use desktop input",
        "@verify=GEMBA-TOUCH.2 hold directions to reach the Andon cord and tap Use",
        "@verify=GEMBA-TOUCH.3 the walk HUD keeps navigation and display controls reachable in a compact viewport",
        "the building map previews floors and opens a room record",
        "the building map walks to the lift and the andon cord from its landmarks",
    )
    must_not_match = (
        "the in-car floor selector rides directly to a nonadjacent stop",
    )
    missing = [t for t in must_match if not rx.search(t)]
    extra = [t for t in must_not_match if rx.search(t)]
    if missing:
        problems.append(f"E2E_GREP {grep!r} does not match: {missing}")
    if extra:
        problems.append(f"E2E_GREP {grep!r} unexpectedly matches: {extra}")

if problems:
    for problem in problems:
        print(f"FAIL: {problem}")
    sys.exit(1)
print("ok: walk-game-touch E2E_GREP selects the GEMBA-TOUCH specs and the building-map shell specs")
print("ok: GATEFIX.16.1 walk-game-touch E2E_GREP selects the GEMBA-TOUCH specs and the building-map shell specs")
PY
