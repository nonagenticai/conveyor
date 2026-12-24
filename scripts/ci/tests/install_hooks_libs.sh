#!/usr/bin/env bash
# Acceptance (#3005): @verify=HOOKLIB.1 @verify=HOOKLIB.2
# Fixture for scripts/install-hooks.sh linking the shared local-CI hook libraries into a fresh
# worktree. Self-contained: throwaway repos under a temp dir, no network, no real-repo config.
set -euo pipefail

# A git hook invocation injects GIT_DIR/GIT_INDEX_FILE etc.; clear them so the fixture's git
# commands never redirect into the caller's real checkout.
unset GIT_DIR GIT_INDEX_FILE GIT_WORK_TREE GIT_COMMON_DIR GIT_PREFIX

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
INSTALL="$ROOT/scripts/install-hooks.sh"

work="$(mktemp -d "${TMPDIR:-/tmp}/install-hooks-libs.XXXXXX")"
trap 'rm -rf "$work"' EXIT

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
has() {
  case "$1" in
    *"$2"*) return 0 ;;
    *) return 1 ;;
  esac
}

write_stub_libs() { # hooks_dir
  local hooks="$1"
  cat >"$hooks/lib-secret-scan.sh" <<'LIB'
#!/bin/bash
# Stub shared secret-scan library for the install-hooks fixture.
stub_secret_scan() {
  return 0
}
LIB
  cat >"$hooks/lib-rust-gate.sh" <<'LIB'
#!/bin/bash
# Stub shared Rust gate library for the install-hooks fixture.
LIB
  cat >"$hooks/lib-prepush-remote.sh" <<'LIB'
#!/bin/bash
# Stub shared pre-push remote library for the install-hooks fixture.
LIB
  cat >"$hooks/prepush-remote-runner.sh" <<'SH'
#!/bin/bash
# Stub pre-push remote runner for the install-hooks fixture.
exit 0
SH
  cat >"$hooks/pre-commit" <<'SH'
#!/bin/bash
# Stub shared pre-commit: mirrors the real hook's library resolution through
# `git rev-parse --git-path hooks`, which honours core.hooksPath.
set -uo pipefail
REPO_ROOT="$(git rev-parse --show-toplevel)"
cd "$REPO_ROOT" || exit 1
_SS_HOOKDIR="$(git rev-parse --git-path hooks 2>/dev/null || true)"
if [ -z "$_SS_HOOKDIR" ] || [ ! -d "$_SS_HOOKDIR" ]; then
  _SS_HOOKDIR="$(dirname "$0")"
fi
_SS_LIB="$_SS_HOOKDIR/lib-secret-scan.sh"
if [ ! -f "$_SS_LIB" ]; then
  echo "lib-secret-scan.sh missing from $_SS_HOOKDIR — commit NOT scanned" >&2
  exit 1
fi
. "$_SS_LIB"
stub_secret_scan || exit 1
printf 'ran\n' > "$REPO_ROOT/.stub-shared-precommit-ran"
exit 0
SH
  cat >"$hooks/pre-push" <<'SH'
#!/bin/bash
# Stub shared pre-push for the install-hooks fixture.
exit 0
SH
  chmod +x "$hooks/pre-commit" "$hooks/pre-push" "$hooks/prepush-remote-runner.sh"
}

make_fixture() { # repo_dir worktree_dir
  local repo="$1" wt="$2"
  git init -q "$repo"
  git -C "$repo" config user.name "Hook Fixture"
  git -C "$repo" config user.email "hook-fixture@example.invalid"
  git -C "$repo" config commit.gpgsign false
  git -C "$repo" config core.hooksPath .git/hooks

  mkdir -p "$repo/scripts" "$repo/.githooks"
  cp "$INSTALL" "$repo/scripts/install-hooks.sh"
  cp "$ROOT/.githooks/commit-msg" "$ROOT/.githooks/pre-commit" "$ROOT/.githooks/pre-push" \
    "$repo/.githooks/"
  chmod +x "$repo/.githooks/commit-msg" "$repo/.githooks/pre-commit" "$repo/.githooks/pre-push"
  git -C "$repo" add scripts/install-hooks.sh .githooks
  git -C "$repo" commit -q -s -m "fixture base"

  git -C "$repo" worktree add -q -b fixture-worktree "$wt"
  write_stub_libs "$repo/.git/hooks"
}

# ── HOOKLIB.1: fresh worktree gets the shared libs linked and a commit succeeds ──
repo1="$work/s1-repo"
wt1="$work/s1-wt"
make_fixture "$repo1" "$wt1"

rc=0
out="$(cd "$wt1" && bash scripts/install-hooks.sh 2>&1)" || rc=$?
s1_ready=1
if [ "$rc" -ne 0 ]; then
  bad "HOOKLIB.1: install-hooks exit 0 (got $rc: $out)"
  s1_ready=0
fi
for lib in lib-secret-scan.sh lib-rust-gate.sh lib-prepush-remote.sh prepush-remote-runner.sh; do
  if [ ! -f "$wt1/.githooks/$lib" ]; then
    bad "HOOKLIB.1: .githooks/$lib linked and resolvable"
    s1_ready=0
  fi
done
if ! has "$out" "linked shared hook libraries"; then
  bad "HOOKLIB.1: install-hooks printed the linked set (got: $out)"
  s1_ready=0
fi
# Idempotent second run.
rc2=0
out2="$(cd "$wt1" && bash scripts/install-hooks.sh 2>&1)" || rc2=$?
if [ "$rc2" -ne 0 ]; then
  bad "HOOKLIB.1: second install-hooks run is idempotent (rc=$rc2: $out2)"
  s1_ready=0
fi

if [ "$s1_ready" -eq 1 ]; then
  printf 'hello\n' >"$wt1/hello.txt"
  git -C "$wt1" add hello.txt
  crc=0
  cout="$(cd "$wt1" && git commit -s -m "fixture commit" 2>&1)" || crc=$?
  if [ "$crc" -ne 0 ]; then
    bad "HOOKLIB.1: commit in fresh worktree succeeds (rc=$crc: $cout)"
  elif [ ! -f "$wt1/.stub-shared-precommit-ran" ]; then
    bad "HOOKLIB.1: shared pre-commit resolved lib-secret-scan.sh and ran"
  elif ! has "$(cd "$wt1" && git config --local --get core.hooksPath)" ".githooks"; then
    bad "HOOKLIB.1: core.hooksPath set to .githooks"
  else
    ok "HOOKLIB.1"
  fi
fi

# ── HOOKLIB.2: a missing required shared library fails loudly ──
repo2="$work/s2-repo"
wt2="$work/s2-wt"
make_fixture "$repo2" "$wt2"
rm -f "$repo2/.git/hooks/lib-secret-scan.sh"

rc=0
out="$(cd "$wt2" && bash scripts/install-hooks.sh 2>&1)" || rc=$?
if [ "$rc" -eq 0 ]; then
  bad "HOOKLIB.2: install-hooks exits non-zero when lib-secret-scan.sh is missing"
elif ! has "$out" "lib-secret-scan.sh"; then
  bad "HOOKLIB.2: output names the missing library (got: $out)"
elif has "$out" "core.hooksPath=.githooks ("; then
  bad "HOOKLIB.2: install-hooks does not print success (got: $out)"
else
  ok "HOOKLIB.2"
fi

exit "$fail"
