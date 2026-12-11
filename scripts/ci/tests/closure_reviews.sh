#!/usr/bin/env bash
# closure_reviews.sh — a closure review carries NO open item (#1780; #2242).
#
#   bash scripts/ci/tests/closure_reviews.sh
#   bash scripts/ci/tests/closure_reviews.sh --self-test
#
# Owner ruling 2026-12-11: a closure review carrying ANY open item is not a closure. An item
# deferred to a later tranche, named as a follow-up, or left with an owner is still open; the
# project stays open until it is delivered at full scope.
#
# The eleven record-only closures below were closed under the old rule and still carry their open
# items. They are recorded as REOPEN DEBT, not as closures: the list may only shrink, a new review
# with an open item fails, and a listed key whose review is now clean must leave the list.
# @verify=CLOSURE-RECERT.1
# @verify=closure.1
set -euo pipefail

dir=docs/evidence/standards-authoring/closure-review
expected="S05 S06 S14 S15 S17 S18 S19 S21 T17 T18 T19F"
# Reopen debt: closed under the old rule, not a closure under the 2026-12-11 ruling. This list is
# an explicit literal ON PURPOSE: it must be decoupled from `expected`, or a review newly added to
# `expected` would also be classified as debt and its open items would never red the gate.
UNCLOSED_LEGACY="S05 S06 S14 S15 S17 S18 S19 S21 T17 T18 T19F"

open_items() { # file — the body of '## Open items', blank lines and HTML comments removed
  awk '
    /^## Open items/ {inside=1; next}
    inside && /^## / {exit}
    inside {print}
  ' "$1" | sed -e 's/^[[:space:]]*//' -e 's/[[:space:]]*$//' | grep -v -e '^$' -e '^<!--' || true
}

is_none() { # body — an empty section or an explicit None. is the no-open-items state
  [ -z "$1" ] || printf '%s\n' "$1" | grep -qiE '^(none|no open items)[.]?$'
}

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

check_reviews() { # root expected legacy
  local root="$1" keys="$2" legacy="$3" key file body
  for key in $keys; do
    file="$root/$key.md"
    if [ ! -s "$file" ]; then bad "$key.md is missing or empty"; continue; fi
    head -1 "$file" | grep -q '^# Closure Review' || bad "$key.md does not open with '# Closure Review'"
    grep -q '^## Open items' "$file" || { bad "$key.md has no '## Open items' section"; continue; }
    body="$(open_items "$file")"
    if is_none "$body"; then
      continue
    fi
    case " $legacy " in
      *" $key "*)
        echo "NOT A CLOSURE (2026-12-11 ruling): $key carries open items; it is reopen debt, not a closure." >&2
        ;;
      *)
        bad "$key.md carries an open item — that is not a closure (owner ruling 2026-12-11)"
        ;;
    esac
  done
  # The debt list may only shrink.
  for key in $legacy; do
    [ -f "$root/$key.md" ] || continue
    if is_none "$(open_items "$root/$key.md")"; then
      bad "$key is listed as reopen debt but now carries no open item — remove it from UNCLOSED_LEGACY"
    fi
  done
}

self_test() { # a fixture review with an open item fails; an explicit None. passes
  local tmp; tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' RETURN
  printf '# Closure Review — A\n\n## Open items\n\n1. missing evidence\n' >"$tmp/A.md"
  printf '# Closure Review — B\n\n## Open items\n\nNone.\n' >"$tmp/B.md"
  printf '# Closure Review — C\n\n## Open items\n\n1. a new review still open\n' >"$tmp/C.md"
  local before="$fail"

  # The production wiring: keys and the debt list are different sets. A is debt (warn only),
  # C is new and open — it must red, or the debt exemption would swallow every future review.
  fail=0
  check_reviews "$tmp" "A C" "A" >/dev/null 2>&1
  [ "$fail" -eq 1 ] || {
    echo "FAIL: self-test — a new review with an open item did not red the gate" >&2
    return 1
  }
  fail=0
  check_reviews "$tmp" "A" "A" >/dev/null 2>&1
  [ "$fail" -eq 0 ] || {
    echo "FAIL: self-test — a listed legacy review's open item should warn, not red" >&2
    return 1
  }
  fail=0
  check_reviews "$tmp" "B" "" >/dev/null 2>&1
  [ "$fail" -eq 0 ] || {
    echo "FAIL: self-test — an explicit None. did not pass" >&2
    return 1
  }
  fail="$before"
  echo "ok: closure.1 an open item reds a new review; a listed legacy review warns; None. passes"
}

if [ "${1:-}" = "--self-test" ]; then
  self_test
  exit "$fail"
fi

cd "$(git rev-parse --show-toplevel)"
actual="$(git ls-files "$dir" | sed -n "s|^$dir/||p" | sed 's/\.md$//' | sort | tr '\n' ' ' | sed 's/ $//')"
[ "$actual" = "$expected" ] && ok "every closure review is tracked" \
  || bad "expected '$expected', got '$actual'"

check_reviews "$dir" "$expected" "$UNCLOSED_LEGACY"

if [ "$fail" -eq 0 ]; then
  echo "closure reviews: every new review carries no open item; the reopen debt is named"
fi
exit "$fail"
