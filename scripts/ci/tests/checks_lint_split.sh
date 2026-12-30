#!/usr/bin/env bash
# Offline harness for the parallel lint job and the archive compile's memory guard (conveyor#4584).
#
# Usage: bash scripts/ci/tests/checks_lint_split.sh [CLINT.1|CLINT.2|CLINT.3|CLINT.4|CLINT.5|all]
#
# @verify=CLINT.1
# @verify=CLINT.2
# @verify=CLINT.3
# @verify=CLINT.4
# @verify=CLINT.5
#
# CLINT.1 checks-lint carries clippy and the served-spec lock; checks-fast compiles nothing.
# CLINT.2 the `checks` aggregate is red on every checks-lint result but success or a designed skip.
# CLINT.3 merge_proven.py does not prove a commit whose queue run lacks a green checks-lint.
# CLINT.4 the archive step runs under the memory guard with its parallelism unchanged, no retry.
# CLINT.5 the memory guard keeps the command's verdict and leaves evidence, also on a termination.
#
# No network, no compile, no sudo: the swap commands are stubs and /proc is a temp directory.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-all}"
case "$only" in
  all|CLINT.1|CLINT.2|CLINT.3|CLINT.4|CLINT.5) ;;
  *) echo "checks_lint_split.sh: unknown scenario $only" >&2; exit 2 ;;
esac
wants() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

WF=.github/workflows/ci-public.yml
GUARD="$PWD/scripts/ci/mem-guard.sh"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/checks-lint-split.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
fail=0
gaps=""
gap() { gaps+="  - $*"$'\n'; }
verdict() { # <id> <what was proven>
  if [ -z "$gaps" ]; then
    echo "ok: $1 $2"
  else
    printf 'FAIL: %s\n%s' "$1" "$gaps" >&2
    fail=1
  fi
  gaps=""
}

# ── CLINT.1 and CLINT.4: the workflow's shape, with mutation controls ───────────────────────────
structure() { # <scenario>
  python3 -I - "$WF" "$1" <<'PY'
import re
import sys

text = open(sys.argv[1], encoding="utf-8").read()
scenario = sys.argv[2]


def job(source, name):
    match = re.search(rf"(?ms)^  {re.escape(name)}:\n(.*?)(?=^  [A-Za-z0-9_-]+:\n|\Z)", source)
    if not match:
        return ""
    return "\n".join(l for l in match.group(1).splitlines() if not l.lstrip().startswith("#"))


def steps(block):
    return re.split(r"(?m)^      - ", block)[1:]


def field(block, key):
    match = re.search(rf"(?m)^    {key}: (.*)$", block)
    return match.group(1) if match else None


COMPILES = re.compile(r"\bcargo (?:build|clippy|test|check|run|nextest)\b")
CLIPPY = "cargo clippy --all-targets --locked -- -D warnings"
BUILD = "cargo build --locked -q -p conveyor-server --bin conveyor"
LOCK = "bash scripts/ci/served-spec-lock.sh --binary target/debug/conveyor --check"


def lint_gaps(source):
    out = []
    lint, fast = job(source, "checks-lint"), job(source, "checks-fast")
    if not lint:
        return ["no checks-lint job"]
    if field(lint, "if") is None or field(lint, "if") != field(fast, "if"):
        out.append("checks-lint and checks-fast select different events")
    if field(lint, "needs") != "classify":
        out.append("checks-lint waits on more than classify")
    if "continue-on-error" in lint:
        out.append("checks-lint tolerates a failure")
    order = [lint.find(f"        run: {command}\n") for command in (BUILD, LOCK)]
    order.append((lint + "\n").find(f"        run: {CLIPPY}\n"))
    if -1 in order or order != sorted(order):
        out.append("checks-lint lacks the build, lock check and clippy in that order")
    upload = [s for s in steps(lint) if "name: served-spec-lock" in s]
    if len(upload) != 1 or "failure() && steps.served_spec_lock.outcome == 'failure'" not in upload[0]:
        out.append("checks-lint does not upload the regenerated lock on a stale lock")
    if "Swatinem/rust-cache@" not in lint or lint.find("Swatinem/rust-cache@") > order[0]:
        out.append("checks-lint does not restore the rust cache before it compiles")
    if COMPILES.search(fast):
        out.append("checks-fast still compiles")
    if "Swatinem/rust-cache@" in fast:
        out.append("checks-fast can overwrite the cache entry checks-lint restores")
    return out


ARCHIVE = '"$RUNNER_TEMP/cargo-nextest" nextest archive --locked --profile ci'


def guard_gaps(source):
    out = []
    block = job(source, "checks-build")
    parts = steps(block)
    swap = [i for i, s in enumerate(parts) if "mem-guard.sh swap" in s]
    archive = [i for i, s in enumerate(parts) if ARCHIVE in s]
    if len(archive) != 1:
        return ["checks-build does not compile the archive exactly once"]
    if len(swap) != 1 or swap[0] > archive[0]:
        out.append("no swap step before the archive compile")
    step = parts[archive[0]]
    if not re.search(r"bash scripts/ci/mem-guard\.sh run -- \\\n\s+" + re.escape(ARCHIVE), step):
        out.append("the archive compile does not run under the memory guard")
    if 'CARGO_BUILD_JOBS: "4"' not in block:
        out.append("the archive compile's parallelism changed")
    if re.search(r"(?m)^\s*(?:for|while|until)\b|\|\| true|continue-on-error", step):
        out.append("the archive step retries or tolerates a failure")
    return out


def swap_text(source, old, new):
    assert old in source, f"mutation anchor missing: {old!r}"
    return source.replace(old, new, 1)


def in_job(name, old, new):
    head, mark, tail = text.partition(f"\n  {name}:\n")
    return head + mark + swap_text(tail, old, new)


if scenario == "CLINT.1":
    check = lint_gaps
    mutants = {
        "clippy removed": in_job("checks-lint", CLIPPY, "true"),
        "warnings allowed": in_job("checks-lint", " -- -D warnings", ""),
        "lock check removed": in_job("checks-lint", LOCK, "true"),
        "a narrower event condition": in_job(
            "checks-lint", "github.event.action != 'edited'", "github.event_name != 'merge_group'"),
        "clippy back in checks-fast": in_job(
            "checks-fast", "    steps:\n", f"    steps:\n      - name: x\n        run: {CLIPPY}\n"),
        "a cache save in checks-fast": in_job(
            "checks-fast", "    steps:\n", "    steps:\n      - uses: Swatinem/rust-cache@x\n"),
    }
else:
    check = guard_gaps
    mutants = {
        "swap step removed": in_job("checks-build", "mem-guard.sh swap", "true"),
        "guard removed": in_job("checks-build", "bash scripts/ci/mem-guard.sh run -- \\\n", ""),
        "parallelism halved": in_job("checks-build", 'CARGO_BUILD_JOBS: "4"', 'CARGO_BUILD_JOBS: "2"'),
        "a retry loop": in_job(
            "checks-build", "          bash scripts/ci/mem-guard.sh run",
            "          for i in 1 2; do\n          bash scripts/ci/mem-guard.sh run"),
    }

problems = check(text)
problems += [f"mutation accepted: {name}" for name, mutant in mutants.items() if not check(mutant)]
print("\n".join(problems))
raise SystemExit(1 if problems else 0)
PY
}

if wants CLINT.1; then
  out="$(structure CLINT.1 2>&1)" || gap "${out:-the structure check failed}"
  verdict CLINT.1 "checks-lint carries clippy and the served-spec lock, checks-fast compiles nothing; 6 mutations refused"
fi

# ── CLINT.2: the aggregate's own script, extracted and executed ─────────────────────────────────
if wants CLINT.2; then
  python3 -I - "$WF" "$tmp" <<'PY' || gap "the aggregate could not be extracted"
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text(encoding="utf-8")
out = Path(sys.argv[2])
checks = text[text.index("\n  checks:\n"):]
needs = re.search(r"(?m)^    needs: \[(.*)\]$", checks).group(1).split(", ")
assert "checks-lint" in needs, "checks does not need checks-lint"
step = checks[checks.index("      - name: the gates for this event passed\n"):]
step = step[: step.index("\n      - name: ", 10)]
assert "LINT_RESULT: ${{ needs.checks-lint.result }}" in step, "LINT_RESULT is not wired"
script = "\n".join(l[10:] for l in step[step.index("        run: |\n"):].splitlines()[1:]) + "\n"
(out / "aggregate.sh").write_text(script, encoding="utf-8")
# Mutation: the same script with the checks-lint rule taken out.
start = script.index("lint_skip_designed=false\n")
rule = script[start:]
end = rule.index("fi\n", rule.index("exit 1", rule.index("checks-lint finished"))) + 3
(out / "mutant.sh").write_text(script[:start] + rule[end:], encoding="utf-8")
PY
  # A green run of each event; a case overrides what it tests.
  GREEN=(EARLY_RESULT=success FAST_RESULT=success LINT_RESULT=success VERIFY_KEY_RESULT=success
    BUILD_RESULT=success BUILD_CACHE_RESULT=skipped SHARD_RESULT=success DOC_RESULT=success
    SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=8 SCENARIO_RESULT=success
    TOUCH_RESULT=skipped CHECKS_MERGE_RESULT=success POLICY_RESULT=success
    PR_CONTRACT_RESULT=success LEAN_RESULT=skipped NO_PRIVATE_REFS_RESULT=success
    DESIGN_PRECHECK_RESULT=skipped DESIGN_PACK_RESULT=skipped SECRET_SCAN_RESULT=success
    IMAGE_RESULT=skipped SERVICE_IMAGE_RESULT=skipped DOCS_ONLY=false GENERATED_ONLY=false
    MERGE_PROVEN=false EVENT_NAME=pull_request)
  aggregate() { # <script> <want rc> <label> [override…]; a red must name checks-lint
    local script=$1 want=$2 label=$3 rc=0 log
    shift 3
    log="$(env "${GREEN[@]}" "$@" bash "$tmp/$script" 2>&1)" || rc=$?
    if [ "$rc" -ne "$want" ]; then gap "$label: exit $rc, expected $want: $log"; return; fi
    if [ "$want" -ne 0 ] && [[ "$log" != *"checks-lint finished"* ]]; then
      gap "$label: the red does not name checks-lint: $log"
    fi
  }
  if [ -z "$gaps" ]; then
    for event in pull_request merge_group workflow_dispatch push; do
      aggregate aggregate.sh 0 "$event, lint green" "EVENT_NAME=$event"
      for result in failure cancelled skipped ""; do
        aggregate aggregate.sh 1 "$event, lint '${result}'" "EVENT_NAME=$event" "LINT_RESULT=$result"
        aggregate mutant.sh 0 "$event, lint '${result}' without the rule (mutation control)" \
          "EVENT_NAME=$event" "LINT_RESULT=$result"
      done
    done
    aggregate aggregate.sh 0 "docs-only PR skip" DOCS_ONLY=true LINT_RESULT=skipped
    aggregate aggregate.sh 1 "docs-only PR failure" DOCS_ONLY=true LINT_RESULT=failure
    aggregate aggregate.sh 0 "docs-only queue skip" EVENT_NAME=merge_group DOCS_ONLY=true \
      SHARD_PLAN=docs-only LINT_RESULT=skipped
    aggregate aggregate.sh 0 "generated-only PR skip" GENERATED_ONLY=true SHARD_RESULT=skipped \
      DOC_RESULT=skipped LINT_RESULT=skipped
    aggregate aggregate.sh 1 "generated-only push skip (the job runs there)" EVENT_NAME=push \
      GENERATED_ONLY=true LINT_RESULT=skipped
    aggregate aggregate.sh 0 "proven push skip" EVENT_NAME=push MERGE_PROVEN=true LINT_RESULT=skipped
    aggregate aggregate.sh 1 "proven push failure" EVENT_NAME=push MERGE_PROVEN=true LINT_RESULT=failure
    aggregate aggregate.sh 1 "merge_proven on a non-push event" EVENT_NAME=merge_group \
      MERGE_PROVEN=true LINT_RESULT=skipped
  fi
  verdict CLINT.2 "a failed, cancelled, empty or unexpectedly skipped checks-lint reds checks on every event; removing the rule lets each one through"
fi

# ── CLINT.3: the merge-queue proof ──────────────────────────────────────────────────────────────
if wants CLINT.3; then
  out="$(python3 - <<'PY' 2>&1
import sys

sys.path.insert(0, "scripts/ci")
import merge_proven as mp

sha = "a" * 40
siblings = {
    "web-gate": mp._green_sibling_run(sha, "web-gate", 2),
    "walk-gate": mp._green_sibling_run(sha, "walk-gate", 3),
}
green = mp._green_run(sha)
problems = []
if not mp.evaluate_proof(green, sha, siblings)[0]:
    problems.append("the green control is not proven")
cases = {"missing": mp._drop_job(green, "checks-lint")}
for conclusion in ("failure", "cancelled", "skipped"):
    cases[conclusion] = mp._replace_job(green, "checks-lint", conclusion)
for label, run in cases.items():
    proven, reasons = mp.evaluate_proof(run, sha, siblings)
    if proven or not any("checks-lint" in reason for reason in reasons):
        problems.append(f"{label}: proven={proven} reasons={reasons}")
skipped = green
for job in green["jobs"]:
    if job["name"] in ("checks-fast", "checks-lint", "checks-build", "checks-doc") or job[
        "name"
    ].startswith("checks-shard"):
        skipped = mp._replace_job(skipped, job["name"], "skipped")
if not mp.evaluate_proof(skipped, sha, siblings)[0]:
    problems.append("the generated-only skip is no longer proven")
print("\n".join(problems))
raise SystemExit(1 if problems else 0)
PY
)" || gap "$out"
  verdict CLINT.3 "a missing, failed, cancelled or skipped checks-lint is not proven and is named"
fi

# ── CLINT.4: the wiring, and the swap step's refusals ───────────────────────────────────────────
write_meminfo() { # <file> <available KiB> <swap free KiB>
  printf 'MemTotal: 16384000 kB\nMemAvailable: %s kB\nSwapTotal: 4194304 kB\nSwapFree: %s kB\n' \
    "$2" "$3" >"$1"
}
mkdir -p "$tmp/proc/pressure"
write_meminfo "$tmp/proc/meminfo" 8192000 4194304
printf 'pgfault 1\noom_kill 3\n' >"$tmp/proc/vmstat"
printf 'some avg10=1.00 avg60=0 avg300=0 total=0\nfull avg10=2.50 avg60=0 avg300=0 total=0\n' \
  >"$tmp/proc/pressure/memory"

if wants CLINT.4; then
  out="$(structure CLINT.4 2>&1)" || gap "${out:-the structure check failed}"
  mkdir -p "$tmp/bin"
  cat >"$tmp/bin/sudo" <<'SH'
#!/usr/bin/env bash
echo "$*" >>"$SUDO_LOG"
[ "$1" != "${SUDO_FAIL:-none}" ]
SH
  cat >"$tmp/bin/df" <<'SH'
#!/usr/bin/env bash
printf 'Filesystem 1024-blocks Used Available Capacity Mounted\nroot 1 1 %s 1%% /\n' "$((FREE_GIB * 1048576))"
SH
  chmod +x "$tmp/bin/sudo" "$tmp/bin/df"
  swap_case() { # <label> <free GiB> <failing command> <wanted GiB> -> $calls, $log
    local rc=0
    : >"$tmp/sudo.log"
    log="$(PATH="$tmp/bin:$PATH" SUDO_LOG="$tmp/sudo.log" SUDO_FAIL="$3" FREE_GIB="$2" \
      MEM_GUARD_PROC="$tmp/proc" MEM_GUARD_SWAP_GIB="$4" bash "$GUARD" swap 2>&1)" || rc=$?
    calls="$(cut -d' ' -f1 "$tmp/sudo.log" | tr '\n' ' ')"
    [ "$rc" -eq 0 ] || gap "swap $1: exit $rc, it must never fail the job"
  }
  swap_case "with room" 88 none 16
  [ "$calls" = "fallocate chmod mkswap swapon " ] || gap "swap with room ran: $calls"
  swap_case "at the floor" 56 none 16
  [ "$calls" = "fallocate chmod mkswap swapon " ] || gap "swap that leaves exactly 40 GiB ran: $calls"
  swap_case "below the floor" 55 none 16
  [ -z "$calls" ] && [[ "$log" == *"::warning"* ]] || gap "swap below the disk floor ran: $calls ($log)"
  swap_case "already present" 88 none 4
  [ -z "$calls" ] || gap "swap already present ran: $calls"
  swap_case "refused by the kernel" 88 swapon 16
  [[ "$calls" == *"rm "* && "$log" == *"::warning"* ]] || gap "a refused swapon left its file: $calls ($log)"
  verdict CLINT.4 "swap precedes the guarded archive compile, 4 jobs stay, no retry; swap keeps the 40 GiB floor and never fails the job; 4 mutations refused"
fi

# ── CLINT.5: the guard's verdict and evidence ───────────────────────────────────────────────────
if wants CLINT.5; then
  export MEM_GUARD_PROC="$tmp/proc" MEM_GUARD_INTERVAL=0.1
  for want in 0 1 101; do
    rc=0
    log="$(bash "$GUARD" run -- bash -c "echo payload; exit $want" 2>&1)" || rc=$?
    [ "$rc" -eq "$want" ] || gap "a command that exits $want made the guard exit $rc"
    [[ "$log" == *payload* && "$log" == *"summary status=$want "* ]] || gap "exit $want: no output or summary: $log"
  done

  # Pressure in the middle of the run: the command holds it until a sample has seen it.
  log="$tmp/pressure.log"
  cat >"$tmp/pressure.sh" <<'SH'
printf 'MemTotal: 16384000 kB\nMemAvailable: 102400 kB\nSwapTotal: 4194304 kB\nSwapFree: 1048576 kB\n' >"$1/meminfo"
printf 'pgfault 1\noom_kill 4\n' >"$1/vmstat"
for _ in $(seq 1 300); do grep -q 'sample .*avail=100/' "$2" && break; sleep 0.1; done
printf 'MemTotal: 16384000 kB\nMemAvailable: 8192000 kB\nSwapTotal: 4194304 kB\nSwapFree: 4194304 kB\n' >"$1/meminfo"
SH
  rc=0
  # shellcheck disable=SC2094 # the command only reads the log it is waiting on
  bash "$GUARD" run -- bash "$tmp/pressure.sh" "$tmp/proc" "$log" >"$log" 2>&1 || rc=$?
  [ "$rc" -eq 0 ] || gap "the pressure run exited $rc"
  grep -q 'avail=100/16000MiB swap_used=3072/4096MiB full_avg10=2.50 oom_kill=4 disk_free=' "$log" \
    || gap "no sample carries the pressure figures: $(cat "$log")"
  grep -q 'min_avail=100MiB peak_swap=3072MiB oom_kills=1$' "$log" \
    || gap "the summary lost the extremes: $(tail -1 "$log")"

  # A termination: evidence first, then 143, and the command does not outlive the guard.
  log="$tmp/term.log"
  # shellcheck disable=SC2016 # $$ and $1 belong to the inner shell
  bash "$GUARD" run -- bash -c 'echo $$ >"$1"; exec sleep 300' _ "$tmp/child" >"$log" 2>&1 &
  guard=$!
  for _ in $(seq 1 300); do [ -s "$tmp/child" ] && break; sleep 0.1; done
  kill -TERM "$guard"
  rc=0
  wait "$guard" || rc=$?
  [ "$rc" -eq 143 ] || gap "a terminated guard exited $rc, expected 143"
  grep -q '^mem-guard terminated ' "$log" || gap "no sample at the termination: $(cat "$log")"
  grep -q 'summary status=143 ' "$log" || gap "no summary after the termination: $(cat "$log")"
  if kill -0 "$(cat "$tmp/child")" 2>/dev/null; then
    gap "the command outlived the terminated guard"
    kill "$(cat "$tmp/child")" 2>/dev/null || true
  fi

  # Unreadable memory files are reported as unknown, never as a number, and change nothing.
  rc=0
  log="$(MEM_GUARD_PROC="$tmp/absent" bash "$GUARD" run -- true 2>&1)" || rc=$?
  [ "$rc" -eq 0 ] && [[ "$log" == *"min_avail=?MiB peak_swap=?MiB oom_kills=?"* ]] \
    || gap "without /proc: exit $rc, $log"
  verdict CLINT.5 "the guard keeps exit 0, 1 and 101, exits 143 on a termination, and logs samples, minimum memory, peak swap and OOM kills"
fi

exit "$fail"
