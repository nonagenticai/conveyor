#!/usr/bin/env bash
# Fixture matrix for the queue gate's disk budget (conveyor#1939, re-scoped #2575).
#
# The subject is the merge-group gate and the shards that now run it. Measured on run
# 48173009988: the gate started with 82 GB free and had 58 MB left when its test command
# `-p <five crates>` recompiled the whole dependency graph beside the tree rust-cache had
# restored, then the runner could not write its diag log. #2575 retired that whole-workspace
# queue build: the queue now runs the four package-partitioned `checks-shard` jobs and a thin
# `checks-merge` aggregate.
#
# Three halves, all offline and read from the tree at the head:
#   1. MERGEDISK.1 — the queue's build job (`checks-shard`) measures and names the disk: the
#      #1907 account invoked before the suite and the same account on failure;
#   2. MERGEDISK.3 — `checks-shard` pins nextest and the package split, and `gate-affected.sh`
#      check 2b still keeps both its routes intact (the local gate still uses it);
#   3. the behavioral check extracts `run_package_tests` and runs it against a stub nextest and
#      a stub guard, asserting the exact argv on both routes.
#
# MERGEDISK.2's static half is asserted below (the merge group runs the package-partitioned
# shards, `checks-merge` is a thin aggregate requiring them, and the required aggregation
# refuses a non-success). No network, no clock, no GitHub context.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

WF=.github/workflows/ci-public.yml
GATE=scripts/ci/gate-affected.sh
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# @verify=MERGEDISK.1
# The queue's build job carries the before-account and the failure-account (#2575).
python3 - "$WF" "$tmp" <<'PY'
import re
import sys
from pathlib import Path

workflow = Path(sys.argv[1]).read_text(encoding="utf-8")
lines = workflow.splitlines()

def job_block(name: str) -> str:
    start = next((i for i, line in enumerate(lines) if line.strip() == f"{name}:"), None)
    if start is None:
        sys.exit(f"FAIL: no job {name}")
    end = next(
        (i for i in range(start + 1, len(lines)) if re.match(r"^  \S", lines[i])),
        len(lines),
    )
    return "\n".join(lines[start:end])

job = job_block("checks-shard")
failures = []
checks = [
    ("the account is present before the suite", "disk account (before the suite)" in job),
    ("the account is invoked before the suite", "bash -c \"$DISK_ACCOUNT\"" in job),
    ("the account names the filesystem", "df -h / /tmp" in job),
    ("the account names the docker layers", "docker system df" in job),
    ("the account names PGDATA and WAL", "/var/lib/postgresql/data/pg_wal" in job),
    ("the account names the database count", "pg_database_size(datname)" in job),
    ("the failure account runs on failure",
     "disk account (on failure)" in job and "if: failure()" in job),
    ("check 2b prints the test-phase free space",
     "check 2b: $TEST_PKGS; disk free" in Path("scripts/ci/gate-affected.sh").read_text(encoding="utf-8")),
]
for label, passed in checks:
    print(("ok" if passed else "FAIL") + ": " + label)
    if not passed:
        failures.append(label)
sys.exit(1 if failures else 0)
PY
rc=$?
[ "$rc" -eq 0 ] && ok "MERGEDISK.1 the queue's shard job reports the disk before the suite and on failure" || bad "MERGEDISK.1 the queue's shard job lacks the disk account"

# @verify=MERGEDISK.2
# The merge-group path runs the same compile-once archive, eight shards and doctest job as a
# PR; `checks-merge` is a thin aggregate that requires them, and the `checks` aggregation
# refuses a non-success.
python3 - "$WF" <<'PY'
import re
import sys
from pathlib import Path

workflow = Path(sys.argv[1]).read_text(encoding="utf-8")
lines = workflow.splitlines()

def job_block(name: str) -> str:
    start = next((i for i, line in enumerate(lines) if line.strip() == f"{name}:"), None)
    if start is None:
        sys.exit(f"FAIL: no job {name}")
    end = next(
        (i for i in range(start + 1, len(lines)) if re.match(r"^  \S", lines[i])),
        len(lines),
    )
    return "\n".join(lines[start:end])

shard = job_block("checks-shard")
build = job_block("checks-build")
merge = job_block("checks-merge")
checks = job_block("checks")
merge_code = "\n".join(
    line for line in merge.splitlines() if not line.lstrip().startswith("#")
)
merge_needs = re.search(r"needs:\s*(\[[^\]]*\])", merge)
shard_code = "\n".join(
    line for line in shard.splitlines() if not line.lstrip().startswith("#")
)
tests = [
    ("checks-merge runs on the merge group only", "github.event_name == 'merge_group'" in merge),
    ("checks-shard is no longer excluded from merge_group",
     "github.event_name != 'merge_group'" not in shard_code),
    ("checks-build archives the workspace once",
     "nextest archive --locked --profile ci" in build
     and "--archive-file nextest-archive.tar.zst" in build
     and "name: nextest-archive" in build),
    ("checks-shard downloads the archive and balanced shard plan and runs its filter list",
     "actions/download-artifact@" in shard_code
     and "name: nextest-archive" in shard_code
     and "name: shard-plan" in shard_code
     and 'scripts/ci/shard_plan.py --plan "$RUNNER_TEMP/shard-plan.json"' in shard_code
     and '-E "$filter_expr"' in shard_code
     and not any(
         "--partition" in line and "shard_s3_profile.py" not in line
         for line in shard_code.splitlines()
     )
     and "shard_packages" not in shard_code),
    ("checks-merge is a thin aggregate (no gate or compile)",
     "gate-affected.sh" not in merge_code and "nextest" not in merge_code and "cargo " not in merge_code),
    ("checks-merge requires the build, shards, doctests and plan",
     merge_needs is not None and "checks-shard" in merge_needs.group(1)
     and "checks-build" in merge_needs.group(1)
     and "checks-doc" in merge_needs.group(1)
     and "shard-plan" in merge_needs.group(1)),
    ("the required checks aggregation depends on checks-merge",
     re.search(r"needs:\s*\[[^\]]*checks-merge", checks) is not None),
    ("a non-success merge gate fails the required context",
     "checks-merge finished" in checks and "not 'success'" in checks),
]
failures = []
for label, passed in tests:
    print(("ok" if passed else "FAIL") + ": " + label)
    if not passed:
        failures.append(label)
sys.exit(1 if failures else 0)
PY
rc=$?
[ "$rc" -eq 0 ] && ok "MERGEDISK.2 the merge group runs the package-partitioned shards and a non-success blocks the merge" || bad "MERGEDISK.2 the merge-group path is not wired to the shards"

# @verify=MERGEDISK.3
# The shard pins nextest and the package split; gate-affected.sh keeps both of its routes
# (the local gate still uses it), and check 2b still names the affected packages.
python3 - "$WF" "$GATE" <<'PY'
import re
import sys
from pathlib import Path

workflow = Path(sys.argv[1]).read_text(encoding="utf-8")
gate = Path(sys.argv[2]).read_text(encoding="utf-8")
lines = workflow.splitlines()

def job_block(name: str) -> str:
    start = next((i for i, line in enumerate(lines) if line.strip() == f"{name}:"), None)
    if start is None:
        sys.exit(f"FAIL: no job {name}")
    end = next(
        (i for i in range(start + 1, len(lines)) if re.match(r"^  \S", lines[i])),
        len(lines),
    )
    return "\n".join(lines[start:end])

shard = job_block("checks-shard")
build = job_block("checks-build")
merge = job_block("checks-merge")
pin = "cargo-nextest-0.9.150-x86_64-unknown-linux-gnu.tar.gz"
sum_ = "b0959bc64232974224cf9fb22c915845398c0e8668fa7831eb5b43fb1eef781f"

helper = gate.split("run_package_tests() {", 1)
if len(helper) != 2:
    sys.exit("FAIL: gate-affected.sh has no run_package_tests")
body = helper[1].split("\n}\n", 1)[0]

calls_2b = "run_package_tests \"$TEST_PKGS\"" in gate
calls_2 = "run_package_tests \"$PKGS\"" in gate

failures = []
checks = [
    ("the pinned nextest is installed in the archive build job", pin in build and sum_ in build),
    ("the pinned nextest is installed in the shard job", pin in shard and sum_ in shard),
    ("the archive job builds and uploads the archive", "nextest archive --locked --profile ci" in build
     and "name: nextest-archive" in build and "retention-days: 1" in build),
    ("the shard job downloads the archive and balanced shard plan and runs its filter list",
     "--archive-file" in shard and "name: shard-plan" in shard
     and '-E "$filter_expr"' in shard
     and not any(
         "--partition" in line and "shard_s3_profile.py" not in line
         for line in shard.splitlines()
     )
     and "actions/download-artifact@" in shard),
    ("the shard job no longer uses the package split", "shard_packages.py" not in shard),
    ("check 2b passes the affected packages", calls_2b),
    ("check 2 passes its packages", calls_2),
    ("the queue route builds the whole workspace", "--workspace" in body),
    ("the queue route filters by package", 'package($p)' in body),
    ("the queue route keeps the no-tests refusal", "--no-tests=fail" in body),
    ("the queue route is locked", "--locked" in body),
    ("the queue route is gated on the merge variable", "MERGE_GATE_NEXTEST" in body),
    ("the local nextest route is gated on the host opt-in",
     "GATE_LOCAL_NEXTEST" in body and "NEXTEST_BIN" in body),
    ("the fallback keeps the package-scoped target set", "--lib --tests" in body),
    ("no test-dropping flag appears", "--skip" not in gate),
]
for label, passed in checks:
    print(("ok" if passed else "FAIL") + ": " + label)
    if not passed:
        failures.append(label)
sys.exit(1 if failures else 0)
PY
rc=$?
[ "$rc" -eq 0 ] && ok "MERGEDISK.3 the queue route runs the same tests, cache-compatible" || bad "MERGEDISK.3 the queue route's test selection is wrong"

# ── the behavioral half: extract run_package_tests and pin both routes' argv ────────────────
{
  echo 'run_guarded() { printf "%s\n" "$@" >"$GUARD_LOG"; return 0; }'
  echo 'CARGO_RUN=(cargo)'
  awk '/^run_package_tests\(\) \{/{on=1} on{print} on && /^\}$/{exit}' "$GATE"
} >"$tmp/helper.sh"

cat >"$tmp/nextest-stub" <<'SH'
#!/usr/bin/env bash
printf '%s\n' "$@" >"$NEXTEST_LOG"
echo "stub: ok"
SH
chmod +x "$tmp/nextest-stub"

NEXTEST_LOG="$tmp/nextest.argv" GUARD_LOG="$tmp/guard.argv" \
  MERGE_GATE_NEXTEST=1 NEXTEST_BIN="$tmp/nextest-stub" \
  bash -c 'source "$1"; shift; run_package_tests "conveyor-api conveyor-pack"' _ "$tmp/helper.sh"

expected="$tmp/nextest.expected"
printf '%s\n' nextest run --workspace --no-tests=fail --color never --locked \
  -E 'package(conveyor-api) + package(conveyor-pack)' >"$expected"
if diff -u "$expected" "$tmp/nextest.argv" >"$tmp/nextest.diff"; then
  ok "the queue route's argv is nextest run --workspace ... -E 'package(a) + package(b)'"
else
  cat "$tmp/nextest.diff"
  bad "the queue route's argv differs from the expected filter"
fi

NEXTEST_LOG="$tmp/nextest.argv2" GUARD_LOG="$tmp/guard.argv2" \
  MERGE_GATE_NEXTEST=0 GATE_LOCAL_NEXTEST=0 NEXTEST_BIN="$tmp/nextest-stub" \
  bash -c 'source "$1"; shift; run_package_tests "conveyor-api conveyor-pack"' _ "$tmp/helper.sh"

expected2="$tmp/guard.expected"
printf '%s\n' test -p conveyor-api -p conveyor-pack --lib --tests -- --test-threads=1 >"$expected2"
if diff -u "$expected2" "$tmp/guard.argv2" >"$tmp/guard.diff"; then
  ok "the local route's argv keeps the package-scoped test form"
else
  cat "$tmp/guard.diff"
  bad "the local route's argv changed"
fi

NEXTEST_LOG="$tmp/nextest.argv3" GUARD_LOG="$tmp/guard.argv3" \
  MERGE_GATE_NEXTEST=0 GATE_LOCAL_NEXTEST=1 NEXTEST_BIN="$tmp/nextest-stub" \
  bash -c 'source "$1"; shift; run_package_tests "conveyor-api conveyor-pack"' _ "$tmp/helper.sh"

expected3="$tmp/guard.expected3"
printf '%s\n' nextest run -p conveyor-api -p conveyor-pack --no-tests=fail --color never --locked >"$expected3"
if diff -u "$expected3" "$tmp/guard.argv3" >"$tmp/guard3.diff"; then
  ok "the local nextest route's argv uses -p with --no-tests=fail --locked"
else
  cat "$tmp/guard3.diff"
  bad "the local nextest route's argv changed"
fi

exit "$fail"
