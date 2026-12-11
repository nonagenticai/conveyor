#!/usr/bin/env bash
# package_a_review.sh — the package A design review names every absorbed unit and dispositions
# every gap.
#
#   bash scripts/ci/tests/package_a_review.sh
#
# Work package A (#2113) absorbs #2088, #2096, #2099 and #2100. Its P0 acceptance is a recorded
# design review that compares each absorbed unit's design with the live state and dispositions
# every gap as `refined` or `accepted`. This test asserts the artefact exists, carries a section
# per unit, and that no `- Gap:` line is left without a disposition. It carries its own
# failure-path self-test on temp fixtures, so a missing section or an undispositioned gap is a red
# here rather than a silent pass.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

# @verify=PKGA.REVIEW.1 — the review artefact exists and carries a section for each absorbed unit.
# @verify=PKGA.REVIEW.2 — every gap line carries a `refined` or `accepted` disposition.

review=docs/reviews/2026-12-10-package-a-design-review.md
issues="2088 2096 2099 2100"
fail=0
ok() { echo "ok: $1"; }

# check FILE [PREFIX] — exit 0 when FILE names every unit and dispositions every gap; else print
# one FAIL line per problem (naming the unit or the gap) and exit non-zero.
check() {
  local file=$1 prefix=${2:-} rc=0
  if [ ! -s "$file" ]; then
    echo "FAIL: ${prefix}review artefact missing or empty: $file" >&2
    return 1
  fi
  local n
  for n in $issues; do
    grep -qE "^## .*#${n} " "$file" \
      || { echo "FAIL: ${prefix}no section for #${n}" >&2; rc=1; }
  done
  local gaps
  gaps=$(grep -cE '^- Gap:' "$file" || true)
  if [ "${gaps:-0}" -lt 4 ]; then
    echo "FAIL: ${prefix}expected at least 4 gap lines, found ${gaps:-0}" >&2
    rc=1
  fi
  local line
  while IFS= read -r line; do
    printf '%s\n' "$line" | grep -qE '^- Gap: .*Disposition: (refined|accepted) — .+$' \
      || { echo "FAIL: ${prefix}gap without a disposition: $line" >&2; rc=1; }
  done < <(grep -E '^- Gap:' "$file" || true)
  return "$rc"
}

# 1) the real artefact must pass.
if check "$review"; then
  ok "review names every absorbed unit and dispositions every gap"
else
  fail=1
fi

# 2) failure-path self-tests on temp fixtures (never committed).
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# 2a) a section removed: the #2096 section must be refused, naming #2096.
awk '
  BEGIN { skip = 0 }
  /^## .*#2096/ { skip = 1; next }
  /^## /        { if (skip == 1) skip = 0 }
  skip == 0     { print }
' "$review" > "$tmp/no-section.md"
if grep -qE '^## .*#2096 ' "$tmp/no-section.md"; then
  echo "FAIL: self-test fixture still carries the #2096 heading" >&2
  fail=1
fi
if out=$(check "$tmp/no-section.md" "fixture(no-section): " 2>&1); then
  echo "FAIL: self-test did not catch a removed section" >&2
  fail=1
elif printf '%s\n' "$out" | grep -q 'no section for #2096'; then
  ok "self-test: a removed section is refused, naming #2096"
else
  echo "FAIL: self-test failed for the wrong reason: $out" >&2
  fail=1
fi

# 2b) a gap without a disposition: every gap line loses its `Disposition:` tail.
sed 's/Disposition: .*$//' "$review" > "$tmp/no-disposition.md"
if out=$(check "$tmp/no-disposition.md" "fixture(no-disposition): " 2>&1); then
  echo "FAIL: self-test did not catch a gap without a disposition" >&2
  fail=1
elif printf '%s\n' "$out" | grep -q 'gap without a disposition'; then
  ok "self-test: a gap without a disposition is refused"
else
  echo "FAIL: self-test failed for the wrong reason: $out" >&2
  fail=1
fi

if [ "$fail" -eq 0 ]; then
  echo "package A review: every absorbed unit is named and every gap is dispositioned"
fi
exit "$fail"
