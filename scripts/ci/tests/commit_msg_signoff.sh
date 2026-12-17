#!/usr/bin/env bash
# Fixture matrix for .githooks/commit-msg and scripts/install-hooks.sh, in a throwaway repo.
#
# @verify=CIGUARD.3 the hook refuses a message with no Signed-off-by trailer
# @verify=CIGUARD.4 the installer sets and verifies core.hooksPath, and a signed commit lands
#
# The real checkout's git config is never touched: the hook and the installer are copied into a
# temporary repository and exercised there.
set -euo pipefail

REPO="$(git rev-parse --show-toplevel)"
# git exports GIT_DIR/GIT_INDEX_FILE/GIT_WORK_TREE to hook processes. When this fixture runs
# from pre-commit, those would redirect every `git -C "$tmp"` below at the real checkout —
# committing its index and writing its config. Shed them before touching the throwaway repo.
unset GIT_DIR GIT_INDEX_FILE GIT_WORK_TREE GIT_COMMON_DIR GIT_OBJECT_DIRECTORY GIT_PREFIX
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

git -C "$tmp" init -q
git -C "$tmp" config user.email test@example.invalid
git -C "$tmp" config user.name "test"
git -C "$tmp" config commit.gpgsign false
mkdir -p "$tmp/.githooks" "$tmp/scripts"
cp "$REPO/.githooks/commit-msg" "$tmp/.githooks/commit-msg"
cp "$REPO/.githooks/pre-commit" "$tmp/.githooks/pre-commit"
cp "$REPO/.githooks/pre-push" "$tmp/.githooks/pre-push"
cp "$REPO/scripts/install-hooks.sh" "$tmp/scripts/install-hooks.sh"
chmod +x "$tmp/.githooks/commit-msg" "$tmp/.githooks/pre-commit" "$tmp/.githooks/pre-push" "$tmp/scripts/install-hooks.sh"

# ---- CIGUARD.4: the installer sets and reads back core.hooksPath ---------------------------
if ( cd "$tmp" && bash scripts/install-hooks.sh >"$tmp/install.out" 2>&1 ); then
  check "CIGUARD.4 installer exits 0" "yes" "yes"
else
  check "CIGUARD.4 installer exits 0" "yes" "no"
fi
configured="$(git -C "$tmp" config --local --get core.hooksPath || true)"
check "CIGUARD.4 core.hooksPath" ".githooks" "$configured"
if [ -x "$tmp/.githooks/commit-msg" ]; then
  check "CIGUARD.4 hook is executable" "yes" "yes"
else
  check "CIGUARD.4 hook is executable" "yes" "no"
fi

# A signed commit is the baseline the refusal case must leave untouched.
if ( cd "$tmp" && git commit --allow-empty -q -s -m "signed base" ); then
  check "CIGUARD.4 signed commit lands" "yes" "yes"
else
  check "CIGUARD.4 signed commit lands" "yes" "no"
fi
base="$(git -C "$tmp" rev-parse HEAD)"

# ---- CIGUARD.3: an unsigned message is refused and the tree does not move ------------------
if ( cd "$tmp" && git commit --allow-empty -q -m "no sign-off" 2>"$tmp/err" ); then
  check "CIGUARD.3 unsigned commit refused" "yes" "no"
else
  check "CIGUARD.3 unsigned commit refused" "yes" "yes"
fi
after="$(git -C "$tmp" rev-parse HEAD)"
check "CIGUARD.3 HEAD unchanged" "$base" "$after"
if grep -q "git commit -s" "$tmp/err"; then
  check "CIGUARD.3 refusal names git commit -s" "yes" "yes"
else
  check "CIGUARD.3 refusal names git commit -s" "yes" "no"
fi

# A trailer written by hand in the message body is as valid as `-s`.
if ( cd "$tmp" && git commit --allow-empty -q -m "signed by hand" -m "Signed-off-by: test <test@example.invalid>" ); then
  check "CIGUARD.3 a hand-written trailer lands" "yes" "yes"
else
  check "CIGUARD.3 a hand-written trailer lands" "yes" "no"
fi

echo "commit_msg_signoff: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
