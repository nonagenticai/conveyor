#!/usr/bin/env bash
# hook_lib_link.sh — regression test for .githooks/link-shared-libs.sh.
#
# The helper links the machine-installed secret-scan / rust-gate libraries from
# <git-common-dir>/hooks/ into the directory core.hooksPath resolves to, so a fresh
# work tree of this repo gates correctly with no per-work-tree install step, and it
# refuses when a required library is missing from everywhere the chained hook looks
# (a scan that did not run is not a clean scan).
#
# Each case builds a throwaway git repo under a temp dir: its .git/hooks/ plays the
# common-dir hook directory (stub libraries + stub executable shared hooks), and the
# helper runs with cwd = the repo root, exactly as the tracked hooks do.
#
# NOT wired into scripts/ci/early-gate.sh: that file is owned by a concurrent lane
# (the install_hooks fixture wiring). Wiring this in is a one-line check_fixture
# addition plus two fixture-list entries once that lane closes. Run it directly:
#   bash scripts/ci/tests/hook_lib_link.sh
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
repo_root="$(cd "$here/../../.." && pwd)"
helper="$repo_root/.githooks/link-shared-libs.sh"
if [ ! -f "$helper" ]; then
  echo "hook_lib_link: helper not found at $helper" >&2
  exit 1
fi

pass=0
fail=0
ok() { pass=$((pass + 1)); echo "ok: $1"; }
bad() { fail=$((fail + 1)); echo "FAIL: $1" >&2; }
check() { # check <description> <cmd...>
  local desc="$1"; shift
  if "$@"; then ok "$desc"; else bad "$desc"; fi
}
check_not() { # check_not <description> <cmd...>
  local desc="$1"; shift
  if ! "$@"; then ok "$desc"; else bad "$desc"; fi
}

tmp="$(mktemp -d "${TMPDIR:-/tmp}/hook-lib-link.XXXXXX")"
# Physical path: git reports --git-common-dir canonicalised (/var → /private/var on macOS),
# and the symlink targets must be compared against what git actually reports.
tmp="$(cd "$tmp" && pwd -P)"
trap 'rm -rf "$tmp"' EXIT

# make_repo <dir> — throwaway git repo with core.hooksPath=.githooks.
make_repo() {
  local d="$1"
  mkdir -p "$d/.githooks"
  git -C "$d" init -q
  git -C "$d" config core.hooksPath .githooks
}

# stub_shared <repo> — stub shared hooks + libraries in <repo>/.git/hooks/ (the
# common dir for a repo with no linked worktrees).
stub_shared() {
  local d="$1" lib
  for lib in lib-secret-scan.sh lib-rust-gate.sh lib-prepush-remote.sh prepush-remote-runner.sh; do
    echo "# stub $lib" > "$d/.git/hooks/$lib"
  done
  printf '#!/bin/bash\nexit 0\n' > "$d/.git/hooks/pre-commit"
  printf '#!/bin/bash\nexit 0\n' > "$d/.git/hooks/pre-push"
  chmod +x "$d/.git/hooks/pre-commit" "$d/.git/hooks/pre-push"
}

# run_helper <repo> — source the helper and run it with cwd = repo root.
# Prints RC=0/RC=1 and, on refusal, the MISSING lines the caller would show.
run_helper() {
  local d="$1"
  (
    cd "$d"
    # shellcheck disable=SC1090
    . "$helper"
    if hg_link_shared_libs "$(git rev-parse --path-format=absolute --git-common-dir)"; then
      echo "RC=0"
    else
      echo "RC=1"
      echo "MISSING:${HG_MISSING}"
    fi
  )
}

# ── Case 1: no shared hook installed (fresh clone) — no-op, nothing linked ──────────
r="$tmp/c1"; make_repo "$r"
out="$(run_helper "$r")"
check "case1: no shared hook installed returns 0 (no-op)" test "$out" = "RC=0"
check_not "case1: nothing linked into .githooks/" test -e "$r/.githooks/lib-secret-scan.sh"

# ── Case 2: shared hooks + libraries present — symlinks created, targets correct ────
r="$tmp/c2"; make_repo "$r"; stub_shared "$r"
out="$(run_helper "$r")"
check "case2: returns 0" test "$out" = "RC=0"
for lib in lib-secret-scan.sh lib-rust-gate.sh lib-prepush-remote.sh prepush-remote-runner.sh; do
  check "case2: $lib linked as a symlink to the common dir" \
    test "$(readlink "$r/.githooks/$lib")" = "$r/.git/hooks/$lib"
done

# ── Case 3: idempotent — a second run changes nothing and still returns 0 ───────────
out="$(run_helper "$r")"
check "case3: second run returns 0" test "$out" = "RC=0"
check "case3: symlink still valid" test -e "$r/.githooks/lib-secret-scan.sh"

# ── Case 4: a regular-file library is kept, never replaced (the shared-root case) ───
r="$tmp/c4"; make_repo "$r"; stub_shared "$r"
printf 'KEEP\n' > "$r/.githooks/lib-secret-scan.sh"
out="$(run_helper "$r")"
check "case4: returns 0" test "$out" = "RC=0"
check_not "case4: regular file was not replaced by a symlink" test -L "$r/.githooks/lib-secret-scan.sh"
check "case4: regular file content preserved" grep -q KEEP "$r/.githooks/lib-secret-scan.sh"

# ── Case 5: required library missing from everywhere — refuse, and say which ────────
r="$tmp/c5"; make_repo "$r"; stub_shared "$r"
rm -f "$r/.git/hooks/lib-secret-scan.sh"
out="$(run_helper "$r")"
first_line="$(printf '%s\n' "$out" | head -1)"
rest="$(printf '%s\n' "$out" | tail -n +2)"
check "case5: refuses (RC=1)" test "$first_line" = "RC=1"
if printf '%s' "$rest" | grep -q lib-secret-scan.sh; then
  ok "case5: HG_MISSING names lib-secret-scan.sh"
else
  bad "case5: HG_MISSING names lib-secret-scan.sh"
fi

# ── Case 6: lib-rust-gate.sh is required only in a Rust repository ──────────────────
r="$tmp/c6"; make_repo "$r"; stub_shared "$r"
rm -f "$r/.git/hooks/lib-rust-gate.sh"
touch "$r/Cargo.toml"
out="$(run_helper "$r")"
first_line="$(printf '%s\n' "$out" | head -1)"
rest="$(printf '%s\n' "$out" | tail -n +2)"
check "case6: Rust repo without the rust lib refuses (RC=1)" test "$first_line" = "RC=1"
if printf '%s' "$rest" | grep -q lib-rust-gate.sh; then
  ok "case6: HG_MISSING names lib-rust-gate.sh"
else
  bad "case6: HG_MISSING names lib-rust-gate.sh"
fi
rm -f "$r/Cargo.toml"
out="$(run_helper "$r")"
check "case6: non-Rust repo with the same state returns 0" test "$out" = "RC=0"

# ── Case 7: a dangling symlink is refreshed, not left broken ────────────────────────
r="$tmp/c7"; make_repo "$r"; stub_shared "$r"
run_helper "$r" >/dev/null
ln -sfn "$tmp/does-not-exist" "$r/.githooks/lib-secret-scan.sh"
out="$(run_helper "$r")"
check "case7: returns 0 after refresh" test "$out" = "RC=0"
check "case7: symlink now resolves into the common dir" \
  test "$(readlink "$r/.githooks/lib-secret-scan.sh")" = "$r/.git/hooks/lib-secret-scan.sh"

# ── Case 8: the link target follows core.hooksPath, it is not hard-coded ────────────
r="$tmp/c8"; mkdir -p "$r/.hooks-alt"
git -C "$r" init -q
git -C "$r" config core.hooksPath .hooks-alt
stub_shared "$r"
out="$(run_helper "$r")"
check "case8: returns 0" test "$out" = "RC=0"
check "case8: libraries linked into the hooksPath directory (.hooks-alt/)" \
  test "$(readlink "$r/.hooks-alt/lib-secret-scan.sh")" = "$r/.git/hooks/lib-secret-scan.sh"

echo "hook_lib_link: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
