#!/usr/bin/env bash
# Fixture matrix for .githooks/commit-msg and scripts/install-hooks.sh, in a throwaway repo.
#
# @verify=CIGUARD.3 the hook refuses a message with no Signed-off-by trailer
# @verify=CIGUARD.4 the installer sets and verifies core.hooksPath, and a signed commit lands
#
# The real checkout's git config is never touched: the hook and the installer are copied into a
# temporary repository and exercised there.
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
# A git hook runs with the outer repository's GIT_DIR/GIT_INDEX_FILE exported (a linked
# worktree exports an absolute GIT_DIR). `git -C "$tmp"` alone still reads those variables and
# would commit to the real checkout's branch. Scrub the outer repository's git environment for
# every command that targets the throwaway repo.
tgit() {
  env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE -u GIT_COMMON_DIR \
      -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES git -C "$tmp" "$@"
}
tmp="$(mktemp -d "${TMPDIR:-/tmp}/commit-msg-signoff.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

pass=0
fail=0
check() { # name expected actual
  if [ "$2" = "$3" ]; then
    printf 'PASS %s\n' "$1"
    pass=$((pass + 1))
  else
    printf 'FAIL %s expected=%s got=%s\n' "$1" "$2" "$3"
    fail=$((fail + 1))
  fi
}

tgit init -q
tgit config user.email test@example.invalid
tgit config user.name "test"
tgit config commit.gpgsign false
mkdir -p "$tmp/.githooks" "$tmp/scripts"
cp "$REPO/.githooks/commit-msg" "$tmp/.githooks/commit-msg"
cp "$REPO/.githooks/pre-commit" "$tmp/.githooks/pre-commit"
cp "$REPO/.githooks/pre-push" "$tmp/.githooks/pre-push"
cp "$REPO/scripts/install-hooks.sh" "$tmp/scripts/install-hooks.sh"
chmod +x "$tmp/.githooks/commit-msg" "$tmp/.githooks/pre-commit" "$tmp/.githooks/pre-push" "$tmp/scripts/install-hooks.sh"

# ---- CIGUARD.4: the installer sets and reads back core.hooksPath ---------------------------
if ( cd "$tmp" && env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE -u GIT_COMMON_DIR bash scripts/install-hooks.sh >"$tmp/install.out" 2>&1 ); then
  check "CIGUARD.4 installer exits 0" "yes" "yes"
else
  check "CIGUARD.4 installer exits 0" "yes" "no"
fi
configured="$(tgit config --local --get core.hooksPath || true)"
check "CIGUARD.4 core.hooksPath" ".githooks" "$configured"
if [ -x "$tmp/.githooks/commit-msg" ]; then
  check "CIGUARD.4 hook is executable" "yes" "yes"
else
  check "CIGUARD.4 hook is executable" "yes" "no"
fi

# A signed commit is the baseline the refusal case must leave untouched.
if ( tgit commit --allow-empty -q -s -m "signed base" ); then
  check "CIGUARD.4 signed commit lands" "yes" "yes"
else
  check "CIGUARD.4 signed commit lands" "yes" "no"
fi
base="$(tgit rev-parse HEAD)"

# ---- CIGUARD.3: an unsigned message is refused and the tree does not move ------------------
if ( tgit commit --allow-empty -q -m "no sign-off" 2>"$tmp/err" ); then
  check "CIGUARD.3 unsigned commit refused" "yes" "no"
else
  check "CIGUARD.3 unsigned commit refused" "yes" "yes"
fi
after="$(tgit rev-parse HEAD)"
check "CIGUARD.3 HEAD unchanged" "$base" "$after"
if grep -q "git commit -s" "$tmp/err"; then
  check "CIGUARD.3 refusal names git commit -s" "yes" "yes"
else
  check "CIGUARD.3 refusal names git commit -s" "yes" "no"
fi

# A trailer written by hand in the message body is as valid as `-s`.
if ( tgit commit --allow-empty -q -m "signed by hand" -m "Signed-off-by: test <test@example.invalid>" ); then
  check "CIGUARD.3 a hand-written trailer lands" "yes" "yes"
else
  check "CIGUARD.3 a hand-written trailer lands" "yes" "no"
fi

echo "commit_msg_signoff: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
