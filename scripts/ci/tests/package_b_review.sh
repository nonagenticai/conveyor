#!/usr/bin/env bash
# conveyor#2124 — the package B design-review gate.
#
# Asserts the review artefact:
#   - exists and carries one section per absorbed unit (#2089, #2090, #2091, #2092);
#   - has at least one gap line, and every gap line carries a disposition
#     (`refined — …` or `accepted — …`);
#   - carries a disposition row for each of the four draft toolkits.
#
# The self-test copies the review to a temporary fixture, removes the #2090 section and then the
# `billing` draft row, and fails unless the checker refuses each fixture by name.
#
# Run: bash scripts/ci/tests/package_b_review.sh [review.md]
#
# @verify=PKGB.REVIEW.1 the review names every absorbed unit and dispositions every gap
# @verify=PKGB.REVIEW.2 each of the four draft toolkits carries a native-coverage disposition row
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

review="${1:-docs/reviews/2026-12-10-package-b-design-review.md}"
drafts=(worker_management billing artifacts retrieval)

fail() {
  echo "package_b_review: $*" >&2
  return 1
}

check_review() {
  local file="$1" unit draft line gaps=0 missing=0

  if [ ! -f "$file" ]; then
    fail "missing review artefact: $file"
    return 1
  fi

  for unit in 2089 2090 2091 2092; do
    if ! grep -q "^## #${unit} " "$file"; then
      echo "package_b_review: missing review section for #${unit}" >&2
      missing=1
    fi
  done

  # Gap blocks may wrap across lines; a block runs from a `- **GAP…` bullet to the next bullet,
  # heading or blank line, and must carry its disposition inside that block.
  gaps="$(grep -c '^- \*\*GAP' "$file" || true)"
  gap_report="$(awk '
    /^- \*\*GAP/ {
      if (buf != "" && !disp) print buf
      buf = $0; disp = ($0 ~ /Disposition:\*\*[[:space:]]+(refined|accepted)[[:space:]]+—/); next
    }
    buf != "" && /^[[:space:]]/ {
      buf = buf " " $0
      if (buf ~ /Disposition:\*\*[[:space:]]+(refined|accepted)[[:space:]]+—/) disp = 1
      next
    }
    buf != "" { if (!disp) print buf; buf = ""; disp = 0 }
    END { if (buf != "" && !disp) print buf }
  ' "$file")"

  if [ -n "$gap_report" ]; then
    while IFS= read -r line; do
      echo "package_b_review: gap line has no disposition: $line" >&2
    done <<< "$gap_report"
    missing=1
  fi

  if [ "$gaps" -eq 0 ]; then
    echo "package_b_review: no gap lines found in $file" >&2
    missing=1
  fi

  for draft in "${drafts[@]}"; do
    if ! grep -q "^| ${draft} " "$file"; then
      echo "package_b_review: missing disposition row for draft toolkit: ${draft}" >&2
      missing=1
    elif ! grep "^| ${draft} " "$file" | grep -q "Disposition:"; then
      echo "package_b_review: draft toolkit ${draft} row carries no disposition" >&2
      missing=1
    fi
  done

  return "$missing"
}

check_review "$review"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# Self-test 1: a review with the #2090 section removed must be refused, naming #2090.
awk '
  /^## #2090 / { skip = 1; next }
  skip && /^## #/ { skip = 0 }
  !skip
' "$review" > "$tmp/without-2090.md"

if check_review "$tmp/without-2090.md" 2> "$tmp/err-2090"; then
  fail "self-test accepted a review with the #2090 section removed"
  exit 1
fi
if ! grep -q '#2090' "$tmp/err-2090"; then
  fail "self-test refusal did not name #2090"
  exit 1
fi

# Self-test 2: a review with the billing draft row removed must be refused, naming billing.
grep -v '^| billing ' "$review" > "$tmp/without-billing.md"

if check_review "$tmp/without-billing.md" 2> "$tmp/err-billing"; then
  fail "self-test accepted a review with the billing draft row removed"
  exit 1
fi
if ! grep -q 'billing' "$tmp/err-billing"; then
  fail "self-test refusal did not name billing"
  exit 1
fi

echo "package_b_review: ok ($review)"
