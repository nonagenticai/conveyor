#!/usr/bin/env bash
# package_c_review.sh — the package C design review names every absorbed unit and dispositions
# every gap.
#
#   bash scripts/ci/tests/package_c_review.sh [review.md]
#
# Work package C (#2115) absorbs #2093, #2094, #2095, #2097 and #2098. Its P0 acceptance is a
# recorded design review that compares each absorbed unit's design with the live state and
# dispositions every gap as `refined` or `accepted`. This test asserts the artefact exists, carries
# a section per unit, has at least ten `- Gap:` lines, that every gap line carries a disposition,
# and that #2097 carries its external-lane disposition row. It carries its own failure-path
# self-tests on temp fixtures, so a missing section or an undispositioned gap is a red here rather
# than a silent pass.
#
# @verify=PKGC.REVIEW.1 — the review artefact exists and carries a section for each absorbed unit.
# @verify=PKGC.REVIEW.2 — every gap line carries a `refined` or `accepted` disposition.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

review="${1:-docs/reviews/2026-12-10-package-c-design-review.md}"
issues="2093 2094 2095 2097 2098"
fail=0
ok() { echo "ok: $1"; }

# check FILE [PREFIX] — exit 0 when FILE names every unit, carries at least ten gap lines, and
# dispositions every gap; else print one FAIL line per problem and exit non-zero.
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
  if ! grep -qE '^\| #2097 .*external lane' "$file"; then
    echo "FAIL: ${prefix}#2097 has no external-lane disposition row" >&2
    rc=1
  fi
  local gaps
  gaps=$(grep -cE '^- Gap:' "$file" || true)
  if [ "${gaps:-0}" -lt 10 ]; then
    echo "FAIL: ${prefix}expected at least 10 gap lines, found ${gaps:-0}" >&2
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

# 2a) a section removed: the #2093 section must be refused, naming #2093.
awk '
  BEGIN { skip = 0 }
  /^## #2093/ { skip = 1; next }
  /^## /      { if (skip == 1) skip = 0 }
  skip == 0   { print }
' "$review" > "$tmp/no-section.md"
if grep -qE '^## .*#2093 ' "$tmp/no-section.md"; then
  echo "FAIL: self-test fixture still carries the #2093 heading" >&2
  fail=1
fi
if out=$(check "$tmp/no-section.md" "fixture(no-section): " 2>&1); then
  echo "FAIL: self-test did not catch a removed section" >&2
  fail=1
elif printf '%s\n' "$out" | grep -q 'no section for #2093'; then
  ok "self-test: a removed section is refused, naming #2093"
else
  echo "FAIL: self-test failed for the wrong reason: $out" >&2
  fail=1
fi

# 2b) a gap with its disposition stripped must be refused.
awk 'BEGIN { done = 0 }
     !done && index($0, "Disposition: refined —") { sub(/Disposition: refined —/, "Disposition:"); done = 1 }
     { print }' "$review" > "$tmp/no-disposition.md"
if cmp -s "$review" "$tmp/no-disposition.md"; then
  echo "FAIL: self-test fixture did not strip a disposition" >&2
  fail=1
elif out=$(check "$tmp/no-disposition.md" "fixture(no-disposition): " 2>&1); then
  echo "FAIL: self-test did not catch an undispositioned gap" >&2
  fail=1
elif printf '%s\n' "$out" | grep -q 'gap without a disposition'; then
  ok "self-test: a gap without a disposition is refused"
else
  echo "FAIL: self-test failed for the wrong reason: $out" >&2
  fail=1
fi

# 2c) the #2097 external-lane row removed must be refused.
grep -vE '^\| #2097 ' "$review" > "$tmp/no-external.md"
if cmp -s "$review" "$tmp/no-external.md"; then
  echo "FAIL: self-test fixture did not remove the #2097 row" >&2
  fail=1
elif out=$(check "$tmp/no-external.md" "fixture(no-external): " 2>&1); then
  echo "FAIL: self-test did not catch a missing #2097 external-lane row" >&2
  fail=1
elif printf '%s\n' "$out" | grep -q 'no external-lane disposition row'; then
  ok "self-test: a missing #2097 external-lane row is refused"
else
  echo "FAIL: self-test failed for the wrong reason: $out" >&2
  fail=1
fi

if [ "$fail" -ne 0 ]; then
  echo "package_c_review: FAILED" >&2
  exit 1
fi
echo "package_c_review: ok ($review)"
