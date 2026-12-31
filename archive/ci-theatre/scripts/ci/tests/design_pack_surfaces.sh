#!/usr/bin/env bash
# design_pack_surfaces.sh — the `--surfaces` launcher must not leave a process behind.
#
# @verify=dp-surfaces.1 — a failing surface check cannot leave a child alive past the launcher.
# @verify=dp-surfaces.2 — the two checkers that used to skip cleanup on failure close it instead.
# @verify=dp-surfaces.3 — a checker that never exits is killed at the per-checker deadline, the
#   launcher returns non-zero, and the failure names it in the output.
#
# DEFECT (measured 2026-12-12, run 48911390407): "the pack's surfaces" failed in 1m53s and the
# job then sat in "Complete job" for 26m34s until the 30-minute cap cancelled the run, hiding
# the real step-8 failure. A child the failing check left alive held the job open. The launcher
# now runs each worker in its own process group and TERM/KILLs the group on every exit path.
# This fixture proves the before/after on the real launcher: without the fix the fixture's child
# survives; with it the child is gone. (Proven manually: the same fixture left pid alive under
# the pre-fix design-pack.sh and is reaped by the fixed one.)
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT" || exit 1
pass=0; fail=0
chk() {
  if [ "$2" = "$3" ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL [$1] want='$3' got='$2'"; fi
}

tmp="$(mktemp -d "${TMPDIR:-/tmp}/dp-surfaces.XXXXXX")"
cleanup() {
  local f p
  for f in "$tmp"/*.pid; do
    [ -f "$f" ] || continue
    p="$(cat "$f" 2>/dev/null || true)"
    [ -n "$p" ] && kill -KILL "$p" 2>/dev/null || true
  done
  rm -rf "$tmp"
}
trap cleanup EXIT

# The failing surface check: starts a long-lived child in the worker's process group (stand-in
# for a server, a browser driver or a browser helper), records its pid, and exits non-zero
# without reaping it — exactly what a checker does when an assertion throws before its cleanup.
cat >"$tmp/survivor.sh" <<'FIX'
#!/usr/bin/env bash
sleep 300 &
printf '%s\n' "$!" >"$PIDFILE"
exit 1
FIX
chmod +x "$tmp/survivor.sh"
survivor="bash $tmp/survivor.sh"

# One launcher pass in a clean shell (sourcing design-pack.sh sets -euo pipefail). The commands
# are captured and the positional parameters cleared before sourcing: design-pack.sh parses the
# caller's "$@" for its mode, so leftover args would make it exit 2 ("unknown argument").
run_pool() { # $1=pidfile  $2..=commands; prints the launcher's exit code
  local pf="$1"; shift
  local rc=0
  env PIDFILE="$pf" DESIGN_PACK_JOBS="${DESIGN_PACK_JOBS:-2}" DESIGN_PACK_LIB_ONLY=1 \
    bash -c 'cmds=("$@"); set --; source scripts/ci/design-pack.sh; run_parallel_list surfaces "${cmds[@]}"' _ "$@" \
    >/dev/null 2>&1 || rc=$?
  printf '%s\n' "$rc"
}

# Same pass, keeping the launcher's output (stdout+stderr) so the failure text can be asserted.
run_pool_capture() { # $1=outfile  $2=pidfile  $3..=commands; prints the launcher's exit code
  local of="$1" pf="$2"; shift 2
  local rc=0
  env PIDFILE="$pf" DESIGN_PACK_JOBS="${DESIGN_PACK_JOBS:-2}" \
    DESIGN_PACK_CHECK_TIMEOUT="${DESIGN_PACK_CHECK_TIMEOUT:-300}" DESIGN_PACK_LIB_ONLY=1 \
    bash -c 'cmds=("$@"); set --; source scripts/ci/design-pack.sh; run_parallel_list surfaces "${cmds[@]}"' _ "$@" \
    >"$of" 2>&1 || rc=$?
  printf '%s\n' "$rc"
}

# Bounded wait so a reaped child is not mistaken for a survivor between SIGKILL and reaping.
alive_after() { # $1=pidfile; prints yes | no | missing
  local pid; pid="$(cat "$1" 2>/dev/null || true)"
  [ -n "$pid" ] || { printf 'missing\n'; return; }
  for _ in $(seq 1 25); do
    if kill -0 "$pid" 2>/dev/null; then sleep 0.2; else printf 'no\n'; return; fi
  done
  printf 'yes\n'
}

# dp-surfaces.1 — a failing worker exits non-zero AND leaves no child alive.
rc="$(run_pool "$tmp/fail.pid" "$survivor")"
chk "dp-surfaces.1 a failing worker exits non-zero" "$([ "$rc" -ne 0 ] && echo yes || echo no)" "yes"
chk "dp-surfaces.1 no child survives a failing worker" "$(alive_after "$tmp/fail.pid")" "no"

# dp-surfaces.1 — a passing worker still exits zero (the fix must not break the pool).
chk "dp-surfaces.1 a passing worker exits zero" "$(run_pool "$tmp/ok.pid" "true")" "0"

# dp-surfaces.1 — one failure does not stop the others (drain-and-report) and still exits 1.
rc="$(run_pool "$tmp/mixed.pid" "true" "$survivor" "true")"
chk "dp-surfaces.1 a mixed pool exits non-zero" "$([ "$rc" -ne 0 ] && echo yes || echo no)" "yes"
chk "dp-surfaces.1 no child survives a mixed pool" "$(alive_after "$tmp/mixed.pid")" "no"

# dp-surfaces.3 — the measured hang (run 48936495079: 28m35s, `completed_at: null`, cancelled):
# a checker that never exits must be killed at the per-checker deadline, not held until the job
# timeout. The stub records its pid and then blocks; the test scales the deadline down to 2s so
# the assertion runs in seconds.
cat >"$tmp/hang.sh" <<'FIX'
#!/usr/bin/env bash
printf '%s\n' "$$" >"$PIDFILE"
echo "hang stub started"
exec sleep 60
FIX
chmod +x "$tmp/hang.sh"
hang="bash $tmp/hang.sh"

hang_start=$SECONDS
rc="$(DESIGN_PACK_CHECK_TIMEOUT=2 run_pool_capture "$tmp/hang.out" "$tmp/hang.pid" "$hang")"
hang_el=$((SECONDS - hang_start))
chk "dp-surfaces.3 a hanging checker makes the launcher non-zero" "$([ "$rc" -ne 0 ] && echo yes || echo no)" "yes"
chk "dp-surfaces.3 the deadline fires in seconds, not the job timeout" "$([ "$hang_el" -lt 30 ] && echo yes || echo no)" "yes"
chk "dp-surfaces.3 the failure names the checker" \
  "$(grep -qF "$tmp/hang.sh" "$tmp/hang.out" && echo yes || echo no)" "yes"
chk "dp-surfaces.3 the failure names the timeout and its deadline" \
  "$(grep -qF 'TIMEOUT after 2s' "$tmp/hang.out" && echo yes || echo no)" "yes"
chk "dp-surfaces.3 the killed checker is reaped" "$(alive_after "$tmp/hang.pid")" "no"

# dp-surfaces.2 — the two checkers that skipped cleanup on failure now close the browser (and,
# for the game surfaces, the stub server) before exiting. Playwright launches the browser
# `detached` in its own process group, so it is the one survivor the script reaper cannot reach.
chk "dp-surfaces.2 check-studio closes the browser on failure" \
  "$(grep -cF 'await browser.close()' docs/design/scripts/check-studio.cjs)" "2"
chk "dp-surfaces.2 check-studio's catch is async" \
  "$(grep -cF ').catch(async (e) => {' docs/design/scripts/check-studio.cjs)" "1"
chk "dp-surfaces.2 check-game-surfaces closes the browser on failure" \
  "$(grep -cF 'await browser.close()' docs/design/scripts/check-game-surfaces.cjs)" "2"
chk "dp-surfaces.2 check-game-surfaces closes the stub server on failure" \
  "$(grep -cF 'server.close(resolve)' docs/design/scripts/check-game-surfaces.cjs)" "2"

echo "design_pack_surfaces test: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
