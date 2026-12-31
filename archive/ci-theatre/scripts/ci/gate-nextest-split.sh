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
#   2. classifies every heavy binary — more than 200 tests, or any binary with >= N tests when
#      the total exceeds 500 — and splits it into p `--partition count:k/p` attempts (1 <= p <= N)
#      filtered by `-E 'binary_id(=...)'`. p is weighted by the binary's measured runtime (or its
#      test count when no measured weight exists) relative to the one-light-group target weight;
#      a package's measured seconds are split across its binaries in proportion to their test
#      counts (the merged `integration` binary carries nearly all of a package's tests and so
#      nearly all of its time), and a measured heavy binary whose estimated runtime exceeds the
#      per-attempt timeout budget (max(--timeout, 2400 s)) is split enough that each partition is
#      estimated to fit it, even when the relative formula leaves it at one partition;
#      all light binaries are assigned greedily to K groups (K = min(N, light binaries, jobs*2))
#      balanced by the same weight, and each group runs as one `-E 'binary_id(=a) | ...'` attempt;
#   3. runs at most --jobs attempts at a time, each under a per-attempt --timeout; on any test
#      failure the remaining attempts are killed and the helper exits 1; on a timeout the child
#      process group is killed and the helper exits 124 (not a test verdict).
#
# Weights: `shard_runtimes.json` beside this script when present, else MEASURED_PACKAGE_SECONDS
# and CONVEYOR_ACTIONS_TARGET_SECONDS from `shard_packages.py` (read-only), else test counts.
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

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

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

# Decide split vs light and build the attempt plan in one Python pass (bash 3.2 has no
# associative arrays or float arithmetic). Heavy: > 200 tests, or when the total exceeds 500
# any binary with at least N tests (fewer than N tests would leave empty --no-tests=fail
# partitions). Output is tab-separated lines:
#   M  <heavy_count> <light_bin_count> <light_K> <light_groups>
#   H  <binary_id> <partitions> <k> <filterset>
#   L  <light_K> <k> <binary_ids space-separated> <filterset>
: > "$WORK/bins.tsv"
i=0
while [ "$i" -lt "${#BIN_IDS[@]}" ]; do
  printf '%s\t%s\n' "${BIN_COUNTS[$i]}" "${BIN_IDS[$i]}" >> "$WORK/bins.tsv"
  i=$((i + 1))
done

cat > "$WORK/plan.py" <<'PY'
import ast
import json
import os
import re
import sys

partitions = int(sys.argv[1])
jobs = int(sys.argv[2])
script_dir = sys.argv[3]
timeout = int(sys.argv[4]) if len(sys.argv) > 4 else 2400

# The per-attempt budget the partition floor plans against. The offline fixture passes a tiny
# --timeout (1-30 s) so its stub finishes quickly; a timeout below the planner's own 2400 s
# default is not a runtime budget, so the floor never plans tighter than that default.
PARTITION_BUDGET_SECONDS = timeout if timeout > 2400 else 2400

bins = []
for line in sys.stdin.read().splitlines():
    if not line:
        continue
    parts = line.split("\t", 1)
    if len(parts) != 2:
        continue
    try:
        count = int(parts[0])
    except ValueError:
        continue
    if count > 0:
        bins.append((parts[1], count))


def nummap(obj):
    return {
        str(k): int(v)
        for k, v in obj.items()
        if isinstance(v, (int, float)) and not isinstance(v, bool)
    }


def load_weights():
    packages = {}
    targets = {}
    json_path = os.path.join(script_dir, "shard_runtimes.json")
    py_path = os.path.join(script_dir, "shard_packages.py")
    if os.path.isfile(json_path):
        try:
            with open(json_path, "r", encoding="utf-8", errors="replace") as fh:
                obj = json.load(fh)
            if isinstance(obj, dict):
                # main #3374's shard_runtimes.json (conveyor.shard-runtimes/1) records per-binary
                # archive shard weights for shard_plan.py; it is not the package/target seconds
                # this local splitter uses. Fall through to shard_packages.py for that schema.
                if obj.get("schema") == "conveyor.shard-runtimes/1":
                    pass
                else:
                    for key in ("packages", "package_seconds", "package_weights", "package_runtimes", "weights"):
                        if isinstance(obj.get(key), dict):
                            packages.update(nummap(obj[key]))
                    for key in ("targets", "target_seconds", "target_weights", "target_runtimes"):
                        if isinstance(obj.get(key), dict):
                            targets.update(nummap(obj[key]))
                    # Only spill a bare mapping of names->numbers; never treat metadata or nested
                    # structures as weights.
                    if not packages and not targets:
                        packages.update(nummap(obj))
                    if not packages and not targets:
                        for val in obj.values():
                            if isinstance(val, dict):
                                packages.update(nummap(val))
                                if packages:
                                    break
        except Exception:
            packages, targets = {}, {}
    if not packages and not targets and os.path.isfile(py_path):
        try:
            with open(py_path, "r", encoding="utf-8", errors="replace") as fh:
                tree = ast.parse(fh.read())
            for node in tree.body:
                if not isinstance(node, ast.Assign):
                    continue
                for target in node.targets:
                    if isinstance(target, ast.Name) and target.id in (
                        "MEASURED_PACKAGE_SECONDS",
                        "CONVEYOR_ACTIONS_TARGET_SECONDS",
                    ):
                        try:
                            val = ast.literal_eval(node.value)
                        except Exception:
                            continue
                        if not isinstance(val, dict):
                            continue
                        d = {
                            str(k): int(v)
                            for k, v in val.items()
                            if isinstance(v, (int, float)) and not isinstance(v, bool) and v > 0
                        }
                        if target.id == "MEASURED_PACKAGE_SECONDS":
                            packages.update(d)
                        else:
                            targets.update(d)
        except Exception:
            packages, targets = {}, {}
    return packages, targets


packages, targets = load_weights()
package_names = sorted(packages.keys(), key=lambda name: (-len(name), name))


def resolve(bid):
    """Return (kind, weight, package_name) where kind is 'target', 'package' or None."""
    if bid in targets:
        return ("target", targets[bid], None)
    if bid in packages:
        return ("package", packages[bid], bid)
    tail = bid.split("::")[-1]
    matched = None
    for name in package_names:
        if re.search(r"(?<![A-Za-z0-9_-])" + re.escape(name) + r"(?![A-Za-z0-9_-])", bid):
            matched = name
            break
    if matched is not None:
        if matched == "conveyor-actions" and tail in targets:
            return ("target", targets[tail], None)
        return ("package", packages[matched], matched)
    if tail in targets:
        return ("target", targets[tail], None)
    return (None, 0, None)


resolved = [resolve(bid) for bid, _ in bins]
package_binaries = {}
package_tests = {}
for idx, (kind, _, pkg_name) in enumerate(resolved):
    if kind == "package" and pkg_name is not None:
        package_binaries[pkg_name] = package_binaries.get(pkg_name, 0) + 1
        package_tests[pkg_name] = package_tests.get(pkg_name, 0) + bins[idx][1]

weights = []
measured = []
for idx, (bid, count) in enumerate(bins):
    kind, val, pkg_name = resolved[idx]
    is_measured = False
    if kind == "target" and val > 0:
        weight = val
        is_measured = True
    elif kind == "package" and val > 0 and pkg_name is not None:
        # Split a package's measured seconds across the binaries of that package in this list in
        # proportion to their runnable test counts: the merged `integration` binary carries
        # nearly all of a package's tests and therefore nearly all of its time, while a separate
        # binary with a handful of tests carries almost none. An even split understated
        # `conveyor-actions::integration` (3448 tests) as 8365/22 = 381 s, so the relative
        # formula planned it as one partition and it timed out at 2400 s.
        tot = package_tests.get(pkg_name, 0)
        if tot > 0:
            weight = max(1, (val * count + tot - 1) // tot)
        else:
            n = package_binaries.get(pkg_name, 1)
            weight = max(1, (val + n - 1) // n)
        is_measured = True
    else:
        weight = count
    weights.append(max(1, weight))
    measured.append(is_measured)

total_tests = sum(c for _, c in bins)

heavy = []
light = []
for idx, (bid, count) in enumerate(bins):
    is_heavy = False
    if count > 200 or total_tests > 500:
        if count >= partitions:
            is_heavy = True
    item = (bid, count, weights[idx], idx)
    if is_heavy:
        heavy.append(item)
    else:
        light.append(item)

n_light = len(light)
if n_light > 0:
    light_k = min(partitions, n_light, jobs * 2)
    if light_k < 1:
        light_k = 1
else:
    light_k = 0

groups = [[] for _ in range(light_k)]
loads = [0] * light_k
for item in sorted(light, key=lambda x: (-x[2], x[3])):
    gi = min(range(light_k), key=lambda j: (loads[j], j))
    groups[gi].append(item)
    loads[gi] += item[2]

light_total_weight = sum(x[2] for x in light)
heavy_total_weight = sum(x[2] for x in heavy)


def escape_bid(bid):
    return (
        bid.replace("\\", "\\\\")
        .replace(")", "\\)")
        .replace(",", "\\,")
        .replace("/", "\\/")
    )


def bid_filter(bid):
    return "binary_id(=%s)" % escape_bid(bid)


out = ["M\t%d\t%d\t%d\t%d" % (len(heavy), n_light, light_k, len(groups))]

for bid, count, weight, idx in heavy:
    if light_k > 0 and light_total_weight > 0:
        # ceil(weight * light_k / light_total_weight), relative to one light-group target.
        p = (weight * light_k + light_total_weight - 1) // light_total_weight
    elif heavy_total_weight > 0:
        p = (weight * partitions + heavy_total_weight - 1) // heavy_total_weight
    else:
        p = partitions
    # Floor: a measured heavy binary whose estimated runtime exceeds the per-attempt timeout
    # budget must be split enough that each partition is estimated to fit it, even when the
    # relative formula leaves it at one partition because other binaries dominate the weight.
    if measured[idx] and weight > PARTITION_BUDGET_SECONDS:
        needed = (weight + PARTITION_BUDGET_SECONDS - 1) // PARTITION_BUDGET_SECONDS
        if needed > p:
            p = needed
    if p < 1:
        p = 1
    if p > partitions:
        p = partitions
    if p > count:
        p = count
    bf = bid_filter(bid)
    for k in range(1, p + 1):
        out.append("H\t%s\t%d\t%d\t%s" % (bid, p, k, bf))

for gi, group in enumerate(groups):
    ids = " ".join(item[0] for item in group)
    filt = " | ".join(bid_filter(item[0]) for item in group)
    out.append("L\t%d\t%d\t%s\t%s" % (light_k, gi + 1, ids, filt))

sys.stdout.write("\n".join(out) + "\n")
PY

PLAN="$(python3 "$WORK/plan.py" "$PARTITIONS" "$JOBS" "$SCRIPT_DIR" "$TIMEOUT" < "$WORK/bins.tsv")"
prc=$?
if [ "$prc" -ne 0 ]; then
  echo "gate-nextest-split: failed to plan attempts (python3 exit $prc)" >&2
  exit 1
fi

HEAVY_COUNT=0
LIGHT_BIN_COUNT=0
LIGHT_K=0
LIGHT_GROUPS=0
while IFS=$'\t' read -r kind f1 f2 f3 f4; do
  case "$kind" in
    M)
      HEAVY_COUNT="$f1"
      LIGHT_BIN_COUNT="$f2"
      LIGHT_K="$f3"
      LIGHT_GROUPS="$f4"
      ;;
    H)
      TASK_LABEL+=("$f1 partition $f3/$f2")
      TASK_PREFIX+=("[partition $f3/$f2]")
      TASK_FILTER+=("$(combine_filter "$f4")")
      TASK_PARTITION+=("count:$f3/$f2")
      ;;
    L)
      if [ "$f1" -eq 1 ]; then
        TASK_LABEL+=("light binaries: $f3")
        TASK_PREFIX+=("[partition light]")
      else
        TASK_LABEL+=("light binaries group $f2/$f1: $f3")
        TASK_PREFIX+=("[partition light $f2/$f1]")
      fi
      TASK_FILTER+=("$(combine_filter "$f4")")
      TASK_PARTITION+=("")
      ;;
  esac
done <<EOF
$PLAN
EOF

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

echo "gate-nextest-split: ${#BIN_IDS[@]} binaries, ${TOTAL} tests; $NUM_TASKS attempt(s) (${HEAVY_COUNT} heavy bin(s), ${LIGHT_BIN_COUNT} light bin(s) in ${LIGHT_GROUPS} group(s)), jobs=${JOBS}, timeout=${TIMEOUT}s"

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
