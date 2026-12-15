#!/usr/bin/env bash
# design-pack-teardown.sh — the design-pack job's FINAL step (ci-public.yml, `if: always()`).
#
# WHY (#2378)
# -----------
# #2344 reaps a worker's PROCESS GROUP. Playwright launches chromium with `detached: true` on
# POSIX (playwright-core 1.62.1, `package/lib/coreBundle.js::launchProcess`), so the browser
# calls setsid and leads a NEW session: no process-group kill on the worker can reach it. A
# checker that receives the 300 s deadline's SIGTERM — or is killed with its group — never runs
# `browser.close()`, so the browser and its renderer/zygote/crashpad children survive the step.
# The GitHub runner then holds the job in "Complete job" until the job cap and concludes
# `cancelled` (measured 2026-12-12: run 48963029646, job `design-pack` 10:51:47 -> 11:26:47 =
# exactly 35m00s on a head that carries #2344; `checks-shard` was then SKIPPED and `checks`
# failed with `checks-shard did not run`).
#
# This step is the end-of-job backstop. It runs on the job's own ephemeral runner, so a sweep of
# the job's own processes is safe and correct. It kills exactly two classes and nothing else:
#
#   1. `node ... docs/design/scripts/check-*.cjs` — a surface or data checker still running.
#   2. chromium launched by the surfaces step — its Playwright profile is created under the
#      directory named by DESIGN_PACK_BROWSER_ROOT (the workflow sets the surfaces step's
#      TMPDIR to $RUNNER_TEMP and passes the same root here), so the match is scoped to THIS
#      job's browsers, never another session's.
#
# A matched PID is TERMed. When it leads its own process group (setsid makes pid == pgid for a
# detached browser), the whole group is TERMed too, so the browser's children die with it. A
# process still matching after a one-second grace is KILLed. The step NEVER signals its own
# process group or PID 1, and it exits 0 whether or not anything matched.
#
# Usage:
#   bash scripts/ci/design-pack-teardown.sh          # sweep this job's checkers and browsers
#   bash scripts/ci/design-pack-teardown.sh --list   # print matches; kill nothing
#
# Outside GitHub Actions the sweep refuses (exit 2): a developer box may host another session's
# Playwright browser. The test sets DESIGN_PACK_TEARDOWN_FORCE=1 with its own browser root.
set -uo pipefail

LIST_ONLY=0
for arg in "$@"; do
  case "$arg" in
    --list) LIST_ONLY=1 ;;
    *) echo "design-pack-teardown: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

# The two owned classes. A `.` is a wildcard in pgrep's ERE; the anchor is the distinctive path,
# so the one character of slack cannot reach an unrelated process (macOS pgrep rejects `[.]`).
CHECKER_RE='docs/design/scripts/check-[^ ]*cjs'
BROWSER_ROOT="${DESIGN_PACK_BROWSER_ROOT:-${TMPDIR:-/tmp}}"
BROWSER_ROOT="${BROWSER_ROOT%/}"
# Playwright names its temporary profile `playwright_chromiumdev_profile-XXXX` under os.tmpdir().
PROFILE_RE="$(printf '%s/playwright_chromiumdev_profile-' "$BROWSER_ROOT" | sed 's/[.[\*^$]/\\&/g')"

if [ "$LIST_ONLY" = 0 ] && [ "${GITHUB_ACTIONS:-}" != "true" ] && [ "${DESIGN_PACK_TEARDOWN_FORCE:-0}" != "1" ]; then
  echo "design-pack-teardown: refusing to sweep outside GitHub Actions (a local box may host another session's browser); --list is always allowed" >&2
  exit 2
fi

SELF_PGID="$(ps -o pgid= -p $$ 2>/dev/null | tr -d ' ')"

# match_pids — every live PID in the two owned classes. pgrep never reports itself.
match_pids() {
  {
    pgrep -f "$CHECKER_RE" 2>/dev/null || true
    pgrep -f "$PROFILE_RE" 2>/dev/null || true
  } | sort -un
}

describe() { ps -o args= -p "$1" 2>/dev/null | cut -c1-200; }

# A PID is ours to signal unless it is this script, PID 1, or this step's own process group.
owned_pgid() {
  local pid="$1" pgid
  [ "$pid" = "$$" ] && return 1
  [ "$pid" = "1" ] && return 1
  pgid="$(ps -o pgid= -p "$pid" 2>/dev/null | tr -d ' ')"
  [ -n "$pgid" ] || return 1
  [ "$pgid" = "$SELF_PGID" ] && return 1
  printf '%s\n' "$pgid"
}

terminated=0
for pid in $(match_pids); do
  pgid="$(owned_pgid "$pid")" || continue
  if [ "$LIST_ONLY" = 1 ]; then
    printf '%s %s %s\n' "$pid" "$pgid" "$(describe "$pid")"
    continue
  fi
  echo "design-pack-teardown: TERM pid=$pid pgid=$pgid $(describe "$pid")"
  kill -TERM "$pid" 2>/dev/null || true
  # A detached browser leads its own group: take the group, so renderers and crashpad die too.
  # A checker shares the worker's group (owned by #2344's reaper), so only its PID is signalled.
  if [ "$pid" = "$pgid" ]; then
    kill -TERM -- "-$pgid" 2>/dev/null || true
  fi
  terminated=$((terminated + 1))
done

[ "$LIST_ONLY" = 1 ] && exit 0

if [ "$terminated" -eq 0 ]; then
  echo "design-pack-teardown: no surviving checker or browser"
  exit 0
fi

sleep 1

# Second pass: everything still matching after SIGTERM is KILLed, under the same ownership rules.
killed=0
for pid in $(match_pids); do
  pgid="$(owned_pgid "$pid")" || continue
  echo "design-pack-teardown: KILL pid=$pid pgid=$pgid $(describe "$pid")"
  kill -KILL "$pid" 2>/dev/null || true
  if [ "$pid" = "$pgid" ]; then
    kill -KILL -- "-$pgid" 2>/dev/null || true
  fi
  killed=$((killed + 1))
done

echo "design-pack-teardown: done (terminated=$terminated, killed=$killed)"
exit 0
