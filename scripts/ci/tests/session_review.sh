#!/usr/bin/env bash
# @verify=sr.1 the review instrument reproduces its tables on a fixture
# @verify=sr2.1 --commands prints the command families, the exit codes, the refusal
#               follow-through and the sessions with no local gate run
# @verify=sr5.1 --inventory lists a declared skill with zero loads
# @verify=sr5.2 --inventory counts a malformed Agent dispatch (no subagent_type)
#
# `scripts/session-review.py` is the answer to three hand-written reviews over 7.6 GB: one
# command, the same tables, and a fixture that proves the counts rather than a prose claim. This
# fixture runs the self-test and pins the failure mode that matters -- an empty corpus must say so
# (exit 1), never print a clean report of zero sessions.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

out="$(python3 -I scripts/session-review.py --self-test)"
case "$out" in
  *"self-test OK"*) echo "ok: $out" ;;
  *) echo "FAIL: the instrument self-test did not pass: $out"; exit 1 ;;
esac

# The `--commands` tables are asserted by the self-test's own checks; this proves they reach the
# human report (a section that only exists in JSON is not the table a reviewer reads).
fixture="$(mktemp -d "${TMPDIR:-/tmp}/session-review-commands.XXXXXX")"
trap 'rm -rf "$empty" "$fixture" "$skills"' EXIT
cat >"$fixture/one.jsonl" <<'JSONL'
{"message": {"content": [{"type": "tool_use", "name": "Bash", "input": {"command": "gh pr checks 7"}}]}}
{"message": {"content": [{"type": "tool_result", "content": "Exit code 124"}]}}
{"message": {"content": [{"type": "tool_use", "name": "Bash", "input": {"command": "bash scripts/ci/gate-affected.sh"}}]}}
{"message": {"content": [{"type": "tool_use", "name": "Agent", "input": {}}]}}
JSONL
report="$(python3 -I scripts/session-review.py --root "$fixture" --commands)"
for section in "COMMAND FAMILIES" "EXIT CODES" "REFUSAL FOLLOW-THROUGH" "LOCAL GATE"; do
  case "$report" in
    *"== $section"*) ;;
    *) echo "FAIL: --commands printed no '$section' table"; exit 1 ;;
  esac
done
case "$report" in
  *"exit 124"*) ;;
  *) echo "FAIL: --commands did not report the non-zero exit code"; exit 1 ;;
esac
echo "ok: @verify=sr2.1 --commands prints its four tables"

# --inventory: a declared card with zero loads must still be listed, and a malformed dispatch
# counted, never dropped. The fixture transcript above carries no Skill load and one Agent call
# with no subagent_type.
skills="$(mktemp -d "${TMPDIR:-/tmp}/session-review-inventory.XXXXXX")"
mkdir -p "$skills/never-loaded"
printf 'fixture\n' >"$skills/never-loaded/SKILL.md"
inventory="$(python3 -I scripts/session-review.py --root "$fixture" --inventory \
  --skills-dir "$skills" --agents-dir "$skills")"
for needle in "SKILL INVENTORY" "0  never-loaded" "unknown subagent_type dispatches: 1"; do
  case "$inventory" in
    *"$needle"*) ;;
    *) echo "FAIL: --inventory did not print '$needle'"; exit 1 ;;
  esac
done
echo "ok: @verify=sr5.1 @verify=sr5.2 --inventory lists zero-load cards and unknown dispatches"

empty="$(mktemp -d "${TMPDIR:-/tmp}/session-review.XXXXXX")"
trap 'rm -rf "$empty"' EXIT
if python3 -I scripts/session-review.py --root "$empty" >/dev/null 2>&1; then
  echo "FAIL: an empty corpus must exit 1, not report zero sessions"
  exit 1
fi
echo "ok: an empty corpus exits 1 instead of reporting a clean zero"
echo "session_review: OK"
