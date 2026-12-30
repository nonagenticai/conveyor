#!/usr/bin/env bash
# Offline fixture matrix for the merge-queue latency unit (conveyor#3374).
#
# Usage: bash scripts/ci/tests/merge_queue_latency.sh [MQLAT.1|MQLAT.2|MQLAT.3|MQLAT.4|
#        MQLAT.5|MQLAT.6|MQLAT.7|MQLAT.8|MQLAT-RES.1|MQLAT-RES.2|all]
#
# Scenarios:
#   @verify=MQLAT.1 the latency report computes checks-build, shard and wall spans from a fixture
#   @verify=MQLAT.2 the budget check fails over-budget checks-build / shard tail and passes within
#   @verify=MQLAT.3 checks-build restores main's checks cache on merge_group; main push seeds it
#   @verify=MQLAT.4 the budget check passes a within-baseline merge_group run and refuses checks-build over 786 s
#   @verify=MQLAT.5 runtime weights balance eight shards within 180 s of the median, non-empty
#   @verify=MQLAT.6 the workflow consumes the balanced shard plan, never count:N/8 alone
#   @verify=MQLAT.7 PR churn prints each removal's failing run/check, re-entries and total wait
#   @verify=MQLAT.8 the arming path refuses while the head preflight run is red, no enqueue
#   @verify=MQLAT-RES.1 the merge_group report prints wall, checks-build, all eight shards, slowest and tail
#   @verify=MQLAT-RES.2 checks-build fits its budget: compile starts at classify, archive is
#                       uploaded stored and the list does not re-extract it; no shard compiles
#
# No network, no clock, no git writes: every fixture is a temp file removed on exit.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-all}"
case "$only" in
  all|MQLAT.1|MQLAT.2|MQLAT.3|MQLAT.4|MQLAT.5|MQLAT.6|MQLAT.7|MQLAT.8|MQLAT-RES.1|MQLAT-RES.2) ;;
  *) echo "merge_queue_latency.sh: unknown scenario $only" >&2; exit 2 ;;
esac
wants() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

QL=scripts/ci/queue_latency.py
SP=scripts/ci/shard_plan.py
WF=.github/workflows/ci-public.yml
tmp="$(mktemp -d "${TMPDIR:-/tmp}/merge-queue-latency.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
fail=0

# ── MQLAT.1 ─────────────────────────────────────────────────────────────────────────────────
if wants MQLAT.1; then
  cat > "$tmp/run.json" <<'JSON'
{
  "id": 51001718637,
  "event": "merge_group",
  "created_at": "2026-12-22T07:35:47Z",
  "updated_at": "2026-12-22T08:12:18Z",
  "jobs": [
    {"name": "checks-build", "started_at": "2026-12-22T07:38:03Z", "completed_at": "2026-12-22T07:51:09Z"},
    {"name": "checks-shard (1)", "started_at": "2026-12-22T07:51:31Z", "completed_at": "2026-12-22T08:00:56Z"},
    {"name": "checks-shard (2)", "started_at": "2026-12-22T07:51:14Z", "completed_at": "2026-12-22T08:01:48Z"},
    {"name": "checks-shard (3)", "started_at": "2026-12-22T07:51:30Z", "completed_at": "2026-12-22T08:00:43Z"},
    {"name": "checks-shard (4)", "started_at": "2026-12-22T07:51:14Z", "completed_at": "2026-12-22T08:00:52Z"},
    {"name": "checks-shard (5)", "started_at": "2026-12-22T07:51:15Z", "completed_at": "2026-12-22T08:03:08Z"},
    {"name": "checks-shard (6)", "started_at": "2026-12-22T07:51:15Z", "completed_at": "2026-12-22T08:11:47Z"},
    {"name": "checks-shard (7)", "started_at": "2026-12-22T07:51:16Z", "completed_at": "2026-12-22T08:04:20Z"},
    {"name": "checks-shard (8)", "started_at": "2026-12-22T07:51:15Z", "completed_at": "2026-12-22T08:02:27Z"}
  ]
}
JSON
  out="$(python3 -I "$QL" --fixture "$tmp/run.json" 2>&1)" && rc=0 || rc=$?
  gaps=""
  [ "$rc" -eq 0 ] || gaps+="script exited $rc: $out; "
  for needle in \
    "checks_build_s=786" \
    "total_wall_s=2191" \
    "shard=1 duration_s=565" \
    "shard=6 duration_s=1232" \
    "shard=8 duration_s=672" \
    "slowest_shard=6"; do
    case "$out" in
      *"$needle"*) ;;
      *) gaps+="missing '$needle'; " ;;
    esac
  done
  if [ -z "$gaps" ]; then
    echo "ok: MQLAT.1 the latency report prints checks-build=786s, every shard, slowest shard 6 and total wall 2191s"
  else
    echo "FAIL: MQLAT.1 $gaps"
    fail=1
  fi
fi

# ── MQLAT.2 ─────────────────────────────────────────────────────────────────────────────────
if wants MQLAT.2; then
  write_run() { # <file> <checks-build-seconds> <shard6-seconds>
    python3 -I - "$1" "$2" "$3" <<'PY'
import json, sys
from datetime import datetime, timedelta, timezone
out, cb, s6 = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
base = datetime(2026, 12, 22, 7, 0, 0, tzinfo=timezone.utc)
def ts(seconds):
    return (base + timedelta(seconds=seconds)).strftime("%Y-%m-%dT%H:%M:%SZ")
jobs = [{"name": "checks-build", "started_at": ts(0), "completed_at": ts(cb)}]
for shard in range(1, 9):
    duration = s6 if shard == 6 else 300
    start = cb
    jobs.append({"name": f"checks-shard ({shard})", "started_at": ts(start),
                 "completed_at": ts(start + duration)})
wall = max(cb + (s6 if 6 else 300), max(cb + (s6 if s in (1,2,3,4,5,7,8) else 300) for s in range(1,9)))
json.dump({"id": f"fixture-{cb}-{s6}", "event": "merge_group", "created_at": ts(0),
           "updated_at": ts(wall), "jobs": jobs}, open(out, "w"))
PY
  }
  write_run "$tmp/over-build.json" 900 300
  write_run "$tmp/over-tail.json" 500 900
  write_run "$tmp/within.json" 500 300
  python3 -I - "$tmp/no-shards.json" <<'PY'
import json, sys
json.dump({
    "id": "fixture-no-shards",
    "event": "merge_group",
    "created_at": "2026-12-22T07:00:00Z",
    "updated_at": "2026-12-22T07:10:00Z",
    "jobs": [
        {"name": "checks-build", "started_at": "2026-12-22T07:00:00Z",
         "completed_at": "2026-12-22T07:05:00Z"}
    ],
}, open(sys.argv[1], "w"))
PY
  over_build="$(python3 -I "$QL" --fixture "$tmp/over-build.json" --budget-check \
    --budget-checks-build 786 --budget-shard-tail 180 --budget-total 1500 2>&1)" && rc1=0 || rc1=$?
  over_tail="$(python3 -I "$QL" --fixture "$tmp/over-tail.json" --budget-check \
    --budget-checks-build 786 --budget-shard-tail 180 --budget-total 1500 2>&1)" && rc2=0 || rc2=$?
  within="$(python3 -I "$QL" --fixture "$tmp/within.json" --budget-check \
    --budget-checks-build 786 --budget-shard-tail 180 --budget-total 1500 2>&1)" && rc3=0 || rc3=$?
  no_shards="$(python3 -I "$QL" --fixture "$tmp/no-shards.json" --budget-check \
    --budget-checks-build 786 --budget-shard-tail 180 --budget-total 1500 2>&1)" && rc4=0 || rc4=$?
  gaps=""
  if [ "$rc1" -eq 0 ]; then gaps+="over-budget checks-build exited 0; "; fi
  case "$over_build" in *checks-build*) ;; *) gaps+="over-budget output does not name checks-build: $over_build; " ;; esac
  if [ "$rc2" -eq 0 ]; then gaps+="over-budget shard tail exited 0; "; fi
  case "$over_tail" in *"slowest shard"*) ;; *) gaps+="over-budget tail output does not name the slowest shard: $over_tail; " ;; esac
  if [ "$rc3" -ne 0 ]; then gaps+="within-budget run exited $rc3: $within; "; fi
  if [ "$rc4" -eq 0 ]; then gaps+="a merge_group run with no checks-shard jobs passed the budget; "; fi
  case "$no_shards" in
    *"no checks-shard durations measured"*) ;;
    *) gaps+="unmeasured-shard output does not name checks-shard durations: $no_shards; " ;;
  esac
  if [ -z "$gaps" ]; then
    echo "ok: MQLAT.2 budget check fails over-budget checks-build (names checks-build), shard tail (names slowest shard) and an unmeasured merge_group shard set; within-budget exits 0"
  else
    echo "FAIL: MQLAT.2 $gaps"
    fail=1
  fi
fi

# ── MQLAT.3 ─────────────────────────────────────────────────────────────────────────────────
if wants MQLAT.3; then
  if python3 -I - "$WF" <<'PY'
import re
import sys
from pathlib import Path

workflow = Path(sys.argv[1]).read_text(encoding="utf-8")


def job_block(text, name):
    lines = text.splitlines()
    starts = [i for i, line in enumerate(lines) if line.rstrip() == f"  {name}:"]
    if len(starts) != 1:
        raise ValueError(f"expected one {name} job, found {len(starts)}")
    start = starts[0]
    end = next(
        (i for i in range(start + 1, len(lines))
         if re.match(r"^  [A-Za-z0-9_-]+:\s*$", lines[i])),
        len(lines),
    )
    return "\n".join(lines[start:end])


def steps(block):
    lines = block.splitlines()
    starts = [i for i, line in enumerate(lines) if re.match(r"^      - ", line)]
    out = []
    for index, start in enumerate(starts):
        end = starts[index + 1] if index + 1 < len(starts) else len(lines)
        out.append("\n".join(lines[start:end]))
    return out


def field(step, key):
    match = re.search(rf"^\s*(?:-\s*)?{re.escape(key)}:\s*(.*?)\s*$", step, re.M)
    return match.group(1) if match else None


def cache_steps(block):
    return [step for step in steps(block) if "Swatinem/rust-cache@" in step]


def gaps(text):
    out = []
    try:
        build = job_block(text, "checks-build")
        seed = job_block(text, "checks-build-cache")
    except ValueError as exc:
        return [str(exc)]
    build_caches = cache_steps(build)
    if len(build_caches) != 2:
        out.append(f"checks-build has {len(build_caches)} rust-cache steps, want 2")
        return out
    main = [step for step in build_caches if "rust-cache PR scope" not in step]
    pr = [step for step in build_caches if "rust-cache PR scope" in step]
    if len(main) != 1 or len(pr) != 1:
        return ["checks-build does not carry one PR-scoped and one main-scoped cache step"]
    main = main[0]
    if field(main, "shared-key") != "checks":
        out.append("checks-build main cache shared-key is not 'checks'")
    if field(main, "prefix-key") != "v1-rust":
        out.append("checks-build main cache prefix-key is not 'v1-rust'")
    if field(main, "save-if") != "${{ github.ref == 'refs/heads/main' }}":
        out.append("checks-build main cache save-if is not main-only (merge_group must restore only)")
    if "merge_group" in (field(main, "save-if") or ""):
        out.append("checks-build main cache saves on merge_group (write-only cache)")
    step_if = field(main, "if")
    if step_if is not None and "merge_group" not in step_if:
        out.append("checks-build main cache step does not run on merge_group")
    env_vars = field(main, "env-vars") or ""
    # env-vars is a block scalar: inspect the step text around it.
    if "CARGO_PROFILE_DEV_DEBUG" not in main or "CARGO_PROFILE_TEST_DEBUG" not in main:
        out.append("checks-build main cache env-vars lacks the profile debug keys")
    # The restore key derives from prefix-key + shared-key + env hash; the main push seed must
    # reproduce all of them and the same job env so the keys match.
    for needle in (
        'CARGO_PROFILE_DEV_DEBUG: "0"',
        'CARGO_PROFILE_TEST_DEBUG: "0"',
        'CARGO_PROFILE_TEST_STRIP: "symbols"',
        'CARGO_INCREMENTAL: "0"',
        'CARGO_BUILD_JOBS: "4"',
    ):
        if needle not in build:
            out.append(f"checks-build job env lacks {needle}")
        if needle not in seed:
            out.append(f"checks-build-cache job env lacks {needle}")
    seed_if = field(seed, "if") or ""
    for clause in ("github.event_name == 'push'", "github.ref == 'refs/heads/main'"):
        if clause not in seed_if:
            out.append(f"checks-build-cache condition lacks {clause}")
    seed_caches = cache_steps(seed)
    if len(seed_caches) != 1:
        out.append(f"checks-build-cache has {len(seed_caches)} rust-cache steps, want 1")
    else:
        seed_cache = seed_caches[0]
        if field(seed_cache, "shared-key") != "checks":
            out.append("checks-build-cache shared-key is not 'checks'")
        if field(seed_cache, "prefix-key") != "v1-rust":
            out.append("checks-build-cache prefix-key is not 'v1-rust'")
        if field(seed_cache, "save-if") != "${{ github.ref == 'refs/heads/main' }}":
            out.append("checks-build-cache save-if is not main-only")
        if "CARGO_PROFILE_TEST_DEBUG" not in seed_cache:
            out.append("checks-build-cache env-vars lacks the profile debug keys")
        if "id: checks-cache" not in seed_cache:
            out.append("checks-build-cache cache step lacks id: checks-cache")
    if "steps.checks-cache.outputs.cache-hit != 'true'" not in seed:
        out.append("checks-build-cache does not skip the cold compile on a cache hit")
    if "nextest archive --locked --profile ci" not in seed:
        out.append("checks-build-cache does not compile the archive on a cold cache")
    if "merge_group" in (field(main, "save-if") or ""):
        out.append("checks-build main cache can be saved on merge_group")
    return out


problems = gaps(workflow)
if problems:
    for problem in problems:
        print(f"FAIL: MQLAT.3 {problem}", file=sys.stderr)
    raise SystemExit(1)

# Mutation controls: removing the cache step, restoring merge_group saves, or dropping the
# main push seed must each be refused.
mutants = {
    "checks-build cache removed": re.sub(
        r"      - name: rust-cache checks \(main scope; merge_group restores only\)\n"
        r"(?:.*\n)*?(?=      - name: cargo nextest archive)",
        "",
        workflow,
        count=1,
    ),
    "checks-build saves on merge_group": workflow.replace(
        "      - name: rust-cache checks (main scope; merge_group restores only)\n"
        "        uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3\n"
        "        with:\n"
        "          prefix-key: v1-rust\n"
        "          shared-key: checks\n"
        "          cache-all-crates: \"false\"\n"
        "          cache-on-failure: \"false\"\n"
        "          save-if: ${{ github.ref == 'refs/heads/main' }}\n",
        "      - name: rust-cache checks (main scope; merge_group restores only)\n"
        "        uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3\n"
        "        with:\n"
        "          prefix-key: v1-rust\n"
        "          shared-key: checks\n"
        "          cache-all-crates: \"false\"\n"
        "          cache-on-failure: \"false\"\n"
        "          save-if: ${{ github.ref == 'refs/heads/main' || github.event_name == 'merge_group' }}\n",
        1,
    ),
    "main push seed removed": workflow.replace(
        "  checks-build-cache:\n", "  disabled-build-cache:\n", 1
    ),
    "seed saved under a different key": workflow.replace(
        "          shared-key: checks\n          cache-all-crates: \"false\"\n          cache-on-failure: \"false\"\n          save-if: ${{ github.ref == 'refs/heads/main' }}\n          env-vars: |\n            CARGO_PROFILE_DEV_DEBUG\n            CARGO_PROFILE_TEST_DEBUG\n\n      - name: cargo nextest archive --locked (cold cache only",
        "          shared-key: checks-other\n          cache-all-crates: \"false\"\n          cache-on-failure: \"false\"\n          save-if: ${{ github.ref == 'refs/heads/main' }}\n          env-vars: |\n            CARGO_PROFILE_DEV_DEBUG\n            CARGO_PROFILE_TEST_DEBUG\n\n      - name: cargo nextest archive --locked (cold cache only",
        1,
    ),
}
for name, mutant in mutants.items():
    if mutant == workflow:
        print(f"FAIL: MQLAT.3 mutation anchor missing: {name}", file=sys.stderr)
        raise SystemExit(1)
    if not gaps(mutant):
        print(f"FAIL: MQLAT.3 mutation control was not refused: {name}", file=sys.stderr)
        raise SystemExit(1)
PY
  then
    echo "ok: MQLAT.3 checks-build restores main's checks cache on merge_group (restore-only) and push main seeds the same key; mutations refused"
  else
    echo "FAIL: MQLAT.3 checks-build merge_group cache configuration is incomplete"
    fail=1
  fi
fi

# ── MQLAT.4 ─────────────────────────────────────────────────────────────────────────────────
if wants MQLAT.4; then
  write_merge_run() { # <file> <checks-build-seconds>
    python3 -I - "$1" "$2" <<'PY'
import json, sys
from datetime import datetime, timedelta, timezone
out, cb = sys.argv[1], int(sys.argv[2])
base = datetime(2026, 12, 25, 10, 0, 0, tzinfo=timezone.utc)
def ts(seconds):
    return (base + timedelta(seconds=seconds)).strftime("%Y-%m-%dT%H:%M:%SZ")
jobs = [{"name": "checks-build", "started_at": ts(0), "completed_at": ts(cb)}]
for shard in range(1, 9):
    jobs.append({"name": f"checks-shard ({shard})", "started_at": ts(cb),
                 "completed_at": ts(cb + 300)})
json.dump({"id": f"fixture-mqlat4-{cb}", "event": "merge_group", "created_at": ts(0),
           "updated_at": ts(cb + 300), "jobs": jobs}, open(out, "w"))
PY
  }
  write_merge_run "$tmp/mqlat4-within.json" 724
  write_merge_run "$tmp/mqlat4-over.json" 900
  within="$(python3 -I "$QL" --fixture "$tmp/mqlat4-within.json" --budget-check \
    --budget-checks-build 786 --budget-shard-tail 180 --budget-total 1500 2>&1)" && rc1=0 || rc1=$?
  over="$(python3 -I "$QL" --fixture "$tmp/mqlat4-over.json" --budget-check \
    --budget-checks-build 786 --budget-shard-tail 180 --budget-total 1500 2>&1)" && rc2=0 || rc2=$?
  gaps=""
  if [ "$rc1" -ne 0 ]; then gaps+="within-baseline run exited $rc1: $within; "; fi
  case "$within" in
    *"ok: budget: checks-build below 786s"*) ;;
    *) gaps+="within-baseline output missing ok: budget: $within; " ;;
  esac
  case "$within" in
    *"checks_build_s=724"*) ;;
    *) gaps+="within-baseline report missing checks_build_s=724: $within; " ;;
  esac
  if [ "$rc2" -eq 0 ]; then gaps+="over-baseline run exited 0; "; fi
  case "$over" in
    *checks-build*) ;;
    *) gaps+="over-baseline output does not name checks-build: $over; " ;;
  esac
  if [ -z "$gaps" ]; then
    echo "ok: MQLAT.4 the budget check passes a merge_group run with checks-build 724s below the 786s baseline and refuses 900s naming checks-build"
  else
    echo "FAIL: MQLAT.4 $gaps"
    fail=1
  fi
fi

# ── MQLAT.5 ─────────────────────────────────────────────────────────────────────────────────
if wants MQLAT.5; then
  python3 -I - "$tmp/skew-weights.json" "$tmp/skew-plan.json" <<'PY'
import json, sys
binary = "conveyor-actions::integration"
tests = {}
for index in range(800):
    name = f"skew_{index:04d}::test"
    # count:N/8 assigns index % 8 + 1 to a shard; put every heavy test on shard 6 (index 5 mod 8).
    tests[name] = 60 if index % 8 == 5 else 1
json.dump({
    "schema": "conveyor.shard-runtimes/1",
    "source": "fixture reproducing 51001718637 shard-6 skew",
    "default_seconds": 1,
    "tests": {binary: tests},
}, open(sys.argv[1], "w"))
PY
  out="$(python3 -I "$SP" --weights "$tmp/skew-weights.json" --of 8 --out "$tmp/skew-plan.json" 2>&1)" || rc=$?
  rc=${rc:-0}
  gaps=""
  [ "$rc" -eq 0 ] || gaps+="plan generator exited $rc: $out; "
  if [ -f "$tmp/skew-plan.json" ]; then
    check="$(python3 -I - "$tmp/skew-plan.json" "$tmp/skew-weights.json" <<'PY'
import json, statistics, sys
plan = json.load(open(sys.argv[1]))
weights = json.load(open(sys.argv[2]))["tests"]["conveyor-actions::integration"]
shards = plan.get("shards", [])
problems = []
if len(shards) != 8:
    problems.append(f"plan has {len(shards)} shards, want 8")
if any(not row.get("tests") for row in shards):
    problems.append("a shard is empty")
loads = []
for row in shards:
    total = sum(weights[item["test"]] for item in row["tests"])
    loads.append(total)
median = statistics.median(loads) if loads else 0
tail = max(loads) - median if loads else 0
if tail > 180:
    problems.append(f"balanced tail {tail:.1f}s exceeds 180s (loads={loads})")
# The fixture itself reproduces the count:N/8 skew: round-robin per binary puts all heavy tests
# on shard 6, whose load exceeds the median by far more than 180 s.
count_loads = [0] * 8
for index, (name, weight) in enumerate(sorted(weights.items())):
    count_loads[index % 8] += weight
count_tail = max(count_loads) - statistics.median(count_loads)
if count_tail <= 180:
    problems.append(f"fixture no longer reproduces the count:N/8 skew (tail={count_tail})")
print("OK" if not problems else "; ".join(problems))
PY
)" || true
    [ "$check" = "OK" ] || gaps+="$check; "
  else
    gaps+="no plan file was written; "
  fi
  if [ -z "$gaps" ]; then
    echo "ok: MQLAT.5 runtime weights balance the eight shards within 180 s of the median, every shard non-empty (count:N/8 skew fixture)"
  else
    echo "FAIL: MQLAT.5 $gaps"
    fail=1
  fi
fi

# ── MQLAT.6 ─────────────────────────────────────────────────────────────────────────────────
if wants MQLAT.6; then
  if python3 -I - "$WF" <<'PY'
import re
import sys
from pathlib import Path

workflow = Path(sys.argv[1]).read_text(encoding="utf-8")


def job_block(text, name):
    lines = text.splitlines()
    starts = [i for i, line in enumerate(lines) if line.rstrip() == f"  {name}:"]
    if len(starts) != 1:
        raise ValueError(f"expected one {name} job, found {len(starts)}")
    start = starts[0]
    end = next(
        (i for i in range(start + 1, len(lines))
         if re.match(r"^  [A-Za-z0-9_-]+:\s*$", lines[i])),
        len(lines),
    )
    return "\n".join(lines[start:end])


def active(text):
    return "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("#"))


def gaps(text):
    out = []
    try:
        build = active(job_block(text, "checks-build"))
        shard = active(job_block(text, "checks-shard"))
        plan_job = active(job_block(text, "shard-plan"))
    except ValueError as exc:
        return [str(exc)]
    for needle in (
        "python3 scripts/ci/shard_plan.py",
        "--tests \"$RUNNER_TEMP/nextest-list.json\"",
        "--weights scripts/ci/shard_runtimes.json",
        "--of 8 --out shard-plan.json",
        "nextest list --locked --workspace --profile ci",
        "--message-format json > \"$RUNNER_TEMP/nextest-list.json\"",
    ):
        if needle not in build:
            out.append(f"checks-build lacks {needle!r}")
    if "nextest list \\\n            --archive-file" in build:
        out.append("checks-build still extracts the archive to list tests (#4509)")
    if not re.search(r"name:\s*shard-plan\s*$", build, re.M) or "path: shard-plan.json" not in build:
        out.append("checks-build does not upload the shard-plan artifact")
    for needle in (
        "scripts/ci/shard_plan.py --plan \"$RUNNER_TEMP/shard-plan.json\"",
        "--shard \"$SHARD\"",
        "--filterset-out \"$RUNNER_TEMP/shard-filter.expr\"",
        "-E \"$filter_expr\"",
        "nextest run",
    ):
        if needle not in shard:
            out.append(f"checks-shard lacks {needle!r}")
    if not re.search(r"name:\s*shard-plan\s*$", shard, re.M):
        out.append("checks-shard does not download the shard-plan artifact")
    if "--partition" in shard or "count:${SHARD}" in shard or "count:N/8" in shard:
        out.append("checks-shard still falls back to a count partition")
    if "matrix: ${{ fromJSON(needs.classify.outputs.shard_matrix) }}" not in shard:
        out.append("checks-shard matrix is not classify's eight-shard matrix")
    if "matrix: ${{ fromJSON(needs.classify.outputs.shard_plan_matrix) }}" not in plan_job:
        out.append("shard-plan marker job matrix is not classify's")
    if "needs: [classify, policy, no-private-refs, design-precheck, checks-early, shard-plan, checks-build]" not in shard:
        out.append("checks-shard does not wait on checks-build")
    return out


problems = gaps(workflow)
if problems:
    for problem in problems:
        print(f"FAIL: MQLAT.6 {problem}", file=sys.stderr)
    raise SystemExit(1)

mutants = {
    "count:N/8 restored": workflow.replace(
        '            -E "$filter_expr" \\\n',
        '            -E "$filter_expr" \\\n            --partition "count:${SHARD}/8" \\\n',
        1,
    ),
    "balanced filter removed": workflow.replace(
        '            -E "$filter_expr" \\\n', "", 1
    ),
    "plan generation removed": workflow.replace(
        "--of 8 --out shard-plan.json", "--of 8 --out other-plan.json", 1
    ),
    "plan artifact download removed": workflow.replace(
        "      - name: download the runtime-balanced shard plan\n"
        "        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2\n"
        "        with:\n"
        "          name: shard-plan\n",
        "      - name: skipped download\n",
        1,
    ),
}
for name, mutant in mutants.items():
    if mutant == workflow:
        print(f"FAIL: MQLAT.6 mutation anchor missing: {name}", file=sys.stderr)
        raise SystemExit(1)
    if not gaps(mutant):
        print(f"FAIL: MQLAT.6 mutation control was not refused: {name}", file=sys.stderr)
        raise SystemExit(1)
PY
  then
    echo "ok: MQLAT.6 checks-build generates the balanced shard plan and each checks-shard leg runs its filter list, never count:N/8 alone; mutations refused"
  else
    echo "FAIL: MQLAT.6 the workflow does not consume the balanced shard plan"
    fail=1
  fi
fi

# ── MQLAT.7 ─────────────────────────────────────────────────────────────────────────────────
if wants MQLAT.7; then
  cat > "$tmp/churn.json" <<'JSON'
{
  "pr": 3296,
  "timeline": [
    {"event": "added_to_merge_queue", "created_at": "2026-12-21T18:44:53Z"},
    {"event": "removed_from_merge_queue", "created_at": "2026-12-21T21:15:26Z",
     "failing_run": 50883312515, "failing_check": "checks-shard (3)"},
    {"event": "added_to_merge_queue", "created_at": "2026-12-21T21:24:07Z"},
    {"event": "removed_from_merge_queue", "created_at": "2026-12-21T22:50:37Z"},
    {"event": "added_to_merge_queue", "created_at": "2026-12-22T07:16:46Z"},
    {"event": "merged", "created_at": "2026-12-22T08:12:20Z"},
    {"event": "removed_from_merge_queue", "created_at": "2026-12-22T08:12:20Z"}
  ],
  "runs": [
    {"id": 50883312515, "head_branch": "gh-readonly-queue/main/pr-3296-abc1234",
     "conclusion": "failure", "updated_at": "2026-12-21T21:15:20Z",
     "failed_jobs": ["checks-shard (3)"]},
    {"id": 50900000001, "head_branch": "gh-readonly-queue/main/pr-3296-def5678",
     "conclusion": "failure", "updated_at": "2026-12-21T22:50:30Z",
     "failed_jobs": ["checks-shard (6)"]}
  ]
}
JSON
  out="$(python3 -I "$QL" --churn-fixture "$tmp/churn.json" 2>&1)" && rc=0 || rc=$?
  gaps=""
  [ "$rc" -eq 0 ] || gaps+="churn reporter exited $rc: $out; "
  for needle in \
    "pr=3296" \
    "additions=3" \
    "re_entries=2" \
    "removals=2" \
    "total_queue_wait_s=17557" \
    "removal=1 at=2026-12-21T21:15:26Z wait_s=9033 failing_run=50883312515 failing_check=checks-shard (3)" \
    "removal=2 at=2026-12-21T22:50:37Z wait_s=5190 failing_run=50900000001 failing_check=checks-shard (6)"; do
    case "$out" in
      *"$needle"*) ;;
      *) gaps+="missing '$needle'; " ;;
    esac
  done
  if [ -z "$gaps" ]; then
    echo "ok: MQLAT.7 churn report prints each removal's failing run/check, re_entries=2 and total_queue_wait_s=17557"
  else
    echo "FAIL: MQLAT.7 $gaps"
    fail=1
  fi
fi

# ── MQLAT.8 ─────────────────────────────────────────────────────────────────────────────────
if wants MQLAT.8; then
  mkdir -p "$tmp/bin"
  cat > "$tmp/bin/gh" <<'SH'
#!/usr/bin/env bash
printf '%s\n' "$*" >> "${FAKE_GH_LOG:?}"
case "$1 $2" in
  "pr view")
    if printf '%s' "$*" | grep -q -- '--json number'; then
      printf '%s\n' '{"number":123}'
    else
      printf '%s\n' '{"headRefOid":"1111111111111111111111111111111111111111","headRefName":"issue/3374-test"}'
    fi
    exit 0
    ;;
  "run list")
    case "${FAKE_GH_RUN_LIST:-preflight}" in
      empty)
        printf '%s\n' '[]'
        ;;
      nonlist)
        printf '%s\n' '{"message":"not a list"}'
        ;;
      otherhead)
        printf '%s\n' '[{"databaseId":990003,"status":"completed","conclusion":"failure","headSha":"2222222222222222222222222222222222222222","url":"https://github.com/nonagenticai/conveyor/actions/runs/990003","createdAt":"2026-12-22T07:00:00Z","event":"push"}]'
        ;;
      *)
        if [ "${FAKE_GH_PREFLIGHT:-failure}" = "success" ]; then
          printf '%s\n' '[{"databaseId":990002,"status":"completed","conclusion":"success","headSha":"1111111111111111111111111111111111111111","url":"https://github.com/nonagenticai/conveyor/actions/runs/990002","createdAt":"2026-12-22T07:00:00Z","event":"push"}]'
        else
          printf '%s\n' '[{"databaseId":990001,"status":"completed","conclusion":"failure","headSha":"1111111111111111111111111111111111111111","url":"https://github.com/nonagenticai/conveyor/actions/runs/990001","createdAt":"2026-12-22T07:00:00Z","event":"push"}]'
        fi
        ;;
    esac
    exit 0
    ;;
esac
exit 0
SH
  chmod +x "$tmp/bin/gh"
  : > "$tmp/gh.log"
  set +e
  guarded="$(PATH="$tmp/bin:$PATH" FAKE_GH_LOG="$tmp/gh.log" FAKE_GH_PREFLIGHT=failure \
    python3 -I "$QL" --repo nonagenticai/conveyor \
    --guard-merge-command "gh pr merge 123 --auto" 2>&1)"
  rc_guard=$?
  arm="$(PATH="$tmp/bin:$PATH" FAKE_GH_LOG="$tmp/gh.log" FAKE_GH_PREFLIGHT=failure \
    python3 -I "$QL" --repo nonagenticai/conveyor --arm-pr 123 2>&1)"
  rc_arm=$?
  allowed="$(PATH="$tmp/bin:$PATH" FAKE_GH_LOG="$tmp/gh.log" FAKE_GH_PREFLIGHT=success \
    python3 -I "$QL" --repo nonagenticai/conveyor \
    --guard-merge-command "gh pr merge 123 --auto" 2>&1)"
  rc_allowed=$?
  # Global flags before `pr` must yield the repository for both explicit and implicit PRs.
  : > "$tmp/global.log"
  global_explicit="$(PATH="$tmp/bin:$PATH" FAKE_GH_LOG="$tmp/global.log" FAKE_GH_PREFLIGHT=failure \
    python3 -I "$QL" --repo nonagenticai/conveyor \
    --guard-merge-command "gh -R other/repo pr merge 123 --auto" 2>&1)"
  rc_global_explicit=$?
  global_implicit="$(PATH="$tmp/bin:$PATH" FAKE_GH_LOG="$tmp/global.log" FAKE_GH_PREFLIGHT=failure \
    python3 -I "$QL" --repo nonagenticai/conveyor \
    --guard-merge-command "gh -R other/repo pr merge --auto" 2>&1)"
  rc_global_implicit=$?
  # A shlex parse error fails closed and makes no gh call.
  : > "$tmp/parse.log"
  unparseable="$(PATH="$tmp/bin:$PATH" FAKE_GH_LOG="$tmp/parse.log" \
    python3 -I "$QL" --repo nonagenticai/conveyor \
    --guard-merge-command "gh pr merge '123 --auto" 2>&1)"
  rc_unparseable=$?
  # A non-list, empty, or off-head run list fails closed with a reason.
  nonlist="$(PATH="$tmp/bin:$PATH" FAKE_GH_LOG="$tmp/gh.log" FAKE_GH_RUN_LIST=nonlist \
    python3 -I "$QL" --repo nonagenticai/conveyor \
    --guard-merge-command "gh pr merge 123 --auto" 2>&1)"
  rc_nonlist=$?
  empty_list="$(PATH="$tmp/bin:$PATH" FAKE_GH_LOG="$tmp/gh.log" FAKE_GH_RUN_LIST=empty \
    python3 -I "$QL" --repo nonagenticai/conveyor \
    --guard-merge-command "gh pr merge 123 --auto" 2>&1)"
  rc_empty=$?
  other_head="$(PATH="$tmp/bin:$PATH" FAKE_GH_LOG="$tmp/gh.log" FAKE_GH_RUN_LIST=otherhead \
    python3 -I "$QL" --repo nonagenticai/conveyor \
    --guard-merge-command "gh pr merge 123 --auto" 2>&1)"
  rc_other_head=$?
  set -e
  gaps=""
  [ "$rc_guard" -ne 0 ] || gaps+="red preflight guard command was allowed; "
  [ "$rc_arm" -ne 0 ] || gaps+="red preflight arm-pr was allowed; "
  for text in "$guarded" "$arm"; do
    case "$text" in
      *990001*) ;;
      *) gaps+="refusal does not name failed preflight run 990001: $text; " ;;
    esac
    case "$text" in
      *preflight*) ;;
      *) gaps+="refusal does not say preflight: $text; " ;;
    esac
  done
  if grep -Eq '(^| )pr merge( |$)|enqueuePullRequest|mergeQueue' "$tmp/gh.log"; then
    gaps+="the refused arming path made a merge/enqueue call: $(cat "$tmp/gh.log"); "
  fi
  [ "$rc_allowed" -eq 0 ] || gaps+="green preflight head was refused: $allowed; "
  # (a) global flags before `pr`.
  if [ "$rc_global_explicit" -eq 0 ]; then gaps+="global -R explicit PR was allowed; "; fi
  case "$global_explicit" in
    *990001*) ;;
    *) gaps+="global -R explicit PR refusal lacks 990001: $global_explicit; " ;;
  esac
  if [ "$rc_global_implicit" -eq 0 ]; then gaps+="global -R implicit PR was allowed; "; fi
  case "$global_implicit" in
    *990001*) ;;
    *) gaps+="global -R implicit PR refusal lacks 990001: $global_implicit; " ;;
  esac
  if ! grep -q 'pr view 123 --repo other/repo' "$tmp/global.log"; then
    gaps+="global -R was not passed to the explicit PR lookup: $(cat "$tmp/global.log"); "
  fi
  if ! grep -q 'pr view --repo other/repo --json number' "$tmp/global.log"; then
    gaps+="global -R was not passed to the implicit PR lookup: $(cat "$tmp/global.log"); "
  fi
  if ! grep -q 'run list --repo other/repo' "$tmp/global.log"; then
    gaps+="global -R was not passed to the preflight run lookup: $(cat "$tmp/global.log"); "
  fi
  if grep -Eq '(^| )pr merge( |$)|enqueuePullRequest|mergeQueue' "$tmp/global.log"; then
    gaps+="the global -R arming path made a merge/enqueue call: $(cat "$tmp/global.log"); "
  fi
  # (b) shlex parse error fails closed.
  if [ "$rc_unparseable" -eq 0 ]; then gaps+="an unparseable merge command was allowed; "; fi
  case "$unparseable" in
    *REFUSED*parsed*) ;;
    *) gaps+="unparseable command refusal is not clear: $unparseable; " ;;
  esac
  if [ -s "$tmp/parse.log" ]; then
    gaps+="an unparseable command still called gh: $(cat "$tmp/parse.log"); "
  fi
  # (c) non-list run list.
  if [ "$rc_nonlist" -eq 0 ]; then gaps+="a non-list preflight run list was allowed; "; fi
  case "$nonlist" in
    *REFUSED*not\ a\ list*) ;;
    *) gaps+="non-list refusal is not clear: $nonlist; " ;;
  esac
  # (d) empty run list and runs at another head.
  if [ "$rc_empty" -eq 0 ]; then gaps+="an empty preflight run list was allowed; "; fi
  case "$empty_list" in
    *REFUSED*no\ preflight\ runs*) ;;
    *) gaps+="empty run list refusal is not clear: $empty_list; " ;;
  esac
  if [ "$rc_other_head" -eq 0 ]; then gaps+="a run list without the PR head was allowed; "; fi
  case "$other_head" in
    *REFUSED*"no completed non-cancelled preflight run"*) ;;
    *) gaps+="off-head preflight refusal is not clear: $other_head; " ;;
  esac
  if [ -z "$gaps" ]; then
    echo "ok: MQLAT.8 the arming path refuses red/absent/unparseable preflight lookups, parses global -R repo flags, resolves implicit PRs in that repo and makes no merge-queue entry; a green head is allowed"
  else
    echo "FAIL: MQLAT.8 $gaps"
    fail=1
  fi
fi

# ── MQLAT-RES.1 ─────────────────────────────────────────────────────────────────────────────
# #4509: after the refreshed shard weights (#4353) land, the next completed merge_group run is
# measured with queue_latency.py and must print every piece of the report. The offline fixture
# exercises the exact report shape of a balanced, post-change merge_group run.
if wants MQLAT-RES.1; then
  python3 -I - "$tmp/mqlat-res1.json" <<'PY'
import json, sys
from datetime import datetime, timedelta, timezone
out = sys.argv[1]
base = datetime(2026, 12, 30, 10, 0, 0, tzinfo=timezone.utc)
def ts(seconds):
    return (base + timedelta(seconds=seconds)).strftime("%Y-%m-%dT%H:%M:%SZ")
jobs = [
    {"name": "classify", "started_at": ts(10), "completed_at": ts(43)},
    {"name": "checks-build", "started_at": ts(46), "completed_at": ts(46 + 582)},
]
starts = 46 + 582 + 8
durations = {1: 825, 2: 810, 3: 830, 4: 805, 5: 820, 6: 812, 7: 828, 8: 818}
for shard in range(1, 9):
    jobs.append({
        "name": f"checks-shard ({shard})",
        "started_at": ts(starts),
        "completed_at": ts(starts + durations[shard]),
    })
jobs.append({"name": "checks-merge", "started_at": ts(starts + 830 + 8),
             "completed_at": ts(starts + 830 + 14)})
jobs.append({"name": "checks", "started_at": ts(starts + 830 + 20),
             "completed_at": ts(starts + 830 + 29)})
json.dump({
    "id": "fixture-mqlat-res1",
    "event": "merge_group",
    "created_at": ts(0),
    "updated_at": ts(starts + 830 + 29),
    "jobs": jobs,
}, open(out, "w"))
PY
  out="$(python3 -I "$QL" --fixture "$tmp/mqlat-res1.json" --budget-check \
    --budget-checks-build 786 --budget-shard-tail 180 --budget-total 1500 2>&1)" && rc=0 || rc=$?
  gaps=""
  [ "$rc" -eq 0 ] || gaps+="within-budget fixture exited $rc: $out; "
  for needle in \
    "total_wall_s=1495" \
    "checks_build_s=582" \
    "shard=1 duration_s=825" \
    "shard=2 duration_s=810" \
    "shard=3 duration_s=830" \
    "shard=4 duration_s=805" \
    "shard=5 duration_s=820" \
    "shard=6 duration_s=812" \
    "shard=7 duration_s=828" \
    "shard=8 duration_s=818" \
    "slowest_shard=3" \
    "median_shard_s=" \
    "shard_tail_s=" \
    "ok: budget"; do
    case "$out" in
      *"$needle"*) ;;
      *) gaps+="missing '$needle'; " ;;
    esac
  done
  if [ -z "$gaps" ]; then
    echo "ok: MQLAT-RES.1 the merge_group report prints total_wall_s, checks_build_s, all eight shard durations, slowest shard, median and tail for a balanced post-change run"
  else
    echo "FAIL: MQLAT-RES.1 $gaps"
    fail=1
  fi
fi

# ── MQLAT-RES.2 ─────────────────────────────────────────────────────────────────────────────
# #4509: checks-build fits its budget — the compile starts at classify's verdict (no cheap-gate
# chain in front of it), uploads the already-compressed archive stored (compression-level 0),
# lists tests from the workspace instead of re-extracting the archive, and the eight shards
# still consume one archive and compile nothing.
if wants MQLAT-RES.2; then
  rc=0
  python3 -I - "$WF" "$QL" "$tmp" <<'PY' || rc=$?
import re
import subprocess
import sys
from pathlib import Path

workflow_path, queue_latency, tmp = sys.argv[1], sys.argv[2], Path(sys.argv[3])
text = Path(workflow_path).read_text(encoding="utf-8")
lines = text.splitlines()


def job_block(name: str) -> str:
    starts = [i for i, line in enumerate(lines) if line.rstrip() == f"  {name}:"]
    if len(starts) != 1:
        raise ValueError(f"expected one {name} job, found {len(starts)}")
    start = starts[0]
    end = next(
        (i for i in range(start + 1, len(lines))
         if re.match(r"^  [A-Za-z0-9_-]+:\s*$", lines[i])),
        len(lines),
    )
    return "\n".join(lines[start:end])


def active(block: str) -> str:
    return "\n".join(line for line in block.splitlines() if not line.lstrip().startswith("#"))


gaps = []
build = job_block("checks-build")
shard = job_block("checks-shard")
build_code = active(build)
shard_code = active(shard)

needs = next((line.strip() for line in build.splitlines() if line.strip().startswith("needs:")), "")
if needs != "needs: [classify]":
    gaps.append(f"checks-build does not start at classify's verdict: {needs!r}")
cond = next((line.strip() for line in build.splitlines() if line.strip().startswith("if:")), "")
for clause in ("needs.policy.result", "needs.checks-early.result",
               "needs.no-private-refs.result", "needs.design-precheck.result",
               "needs.shard-plan.result"):
    if clause in cond:
        gaps.append(f"checks-build still waits on {clause}")
for needle in (
    "nextest archive --locked --profile ci",
    "--archive-file nextest-archive.tar.zst",
    "nextest list --locked --workspace --profile ci",
    "compression-level: 0",
    "name: nextest-archive",
):
    if needle not in build_code:
        gaps.append(f"checks-build lacks {needle!r}")
if "nextest list \\\n            --archive-file" in build_code:
    gaps.append("checks-build re-extracts the archive to list its tests")
for needle in ("--archive-file", "-E \"$filter_expr\"", "nextest run"):
    if needle not in shard_code:
        gaps.append(f"checks-shard lacks {needle!r}")
if re.search(r"\bcargo\s+(?:build|test|nextest|archive)\b", shard_code):
    gaps.append("checks-shard invokes a compiling cargo command")

# Budget instrument: a checks-build below the 786 s budget passes; 800 s is refused naming it.
import json
from datetime import datetime, timedelta, timezone
base = datetime(2026, 12, 30, 10, 0, 0, tzinfo=timezone.utc)
def ts(seconds):
    return (base + timedelta(seconds=seconds)).strftime("%Y-%m-%dT%H:%M:%SZ")
for cb, expected in ((582, 0), (800, 1)):
    fixture = tmp / f"mqlat-res2-{cb}.json"
    jobs = [{"name": "checks-build", "started_at": ts(0), "completed_at": ts(cb)}]
    for s in range(1, 9):
        jobs.append({"name": f"checks-shard ({s})", "started_at": ts(cb),
                     "completed_at": ts(cb + 820)})
    fixture.write_text(json.dumps({
        "id": f"fixture-mqlat-res2-{cb}", "event": "merge_group", "created_at": ts(0),
        "updated_at": ts(cb + 820), "jobs": jobs,
    }), encoding="utf-8")
    proc = subprocess.run(
        [sys.executable, "-I", queue_latency, "--fixture", str(fixture), "--budget-check",
         "--budget-checks-build", "786", "--budget-shard-tail", "180", "--budget-total", "1500"],
        capture_output=True, text=True,
    )
    if (proc.returncode == 0) != (expected == 0):
        gaps.append(f"checks-build {cb}s budget verdict exit {proc.returncode} != {expected}")
    if expected == 1 and "checks-build" not in proc.stdout + proc.stderr:
        gaps.append("over-budget checks-build output does not name checks-build")

if gaps:
    for gap in gaps:
        print(f"FAIL: MQLAT-RES.2 {gap}", file=sys.stderr)
    raise SystemExit(1)
PY
  rc=$?
  if [ "$rc" -eq 0 ]; then
    echo "ok: MQLAT-RES.2 checks-build starts at classify, stores the compressed archive upload, lists tests without re-extracting it, stays below the 786 s budget and no shard compiles"
  else
    echo "FAIL: MQLAT-RES.2 checks-build contract or budget check failed"
    fail=1
  fi
fi

exit "$fail"
