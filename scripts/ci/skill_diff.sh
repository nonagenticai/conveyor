#!/usr/bin/env bash
# Does this diff touch the skill/agent set? (#2017)
#
# `gate-affected.sh` runs `scripts/check-skills.py --check` only when the diff touches a skill or
# an agent: the check scans the whole tree, so on a crate-only diff it would be a constant-cost
# guess rather than a statement about the change. Kept as its own file so the predicate is a
# fixture (`scripts/ci/tests/skills_contract.sh`) rather than an untested `grep` inline in the gate.
#
# `CLAUDE.md` is part of the set (#2032): it carries the Roles and Agents indexes, and a diff
# that drops a row is the drift this check exists to catch.
#
# Usage: scripts/ci/skill_diff.sh [BASE HEAD]     # default: origin/main HEAD
# Exit 0 when the diff touches `.claude/skills/**`, `.claude/agents/**` or `CLAUDE.md`, 1 otherwise.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
BASE="${1:-origin/main}"
HEAD="${2:-HEAD}"
# Not a pipe into grep -q: under pipefail that reads a match in a long list as no match.
changed="$(git diff --name-only --no-renames "$BASE...$HEAD")"
grep -qE '^(\.claude/(skills|agents)/|CLAUDE\.md$)' <<<"$changed"
