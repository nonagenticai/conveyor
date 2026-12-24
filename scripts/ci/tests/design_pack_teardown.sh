#!/usr/bin/env bash
# design_pack_teardown.sh — #2378: the design-pack job's final step kills a detached survivor.
#
# The measured failure: run 48963029646 (PR #2371), job `design-pack` started 10:51:47 and
# completed 11:26:47 — exactly 35m00s, the job cap — although the head carries #2344's
# process-group reaper, the 15-minute surfaces step timeout and the inner `timeout 780`.
# Playwright launches chromium `detached` (setsid), so the browser is in its own session and
# every group kill on the worker misses it. The job's final `if: always()` step is the backstop.
#
# This test drives the real teardown script against real setsid survivors:
#   1. a survivor outlives the worker's process-group kill (the #2344 reaper's act) — the bug;
#   2. the teardown kills the survivor — the step's effect;
#   3. a sweep with nothing to kill exits 0 — the step never reds a green job;
#   4. the workflow's LAST design-pack step is `if: always()` and runs the script — the wiring.
# The teardown scopes its class matches to the run's own root (DESIGN_PACK_ROOT / browser root),
# so another session's process of the same class must never be listed or killed here: the test
# plants a FOREIGN checker and browser decoy and asserts they stay unseen and alive throughout.
#
# @verify=dp-teardown.1 — a setsid survivor outlives the worker-group kill; the teardown kills it.
# @verify=dp-teardown.2 — no match: the teardown kills nothing and exits 0.
# @verify=dp-teardown.3 — the job's last step carries `if: always()` and runs the teardown.
# @verify=dp-teardown.4 — the surfaces step runs the teardown in its own shell before it exits.
# @verify=GATEFIX.5.1 — foreign checkers and browsers of the same class are never listed or killed
# @verify=GATEFIX.5.2 — a sweep with nothing owned to kill exits 0
#
# Usage: bash scripts/ci/tests/design_pack_teardown.sh [GATEFIX.5.1|GATEFIX.5.2]
set -uo pipefail

WANT="${1:-}"
case "$WANT" in
  ""|GATEFIX.5.1|GATEFIX.5.2) ;;
  *) echo "design_pack_teardown: unknown argument: $WANT" >&2; exit 2 ;;
esac
want() { [ -z "$WANT" ] || [ "$WANT" = "$1" ]; }

ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT" || exit 1
TEARDOWN=scripts/ci/design-pack-teardown.sh
pass=0; fail=0
chk() {
  if [ "$2" = "$3" ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL [$1] want='$3' got='$2'"; fi
}

TMP_ROOT="$(mktemp -d "${TMPDIR:-/tmp}/design-pack-teardown.XXXXXX")"
FOREIGN_ROOT="$(mktemp -d "${TMPDIR:-/tmp}/design-pack-foreign.XXXXXX")"
BROWSER_ROOT="$TMP_ROOT/browsers"
mkdir -p "$BROWSER_ROOT"
# The teardown scopes its matches to the caller's root: this test plays that caller.
export DESIGN_PACK_ROOT="$TMP_ROOT"
export DESIGN_PACK_BROWSER_ROOT="$BROWSER_ROOT"
pidfiles=("$TMP_ROOT/checker.pid" "$TMP_ROOT/browser.pid" \
          "$TMP_ROOT/foreign_checker.pid" "$TMP_ROOT/foreign_browser.pid")
cleanup() {
  local f
  for f in "${pidfiles[@]}"; do
    [ -s "$f" ] && kill -KILL "$(cat "$f")" 2>/dev/null || true
  done
  rm -rf "$TMP_ROOT" "$FOREIGN_ROOT"
}
trap cleanup EXIT

# start_detached ARGV0 PIDFILE — a process in a NEW SESSION (setsid), exactly what Playwright's
# `detached: true` does to chromium. Its argv is the only marker the teardown may match.
start_detached() {
  local argv0="$1" pidfile="$2" _
  rm -f "$pidfile"
  if command -v setsid >/dev/null 2>&1; then
    setsid bash -c 'echo $$ >"$1"; exec -a "$2" sleep 120' _ "$pidfile" "$argv0" &
  else
    python3 - "$argv0" "$pidfile" <<'PY' &
import os, sys
argv0, pidfile = sys.argv[1], sys.argv[2]
os.setsid()
with open(pidfile, "w") as fh:
    fh.write(str(os.getpid()))
os.execvp("sleep", [argv0, "120"])
PY
  fi
  for _ in $(seq 1 50); do
    [ -s "$pidfile" ] && return 0
    sleep 0.1
  done
  return 1
}

wait_dead() {
  local p="$1" _
  for _ in $(seq 1 40); do
    kill -0 "$p" 2>/dev/null || return 0
    sleep 0.1
  done
  return 1
}

# A FOREIGN session's checker and browser of the SAME two classes, carrying a different tmp root
# and cwd. The teardown must never list or kill them.
FOREIGN_CHECKER_ARGV0="node $FOREIGN_ROOT/docs/design/scripts/check-foreign.cjs"
FOREIGN_BROWSER_ARGV0="$FOREIGN_ROOT/browsers/playwright_chromiumdev_profile-foreign"
(
  cd "$FOREIGN_ROOT" || exit 1
  start_detached "$FOREIGN_CHECKER_ARGV0" "$TMP_ROOT/foreign_checker.pid"
  start_detached "$FOREIGN_BROWSER_ARGV0" "$TMP_ROOT/foreign_browser.pid"
) >/dev/null 2>&1 &
fworker=$!
wait "$fworker" 2>/dev/null || true
foreign_checker="$(cat "$TMP_ROOT/foreign_checker.pid" 2>/dev/null || true)"
foreign_browser="$(cat "$TMP_ROOT/foreign_browser.pid" 2>/dev/null || true)"
chk "the foreign checker decoy was started" "$([ -n "$foreign_checker" ] && echo yes)" "yes"
chk "the foreign browser decoy was started" "$([ -n "$foreign_browser" ] && echo yes)" "yes"
chk "the foreign checker decoy is alive before the test" \
  "$(kill -0 "$foreign_checker" 2>/dev/null && echo alive || echo dead)" "alive"
chk "the foreign browser decoy is alive before the test" \
  "$(kill -0 "$foreign_browser" 2>/dev/null && echo alive || echo dead)" "alive"

# The sweep is scoped to our root; it must not see the foreign decoys of the same class.
pre="$(bash "$TEARDOWN" --list 2>/dev/null)"
chk "no checker or browser owned by our root is alive before the test" "$pre" ""

if want GATEFIX.5.2; then
pre52="$fail"
# dp-teardown.2: nothing to kill is a clean, silent no-op — even with foreign decoys alive.
out="$(DESIGN_PACK_TEARDOWN_FORCE=1 bash "$TEARDOWN" 2>&1)"; rc=$?
chk "a sweep with nothing to kill exits 0" "$rc" "0"
chk "a sweep with nothing to kill says so" \
  "$(printf '%s\n' "$out" | grep -c 'no surviving checker or browser' || true)" "1"
chk "the foreign checker decoy survives a sweep with nothing of ours to kill" \
  "$(kill -0 "$foreign_checker" 2>/dev/null && echo alive || echo dead)" "alive"
chk "the foreign browser decoy survives a sweep with nothing of ours to kill" \
  "$(kill -0 "$foreign_browser" 2>/dev/null && echo alive || echo dead)" "alive"
if [ "$fail" = "$pre52" ] && [ "$pre52" = 0 ]; then
  echo "ok: GATEFIX.5.2 a sweep with nothing owned to kill exits 0 and leaves foreign decoys alive"
else
  echo "FAIL: GATEFIX.5.2 a sweep with nothing owned to kill must exit 0 and leave foreign decoys alive"
fi
fi

if want GATEFIX.5.1; then
pre51="$fail"
# dp-teardown.1: two detached survivors — one checker-class, one browser-class — started inside
# a worker process group, then the reaper's own act: TERM the worker's group. Both must survive.
# Their argv carries this run's TMP_ROOT so the teardown owns them.
CHECKER_ARGV0="node $TMP_ROOT/docs/design/scripts/check-teardown-fixture.cjs"
BROWSER_ARGV0="$BROWSER_ROOT/playwright_chromiumdev_profile-fixture"
set -m
(
  start_detached "$CHECKER_ARGV0" "$TMP_ROOT/checker.pid"
  start_detached "$BROWSER_ARGV0" "$TMP_ROOT/browser.pid"
) >/dev/null 2>&1 &
worker=$!
set +m
wait "$worker" 2>/dev/null || true
kill -TERM -- "-$worker" 2>/dev/null || true

checker="$(cat "$TMP_ROOT/checker.pid" 2>/dev/null || true)"
browser="$(cat "$TMP_ROOT/browser.pid" 2>/dev/null || true)"
chk "the checker survivor was started" "$([ -n "$checker" ] && echo yes)" "yes"
chk "the browser survivor was started" "$([ -n "$browser" ] && echo yes)" "yes"
chk "the checker survivor outlives the worker process-group kill" \
  "$(kill -0 "$checker" 2>/dev/null && echo alive || echo dead)" "alive"
chk "the browser survivor outlives the worker process-group kill" \
  "$(kill -0 "$browser" 2>/dev/null && echo alive || echo dead)" "alive"

listed="$(bash "$TEARDOWN" --list 2>/dev/null)"
chk "the list shows our checker survivor" \
  "$(printf '%s\n' "$listed" | grep -c "^$checker " || true)" "1"
chk "the list shows our browser survivor" \
  "$(printf '%s\n' "$listed" | grep -c "^$browser " || true)" "1"
chk "the list hides the foreign checker decoy" \
  "$(printf '%s\n' "$listed" | grep -c "^$foreign_checker " || true)" "0"
chk "the list hides the foreign browser decoy" \
  "$(printf '%s\n' "$listed" | grep -c "^$foreign_browser " || true)" "0"

DESIGN_PACK_TEARDOWN_FORCE=1 bash "$TEARDOWN" >/dev/null 2>&1; rc=$?
chk "the teardown exits 0" "$rc" "0"
chk "the teardown kills the detached checker survivor" \
  "$(wait_dead "$checker" && echo dead || echo alive)" "dead"
chk "the teardown kills the detached browser survivor" \
  "$(wait_dead "$browser" && echo dead || echo alive)" "dead"
chk "the foreign checker decoy survives the sweep" \
  "$(kill -0 "$foreign_checker" 2>/dev/null && echo alive || echo dead)" "alive"
chk "the foreign browser decoy survives the sweep" \
  "$(kill -0 "$foreign_browser" 2>/dev/null && echo alive || echo dead)" "alive"
if [ "$fail" = "$pre51" ] && [ "$pre51" = 0 ]; then
  echo "ok: GATEFIX.5.1 foreign checkers and browsers of the same class are never listed or killed; only this run's survivors are listed and killed"
else
  echo "FAIL: GATEFIX.5.1 owned survivors were not isolated from foreign decoys"
fi
fi

if [ -z "$WANT" ]; then
# dp-teardown.3: the wiring. The LAST step of the design-pack job always runs the teardown.
wf=.github/workflows/ci-public.yml
job="$(awk '/^  design-surfaces:$/ {on=1; next} on && /^  [a-z][a-z0-9-]*:$/ {exit} on' "$wf")"
chk "the design-surfaces job was found" "$([ -n "$job" ] && echo yes)" "yes"
chk "the job's last step is the teardown" \
  "$(printf '%s\n' "$job" | grep -E '^      - name:' | tail -1)" \
  "      - name: kill a surviving surface checker and its detached browser"
last="$(printf '%s\n' "$job" | sed -n '/^      - name: kill a surviving surface checker/,$p')"
chk "the last step always runs" \
  "$(printf '%s\n' "$last" | grep -cx '        if: always()' || true)" "1"
chk "the last step runs the teardown script" \
  "$(printf '%s\n' "$last" | grep -cx '        run: bash scripts/ci/design-pack-teardown.sh' || true)" "1"

# dp-teardown.4: the surfaces step runs the teardown in ITS OWN shell before it exits, so the
# teardown is reachable even when a detached browser holds the step's stdout open. On job
# 150649880258 the surfaces summary printed at 13:39:27Z yet step 8 was still in_progress at the
# 14:03:22Z cap; step 9 (the `if: always()` backstop above) only runs AFTER step 8, so it never ran.
surfaces="$(printf '%s\n' "$job" | sed -n '/^      - name: the pack.s surfaces/,/^      - name: kill a surviving surface checker/p')"
chk "the surfaces step was found" "$([ -n "$surfaces" ] && echo yes)" "yes"
chk "the surfaces step captures the driver exit code" \
  "$(printf '%s\n' "$surfaces" | grep -cF 'timeout --signal=TERM --kill-after=60 780 bash scripts/ci/design-pack.sh --surfaces || rc=$?' || true)" "1"
chk "the surfaces step always runs the teardown in the same shell" \
  "$(printf '%s\n' "$surfaces" | grep -cxF '          bash scripts/ci/design-pack-teardown.sh || true' || true)" "1"
chk "the surfaces step exits with the captured code" \
  "$(printf '%s\n' "$surfaces" | grep -cxF '          exit "$rc"' || true)" "1"

fi

echo "design_pack_teardown test: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
