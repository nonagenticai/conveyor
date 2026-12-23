#!/usr/bin/env bash
# gate-nextest-split.sh — fan out a heavy nextest run across count partitions with bounded
# concurrency and a per-attempt timeout (issue #3332).
#
# Check 2b of gate-affected.sh runs the whole affected test closure in one `nextest run`;
# conveyor-actions::integration alone is ~2672 tests / ~8128 s. CI already shards with
# `--partition count:K/N` (see .github/workflows/ci-public.yml checks-shard), so this helper:
#
#   1. lists the selected tests once with `nextest list --message-format json` (run-only flags
#      such as --no-tests are stripped: `nextest list` rejects them);
#   2. splits every heavy binary — more than 200 tests, or any binary with >= N tests when the
#      total exceeds 500 — into N `--partition count:k/N` attempts filtered by
#      `-E 'binary_id(=...)'`; all light binaries run once together in one filtered attempt;
#   3. runs at most --jobs attempts at a time, each under a per-attempt --timeout; on any test
#      failure the remaining attempts are killed and the helper exits 1; on a timeout the child
#      process group is killed and the helper exits 124 (not a test verdict).
#
# When the list is cheap (no binary is split) the original `nextest run <args>` is run unchanged.
# Nothing is compiled here; nextest reuses the existing build.
#
# Exit codes: 0 all attempts passed; 1 a test attempt failed; 2 usage/tooling error;
#             124 per-attempt timeout expired (not a test verdict).
#
# List formats understood: cargo-nextest 0.9.x's single JSON document
#   {"rust-build-meta": ..., "test-count": N, "rust-suites": {"<binary-id>": {"binary-id": ...,
#     "testcases": {"<name>": {"ignored": ..., "filter-match": {"status": "matches"}}}}}}
# and newline-delimited JSON objects carrying "binary_id" (with "test_count", "tests" or
# "testcases"). Non-JSON lines (cargo diagnostics) are ignored.
#
# Compatible with bash 3.2 (macOS /bin/bash): no associative arrays, no mapfile, no `wait -n`.
# Deliberately no `set -e`/`set -u`: bash 3.2 errors when expanding an empty array under
# `set -u`, and the poll/wait loop must inspect each attempt's exit code rather than abort.

usage() {
  cat >&2 <<'EOF'
usage: gate-nextest-split.sh --nextest <path-or-command> [--partitions N] [--jobs J]
                             [--timeout SECONDS] -- <nextest args...>
EOF
}

NEXTEST=""
PARTITIONS=4
JOBS=2
TIMEOUT=2400

while [ $# -gt 0 ]; do
  case "$1" in
    --nextest)     [ $# -ge 2 ] || { usage; echo "gate-nextest-split: --nextest needs a value" >&2; exit 2; }; NEXTEST="$2"; shift 2 ;;
    --nextest=*)   NEXTEST="${1#--nextest=}"; shift ;;
    --partitions)  [ $# -ge 2 ] || { usage; echo "gate-nextest-split: --partitions needs a value" >&2; exit 2; }; PARTITIONS="$2"; shift 2 ;;
    --partitions=*) PARTITIONS="${1#--partitions=}"; shift ;;
    --jobs)        [ $# -ge 2 ] || { usage; echo "gate-nextest-split: --jobs needs a value" >&2; exit 2; }; JOBS="$2"; shift 2 ;;
    --jobs=*)      JOBS="${1#--jobs=}"; shift ;;
    --timeout)     [ $# -ge 2 ] || { usage; echo "gate-nextest-split: --timeout needs a value" >&2; exit 2; }; TIMEOUT="$2"; shift 2 ;;
    --timeout=*)   TIMEOUT="${1#--timeout=}"; shift ;;
    -h|--help)     usage; exit 0 ;;
    --)            shift; break ;;
    *)             usage; echo "gate-nextest-split: unknown argument: $1" >&2; exit 2 ;;
  esac
done

ARGS=("$@")

[ -n "$NEXTEST" ] || { usage; echo "gate-nextest-split: --nextest is required" >&2; exit 2; }
for pair in "partitions:$PARTITIONS" "jobs:$JOBS" "timeout:$TIMEOUT"; do
  name="${pair%%:*}"
  val="${pair#*:}"
  case "$val" in
    ''|*[!0-9]*) echo "gate-nextest-split: --${name} must be a positive integer (got '$val')" >&2; exit 2 ;;
  esac
  if [ "$val" -lt 1 ]; then
    echo "gate-nextest-split: --${name} must be a positive integer (got '$val')" >&2
    exit 2
  fi
done

# `--nextest` is a path to cargo-nextest (/path/cargo-nextest) or a command ("cargo nextest",
# "cargo-nextest", "cargo"). Avoid doubling the `nextest` subcommand token.
# shellcheck disable=SC2206
NEXTEST_WORDS=( $NEXTEST )
NW=${#NEXTEST_WORDS[@]}
if [ "$NW" -eq 0 ]; then
  usage; echo "gate-nextest-split: --nextest is required" >&2; exit 2
fi
if [ "${NEXTEST_WORDS[$((NW - 1))]}" = "nextest" ]; then
  NEXTEST_PREFIX=("${NEXTEST_WORDS[@]}")
else
  NEXTEST_PREFIX=("${NEXTEST_WORDS[@]}" nextest)
fi

WORK="$(mktemp -d "${TMPDIR:-/tmp}/gate-nextest-split.XXXXXX")" || {
  echo "gate-nextest-split: mktemp failed" >&2; exit 2;
}
if [ "$WORK" = "${WORK%/gate-nextest-split.*}" ] || [ -z "$WORK" ]; then
  echo "gate-nextest-split: mktemp returned an unexpected path: $WORK" >&2; exit 2
fi

# Per-attempt timeout implementation: GNU coreutils timeout (Linux `timeout`, macOS `gtimeout`)
# runs the command in its own process group and sends the configured signal to that group, so a
# timed-out attempt cannot leave test processes behind. Without it, fall back to a perl alarm
# wrapper that puts the child in its own process group and kills that group on timeout.
TIMEOUT_BIN=""
if [ "${GATE_NEXTEST_SPLIT_TIMEOUT_IMPL:-auto}" != "perl" ]; then
  if command -v timeout >/dev/null 2>&1; then
    TIMEOUT_BIN="$(command -v timeout)"
  elif command -v gtimeout >/dev/null 2>&1; then
    TIMEOUT_BIN="$(command -v gtimeout)"
  fi
fi
USE_TIMEOUT_BIN=0
if [ -n "$TIMEOUT_BIN" ]; then USE_TIMEOUT_BIN=1; fi

PERL_TIMEOUT_CODE='use strict; use warnings; my $timeout = shift @ARGV; my $pid = fork(); die "gate-nextest-split: fork failed: $!\n" unless defined $pid; if ($pid == 0) { setpgrp(0, 0); exec @ARGV or do { print STDERR "gate-nextest-split: exec failed: $!\n"; exit 127; }; } my $done = 0; my $reap = sub { my ($limit, $fail_status) = @_; my $i = 0; while ($i < $limit) { my $w = waitpid($pid, 1); exit $fail_status if $w == $pid || $w == -1; select(undef, undef, undef, 0.05); $i++; } kill "KILL", -$pid; waitpid($pid, 0); exit $fail_status; }; $SIG{ALRM} = sub { $done = 1; kill "TERM", -$pid; $reap->(40, 124); }; $SIG{TERM} = sub { kill "TERM", -$pid; $reap->(10, 143); }; $SIG{INT} = sub { kill "INT", -$pid; waitpid($pid, 0); exit 130; }; alarm $timeout; my $r = waitpid($pid, 0); alarm 0; exit 124 if $done; my $st = $?; if ($r == -1 || $st == -1) { exit 1; } if (($st & 127) != 0) { exit 128 + ($st & 127); } exit($st >> 8);'
if [ "$USE_TIMEOUT_BIN" -eq 0 ]; then
  if ! command -v perl >/dev/null 2>&1; then
    echo "gate-nextest-split: neither timeout/gtimeout nor perl is available for --timeout" >&2
    exit 2
  fi
fi

# Run a command under the per-attempt timeout, capturing combined output into $1.
run_foreground() {
  local out="$1"; shift
  if [ "$USE_TIMEOUT_BIN" -eq 1 ]; then
    "$TIMEOUT_BIN" -k 10 "$TIMEOUT" "$@" >"$out" 2>&1
  else
    perl -e "$PERL_TIMEOUT_CODE" "$TIMEOUT" "$@" >"$out" 2>&1
  fi
}

# Run a command under the per-attempt timeout, streaming output through inherited fds.
run_streaming() {
  if [ "$USE_TIMEOUT_BIN" -eq 1 ]; then
    "$TIMEOUT_BIN" -k 10 "$TIMEOUT" "$@"
  else
    perl -e "$PERL_TIMEOUT_CODE" "$TIMEOUT" "$@"
  fi
}

# ── argument split: user filterset(s), run args, and list-safe args ─────────────────────────
# -E/--filterset expressions are extracted from the run args so the per-binary filter can be
# intersected with them as one expression (rather than relying on repeated -E semantics).
USER_FILTERS=()
BASE_ARGS=()
i=0
while [ "$i" -lt "${#ARGS[@]}" ]; do
  a="${ARGS[$i]}"
  case "$a" in
    -E|--filterset)
      if [ $((i + 1)) -lt "${#ARGS[@]}" ]; then
        USER_FILTERS+=("${ARGS[$((i + 1))]}")
        i=$((i + 2))
      else
        echo "gate-nextest-split: $a needs a filterset value" >&2
        exit 2
      fi
      ;;
    --filterset=*)
      USER_FILTERS+=("${a#--filterset=}")
      i=$((i + 1))
      ;;
    -E=*)
      USER_FILTERS+=("${a#-E=}")
      i=$((i + 1))
      ;;
    -E?*)
      USER_FILTERS+=("${a#-E}")
      i=$((i + 1))
      ;;
    *)
      BASE_ARGS+=("$a")
      i=$((i + 1))
      ;;
  esac
done

# `nextest list` rejects run-only flags (measured: `--no-tests` is an "unexpected argument" on
# cargo-nextest 0.9.150). Drop them (and their values / =forms) from the list invocation only.
LIST_ARGS=()
i=0
while [ "$i" -lt "${#ARGS[@]}" ]; do
  a="${ARGS[$i]}"
  case "$a" in
    --no-tests|--test-threads|-j|--jobs|--retries|--flaky-result|--max-fail|--debugger|--tracer|--stress-count|--stress-duration|--failure-output|--success-output|--status-level|--final-status-level|--partition|--slow-timeout|--leak-timeout|--message-format|-T)
      i=$((i + 2))
      ;;
    --no-tests=*|--test-threads=*|--jobs=*|--retries=*|--flaky-result=*|--max-fail=*|--debugger=*|--tracer=*|--stress-count=*|--stress-duration=*|--failure-output=*|--success-output=*|--status-level=*|--final-status-level=*|--partition=*|--slow-timeout=*|--leak-timeout=*|--message-format=*)
      i=$((i + 1))
      ;;
    -j[0-9]*|-T?*)
      i=$((i + 1))
      ;;
    --fail-fast|--ff|--no-fail-fast|--nff|--no-capture|--no-output-indent|--no-run)
      i=$((i + 1))
      ;;
    *)
      LIST_ARGS+=("$a")
      i=$((i + 1))
      ;;
  esac
done

# --run-ignored mode decides whether ignored tests count toward a binary's runnable total.
RUN_IGNORED="default"
i=0
while [ "$i" -lt "${#ARGS[@]}" ]; do
  a="${ARGS[$i]}"
  case "$a" in
    --run-ignored)
      RUN_IGNORED="${ARGS[$((i + 1))]:-default}"
      i=$((i + 2))
      ;;
    --run-ignored=*)
      RUN_IGNORED="${a#--run-ignored=}"
      i=$((i + 1))
      ;;
    *)
      i=$((i + 1))
      ;;
  esac
done

# Escape a binary id for the filterset equality matcher (nextest filterset reference: \\, \), \,, \/).
filterset_binary_id() {
  local bid="$1"
  bid="${bid//\\/\\\\}"
  bid="${bid//)/\\)}"
  bid="${bid//,/\\,}"
  bid="${bid//\//\\/}"
  printf 'binary_id(=%s)' "$bid"
}

# Intersect $1 with every user filterset expression (nextest uses `&` for intersection).
combine_filter() {
  local ours="$1" expr="" f
  for f in "${USER_FILTERS[@]}"; do
    if [ -z "$expr" ]; then
      expr="($f)"
    else
      expr="$expr & ($f)"
    fi
  done
  if [ -n "$expr" ]; then
    expr="$expr & ($ours)"
  else
    expr="$ours"
  fi
  printf '%s' "$expr"
}

# ── state for cleanup / task pool ───────────────────────────────────────────────────────────
NUM_TASKS=0
STATE=()
WRAPPER_PID=()
TASK_PID_FILE=()
TASK_OUT=()
TASK_LABEL=()
TASK_PREFIX=()
TASK_FILTER=()
TASK_PARTITION=()
ACTIVE_KILL_PIDS=()
STARTED=0

kill_remaining() {
  local i tpid pidfile
  i=0
  while [ "$i" -lt "$NUM_TASKS" ]; do
    if [ "${STATE[$i]:-0}" = "1" ]; then
      pidfile="$WORK/task-$i.pid"
      tpid=""
      if [ -s "$pidfile" ]; then tpid="$(cat "$pidfile" 2>/dev/null)"; fi
      if [ -z "$tpid" ]; then
        sleep 0.1
        if [ -s "$pidfile" ]; then tpid="$(cat "$pidfile" 2>/dev/null)"; fi
      fi
      if [ -n "$tpid" ]; then
        if [ "$USE_TIMEOUT_BIN" -eq 1 ]; then
          kill -TERM "-$tpid" 2>/dev/null
        else
          kill -TERM "$tpid" 2>/dev/null
        fi
        ACTIVE_KILL_PIDS[$i]="$tpid"
      fi
    fi
    i=$((i + 1))
  done
  sleep 0.2
  i=0
  while [ "$i" -lt "$NUM_TASKS" ]; do
    if [ "${STATE[$i]:-0}" = "1" ]; then
      tpid="${ACTIVE_KILL_PIDS[$i]:-}"
      # The perl wrapper traps TERM and kills its own child process group; only the GNU
      # timeout process group is force-killed here (KILLing perl itself would orphan its child).
      if [ -n "$tpid" ] && [ "$USE_TIMEOUT_BIN" -eq 1 ]; then
        kill -KILL "-$tpid" 2>/dev/null
      fi
    fi
    i=$((i + 1))
  done
  # Wait for the wrapper subshells to write their status files and exit, so nothing writes into
  # the work directory after cleanup removes it.
  i=0
  while [ "$i" -lt "$NUM_TASKS" ]; do
    if [ "${STATE[$i]:-0}" = "1" ] && [ -n "${WRAPPER_PID[$i]:-}" ]; then
      wait "${WRAPPER_PID[$i]}" 2>/dev/null
    fi
    i=$((i + 1))
  done
}

cleanup() {
  if [ -n "${WORK:-}" ] && [ -d "$WORK" ]; then
    NUM_TASKS="${NUM_TASKS:-0}"
    kill_remaining
    rm -rf "$WORK"
  fi
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# ── list the selected tests (one nextest invocation, captured) ──────────────────────────────
list_file="$WORK/list.json"
run_foreground "$list_file" "${NEXTEST_PREFIX[@]}" list --message-format json "${LIST_ARGS[@]}"
lrc=$?
if [ "$lrc" -eq 124 ]; then
  echo "gate-nextest-split: TIMEOUT after ${TIMEOUT}s on nextest list (not a test verdict)" >&2
  exit 124
fi
if [ "$lrc" -ne 0 ]; then
  cat "$list_file" >&2
  echo "gate-nextest-split: nextest list failed (exit $lrc)" >&2
  exit 1
fi

# Parse per-binary runnable test counts. Handles cargo-nextest 0.9.x's single JSON document
# (rust-suites -> binary-id -> testcases, kebab-case) and newline-delimited JSON lines with
# binary_id/test_count/tests. Non-JSON output lines are ignored.
PARSED="$(python3 - "$list_file" "$RUN_IGNORED" <<'PY'
import json
import sys

path = sys.argv[1]
run_ignored = sys.argv[2] if len(sys.argv) > 2 else "default"

try:
    with open(path, "r", encoding="utf-8", errors="replace") as fh:
        data = fh.read()
except OSError:
    sys.exit(1)

counts = {}
order = []


def add(bid, n):
    if not bid:
        return
    if bid not in counts:
        counts[bid] = 0
        order.append(bid)
    counts[bid] += n


def count_suite(obj):
    # Explicit per-suite count (NDJSON form) is authoritative when present.
    for key in ("test_count", "test-count", "testCount"):
        val = obj.get(key)
        if isinstance(val, int) and not isinstance(val, bool):
            return val
    testcases = obj.get("testcases")
    if isinstance(testcases, dict):
        n = 0
        for case in testcases.values():
            if not isinstance(case, dict):
                n += 1
                continue
            fm = case.get("filter-match")
            if fm is None:
                fm = case.get("filter_match")
            if isinstance(fm, dict):
                status = fm.get("status")
                if status is not None and status != "matches":
                    continue
            if case.get("ignored") is True and run_ignored == "default":
                continue
            n += 1
        return n
    tests = obj.get("tests")
    if isinstance(tests, list):
        n = 0
        for case in tests:
            if isinstance(case, dict) and case.get("ignored") is True and run_ignored == "default":
                continue
            n += 1
        return n
    return 0


def handle_obj(obj):
    if not isinstance(obj, dict):
        return False
    suites = obj.get("rust-suites")
    if suites is None:
        suites = obj.get("rust_suites")
    if isinstance(suites, dict):
        found = False
        for key, suite in suites.items():
            if not isinstance(suite, dict):
                continue
            if suite.get("status") in ("skipped", "skipped-default-filter"):
                continue
            bid = suite.get("binary-id") or suite.get("binary_id") or key
            add(bid, count_suite(suite))
            found = True
        return found
    bid = obj.get("binary-id") or obj.get("binary_id") or obj.get("binaryId")
    if bid:
        add(bid, count_suite(obj))
        return True
    # Defensive: a map of binary-id -> suite object.
    found = False
    for key, val in obj.items():
        if isinstance(val, dict):
            sub = val.get("binary-id") or val.get("binary_id") or val.get("binaryId")
            if sub:
                add(sub, count_suite(val))
                found = True
    return found


parsed = False
try:
    doc = json.loads(data)
except Exception:
    doc = None
if doc is not None:
    parsed = handle_obj(doc)
if not parsed:
    for line in data.splitlines():
        line = line.strip()
        if not line:
            continue
        try:
            obj = json.loads(line)
        except Exception:
            continue
        if handle_obj(obj):
            parsed = True

if parsed:
    for bid in order:
        sys.stdout.write("%d\t%s\n" % (counts[bid], bid))
PY
)"
prc=$?
if [ "$prc" -ne 0 ]; then
  echo "gate-nextest-split: failed to parse nextest list output (python3 exit $prc)" >&2
  exit 1
fi

BIN_COUNTS=()
BIN_IDS=()
TOTAL=0
while IFS=$'\t' read -r c bid; do
  [ -n "$bid" ] || continue
  case "$c" in ''|*[!0-9]*) continue ;; esac
  BIN_COUNTS+=("$c")
  BIN_IDS+=("$bid")
  TOTAL=$((TOTAL + c))
done <<EOF
$PARSED
EOF

# Cheap case: no binaries parsed, no runnable tests, or nothing heavy enough to split — run the
# original nextest invocation unchanged.
run_plain() {
  run_streaming "${NEXTEST_PREFIX[@]}" run "${ARGS[@]}"
  local rc=$?
  if [ "$rc" -eq 124 ]; then
    echo "gate-nextest-split: TIMEOUT after ${TIMEOUT}s on nextest run (not a test verdict)"
    return 124
  fi
  if [ "$rc" -eq 0 ]; then
    return 0
  fi
  return 1
}

if [ "${#BIN_IDS[@]}" -eq 0 ] || [ "$TOTAL" -eq 0 ]; then
  run_plain
  exit $?
fi

# Decide split vs light. Heavy: > 200 tests, or when the total exceeds 500 any binary with at
# least N tests (fewer than N tests would leave empty --no-tests=fail partitions).
HEAVY_COUNT=0
LIGHT_IDS=()
LIGHT_PARTS=()
i=0
while [ "$i" -lt "${#BIN_IDS[@]}" ]; do
  c="${BIN_COUNTS[$i]}"
  bid="${BIN_IDS[$i]}"
  i=$((i + 1))
  [ "$c" -gt 0 ] || continue
  split=0
  if [ "$c" -gt 200 ] || [ "$TOTAL" -gt 500 ]; then
    if [ "$c" -ge "$PARTITIONS" ]; then
      split=1
    fi
  fi
  if [ "$split" -eq 1 ]; then
    HEAVY_COUNT=$((HEAVY_COUNT + 1))
    bf="$(filterset_binary_id "$bid")"
    combined="$(combine_filter "$bf")"
    k=1
    while [ "$k" -le "$PARTITIONS" ]; do
      TASK_LABEL+=("$bid partition $k/$PARTITIONS")
      TASK_PREFIX+=("[partition $k/$PARTITIONS]")
      TASK_FILTER+=("$combined")
      TASK_PARTITION+=("count:$k/$PARTITIONS")
      k=$((k + 1))
    done
  else
    LIGHT_IDS+=("$bid")
    LIGHT_PARTS+=("$(filterset_binary_id "$bid")")
  fi
done

if [ "${#LIGHT_PARTS[@]}" -gt 0 ]; then
  light_filter=""
  for p in "${LIGHT_PARTS[@]}"; do
    if [ -z "$light_filter" ]; then
      light_filter="$p"
    else
      light_filter="$light_filter + $p"
    fi
  done
  TASK_LABEL+=("light binaries: ${LIGHT_IDS[*]}")
  TASK_PREFIX+=("[partition light]")
  TASK_FILTER+=("$(combine_filter "$light_filter")")
  TASK_PARTITION+=("")
fi

NUM_TASKS=${#TASK_LABEL[@]}
if [ "$NUM_TASKS" -eq 0 ]; then
  run_plain
  exit $?
fi

# If no binary got split (e.g. total > 500 but every binary has < N tests) run unchanged.
if [ "$HEAVY_COUNT" -eq 0 ]; then
  run_plain
  exit $?
fi

echo "gate-nextest-split: ${#BIN_IDS[@]} binaries, ${TOTAL} tests; $NUM_TASKS attempt(s) (${HEAVY_COUNT} heavy bin(s) x ${PARTITIONS} partitions, ${#LIGHT_IDS[@]} light bin(s)), jobs=${JOBS}, timeout=${TIMEOUT}s"

# ── task pool: launch at most JOBS attempts, record each one's exit code via a status file ──
launch_task() {
  local idx="$1"
  local out="$WORK/task-$idx.out"
  local rcfile="$WORK/task-$idx.rc"
  local pidfile="$WORK/task-$idx.pid"
  local cmd
  cmd=("${NEXTEST_PREFIX[@]}" run)
  local a
  for a in "${BASE_ARGS[@]}"; do
    cmd+=("$a")
  done
  cmd+=(-E "${TASK_FILTER[$idx]}")
  if [ -n "${TASK_PARTITION[$idx]}" ]; then
    cmd+=(--partition "${TASK_PARTITION[$idx]}")
  fi
  TASK_OUT[$idx]="$out"
  TASK_PID_FILE[$idx]="$pidfile"
  (
    if [ "$USE_TIMEOUT_BIN" -eq 1 ]; then
      "$TIMEOUT_BIN" -k 10 "$TIMEOUT" "${cmd[@]}" >"$out" 2>&1 &
    else
      perl -e "$PERL_TIMEOUT_CODE" "$TIMEOUT" "${cmd[@]}" >"$out" 2>&1 &
    fi
    tpid=$!
    printf '%s\n' "$tpid" >"$pidfile"
    wait "$tpid"
    rc=$?
    printf '%s\n' "$rc" >"$rcfile"
  ) &
  WRAPPER_PID[$idx]=$!
}

print_tail() {
  local idx="$1"
  local out="$WORK/task-$idx.out"
  local prefix="${TASK_PREFIX[$idx]}"
  [ -s "$out" ] || return 0
  tail -n 40 "$out" | awk -v p="$prefix" '{ print p " " $0 }'
}

running=0
next=0
overall_rc=0
aborted=0

while :; do
  while [ "$running" -lt "$JOBS" ] && [ "$next" -lt "$NUM_TASKS" ]; do
    launch_task "$next"
    STATE[$next]=1
    running=$((running + 1))
    next=$((next + 1))
  done

  progressed=0
  i=0
  while [ "$i" -lt "$NUM_TASKS" ]; do
    if [ "${STATE[$i]:-0}" = "1" ]; then
      rcfile="$WORK/task-$i.rc"
      if [ -s "$rcfile" ]; then
        rc="$(cat "$rcfile" 2>/dev/null)"
        STATE[$i]=2
        running=$((running - 1))
        progressed=1
        print_tail "$i"
        if [ "$rc" -eq 124 ]; then
          echo "gate-nextest-split: TIMEOUT after ${TIMEOUT}s on ${TASK_LABEL[$i]} (not a test verdict)"
          overall_rc=124
          aborted=1
        elif [ "$rc" -ne 0 ]; then
          echo "gate-nextest-split: FAILED on ${TASK_LABEL[$i]} (exit ${rc})"
          if [ "$overall_rc" -eq 0 ]; then overall_rc=1; fi
          aborted=1
        fi
      fi
    fi
    i=$((i + 1))
  done

  if [ "$aborted" -eq 1 ]; then
    kill_remaining
    break
  fi
  if [ "$running" -eq 0 ] && [ "$next" -ge "$NUM_TASKS" ]; then
    break
  fi
  if [ "$progressed" -eq 0 ]; then
    sleep 0.1
  fi
done

if [ "$overall_rc" -eq 0 ]; then
  echo "gate-nextest-split: all ${NUM_TASKS} attempt(s) passed"
fi
exit "$overall_rc"
