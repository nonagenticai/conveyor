#!/usr/bin/env bash
# conveyor#4416 — walk pages that need one read per row read them side by side.
#
# @verify=WMODES.1 twenty dials are read with bounded concurrency and shown in list order
# @verify=WMODES.2 one refused dial leaves the others visible
# @verify=WPROG.1 the seats are read with bounded concurrency and shown in list order
# @verify=WPROG.2 one refused seat shows the server's words and leaves the others visible
#
# Usage: bash scripts/ci/tests/walk_page_reads.sh [WMODES.1|WMODES.2|WPROG.1|WPROG.2]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
[ "${#ids[@]}" -gt 0 ] || ids=(WMODES.1 WMODES.2 WPROG.1 WPROG.2)
fail=0
for id in "${ids[@]}"; do
  case "$id" in
    WMODES.1|WMODES.2) page=modes ;;
    WPROG.1|WPROG.2) page=programme ;;
    *) echo "usage: $0 [WMODES.1|WMODES.2|WPROG.1|WPROG.2]" >&2; exit 2 ;;
  esac
  # A pattern that matches nothing exits 0, so the named case itself must be reported as passed.
  if out=$(node --test --test-reporter=tap --test-name-pattern="^${id//./\\.} " \
      "apps/walk/src/destinations/$page.test.js" 2>&1) \
    && grep -qE "^ok [0-9]+ - ${id//./\\.} " <<<"$out"; then
    echo "ok: $id"
  else
    echo "FAIL: $id"; echo "$out"; fail=1
  fi
done
exit "$fail"
