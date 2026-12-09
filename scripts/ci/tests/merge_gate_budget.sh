#!/usr/bin/env bash
# Fixture matrix for the queue gate's disk budget (conveyor#1939).
#
# The subject is the merge-group `checks-merge` job and check 2b of `gate-affected.sh`.
# Measured on run 48173009988: the gate started with 82 GB free and had 58 MB left when its
# test command `-p <five crates>` recompiled the whole dependency graph beside the tree
# rust-cache had restored (that build's feature unification differs from the whole-workspace
# one main's shards cache), then the runner could not write its diag log.
#
# Three halves, all offline and read from the tree at the head:
#   1. MERGEDISK.1 — the job measures and names the disk at the gate boundary: a floor step that
#      refuses below the configured space with the measured number, the #1907 account invoked
#      before the gate, and the same account on failure;
#   2. MERGEDISK.3 — check 2b still runs the SAME tests: the queue route builds the whole
#      workspace with the pinned nextest and filters to exactly the affected packages at run
#      time; the fallback keeps the `-p --lib --tests` form; no skip or extra filter;
#   3. the behavioral check extracts `run_package_tests` and runs it against a stub nextest and
#      a stub guard, asserting the exact argv on both routes.
#
# MERGEDISK.2's static half is asserted below (the merge job's trigger, the one diff-scoped gate
# on the queue's explicit merge commit, the floor's order, and the required aggregation that
# refuses a non-success); its live half is the delivering PR's own merge-group run, recorded in
# the PR body: `gh run list --event merge_group --limit 5`.
# No network, no clock, no GitHub context.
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
# The job carries the floor, the before-account and the failure-account.
python3 - "$WF" "$tmp" <<'PY'
import sys
from pathlib import Path

workflow = Path(sys.argv[1]).read_text(encoding="utf-8")
lines = workflow.splitlines()

def job_block(name: str) -> str:
    start = next((i for i, line in enumerate(lines) if line.strip() == f"{name}:"), None)
    if start is None:
        sys.exit(f"FAIL: no job {name}")
    end = next(
        (i for i in range(start + 1, len(lines)) if lines[i] and not lines[i].startswith(" ")),
        len(lines),
    )
    return "\n".join(lines[start:end])

job = job_block("checks-merge")
failures = []
checks = [
    ("the floor step is present", "disk floor and account (before the gate)" in job),
    ("the floor is configured", "MERGE_DISK_FLOOR_GB" in job),
    ("the floor names the measurement in its refusal",
     "the queue gate needs at least" in job and "measured ${free_gb} GB" in job),
    ("the account is invoked before the gate", "bash -c \"$DISK_ACCOUNT\"" in job),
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
[ "$rc" -eq 0 ] && ok "MERGEDISK.1 the gate boundary has the floor and the account" || bad "MERGEDISK.1 the gate boundary lacks the floor or the account"

# @verify=MERGEDISK.2
# The merge-group path is the gate that decides the merge: checks-merge runs only on the merge
# group, its step runs the one diff-scoped gate on the queue's explicit merge commit with the
# queue route set, the disk floor precedes it, and the required `checks` aggregation refuses any
# non-success. The live half (this PR's own merge-group run) is recorded after the queue.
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
        (i for i in range(start + 1, len(lines)) if lines[i] and not lines[i].startswith(" ")),
        len(lines),
    )
    return "\n".join(lines[start:end])

merge = job_block("checks-merge")
checks = job_block("checks")
gate_at = merge.find("bash scripts/ci/gate-affected.sh")
floor_at = merge.find("MERGE_DISK_FLOOR_GB")
tests = [
    ("checks-merge runs on the merge group only", "github.event_name == 'merge_group'" in merge),
    ("the merge gate is the one diff-scoped gate",
     "the diff-scoped gate on the synthetic merge commit" in merge and gate_at != -1),
    ("the gate takes the queue's explicit base and head",
     "merge_group.base_sha" in merge and "merge_group.head_sha" in merge),
    ("the queue route is set on the gate step", 'MERGE_GATE_NEXTEST: "1"' in merge),
    ("the disk floor precedes the gate", floor_at != -1 and gate_at != -1 and floor_at < gate_at),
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
[ "$rc" -eq 0 ] && ok "MERGEDISK.2 the merge group's gate is the fixed one and a non-success blocks the merge" || bad "MERGEDISK.2 the merge-group path is not wired to the fixed gate"

# @verify=MERGEDISK.3
# The queue route builds the whole workspace with the pinned nextest; the filter names exactly
# the affected packages; the fallback is unchanged.
python3 - "$WF" "$GATE" <<'PY'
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
        (i for i in range(start + 1, len(lines)) if lines[i] and not lines[i].startswith(" ")),
        len(lines),
    )
    return "\n".join(lines[start:end])

shard = job_block("checks-shard")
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
    ("the pinned nextest is installed in the merge job", pin in merge and sum_ in merge),
    ("the merge job and the shards pin the same nextest", pin in shard and sum_ in shard),
    ("the gate step sets MERGE_GATE_NEXTEST", 'MERGE_GATE_NEXTEST: "1"' in merge),
    ("the gate step names NEXTEST_BIN", "NEXTEST_BIN: ${{ runner.temp }}/cargo-nextest" in merge),
    ("check 2b passes the affected packages", calls_2b),
    ("check 2 passes its packages", calls_2),
    ("the queue route builds the whole workspace", "--workspace" in body),
    ("the queue route filters by package", 'package($p)' in body),
    ("the queue route keeps the no-tests refusal", "--no-tests=fail" in body),
    ("the queue route is locked", "--locked" in body),
    ("the queue route is gated on the merge variable", "MERGE_GATE_NEXTEST" in body),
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
  MERGE_GATE_NEXTEST=0 NEXTEST_BIN="$tmp/nextest-stub" \
  bash -c 'source "$1"; shift; run_package_tests "conveyor-api conveyor-pack"' _ "$tmp/helper.sh"

expected2="$tmp/guard.expected"
printf '%s\n' test -p conveyor-api -p conveyor-pack --lib --tests -- --test-threads=1 >"$expected2"
if diff -u "$expected2" "$tmp/guard.argv2" >"$tmp/guard.diff"; then
  ok "the local route's argv keeps the package-scoped test form"
else
  cat "$tmp/guard.diff"
  bad "the local route's argv changed"
fi

exit "$fail"
