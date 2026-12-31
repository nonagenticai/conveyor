#!/usr/bin/env bash
# merge_flow.sh — acceptance harness for #3549 (a conflicted PR names its blocker; a
# required-green PR enters the merge queue without a human arm).
#
#   bash scripts/ci/tests/merge_flow.sh MQFLOW.1|MQFLOW.2|MQFLOW.3|MQFLOW.4|MQFLOW.5|MQFLOW.6|MQFLOW.7|MQTOKEN.1|MQTOKEN.2|MQTOKEN.3|MQTOKEN.4|MQTOKEN.5|all
#
# Offline: a fake `gh` on PATH records and serves JSON, and a real temp git repo is the
# merge-tree fixture. No network, no auth, no compile. Prints `ok: <id>` per scenario and exits
# non-zero on a miss.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel 2>/dev/null || true)"
if [ -z "$ROOT" ]; then
  ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
fi
cd "$ROOT" || exit 1

ID="${1:-all}"
case "$ID" in
  MQFLOW.1|MQFLOW.2|MQFLOW.3|MQFLOW.4|MQFLOW.5|MQFLOW.6|MQFLOW.7|MQTOKEN.1|MQTOKEN.2|MQTOKEN.3|MQTOKEN.4|MQTOKEN.5|all) ;;
  *) echo "usage: $0 MQFLOW.1|MQFLOW.2|MQFLOW.3|MQFLOW.4|MQFLOW.5|MQFLOW.6|MQFLOW.7|MQTOKEN.1|MQTOKEN.2|MQTOKEN.3|MQTOKEN.4|MQTOKEN.5|all" >&2; exit 2 ;;
esac

exec python3 scripts/ci/tests/test_merge_flow.py "$ID"
