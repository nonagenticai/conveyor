#!/usr/bin/env bash
# queue_alarm_test.sh — the acceptance command for #1275.
#
#   bash scripts/ci/tests/queue_alarm_test.sh              # parser + attribution unit tests
#   bash scripts/ci/tests/queue_alarm_test.sh --run <id>   # plus a live dry-run replay of a
#                                                          # failed merge_group run (read-only)
#
# The live replay never posts (--dry-run) and exits 1 if the run is not a failed merge group or
# its ref names no PR. The DoD in #1275 uses run 46842798928 (the 2026-12-02 tenant_erase red).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 scripts/ci/tests/test_queue_alarm.py

if [ "${1:-}" = "--run" ]; then
  [ -n "${2:-}" ] || { echo "usage: $0 --run <run-id>" >&2; exit 2; }
  python3 scripts/ci/queue_alarm.py --run "$2" --dry-run
fi
