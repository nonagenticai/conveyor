#!/usr/bin/env bash
# conveyor §9 — run the served-surface smoke profile against a target URL.
#
#   bash load/run.sh https://conveyor.nonagentic.ai [smoke]
#
# The URL argument is required: the profile carries no default target, so a run always names
# where it sends traffic. Only the `smoke` profile exists (3 VUs, 6 s, GET /health and
# GET /design/); a mutating or authenticated profile is a different gate, not a second argument.
# k6's exit code is the gate: 0 passed thresholds, 99 breached, anything else is a k6 error.
set -euo pipefail

if [ "$#" -lt 1 ] || [ -z "${1:-}" ]; then
  echo "usage: $0 <base-url> [smoke]" >&2
  exit 2
fi
BASE_URL="${1%/}"
PROFILE="${2:-smoke}"

case "$PROFILE" in
  smoke) SCRIPT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/smoke.js" ;;
  *)
    echo "load: unknown profile '$PROFILE' (only: smoke)" >&2
    exit 2
    ;;
esac

command -v k6 >/dev/null 2>&1 || {
  echo "load: k6 is required (https://k6.io) — smoke: 3 VUs, 6 s, read-only GETs" >&2
  exit 2
}

echo "load: smoke -> $BASE_URL (3 VUs, 6 s, GET /health + GET /design/)"
exec k6 run --no-color -e BASE_URL="$BASE_URL" "$SCRIPT"
