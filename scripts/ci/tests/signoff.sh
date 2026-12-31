#!/usr/bin/env bash
# The DCO check's fixture matrix — the same range and flag the `dco` job uses, without a runner.
#
# @verify=signoff.1 an unsigned non-merge commit fails the check and is named
# @verify=signoff.2 a fully signed range passes
# @verify=signoff.3 an unresolvable base is a skip, never a verdict
# @verify=signoff.4 a merge commit without a trailer does not fail the check
# @verify=signoff.5 the pre-PR gate runs the check
# @verify=LONGLIST.5 a sign-off followed by more than 64 KB of text counts as signed
# @verify=SK8 the DCO contract of #2017 P6: an unsigned commit is refused, a signed range passes
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel)"
CHECK="$ROOT/scripts/ci/check-signoff.sh"
fails=0
pass() { printf 'PASS %-28s %s\n' "$1" "$2"; }
fail() { printf 'FAIL %-28s %s\n' "$1" "$2"; fails=$((fails + 1)); }

WORK="$(mktemp -d "${TMPDIR:-/tmp}/signoff.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

new_repo() {
  local dir="$1"
  mkdir -p "$dir"
  git -C "$dir" init -q -b main
  git -C "$dir" config user.name "Fixture"
  git -C "$dir" config user.email "fixture@example.invalid"
  git -C "$dir" config commit.gpgsign false
  echo base >"$dir/base.txt"
  git -C "$dir" add base.txt
  git -C "$dir" commit -q -s -m "base"
  git -C "$dir" tag base
}

# ---- 1 + 2: unsigned is named, signed passes -----------------------------------------------
new_repo "$WORK/a"
echo one >>"$WORK/a/base.txt" && git -C "$WORK/a" commit -qam "signed work" --signoff
git -C "$WORK/a" commit -q --allow-empty -m "unsigned marker"
unsigned="$(git -C "$WORK/a" rev-parse HEAD)"
out="$(cd "$WORK/a" && bash "$CHECK" base HEAD 2>&1)"; rc=$?
if [ "$rc" -eq 1 ] && printf '%s' "$out" | grep -q "${unsigned:0:10}"; then
  pass "signoff.1-unsigned-named" "exit=$rc names=${unsigned:0:10}"
else
  fail "signoff.1-unsigned-named" "exit=$rc out=$(printf '%s' "$out" | tail -2 | tr '\n' ' ')"
fi

# a range that ends at the last SIGNED commit must pass
signed_head="$(git -C "$WORK/a" rev-parse HEAD~1)"
out="$(cd "$WORK/a" && bash "$CHECK" base "$signed_head" 2>&1)"; rc=$?
if [ "$rc" -eq 0 ] && printf '%s' "$out" | grep -q "signed off"; then
  pass "signoff.2-signed-passes" "exit=$rc"
else
  fail "signoff.2-signed-passes" "exit=$rc out=$(printf '%s' "$out" | tail -2 | tr '\n' ' ')"
fi

# ---- 3: an unresolvable base is a skip -----------------------------------------------------
out="$(cd "$WORK/a" && bash "$CHECK" origin/does-not-exist HEAD 2>&1)"; rc=$?
if [ "$rc" -eq 0 ] && printf '%s' "$out" | grep -qi "skipped"; then
  pass "signoff.3-base-missing-skip" "exit=$rc"
else
  fail "signoff.3-base-missing-skip" "exit=$rc out=$(printf '%s' "$out" | tail -1)"
fi

# ---- 4: a merge commit without a trailer is not counted ------------------------------------
new_repo "$WORK/b"
git -C "$WORK/b" checkout -q -b side
echo side >"$WORK/b/side.txt" && git -C "$WORK/b" add side.txt && git -C "$WORK/b" commit -qsm "side"
git -C "$WORK/b" checkout -q main
echo main >"$WORK/b/main.txt" && git -C "$WORK/b" add main.txt && git -C "$WORK/b" commit -qsm "main"
git -C "$WORK/b" merge -q --no-ff -m "merge side" side
if [ "$(git -C "$WORK/b" rev-list --merges base..HEAD | wc -l | tr -d ' ')" -lt 1 ]; then
  fail "signoff.4-merge-ignored" "fixture produced no merge commit"
else
  out="$(cd "$WORK/b" && bash "$CHECK" base HEAD 2>&1)"; rc=$?
  if [ "$rc" -eq 0 ]; then
    pass "signoff.4-merge-ignored" "exit=$rc"
  else
    fail "signoff.4-merge-ignored" "exit=$rc out=$(printf '%s' "$out" | tail -2 | tr '\n' ' ')"
  fi
fi

# ---- 5: the pre-PR gate calls it -----------------------------------------------------------
if grep -q 'check-signoff.sh' "$ROOT/scripts/ci/gate-affected.sh"; then
  pass "signoff.5-gate-calls-check" "gate-affected.sh"
else
  fail "signoff.5-gate-calls-check" "gate-affected.sh does not call check-signoff.sh"
fi

# ---- 6: a sign-off early in a long message counts --------------------------------------------
new_repo "$WORK/c"
{ printf 'long message\n\nSigned-off-by: Fixture <fixture@example.invalid>\n\n'
  for i in $(seq 1 4000); do printf 'line %s of a message that does not fit in one pipe\n' "$i"; done; } >"$WORK/long-message"
git -C "$WORK/c" commit -q --allow-empty -F "$WORK/long-message"
out="$(cd "$WORK/c" && bash "$CHECK" base HEAD 2>&1)"; rc=$?
if [ "$rc" -eq 0 ]; then
  pass "signoff.6-long-message" "exit=$rc"
  echo "ok: LONGLIST.5 a sign-off in a long message counts"
else
  fail "signoff.6-long-message" "exit=$rc out=$(printf '%s' "$out" | tail -2 | tr '\n' ' ')"
  echo "FAIL: LONGLIST.5 a sign-off in a long message must count"
fi

printf '\n%s/6 signoff cases passed\n' "$((6 - fails))"
[ "$fails" -eq 0 ]
