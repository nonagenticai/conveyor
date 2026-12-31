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
# #2284: the delivered reopen-debt closures (S05, S06, S18, S19, T18) and the shrunken debt list.
# @verify=DEBT.1
# @verify=DEBT.2
# @verify=DEBT.3
# @verify=DEBT.4
# @verify=DEBT.6
# #2592: the delivered items are cleared from the debt reviews; the open ones stay carried.
# @verify=CLOSURE.DEBT.1
# @verify=CLOSURE.DEBT.2
# #3042 CLO.4: the frozen reopen-debt exemption may not grow; a temp fixture re-proves it.
# @verify=CLO.4
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
# #3332: the automated issue-registry refresh PR (head ref automation/issue-registry-*) updates
# the offline registry snapshot; carrier state checks against that snapshot are not closure
# evidence and would red on a unit issue legitimately closed since. Exempt only that prefix.
if bash "$root/scripts/ci/registry-pr-exempt.sh"; then
  echo "closure_reviews: exempt automation/issue-registry-* registry refresh PR (#3332)"
  exit 0
fi

dir=docs/evidence/standards-authoring/closure-review
expected="S05 S06 S14 S15 S17 S18 S19 S21 T17 T18 T19F T4"
# Reopen debt: closed under the old rule, not a closure under the 2026-12-11 ruling. This list is
# an explicit literal ON PURPOSE: it must be decoupled from `expected`, or a review newly added to
# `expected` would also be classified as debt and its open items would never red the gate.
# It is FROZEN at the eleven keys of the ruling; #2284 shrank it to seven, #2592 to six, and
# #2237 cleared the remaining keys (S14, S15, S18, S21, T17, T19F) on executed live evidence.
# A key in the debt list that is not in the frozen set reds the gate, so the exemption cannot
# grow; a cleaned review must leave the list (and then the debt-list hash below fails, which is
# the deliberate re-baseline prompt).
DEBT_AT_RULING=""
DEBT_AT_RULING_SHA="e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
UNCLOSED_LEGACY="$DEBT_AT_RULING"

open_items() { # file — every '## Open items…' section, read by claim_truth.py: `open: <item>` per
  # open item, then each statement that none remains exactly as written
  python3 -I - "$root/scripts/ci/claim_truth.py" "$1" <<'PY'
import importlib.util
import pathlib
import sys

spec = importlib.util.spec_from_file_location("claim_truth", sys.argv[1])
module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = module
spec.loader.exec_module(module)
state = module.markdown_open_items_state(pathlib.Path(sys.argv[2]).read_text(encoding="utf-8"))
items, statements = state or ([], [])
print("\n".join([f"open: {item}" for item in items] + statements))
PY
}

is_none() { # body — only explicit None. statements; an empty section is an open item
  [ -n "$1" ] || return 1
  ! printf '%s\n' "$1" | grep -qviE '^(none|no open items)[.]?$'
}

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

check_reviews() { # dir expected legacy frozen
  local reviews="$1" keys="$2" legacy="$3" frozen="${4:-$3}" key file body
  for key in $keys; do
    file="$reviews/$key.md"
    if [ ! -s "$file" ]; then bad "$key.md is missing or empty"; continue; fi
    head -1 "$file" | grep -q '^# Closure Review' || bad "$key.md does not open with '# Closure Review'"
    grep -qE '^## Open items[[:space:].:]*$' "$file" || { bad "$key.md has no '## Open items' section"; continue; }
    body="$(open_items "$file")"
    if is_none "$body"; then
      continue
    fi
    case " $legacy " in
      *" $key "*)
        case " $frozen " in
          *" $key "*)
            echo "NOT A CLOSURE (2026-12-11 ruling): $key carries open items; it is reopen debt, not a closure." >&2
            ;;
          *)
            bad "$key is listed as reopen debt but is not in the frozen 2026-12-11 set — the exemption may not grow"
            ;;
        esac
        ;;
      *)
        bad "$key.md carries an open item — that is not a closure (owner ruling 2026-12-11)"
        ;;
    esac
  done
  # The debt list may only shrink.
  for key in $legacy; do
    [ -f "$reviews/$key.md" ] || continue
    if is_none "$(open_items "$reviews/$key.md")"; then
      bad "$key is listed as reopen debt but now carries no open item — remove it from UNCLOSED_LEGACY"
    fi
  done
}

self_test() { # a fixture review with an open item fails; an explicit None. passes
  local here; here="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
  # #2306: the ledger parser must agree with is_none — None. is ZERO items, not one.
  # @verify=NONE.1 — the parser's fixture proves None. is zero items and a list is one item.
  # @verify=NONE.2 — this harness self-test is the witness for both directions.
  # @verify=NONE.3 — the committed-ledger check stays green beside this witness.
  if ! python3 -I "$here/scripts/closure-open-items.py" --self-test; then
    echo "FAIL: self-test — the carrier-ledger parser treats None. as an open item" >&2
    return 1
  fi
  local tmp record none case_key; tmp="$(mktemp -d)"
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
  check_reviews "$tmp" "A" "A" "A" >/dev/null 2>&1
  [ "$fail" -eq 0 ] || {
    echo "FAIL: self-test — a listed legacy review's open item should warn, not red" >&2
    return 1
  }
  # The exemption may not grow: a key added to both `expected` and the debt list, but not in the
  # frozen set, still reds.
  fail=0
  check_reviews "$tmp" "A C" "A C" "A" >/dev/null 2>&1
  [ "$fail" -eq 1 ] || {
    echo "FAIL: self-test — a debt-list key outside the frozen set did not red the gate" >&2
    return 1
  }
  fail=0
  check_reviews "$tmp" "B" "" >/dev/null 2>&1
  [ "$fail" -eq 0 ] || {
    echo "FAIL: self-test — an explicit None. did not pass" >&2
    return 1
  }
  # Strict parser: an empty section is not an explicit None., a comment line is an item, and
  # every ## Open items section is read (a later section's item is still open).
  printf '# Closure Review — E\n\n## Open items\n\n## Decision\n\nClose.\n' >"$tmp/E.md"
  printf '# Closure Review — F\n\n## Open items\n\n<!-- owner: PM -->\n' >"$tmp/F.md"
  printf '# Closure Review — G\n\n## Open items\n\nNone.\n\n## Decision\n\nClose.\n\n## Open items\n\n1. later item\n' >"$tmp/G.md"
  for empty_key in E F G; do
    fail=0
    check_reviews "$tmp" "$empty_key" "" >/dev/null 2>&1
    [ "$fail" -eq 1 ] || {
      echo "FAIL: self-test — review $empty_key carried no explicit None. but did not red the gate" >&2
      return 1
    }
  done
  # A suffixed heading opens a section too, and a discharge record's unproved row is still open;
  # a fully proved record and a second None. statement leave nothing open.
  record='## Open items of the earlier review — discharged\n\n| Open item | Status | Evidence |\n|---|---|---|\n| settled | discharged | `proof.json` |\n'
  none='\n## Open items\n\nNone.\n'
  printf '# Closure Review — H\n\n## Open items for the next tranche\n\n1. later item\n'"$none" >"$tmp/H.md"
  printf '# Closure Review — I\n\n'"$record"'| later item | open | - |\n'"$none" >"$tmp/I.md"
  printf '# Closure Review — J\n\n## Open items\n'"$none" >"$tmp/J.md"
  printf '# Closure Review — K\n\n'"$record$none" >"$tmp/K.md"
  printf '# Closure Review — L\n'"$none$none" >"$tmp/L.md"
  for case_key in H:1 I:1 J:1 K:0 L:0; do
    fail=0
    check_reviews "$tmp" "${case_key%:*}" "" >/dev/null 2>&1
    [ "$fail" -eq "${case_key#*:}" ] || {
      echo "FAIL: self-test — review ${case_key%:*}: every open-items section must be read" >&2
      return 1
    }
  done
  fail="$before"

  # #2363 RETAG.1-3: the carrier is the item text, not the page id. A review re-staged under a
  # new page id is carried by the seeded row with the same items; a seeded row is satisfied when
  # its texts are published on another page; the negative arms still name the review.
  # @verify=RETAG.1 — a page with no ledger row of its own is carried by its seeded item texts.
  # @verify=RETAG.2 — a row is satisfied when its texts are published on another page, and still
  #                   fails when its page is absent and its texts appear nowhere.
  # @verify=RETAG.3 — an unmatched page, a changed text or count, and a null carrier all fail.
  local retag; retag="$(mktemp -d "$tmp/retag.XXXXXX")"
  # The ledger check reads the offline issue registry; the fixture carriers (issue:1..issue:6)
  # are OPEN in this fixture registry so the retag arms test text matching, not registry state.
  printf '{"schema":"issue-registry/v1","issues":[{"number":1,"state":"OPEN"},{"number":2,"state":"OPEN"},{"number":3,"state":"OPEN"},{"number":4,"state":"OPEN"},{"number":5,"state":"OPEN"},{"number":6,"state":"OPEN"}]}\n' >"$retag/registry.json"
  review_page() { # dir review-id open-items-html
    cat >"$1/output-$2.html" <<HTML
<!doctype html><html><head><title>$2</title></head><body>
<main class="doc-body" data-provenance-kind="closure-review">
<h1>Closure Review — $2</h1>
<h2>Open items</h2>
$3
</main></body></html>
HTML
  }
  ledger_check() { # seed outputs
    python3 -I "$here/scripts/closure-open-items.py" --check --seed "$1" --outputs "$2" \
      --registry "$retag/registry.json"
  }
  mkdir -p "$retag/pass"
  review_page "$retag/pass" old1 '<ol><li>alpha</li></ol>'
  review_page "$retag/pass" new1 '<ol><li>alpha</li></ol>'
  review_page "$retag/pass" old2 '<p>None.</p>'
  review_page "$retag/pass" new2 '<ol><li>beta</li></ol>'
  cat >"$retag/pass.json" <<'JSON'
{"reviews": [
  {"review": "output-old1", "items": [{"text": "alpha", "carrier": "issue:1"}]},
  {"review": "output-old2", "items": [{"text": "beta", "carrier": "issue:2"}]}
]}
JSON
  if ! ledger_check "$retag/pass.json" "$retag/pass" >"$retag/out" 2>&1; then
    echo "FAIL: self-test — RETAG.1/RETAG.2: a re-staged page or a row carried on another page was refused" >&2
    cat "$retag/out" >&2
    return 1
  fi
  mkdir -p "$retag/unmatched"
  review_page "$retag/unmatched" new4 '<ol><li>delta</li></ol>'
  cat >"$retag/unmatched.json" <<'JSON'
{"reviews": [{"review": "output-old3", "items": [{"text": "gamma", "carrier": "issue:3"}]}]}
JSON
  if ledger_check "$retag/unmatched.json" "$retag/unmatched" >"$retag/out" 2>&1; then
    echo "FAIL: self-test — RETAG.2/RETAG.3: an unmatched page or an uncarried row passed" >&2
    return 1
  fi
  for needle in output-new4 output-old3; do
    if ! grep -qF "$needle" "$retag/out"; then
      echo "FAIL: self-test — RETAG.3 negative arm did not name $needle" >&2
      cat "$retag/out" >&2
      return 1
    fi
  done
  mkdir -p "$retag/changed"
  review_page "$retag/changed" old5 '<ol><li>epsilon changed</li></ol>'
  review_page "$retag/changed" old6 '<ol><li>zeta</li></ol>'
  cat >"$retag/changed.json" <<'JSON'
{"reviews": [
  {"review": "output-old5", "items": [{"text": "epsilon", "carrier": "issue:5"}]},
  {"review": "output-old6", "items": [{"text": "zeta", "carrier": "issue:6"},
                                      {"text": "eta", "carrier": "issue:6"}]}
]}
JSON
  if ledger_check "$retag/changed.json" "$retag/changed" >"$retag/out" 2>&1; then
    echo "FAIL: self-test — RETAG.3: a changed item text or count passed" >&2
    return 1
  fi
  for needle in output-old5 output-old6; do
    if ! grep -qF "$needle" "$retag/out"; then
      echo "FAIL: self-test — RETAG.3 did not name $needle for a changed text or count" >&2
      cat "$retag/out" >&2
      return 1
    fi
  done
  mkdir -p "$retag/carrier"
  review_page "$retag/carrier" old1 '<ol><li>alpha</li></ol>'
  cat >"$retag/carrier.json" <<'JSON'
{"reviews": [{"review": "output-old1", "items": [{"text": "alpha", "carrier": null}]}]}
JSON
  if ledger_check "$retag/carrier.json" "$retag/carrier" >"$retag/out" 2>&1; then
    echo "FAIL: self-test — RETAG.3: a null carrier passed" >&2
    return 1
  fi
  if ! grep -qF "output-old1" "$retag/out" || ! grep -qF "no carrier" "$retag/out"; then
    echo "FAIL: self-test — RETAG.3 did not name output-old1's null carrier" >&2
    cat "$retag/out" >&2
    return 1
  fi
  echo "ok: RETAG.1-3 a re-staged page is carried by its item texts; the negative arms still name the review"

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

check_reviews "$dir" "$expected" "$UNCLOSED_LEGACY" "$DEBT_AT_RULING"

# The frozen baseline is hashed: an edit to it must be a deliberate re-baseline, not a quiet way
# to widen the exemption. The shrink path re-baselines this hash on purpose.
debt_sha="$(python3 -c 'import hashlib,sys; print(hashlib.sha256(sys.argv[1].encode()).hexdigest())' "$DEBT_AT_RULING")"
[ "$debt_sha" = "$DEBT_AT_RULING_SHA" ] \
  || bad "the frozen reopen-debt baseline changed (sha256 $debt_sha) — the exemption may not grow; re-baseline deliberately"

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

# CLO.4 (#3042): the frozen exemption may not grow. A temporary review carrying an open item,
# listed as reopen debt outside the frozen 2026-12-11 set, is refused by the same check_reviews
# the real gate runs — proved on a TEMP fixture so the committed debt baseline stays untouched.
clo_tmp="$(mktemp -d "${TMPDIR:-/tmp}/closure-clo4.XXXXXX")"
printf '# Closure Review — CLO4\n\n## Open items\n\n1. a grown exemption\n' >"$clo_tmp/CLO4.md"
before_clo4="$fail"
fail=0
check_reviews "$clo_tmp" "CLO4" "CLO4" "S05" >"$clo_tmp/out" 2>&1
clo4_rc="$fail"
fail="$before_clo4"
if [ "$clo4_rc" -eq 1 ] \
   && grep -qF "CLO4 is listed as reopen debt but is not in the frozen 2026-12-11 set" "$clo_tmp/out"; then
  ok "CLO.4 a grown exemption outside the frozen 2026-12-11 set still reds the gate (temp fixture)"
else
  bad "CLO.4 the grown-exemption temp fixture did not red the gate"
  cat "$clo_tmp/out" >&2
fi
rm -rf "$clo_tmp"

if [ "$fail" -eq 0 ]; then
  echo "ok: CLOSURE.DEBT.1 the delivered items are cleared from the debt reviews with evidence on main"
  echo "ok: CLOSURE.DEBT.2 the open items stay listed and carried; the debt list shrinks only deliberately"
  echo "closure reviews: every new review carries no open item, the reopen debt is named, and every open item has a carrier"
else
  echo "FAIL: CLOSURE.DEBT.1 the debt reviews do not state the measured truth"
  echo "FAIL: CLOSURE.DEBT.2 the debt reviews or carrier check failed"
fi
exit "$fail"
