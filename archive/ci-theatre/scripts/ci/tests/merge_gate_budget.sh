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
# Both halves are offline and read from the tree at the head:
#   1. MERGEDISK.1 — the queue's build job (`checks-shard`) measures and names the disk: the
#      #1907 account invoked before the suite and the same account on failure;
#   2. MERGEDISK.3 — `checks-shard` pins nextest and runs the archive's balanced plan. The local
#      gate no longer runs tests (owner direction 2026-11-20), so it has no route to pin;
#      gate_affected_scope.sh proves it compiles nothing.
#
# MERGEDISK.2's static half is asserted below (the merge group runs the package-partitioned
# shards, `checks-merge` is a thin aggregate requiring them, and the required aggregation
# refuses a non-success). No network, no clock, no GitHub context.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

WF=.github/workflows/ci-public.yml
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
     and "--partition" not in shard_code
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
# The shard pins nextest and the balanced plan.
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
pin = "cargo-nextest-0.9.150-x86_64-unknown-linux-gnu.tar.gz"
sum_ = "b0959bc64232974224cf9fb22c915845398c0e8668fa7831eb5b43fb1eef781f"

failures = []
checks = [
    ("the pinned nextest is installed in the archive build job", pin in build and sum_ in build),
    ("the pinned nextest is installed in the shard job", pin in shard and sum_ in shard),
    ("the archive job builds and uploads the archive", "nextest archive --locked --profile ci" in build
     and "name: nextest-archive" in build and "retention-days: 1" in build),
    ("the shard job downloads the archive and balanced shard plan and runs its filter list",
     "--archive-file" in shard and "name: shard-plan" in shard
     and '-E "$filter_expr"' in shard and "--partition" not in shard
     and "actions/download-artifact@" in shard),
    ("the shard job no longer uses the package split", "shard_packages.py" not in shard),
]
for label, passed in checks:
    print(("ok" if passed else "FAIL") + ": " + label)
    if not passed:
        failures.append(label)
sys.exit(1 if failures else 0)
PY
rc=$?
[ "$rc" -eq 0 ] && ok "MERGEDISK.3 the shards run the archive's balanced plan" || bad "MERGEDISK.3 the shards' test selection is wrong"

exit "$fail"
