#!/usr/bin/env bash
# gate_affected_fixes.sh — regression fixture for the two local pre-PR gate fixes:
# changed_consts skips digits inside string constants, and --self-test uses its own temp dir.
#
# @verify=GATEAFF.5 changed_consts treats a &str constant's digits as a value, not numeric
#   constants, so a SHA pin change cannot select unrelated tests; the self-test carries the case.
# @verify=GATEAFF.6 gate-affected --self-test never deletes the caller's .gate-tmp, so a nested
#   self-test (keybind_gap_content_estate) cannot wipe an enclosing gate's check log mid-run.
#
# Usage: bash scripts/ci/tests/gate_affected_fixes.sh [GATEAFF.5|GATEAFF.6|all]
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all | GATEAFF.5 | GATEAFF.6) ;;
  *)
    echo "usage: bash scripts/ci/tests/gate_affected_fixes.sh [GATEAFF.5|GATEAFF.6|all]" >&2
    exit 2
    ;;
esac

pass=0
fail=0
ok() { pass=$((pass + 1)); echo "ok: $1"; }
bad() { fail=$((fail + 1)); echo "FAIL: $1" >&2; }

mutdir="$(mktemp -d "${TMPDIR:-/tmp}/gate-affected-fixes.XXXXXX")"
sentinel_dir="$ROOT/.gate-tmp"
sentinel="$sentinel_dir/gate-selftest-sentinel"
cleanup() {
  rm -f "$sentinel" 2>/dev/null || true
  rmdir "$sentinel_dir" 2>/dev/null || true
  rm -rf "$mutdir"
}
trap cleanup EXIT

strip_lines() { # <source> <dest> <needle...> — write a copy without lines containing any needle
  local src="$1" dest="$2"
  shift 2
  python3 -I - "$src" "$dest" "$@" <<'PY'
import sys

src, dest = sys.argv[1], sys.argv[2]
needles = sys.argv[3:]
kept = []
for line in open(src, encoding="utf-8"):
    if any(needle in line for needle in needles):
        continue
    kept.append(line)
open(dest, "w", encoding="utf-8").writelines(kept)
PY
}

if [ "$only" = "all" ] || [ "$only" = "GATEAFF.5" ]; then
  out="$(bash scripts/ci/gate-affected.sh --self-test 2>&1)"
  rc=$?
  if [ "$rc" -eq 0 ] && grep -q 'gate-affected self-test: passed=35 failed=0' <<<"$out"; then
    ok "GATEAFF.5 gate-affected --self-test passes with the string-constant case"
  else
    bad "GATEAFF.5 gate-affected --self-test rc=$rc out=$(tail -3 <<<"$out" | tr '\n' ' ')"
  fi
  mut="$mutdir/gate-affected-no-string-skip.sh"
  strip_lines "$ROOT/scripts/ci/gate-affected.sh" "$mut" \
    'if (trimmed ~ /^[bcr]?#*"/) next' \
    'if (pt ~ /^[bcr]?#*"/) next'
  out="$(bash "$mut" --self-test 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ] && grep -q 'string constant digits are not numeric constants' <<<"$out"; then
    ok "GATEAFF.5 mutation control: without the string-constant skip the self-test fails naming the case"
  else
    bad "GATEAFF.5 mutation control rc=$rc out=$(tail -3 <<<"$out" | tr '\n' ' ')"
  fi
fi

if [ "$only" = "all" ] || [ "$only" = "GATEAFF.6" ]; then
  mkdir -p "$sentinel_dir"
  : > "$sentinel"
  bash scripts/ci/gate-affected.sh --self-test >/dev/null 2>&1
  rc=$?
  if [ "$rc" -eq 0 ] && [ -f "$sentinel" ]; then
    ok "GATEAFF.6 gate-affected --self-test preserves the caller's .gate-tmp sentinel"
  else
    bad "GATEAFF.6 gate-affected --self-test rc=$rc sentinel_present=$([ -f "$sentinel" ] && echo yes || echo no)"
  fi
  mkdir -p "$sentinel_dir"
  : > "$sentinel"
  # Reproduce main's shared-dir layout: drop the self-test's private temp dir AND the per-PID
  # CHECK_TMP (branch #3332's structural fix). Then the EXIT trap removes the caller's .gate-tmp.
  mut="$mutdir/gate-affected-shared-tmp.sh"
  strip_lines "$ROOT/scripts/ci/gate-affected.sh" "$mut" \
    'CHECK_TMP="$(mktemp -d "${TMPDIR:-/tmp}/gate-affected-selftest.XXXXXX")"'
  python3 -I - "$mut" <<'PY'
import sys

path = sys.argv[1]
text = open(path, encoding="utf-8").read()
needle = 'CHECK_TMP="$PWD/.gate-tmp/gate-$$"'
assert needle in text, "per-PID CHECK_TMP line not found"
text = text.replace(needle, 'CHECK_TMP="$PWD/.gate-tmp"', 1)
open(path, "w", encoding="utf-8").write(text)
PY
  bash "$mut" --self-test >/dev/null 2>&1
  rc=$?
  if [ ! -f "$sentinel" ]; then
    ok "GATEAFF.6 mutation control: without the private temp dir and per-PID CHECK_TMP the self-test deletes the caller's .gate-tmp"
  else
    bad "GATEAFF.6 mutation control sentinel survived (rc=$rc) — fixture does not catch the shared-tmp bug"
  fi
fi

echo "gate_affected_fixes: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
