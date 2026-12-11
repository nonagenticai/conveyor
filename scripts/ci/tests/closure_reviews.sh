#!/usr/bin/env bash
# closure_reviews.sh — the record-only closures carry a merged closure review (#1780; #1876
# adds S18).
#
#   bash scripts/ci/tests/closure_reviews.sh
#
# The ten reviews were authored on the unmerged issue/1429-project-closures lane and never
# reached main; #1780 merges them so each record-only closure has an artifact the repository can
# show. #1876 authors S18's review (its closure waited on #12) and adds it here, so every
# record-only closure has its closed set. This fixture keeps them present, titled and carrying
# their open items — a closure whose review loses its open items is not terminal, so its absence
# is a red here, not a silent state.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

# @verify=CLOSURE-RECERT.1
dir=docs/evidence/standards-authoring/closure-review
expected="S05 S06 S14 S15 S17 S18 S19 S21 T17 T18 T19F"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

actual="$(git ls-files "$dir" | sed -n "s|^$dir/||p" | sed 's/\.md$//' | sort | tr '\n' ' ' | sed 's/ $//')"
[ "$actual" = "$expected" ] && ok "every closure review is tracked" \
  || bad "expected '$expected', got '$actual'"

for key in $expected; do
  file="$dir/$key.md"
  if [ ! -s "$file" ]; then bad "$key.md is missing or empty"; continue; fi
  head -1 "$file" | grep -q '^# Closure Review' || bad "$key.md does not open with '# Closure Review'"
  grep -q '^## Open items' "$file" || bad "$key.md has no '## Open items' section"
done

# #2088: a review is terminal only when each open item is carried by the carrier ledger
# (`issue:<n>`, `decision:<id>` or `historical:<reason>`). Section presence alone is not a
# carrier; the checker compares the ledger row's item text with the published review.
ledger=docs/evidence/closure-open-items.json
# @verify=GUARD.2 — every open item of a fully carried review resolves, and the check exits zero.
# @verify=GUARD.3 — the committed ledger seeds every published closure review with open items.
if [ ! -s "$ledger" ]; then
  bad "the carrier ledger $ledger is missing or empty"
elif ! python3 scripts/closure-open-items.py --check --seed "$ledger"; then
  bad "the carrier ledger does not carry every published closure review's open items"
fi

# The negative arm: remove one carrier entry and the check must fail, naming the review.
# @verify=GUARD.1 — an uncarried item is refused, naming the review and the item.
# @verify=GUARD.4 — the closure test reds on a review whose carrier map is missing an entry.
tmp="$(mktemp -d "${TMPDIR:-/tmp}/closure-carriers.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
review="$(python3 - "$ledger" "$tmp/holed.json" <<'PY'
import json
import sys

seed = json.load(open(sys.argv[1], encoding="utf-8"))
row = next(row for row in seed["reviews"] if row["items"])
del row["items"][0]["carrier"]
json.dump(seed, open(sys.argv[2], "w", encoding="utf-8"), indent=2)
print(row["review"])
PY
)"
if python3 scripts/closure-open-items.py --check --seed "$tmp/holed.json" >"$tmp/out" 2>&1; then
  bad "a ledger row with a removed carrier passed the check"
elif grep -qF "$review" "$tmp/out"; then
  ok "a removed carrier is refused, naming $review"
else
  bad "the removed-carrier refusal did not name $review"
fi

if [ "$fail" -eq 0 ]; then
  echo "closure reviews: every review is present, titled, carries its open items and a carrier for each"
fi
exit "$fail"
