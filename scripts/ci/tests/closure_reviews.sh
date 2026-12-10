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

# #2088 GUARD.4: section presence alone cannot tell a carried open item from a buried one.
# The carrier ledger (docs/evidence/closure-open-items.json) is the disposition of record and
# scripts/closure-open-items.py refuses an item with no carrier. The arms below witness both
# directions on fixtures: a seeded review that loses its carriers is refused (naming the
# review), and a fully carried review passes with its carried count. The published outputs are
# a build output; without the fetched pack the arms skip with a named line — the design-pack
# --data step fetches the pack before this list runs.
checker=scripts/closure-open-items.py
ledger=docs/evidence/closure-open-items.json
corpus=docs/design/docs
if [ ! -f "$checker" ] || [ ! -f "$ledger" ]; then
  bad "the closure-open-items checker or its carrier ledger is missing"
elif ! compgen -G "$corpus/output-*.html" >/dev/null; then
  echo "skip: no published design pack in $corpus — run scripts/ci/fetch-design-pack.sh for the carrier arms"
else
  tmp="$(mktemp -d "${TMPDIR:-/tmp}/closure-items.XXXXXX")"
  trap 'rm -rf "$tmp"' EXIT

  # @verify=GUARD.1
  # @verify=GUARD.4
  # Negative arm: one seeded review loses every carrier; the check must refuse it by id.
  review_id="$(python3 -I - "$ledger" "$tmp/mutated.json" <<'PY'
import json, sys
ledger = json.load(open(sys.argv[1]))
for row in ledger["reviews"]:
    if row["items"] and all(item.get("carrier") for item in row["items"]):
        for item in row["items"]:
            item["carrier"] = None
        json.dump(ledger, open(sys.argv[2], "w"))
        print(row["id"])
        break
else:
    sys.exit("no fully carried seeded review to mutate")
PY
)"
  set +e
  out="$(python3 -I "$checker" --check --seed "$tmp/mutated.json" 2>&1)"
  rc=$?
  set -e
  if [ "$rc" -ne 0 ] && printf '%s\n' "$out" | grep -q "REFUSED $review_id"; then
    ok "a seeded review that loses its carriers is refused ($review_id)"
  else
    bad "the checker did not refuse the carrier-less review $review_id (exit $rc)"
  fi

  # @verify=GUARD.2
  # Positive arm: one fully carried review passes and prints its carried count.
  carried_id="$(python3 -I - "$ledger" "$tmp/one.json" "$corpus" "$tmp/corpus" <<'PY'
import json, shutil, sys
seed, dest, corpus, out = (sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4])
ledger = json.load(open(seed))
for row in ledger["reviews"]:
    if not (row["items"] and all(item.get("carrier") for item in row["items"])):
        continue
    source = f"{corpus}/output-{row['id']}.html"
    try:
        with open(source, "rb"):
            pass
    except FileNotFoundError:
        continue
    import os
    os.makedirs(out, exist_ok=True)
    shutil.copy(source, out)
    json.dump({"schema": ledger["schema"], "corpus": ledger["corpus"], "reviews": [row]}, open(dest, "w"))
    print(row["id"])
    break
else:
    sys.exit("no fully carried seeded review with its published output")
PY
)"
  set +e
  out="$(python3 -I "$checker" --check --seed "$tmp/one.json" --corpus "$tmp/corpus" 2>&1)"
  rc=$?
  set -e
  if [ "$rc" -eq 0 ] && printf '%s\n' "$out" | grep -q "1 seeded reviews"; then
    ok "a fully carried review passes with its carried count ($carried_id)"
  else
    bad "the fully carried review $carried_id was not reported carried (exit $rc): $out"
  fi

  # @verify=GUARD.3
  # Coverage arm: the committed ledger seeds every review with open items and every item.
  # Where the corpus carries a genuinely uncarried item the check legitimately exits non-zero;
  # every refusal must then name a review the ledger itself records as unclassified — a
  # "not seeded"/"no ledger row" refusal is the coverage defect this arm catches.
  set +e
  out="$(python3 -I "$checker" --check --seed "$ledger" 2>&1)"
  rc=$?
  set -e
  unexpected="$(printf '%s\n' "$out" | grep -E 'not seeded|no ledger row|absent from the corpus' || true)"
  if [ -n "$unexpected" ]; then
    bad "the ledger does not cover the published corpus: $unexpected"
  elif [ "$rc" -eq 0 ]; then
    ok "the ledger seeds every review and every open item (fully carried)"
  else
    seeded="$(python3 -I - "$ledger" <<'PY'
import json, sys
ledger = json.load(open(sys.argv[1]))
print(sum(1 for row in ledger["reviews"] for item in row["items"] if not item.get("carrier")))
PY
)"
    refused="$(printf '%s\n' "$out" | grep -c '^REFUSED' || true)"
    if [ "$refused" -eq "$seeded" ]; then
      ok "the ledger seeds every review and item; only its $seeded recorded residual is refused"
    else
      bad "the check refused $refused items but the ledger records $seeded unclassified"
    fi
  fi
fi

if [ "$fail" -eq 0 ]; then
  echo "closure reviews: every review is present, titled and carries its open items"
fi
exit "$fail"
