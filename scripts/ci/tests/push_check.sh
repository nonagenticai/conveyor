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

# --- the recovery path must not dead-end (the hook cites this script) ---------
# The hook's refusal routes the user here. In a master-default repo the old script
# resolved no range and named `git fetch origin main`, which fails with
# "fatal: couldn't find remote ref main" (measured 2026-12-21) — a repair that cannot
# work in exactly the state it was offered in. It now discovers the recorded default
# the way the hook does, so the two agree and the verdict names the offending sha.
run_check_in() { ( cd "$1" && bash "$script" 2>&1 ); }

seed_master="$tmp/seed-master"
mkdir -p "$seed_master"
git_in() { git -C "$1" -c user.email=push-check@example.invalid -c user.name='Push Check' "${@:2}"; }
git_in "$seed_master" init -q -b master
printf 'base\n' > "$seed_master/file.txt"
git -C "$seed_master" add file.txt
git_in "$seed_master" commit -q -m 'base'

mclone="$tmp/clone-master"
git clone -q "$seed_master" "$mclone"
git -C "$mclone" checkout -q -b feature
printf 'wip\n' > "$mclone/wip.txt"
git -C "$mclone" add wip.txt
git_in "$mclone" commit -q -m 'wip: unfinished slice'
master_wip_sha="$(git -C "$mclone" rev-parse HEAD)"

out=''
rc=0
if out="$(run_check_in "$mclone")"; then rc=0; else rc=$?; fi
[ "$rc" -eq 1 ] || fail "master-default wip: expected exit 1, got $rc: $out"
case "$out" in
  *"$master_wip_sha"*) ;;
  *) fail "master-default wip: output does not name sha $master_wip_sha: $out" ;;
esac
case "$out" in
  *'git fetch origin main'*)
    fail "master-default wip: still offers the unsatisfiable 'git fetch origin main' repair: $out" ;;
esac
case "$out" in
  *"find remote ref"*)
    fail "master-default wip: output quotes the failing fetch: $out" ;;
esac

# --- a first push is CHECKED, not waved through and not blocked ---------------
# An empty remote records no ref at all, so the whole history is the outgoing set.
# A clean first push is allowed; a `wip:` one is denied and says the set was assumed.
empty_remote="$tmp/empty.git"
git init -q --bare "$empty_remote"

first_clean="$tmp/first-clean"
mkdir -p "$first_clean"
git_in "$first_clean" init -q -b main
printf 'a\n' > "$first_clean/file.txt"
git -C "$first_clean" add file.txt
git_in "$first_clean" commit -q -m 'feat: first real commit'
git -C "$first_clean" remote add origin "$empty_remote"
out=''
rc=0
if out="$(run_check_in "$first_clean")"; then rc=0; else rc=$?; fi
[ "$rc" -eq 0 ] || fail "first push clean: expected exit 0, got $rc: $out"
case "$out" in
  *'PUSH OK'*) ;;
  *) fail "first push clean: missing PUSH OK: $out" ;;
esac

first_wip="$tmp/first-wip"
mkdir -p "$first_wip"
git_in "$first_wip" init -q -b main
printf 'a\n' > "$first_wip/file.txt"
git -C "$first_wip" add file.txt
git_in "$first_wip" commit -q -m 'feat: real work'
printf 'b\n' > "$first_wip/other.txt"
git -C "$first_wip" add other.txt
git_in "$first_wip" commit -q -m 'wip: half done'
first_wip_sha="$(git -C "$first_wip" rev-parse HEAD)"
git -C "$first_wip" remote add origin "$empty_remote"
out=''
rc=0
if out="$(run_check_in "$first_wip")"; then rc=0; else rc=$?; fi
[ "$rc" -eq 1 ] || fail "first push wip: expected exit 1, got $rc: $out"
case "$out" in
  *"$first_wip_sha"*) ;;
  *) fail "first push wip: output does not name sha $first_wip_sha: $out" ;;
esac
case "$out" in
  *'assumed, not measured'*) ;;
  *) fail "first push wip: missing the assumed-range disclosure: $out" ;;
esac

# --- no remote at all: refuse, and never tell the user to fetch one -----------
no_remote="$tmp/no-remote"
mkdir -p "$no_remote"
git_in "$no_remote" init -q -b main
printf 'a\n' > "$no_remote/file.txt"
git -C "$no_remote" add file.txt
git_in "$no_remote" commit -q -m 'feat: x'
out=''
rc=0
if out="$(run_check_in "$no_remote")"; then rc=0; else rc=$?; fi
[ "$rc" -eq 1 ] || fail "no remote: expected exit 1, got $rc: $out"
case "$out" in
  *'no git remote'*) ;;
  *) fail "no remote: missing the no-remote refusal: $out" ;;
esac

# --- no resolvable range is a refusal, never a pass -------------------------
# @verify=push.4
# With no upstream and no remote this gate has nothing to compare against, so it
# checked nothing. It must not report PUSH OK: a green there would mean "I
# verified nothing", which is exactly the state where an unfinished-commit push
# is least visible. The hardened script refuses this state by naming it (no git
# remote — it is never told to fetch one). A legitimate fresh clone is NOT this
# case: cloning sets up @{u} and fetches the default branch, so its first push
# still passes.
reset_branch
gitq branch --unset-upstream
out=''
rc=0
if out="$(run_check)"; then rc=0; else rc=$?; fi
[ "$rc" -eq 1 ] || fail "no-range: expected exit 1, got $rc: $out"
case "$out" in
  *'PUSH OK'*) fail "no-range: must not report a pass: $out" ;;
esac
case "$out" in
  *'no git remote'*) ;;
  *) fail "no-range: missing the refusal naming the state: $out" ;;
esac

# --- the same no-range state DOES pass once a base resolves ------------------
# Proves the refusal is about the missing baseline, not about the branch.
gitq remote add origin "$repo"
gitq fetch -q origin main
out=''
rc=0
if out="$(run_check)"; then rc=0; else rc=$?; fi
[ "$rc" -eq 0 ] || fail "no-range-then-fetch: expected exit 0, got $rc: $out"
case "$out" in
  *'PUSH OK'*) ;;
  *) fail "no-range-then-fetch: missing PUSH OK: $out" ;;
esac

printf 'ok: @verify=push.1 push-check denies wip/fixup subjects and an unmerged index, and allows clean slices and empty claim markers\n'
printf 'ok: @verify=push.4 push-check refuses instead of passing when no outgoing range resolves, and passes again once the base is fetched\n'
