#!/usr/bin/env bash
# package_c_review.sh — the package C design review names every absorbed unit and dispositions
# every gap.
#
#   bash scripts/ci/tests/package_c_review.sh
#
# Work package C (#2159) absorbs #2093, #2094, #2095 and #2098. Its P0 acceptance is a recorded
# design review that compares each absorbed unit's design with the live state and dispositions
# every gap as `refined`, `accepted` or `deferred`. This test asserts the artefact exists, carries
# a section per unit, and that no `- Gap:` line is left without a disposition. It carries its own
# failure-path self-test on temp fixtures, so a missing section or an undispositioned gap is a red
# here rather than a silent pass.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

# @verify=PKGC.REVIEW.1 — the review artefact exists and carries a section for each absorbed unit.
# @verify=PKGC.REVIEW.2 — every gap line carries a refined/accepted/deferred disposition.

review=docs/reviews/2026-12-10-package-c-design-review.md
issues="2093 2094 2095 2098"
fail=0
ok() { echo "ok: $1"; }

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
    printf '%s\n' "$line" | grep -qE '^- Gap: .*Disposition: (refined|accepted|deferred) — .+$' \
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
fixture="$tmp/review.md"
{
  for n in $issues; do printf '## #%s subject\n\n' "$n"; done
  printf -- '- Gap: a gap. Disposition: refined — the build change.\n'
  printf -- '- Gap: another. Disposition: accepted — the live state stands.\n'
  printf -- '- Gap: a third. Disposition: deferred — #2094 owns it.\n'
  printf -- '- Gap: a fourth. Disposition: refined — the build change.\n'
} > "$fixture"
if check "$fixture" "self-test: "; then ok "self-test: a complete review passes"; else fail=1; fi
printf -- '- Gap: left open without a disposition.\n' >> "$fixture"
if check "$fixture" "self-test: " >/dev/null 2>&1; then
  echo "FAIL: self-test: an undispositioned gap was accepted" >&2
  fail=1
else
  ok "self-test: an undispositioned gap is refused"
fi

[ "$fail" -eq 0 ] || { echo "package C review: FAILED" >&2; exit 1; }
echo "package C review: every absorbed unit is named and every gap is dispositioned"
