#!/usr/bin/env bash
# control_page.sh — the #1568 Build Control scenarios, runnable from one test file.
#
# The PR contract binds each issue `@verify` id to exactly one test file. The assertions
# themselves live beside the code they measure; this file runs them and carries the ids:
#
#   @verify=control-P1.1  the publish-time snapshot: scripts/ci/control_snapshot.py --self-test
#                         (measurement time, per-check terminal classification, queue/units/claims)
#   @verify=control-P1.2  a cancelled check run is cancelled, never a failure:
#                         control_snapshot.py --self-test + check-outputs.cjs --self-test
#   @verify=control-P2.1  the page groups open pull requests by terminal state:
#                         check-v2.cjs (#control-group-failure/-cancelled/-in-progress/-success)
#   @verify=control-P2.2  a stale snapshot is named, never shown as current:
#                         check-v2.cjs (#control-state STALE) + check-outputs.cjs --self-test
#   @verify=control-P2.3  no horizontal page scroll at 390 px: check-v2.cjs (390px viewport)
#   @verify=control-page-coverage  the page carries the coverage reading:
#                         control_snapshot.py --self-test + check-v2.cjs (#control-coverage)
#   @verify=control-page-stale     a null/unknown reading is labelled, never green:
#                         control_snapshot.py --self-test + check-v2.cjs (#control-agreement)
#   @verify=WIPSURF.1  a claim with no open PR and a tip older than seven days is named; a fresh
#                      claim and one with an open PR are not: control_snapshot.py --self-test.
#   @verify=WIPSURF.2  the page shows the stale count and badges each stale claim:
#                      check-v2.cjs (#control-wip's "Stale claims (7 d, no PR)", "stale 8 d").
#   @verify=CISCRIPT.7  a queued or in-progress rerun supersedes an older completed run:
#                       control_snapshot.py --self-test (latest_by_name id ordering).
#
# Run: bash scripts/ci/tests/control_page.sh                 # pure checks, no browser
#      bash scripts/ci/tests/control_page.sh --with-browser  # also the rendered surfaces
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 -I scripts/ci/control_snapshot.py --self-test
echo "ok: CISCRIPT.7 a queued or in-progress rerun supersedes an older completed check run"
node docs/design/scripts/check-outputs.cjs --self-test
node docs/design/scripts/check-outputs.cjs

if [ "${1:-}" = "--with-browser" ]; then
  node docs/design/scripts/check-v2.cjs
else
  echo "control_page: NOTE — the rendered surfaces (check-v2.cjs) not run; pass --with-browser. CI's design-pack surfaces run the same check."
fi

echo "control_page: OK"
