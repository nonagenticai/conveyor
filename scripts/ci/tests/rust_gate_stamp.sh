#!/usr/bin/env bash
# rust_gate_stamp.sh — offline fixture for .githooks/rust-gate-stamp.sh.
#
# Exercises the tree-sha stamp decision the tracked pre-commit/pre-push hooks use to avoid
# running the shared local Rust gate (cargo fmt + cargo metadata) twice on the same tree:
#   * equal tree + equal config hash  -> pre-push reuses the pre-commit verdict;
#   * different tree (new commit, amend, merge/rebase) -> full gate (reuse refused);
#   * different Rust config hash with the same tree -> full gate;
#   * missing/malformed stamp, remote gate mode, root Python manifest -> full gate;
#   * partially staged tree (index != work tree) -> no stamp is written.
#
# Throwaway git repositories only; hooks are disabled (core.hooksPath points at an empty dir),
# nothing compiles and no real cargo is executed. It also checks the link-shared-libs.sh
# stat-only fast path (a correctly pointing symlink is not rewritten).
#
# @verify=GATEFIX.10.1 matching tree+config reuses the pre-commit gate at push
# @verify=GATEFIX.10.2 changed tree or config re-runs the gate
#
# Run directly:  bash scripts/ci/tests/rust_gate_stamp.sh [GATEFIX.10.1|GATEFIX.10.2]
set -euo pipefail

# A git hook invocation injects GIT_DIR/GIT_INDEX_FILE etc.; clear them so the fixture's git
# commands never redirect into the caller's real checkout.
unset GIT_DIR GIT_INDEX_FILE GIT_WORK_TREE GIT_COMMON_DIR GIT_PREFIX GIT_OBJECT_DIRECTORY

for arg in "$@"; do
  case "$arg" in
    GATEFIX.10.1|GATEFIX.10.2) ;;
    *) echo "rust_gate_stamp: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

here="$(cd "$(dirname "$0")" && pwd)"
repo_root="$(cd "$here/../../.." && pwd)"
helper="$repo_root/.githooks/rust-gate-stamp.sh"
link_helper="$repo_root/.githooks/link-shared-libs.sh"
if [ ! -f "$helper" ]; then
  echo "rust_gate_stamp: helper not found at $helper" >&2
  exit 1
fi
# shellcheck source=/dev/null
. "$helper"

pass=0
fail=0
ok() { pass=$((pass + 1)); echo "ok: $1"; }
bad() { fail=$((fail + 1)); echo "FAIL: $1" >&2; }
check() { # check <description> <cmd...>
  local desc="$1"; shift
  if "$@"; then ok "$desc"; else bad "$desc"; fi
}
expect_rc() { # expect_rc <description> <expected-rc> <dir> <fn> [args...]
  local desc="$1" want="$2" dir="$3" fn="$4"; shift 4
  local rc=0
  ( cd "$dir" && "$fn" "$@" ) >/dev/null 2>&1 || rc=$?
  if [ "$rc" -eq "$want" ]; then ok "$desc"; else bad "$desc (rc=$rc, want $want)"; fi
}

tmp="$(mktemp -d "${TMPDIR:-/tmp}/rust-gate-stamp.XXXXXX")"
tmp="$(cd "$tmp" && pwd -P)"
trap 'rm -rf "$tmp"' EXIT

empty_hooks="$tmp/empty-hooks"
mkdir -p "$empty_hooks"

# new_repo <dir> — throwaway repo with hooks disabled and stable identity.
new_repo() {
  local d="$1"
  mkdir -p "$d/src"
  git -C "$d" init -q
  git -C "$d" config user.email test@example.invalid
  git -C "$d" config user.name "Test"
  git -C "$d" config commit.gpgsign false
  git -C "$d" config core.hooksPath "$empty_hooks"
}

commit_all() { # commit_all <dir> <message>
  git -C "$1" add -A
  git -C "$1" commit -q -m "$2"
}

# ── Case 1: pre-commit stamp shape + equal tree => reuse ─────────────────────────────────────
r="$tmp/r1"; new_repo "$r"
printf '[package]\nname = "probe"\nversion = "0.1.0"\n' >"$r/Cargo.toml"
printf 'pub fn one() -> u8 { 1 }\n' >"$r/src/lib.rs"
commit_all "$r" "base"

printf 'pub fn one() -> u8 { 2 }\n' >"$r/src/lib.rs"
git -C "$r" add src/lib.rs
staged_tree="$(git -C "$r" write-tree)"
staged_cfg="$(cd "$r" && rgs_config_hash "$staged_tree")"

expect_rc "case1: rgs_record_pre_commit writes a stamp for a rust-touching staged tree" 0 "$r" rgs_record_pre_commit
common="$(cd "$r" && rgs_common_dir)"
stamp="$common/rust-gate-stamp"
check "case1: stamp exists under the git common dir" test -f "$stamp"
fields="$(cat "$stamp" 2>/dev/null || true)"
set -- $fields
if [ "$#" -eq 2 ] && [ "$1" = "$staged_tree" ] && [ "$2" = "$staged_cfg" ]; then
  ok "case1: stamp holds exactly <write-tree sha> <config-hash>"
else
  bad "case1: stamp fields wrong: '$fields' (want '$staged_tree $staged_cfg')"
fi
leftover="$(find "$common" -maxdepth 1 -name '.rust-gate-stamp.*' 2>/dev/null | wc -l | tr -d ' ')"
check "case1: no temp stamp residue after atomic write" test "$leftover" = "0"

git -C "$r" commit -q -m "change one"
head_tree="$(git -C "$r" rev-parse 'HEAD^{tree}')"
check "case1: commit tree equals the tree stamped before the commit existed" test "$head_tree" = "$staged_tree"
expect_rc "case1: pre-push reuse allowed for the identical committed tree" 0 "$r" rgs_pre_push_reuse_allowed
reuse_tree="$( ( cd "$r" && rgs_pre_push_reuse_allowed && printf '%s' "$RGS_REUSE_TREE" ) 2>/dev/null || true )"
check "case1: RGS_REUSE_TREE names HEAD^{tree}" test "$reuse_tree" = "$head_tree"
expect_rc "case1: rgs_should_reuse accepts exact tree+config match" 0 "$r" rgs_should_reuse "$head_tree" "$(cd "$r" && rgs_config_hash "$head_tree")"
fail_after_case1=$fail

# ── Case 2: changed tree => full gate ───────────────────────────────────────────────────────
printf 'pub fn one() -> u8 { 3 }\n' >"$r/src/lib.rs"
commit_all "$r" "change again"
new_tree="$(git -C "$r" rev-parse 'HEAD^{tree}')"
check "case2: new commit has a different tree" test "$new_tree" != "$head_tree"
expect_rc "case2: changed tree refuses reuse (full gate runs)" 1 "$r" rgs_pre_push_reuse_allowed
expect_rc "case2: rgs_should_reuse refuses the old stamp for the new tree" 1 "$r" rgs_should_reuse "$new_tree" "$(cd "$r" && rgs_config_hash "$new_tree")"

# Amend with different content produces a different tree too.
printf 'pub fn one() -> u8 { 4 }\n' >"$r/src/lib.rs"
git -C "$r" add src/lib.rs
git -C "$r" commit -q --amend -m "amended content"
amended_tree="$(git -C "$r" rev-parse 'HEAD^{tree}')"
check "case2: amend with content change changes the tree" test "$amended_tree" != "$new_tree"
expect_rc "case2: amend with content change refuses reuse" 1 "$r" rgs_pre_push_reuse_allowed

# Re-stamping the amended tree restores reuse.
git -C "$r" reset -q --soft HEAD~0 2>/dev/null || true
# Simulate pre-commit on the next commit: stage a change, record, commit.
printf 'pub fn one() -> u8 { 5 }\n' >"$r/src/lib.rs"
git -C "$r" add src/lib.rs
expect_rc "case2: rgs_record_pre_commit stamps the new tree" 0 "$r" rgs_record_pre_commit
git -C "$r" commit -q -m "change five"
expect_rc "case2: reuse allowed again after a fresh stamp" 0 "$r" rgs_pre_push_reuse_allowed

# ── Case 3: config hash change with the same tree => full gate ──────────────────────────────
r3="$tmp/r3"; new_repo "$r3"
printf '[package]\nname = "probe"\nversion = "0.1.0"\n' >"$r3/Cargo.toml"
printf 'pub fn x() {}\n' >"$r3/src/lib.rs"
commit_all "$r3" "base"
printf 'pub fn x() { }\n' >"$r3/src/lib.rs"
git -C "$r3" add src/lib.rs
expect_rc "case3: stamp written" 0 "$r3" rgs_record_pre_commit
git -C "$r3" commit -q -m "fmt change"
expect_rc "case3: reuse allowed before the config changes" 0 "$r3" rgs_pre_push_reuse_allowed
# Change an untracked shared-hook file the gate logic lives in; tree stays identical.
printf '#!/bin/bash\n# changed shared rust gate\n' >"$r3/.git/hooks/lib-rust-gate.sh"
check "case3: tree is unchanged" test "$(git -C "$r3" rev-parse 'HEAD^{tree}')" = "$(cd "$r3" && git rev-parse 'HEAD^{tree}')"
expect_rc "case3: changed rust-gate config hash refuses reuse (same tree)" 1 "$r3" rgs_pre_push_reuse_allowed
rm -f "$r3/.git/hooks/lib-rust-gate.sh"
expect_rc "case3: restoring the config hash restores reuse" 0 "$r3" rgs_pre_push_reuse_allowed
fail_after_case3=$fail

# ── Case 4: missing / malformed / mismatched stamp => full gate ─────────────────────────────
r4="$tmp/r4"; new_repo "$r4"
printf '[package]\nname = "probe"\nversion = "0.1.0"\n' >"$r4/Cargo.toml"
printf 'pub fn y() {}\n' >"$r4/src/lib.rs"
commit_all "$r4" "base"
expect_rc "case4: no stamp => reuse refused" 1 "$r4" rgs_pre_push_reuse_allowed
stamp4="$(cd "$r4" && rgs_stamp_path)"
printf 'only-one-field\n' >"$stamp4"
expect_rc "case4: one-field stamp refused" 1 "$r4" rgs_pre_push_reuse_allowed
printf 'aaa bbb ccc\n' >"$stamp4"
expect_rc "case4: three-field stamp refused" 1 "$r4" rgs_pre_push_reuse_allowed
printf 'aaa\nbbb\n' >"$stamp4"
expect_rc "case4: multi-line stamp refused" 1 "$r4" rgs_pre_push_reuse_allowed
printf '   \n' >"$stamp4"
expect_rc "case4: whitespace-only stamp refused" 1 "$r4" rgs_pre_push_reuse_allowed
rm -f "$stamp4"

# ── Case 5: partially staged tree writes no stamp ───────────────────────────────────────────
r5="$tmp/r5"; new_repo "$r5"
printf '[package]\nname = "probe"\nversion = "0.1.0"\n' >"$r5/Cargo.toml"
printf 'pub fn z() {}\n' >"$r5/src/lib.rs"
commit_all "$r5" "base"
printf 'pub fn z() { 1; }\n' >"$r5/src/lib.rs"
git -C "$r5" add src/lib.rs
printf 'pub fn z() { 2; }\n' >"$r5/src/lib.rs"   # index != work tree
expect_rc "case5: index != work tree => no stamp" 1 "$r5" rgs_record_pre_commit
stamp5="$(cd "$r5" && rgs_stamp_path)"
check "case5: no stamp file left behind" test ! -e "$stamp5"
git -C "$r5" add src/lib.rs                      # now index == work tree
expect_rc "case5: index == work tree => stamp written" 0 "$r5" rgs_record_pre_commit

# ── Case 6: non-rust staged set writes no stamp ─────────────────────────────────────────────
r6="$tmp/r6"; new_repo "$r6"
printf '[package]\nname = "probe"\nversion = "0.1.0"\n' >"$r6/Cargo.toml"
printf 'hello\n' >"$r6/README.md"
commit_all "$r6" "base"
printf 'hello again\n' >"$r6/README.md"
git -C "$r6" add README.md
expect_rc "case6: docs-only staged set writes no stamp" 1 "$r6" rgs_record_pre_commit

# ── Case 7: remote gate mode and root Python manifest refuse reuse ──────────────────────────
r7="$tmp/r7"; new_repo "$r7"
printf '[package]\nname = "probe"\nversion = "0.1.0"\n' >"$r7/Cargo.toml"
printf 'pub fn w() {}\n' >"$r7/src/lib.rs"
commit_all "$r7" "base"
printf 'pub fn w() { 1; }\n' >"$r7/src/lib.rs"
git -C "$r7" add src/lib.rs
expect_rc "case7: stamp written" 0 "$r7" rgs_record_pre_commit
git -C "$r7" commit -q -m "w"
expect_rc "case7: baseline reuse allowed" 0 "$r7" rgs_pre_push_reuse_allowed
rc=0
( cd "$r7" && CODING_GATE_RUST=remote rgs_pre_push_reuse_allowed ) >/dev/null 2>&1 || rc=$?
check "case7: CODING_GATE_RUST=remote refuses reuse" test "$rc" = "1"
rc=0
( cd "$r7" && CODING_GATE_RUST=1 rgs_pre_push_reuse_allowed ) >/dev/null 2>&1 || rc=$?
check "case7: CODING_GATE_RUST=1 refuses reuse" test "$rc" = "1"
rc=0
( cd "$r7" && CODING_GATE_RUST=local rgs_pre_push_reuse_allowed ) >/dev/null 2>&1 || rc=$?
check "case7: CODING_GATE_RUST=local allows reuse" test "$rc" = "0"
printf '[tool.ruff]\n' >"$r7/pyproject.toml"
expect_rc "case7: root pyproject.toml refuses reuse (push skips rust gate)" 1 "$r7" rgs_pre_push_reuse_allowed
rm -f "$r7/pyproject.toml"
expect_rc "case7: removing pyproject restores reuse" 0 "$r7" rgs_pre_push_reuse_allowed

# ── Case 8: link-shared-libs.sh stat-only fast path ─────────────────────────────────────────
if [ -f "$link_helper" ]; then
  r8="$tmp/r8"
  mkdir -p "$r8/.githooks"
  git -C "$r8" init -q
  git -C "$r8" config core.hooksPath .githooks
  for lib in lib-secret-scan.sh lib-rust-gate.sh lib-prepush-remote.sh prepush-remote-runner.sh; do
    echo "# stub $lib" >"$r8/.git/hooks/$lib"
  done
  printf '#!/bin/bash\nexit 0\n' >"$r8/.git/hooks/pre-commit"
  printf '#!/bin/bash\nexit 0\n' >"$r8/.git/hooks/pre-push"
  chmod +x "$r8/.git/hooks/pre-commit" "$r8/.git/hooks/pre-push"
  # shellcheck disable=SC1090
  ( cd "$r8" && . "$link_helper" && hg_link_shared_libs "$(git rev-parse --path-format=absolute --git-common-dir)" ) >/dev/null
  inode_of() { stat -f '%i' "$1" 2>/dev/null || stat -c '%i' "$1" 2>/dev/null; }
  before="$(inode_of "$r8/.githooks/lib-secret-scan.sh")"
  # shellcheck disable=SC1090
  ( cd "$r8" && . "$link_helper" && hg_link_shared_libs "$(git rev-parse --path-format=absolute --git-common-dir)" ) >/dev/null
  after="$(inode_of "$r8/.githooks/lib-secret-scan.sh")"
  check "case8: correct symlink is not rewritten (same inode)" test -n "$before" -a "$before" = "$after"
  check "case8: symlink still resolves" test -e "$r8/.githooks/lib-secret-scan.sh"
else
  bad "case8: link-shared-libs.sh missing"
fi

if [ "$fail_after_case1" -eq 0 ]; then
  ok "GATEFIX.10.1 matching tree+config reuses the pre-commit gate at push"
fi
if [ "$fail_after_case3" -eq "$fail_after_case1" ]; then
  ok "GATEFIX.10.2 changed tree or config re-runs the gate"
fi

echo "rust_gate_stamp: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
