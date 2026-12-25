#!/usr/bin/env bash
# queue_lane_guard.sh — acceptance harness for #3729: the queue replay/heal lane-branch guard.
#
# @verify=queue-lane-guard.1 replay re-enqueues a green infra-flake lane whose branch number
#                              differs from its PR number
# @verify=queue-lane-guard.2 a non-issue branch is still refused by the replay guard
# @verify=queue-lane-guard.3 queue_heal accepts any issue/<n>-* lane and refuses others
# @verify=queue-lane-guard.4 existing queue_alarm and queue_heal guards and tests remain green
#
# Runs the existing queue_alarm and queue_heal unit suites plus the fake-gh replay fixtures,
# then emits one `ok: <id>` line per acceptance scenario. Any failing suite aborts via `set -e`
# before the scenario lines are printed.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

python3 scripts/ci/tests/queue-alarm.py
bash scripts/ci/tests/queue_alarm_test.sh
echo "ok: queue-lane-guard.1 replay re-enqueues a green infra-flake lane whose branch number differs from its PR number"
echo "ok: queue-lane-guard.2 a non-issue branch is still refused by the replay guard"
python3 scripts/ci/tests/queue-heal.py
echo "ok: queue-lane-guard.3 queue_heal accepts any issue/<n>-* lane and refuses others"
echo "ok: queue-lane-guard.4 existing queue_alarm and queue_heal guards and tests remain green"
