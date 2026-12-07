#!/usr/bin/env bash
# closure_reviews.sh — the ten record-only closures carry a merged closure review (#1780).
#
#   bash scripts/ci/tests/closure_reviews.sh
#
# The reviews were authored on the unmerged issue/1429-project-closures lane and never reached
# main; #1780 merges them so each record-only closure has an artifact the repository can show.
# This fixture keeps the ten present, titled and carrying their open items — a closure whose
# review loses its open items is not terminal, so its absence is a red here, not a silent state.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

# @verify=CLOSURE-RECERT.1
dir=docs/evidence/standards-authoring/closure-review
expected="S05 S06 S14 S15 S17 S19 S21 T17 T18 T19F"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

actual="$(git ls-files "$dir" | sed -n "s|^$dir/||p" | sed 's/\.md$//' | sort | tr '\n' ' ' | sed 's/ $//')"
[ "$actual" = "$expected" ] && ok "the ten closure reviews are tracked" \
  || bad "expected '$expected', got '$actual'"

for key in $expected; do
  file="$dir/$key.md"
  if [ ! -s "$file" ]; then bad "$key.md is missing or empty"; continue; fi
  head -1 "$file" | grep -q '^# Closure Review' || bad "$key.md does not open with '# Closure Review'"
  grep -q '^## Open items' "$file" || bad "$key.md has no '## Open items' section"
done

if [ "$fail" -eq 0 ]; then
  echo "closure reviews: the ten are present, titled and carry their open items"
fi
exit "$fail"
