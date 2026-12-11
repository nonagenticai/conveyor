#!/usr/bin/env bash
# Offline fixture test for scripts/ci/push-check.sh. Builds a throwaway git repo
# and asserts the gate's refusal and allowance paths. No network.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
script="$here/../push-check.sh"

tmp="$(mktemp -d "${TMPDIR:-/tmp}/push-check-test.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

repo="$tmp/repo"
mkdir -p "$repo/sub"

fail() {
  printf 'FAIL: %s\n' "$*" >&2
  exit 1
}

gitq() {
  git -C "$repo" -c user.email=push-check@example.invalid \
    -c user.name='Push Check' "$@"
}

# Run the gate from a subdirectory to prove it resolves the worktree toplevel
# rather than trusting the current directory. Combined stdout+stderr is captured.
run_check() {
  ( cd "$repo/sub" && bash "$script" 2>&1 )
}

gitq init -q -b main
printf 'base\n' > "$repo/file.txt"
gitq add file.txt
gitq commit -q -m 'base'

# Reset to a fresh issue branch whose upstream is main, so @{u} resolves and the
# range is main..HEAD.
reset_branch() {
  gitq checkout -q -f main
  if gitq rev-parse --verify --quiet refs/heads/issue/1-test >/dev/null 2>&1; then
    gitq branch -D issue/1-test >/dev/null
  fi
  gitq checkout -q -b issue/1-test
  gitq branch --set-upstream-to=main >/dev/null
}

# --- wip: subject is refused and the sha + subject are named -----------------
reset_branch
printf 'wip change\n' > "$repo/wip.txt"
gitq add wip.txt
gitq commit -q -m 'wip: unfinished slice'
wip_sha="$(gitq rev-parse HEAD)"
out=''
rc=0
if out="$(run_check)"; then rc=0; else rc=$?; fi
[ "$rc" -eq 1 ] || fail "wip subject: expected exit 1, got $rc: $out"
case "$out" in
  *"$wip_sha"*) ;;
  *) fail "wip subject: output does not name sha $wip_sha: $out" ;;
esac
case "$out" in
  *'wip: unfinished slice'*) ;;
  *) fail "wip subject: output does not name the subject: $out" ;;
esac
case "$out" in
  *'Refused: git push carries unfinished commits'*) ;;
  *) fail "wip subject: missing refusal first line: $out" ;;
esac

# --- fixup! subject is refused ----------------------------------------------
reset_branch
printf 'fix\n' > "$repo/fix.txt"
gitq add fix.txt
gitq commit -q -m 'fixup! base'
out=''
rc=0
if out="$(run_check)"; then rc=0; else rc=$?; fi
[ "$rc" -eq 1 ] || fail "fixup! subject: expected exit 1, got $rc: $out"
case "$out" in
  *'fixup! base'*) ;;
  *) fail "fixup! subject: output does not name the subject: $out" ;;
esac

# --- clean subject is allowed ------------------------------------------------
reset_branch
printf 'docs\n' > "$repo/docs.txt"
gitq add docs.txt
gitq commit -q -m '#1 docs: x'
out=''
rc=0
if out="$(run_check)"; then rc=0; else rc=$?; fi
[ "$rc" -eq 0 ] || fail "clean subject: expected exit 0, got $rc: $out"
case "$out" in
  *'PUSH OK'*) ;;
  *) fail "clean subject: missing PUSH OK: $out" ;;
esac

# --- marker-only branch (empty claim commit) is allowed ----------------------
reset_branch
gitq commit -q --allow-empty -m 'claim: issue/1-test'
out=''
rc=0
if out="$(run_check)"; then rc=0; else rc=$?; fi
[ "$rc" -eq 0 ] || fail "claim marker: expected exit 0, got $rc: $out"
case "$out" in
  *'PUSH OK'*) ;;
  *) fail "claim marker: missing PUSH OK: $out" ;;
esac

# --- unmerged index is refused (real conflict) -------------------------------
reset_branch
printf 'branch side\n' > "$repo/file.txt"
gitq commit -q -am '#1 branch change'
gitq checkout -q -b other main
printf 'other side\n' > "$repo/file.txt"
gitq commit -q -am '#1 other change'
gitq checkout -q issue/1-test
if gitq merge -q --no-commit --no-edit other >/dev/null 2>&1; then
  fail "unmerged index: fixture merge unexpectedly succeeded"
fi
[ -n "$(gitq ls-files -u)" ] || fail "unmerged index: fixture did not create a conflict"
out=''
rc=0
if out="$(run_check)"; then rc=0; else rc=$?; fi
[ "$rc" -eq 1 ] || fail "unmerged index: expected exit 1, got $rc: $out"
case "$out" in
  *'Refused: the index has unmerged paths'*) ;;
  *) fail "unmerged index: missing refusal line: $out" ;;
esac

# --- the same unmerged index refuses with NO resolvable range ----------------
# The check runs before the range resolution, so an unresolved index is never
# waved through as "(no range resolved)". The hook has the same order.
gitq branch --unset-upstream
out=''
rc=0
if out="$(run_check)"; then rc=0; else rc=$?; fi
[ "$rc" -eq 1 ] || fail "unmerged/no-range: expected exit 1, got $rc: $out"
case "$out" in
  *'Refused: the index has unmerged paths'*) ;;
  *) fail "unmerged/no-range: missing refusal line: $out" ;;
esac

printf 'ok: @verify=push.1 push-check denies wip/fixup subjects and an unmerged index, and allows clean slices and empty claim markers\n'
