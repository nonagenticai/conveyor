#!/usr/bin/env bash
# The public projection's reviewed-column guard (#4599).
#
# @verify=PUBPROJ.5 the committed projection passes, and a source that publishes a new free-text
#                   column, a new JSON key or a whole table row is refused by name
#
# Usage: bash scripts/ci/tests/public_projection.sh [PUBPROJ.5]
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
CHECK="$ROOT/scripts/ci/check-public-projection.py"
SOURCE="$ROOT/crates/store/src/snapshot.rs"
case "${1:-}" in
  ""|PUBPROJ.5) ;;
  *) echo "usage: $0 [PUBPROJ.5]" >&2; exit 2 ;;
esac
tmp="$(mktemp -d "${TMPDIR:-/tmp}/public-projection.XXXXXX")"
trap 'rm -r "$tmp"' EXIT
fail=0

if ! python3 "$CHECK"; then
  echo "FAIL: PUBPROJ.5 the committed projection has an unreviewed column"
  fail=1
fi

# refuses NAME ANCHOR REPLACEMENT EXPECTED — mutate one line of the source; the check must exit 1
# and name the finding. An anchor that no longer occurs exactly once is a broken fixture.
refuses() {
  local out rc=0
  if ! python3 - "$SOURCE" "$tmp/source.rs" "$2" "$3" <<'PY'
import sys
source, target, anchor, replacement = sys.argv[1:]
text = open(source, encoding="utf-8").read()
if text.count(anchor) != 1:
    sys.exit(f"the anchor occurs {text.count(anchor)} times: {anchor}")
open(target, "w", encoding="utf-8").write(text.replace(anchor, replacement))
PY
  then
    echo "FAIL: PUBPROJ.5 $1: the mutation did not apply"
    fail=1
    return
  fi
  out="$(python3 "$CHECK" --source "$tmp/source.rs")" || rc=$?
  if [ "$rc" -ne 1 ] || [[ "$out" != *"$4"* ]]; then
    echo "FAIL: PUBPROJ.5 $1: exit $rc, expected 1 and: $4"
    fail=1
  else
    echo "ok: PUBPROJ.5 $1 is refused"
  fi
}

# shellcheck disable=SC2016 # the backticks are the check's own output, not a command
{
refuses "a new card column" \
  'c.list_changed_at, c.created_by,' 'c.list_changed_at, c.created_by, c.description,' \
  '`cards`: column `description` is not reviewed'
refuses "a new meta key" \
  "c.meta ->> 'plan' AS plan," "c.meta ->> 'plan' AS plan, c.meta ->> 'email' AS email," \
  '`cards`: column `email` is not reviewed'
refuses "a new JSON key" \
  "'axis_b', e.axis_b, 'value', e.value," "'axis_b', e.axis_b, 'value', e.value, 'notes', e.notes," \
  '`architecture_artifacts`: column `notes` is not reviewed'
refuses "a whole table row" \
  'SELECT id, code, label, definition, is_active, version' 'SELECT *' \
  '`card_types`: whole-row publication'
}

if [ "$fail" -ne 0 ]; then
  exit 1
fi
echo "ok: PUBPROJ.5 public projection guard"
