#!/usr/bin/env bash
# Prove the skill contract is wired into the diff gate (#2017).
#
# Two assertions, both needed:
#  1. the predicate `scripts/ci/skill_diff.sh` is false on a crate-only diff and true on a
#     `.claude/skills` diff — measured in a throwaway git repository, so it tests the predicate
#     rather than a copy of it;
#  2. `gate-affected.sh` calls it and fails the gate on its result — a structural assertion,
#     because running the whole gate here would compile the workspace.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

git init -q "$tmp/repo"
git -C "$tmp/repo" config user.email test@example.com
git -C "$tmp/repo" config user.name test
mkdir -p "$tmp/repo/scripts" "$tmp/repo/crates/a/src" "$tmp/repo/.claude/skills/x"
cp scripts/ci/skill_diff.sh "$tmp/repo/scripts/skill_diff.sh"
echo "fn main() {}" > "$tmp/repo/crates/a/src/lib.rs"
git -C "$tmp/repo" add -A
git -C "$tmp/repo" commit -qm base
base="$(git -C "$tmp/repo" rev-parse HEAD)"

# A crate-only diff is not a skill diff.
echo "// change" >> "$tmp/repo/crates/a/src/lib.rs"
git -C "$tmp/repo" commit -qam crate
if bash "$tmp/repo/scripts/skill_diff.sh" "$base" HEAD >/dev/null 2>&1; then
  bad "a crate-only diff was classified as a skill diff"
else
  ok "a crate-only diff is not a skill diff"
fi

# A skill diff is, and an agent diff is.
base="$(git -C "$tmp/repo" rev-parse HEAD)"
echo "body" > "$tmp/repo/.claude/skills/x/SKILL.md"
git -C "$tmp/repo" add -A && git -C "$tmp/repo" commit -qm skill
if (cd "$tmp/repo" && bash scripts/skill_diff.sh "$base" HEAD); then
  ok "a .claude/skills diff is a skill diff"
else
  bad "a .claude/skills diff was not classified as a skill diff"
fi

base="$(git -C "$tmp/repo" rev-parse HEAD)"
mkdir -p "$tmp/repo/.claude/agents"
echo "body" > "$tmp/repo/.claude/agents/worker.md"
git -C "$tmp/repo" add -A && git -C "$tmp/repo" commit -qm agent
if (cd "$tmp/repo" && bash scripts/skill_diff.sh "$base" HEAD); then
  ok "a .claude/agents diff is a skill diff"
else
  bad "a .claude/agents diff was not classified as a skill diff"
fi

# The gate calls the predicate and fails on the check, not merely logs it.
if grep -q 'scripts/ci/skill_diff.sh' scripts/ci/gate-affected.sh; then
  ok "gate-affected.sh calls the predicate"
else
  bad "gate-affected.sh does not call scripts/ci/skill_diff.sh"
fi
if grep -A3 'skill_diff.sh' scripts/ci/gate-affected.sh | grep -q 'check-skills.py --check || failed=1'; then
  ok "gate-affected.sh fails the gate on the skill check"
else
  bad "gate-affected.sh does not fail the gate on the skill check"
fi

if [ "$fail" -ne 0 ]; then
  echo "skills_contract: FAILED"
  exit 1
fi
echo "skills_contract: OK"
