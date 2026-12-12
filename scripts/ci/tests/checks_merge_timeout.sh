#!/usr/bin/env bash
# Asserts that the merge-queue gate's job cap bounds a hang, not a cold compile (#2404).
#
# @verify=CHECKSMERGE.1 — a cold merge-group entry completes the diff-scoped gate
#
# The `checks-merge` job in `.github/workflows/ci-public.yml` must carry
# `timeout-minutes: 240`: it has to cover a cold compile (measured 119 minutes and still
# running), and it must stay inside the merge queue's 300-minute check-response timeout.
# Offline and seconds: the workflow file is parsed directly, no network, no compilation.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

WORKFLOW=.github/workflows/ci-public.yml

python3 - "$WORKFLOW" <<'PY'
import re
import sys

path = sys.argv[1]
lines = open(path, encoding="utf-8").read().splitlines()


def job_block(name):
    start = None
    for index, line in enumerate(lines):
        if line.startswith("  ") and not line.startswith("    ") and line.strip() == f"{name}:":
            start = index
            break
    if start is None:
        sys.exit(f"FAIL: {path} has no `{name}:` job")
    end = len(lines)
    for index in range(start + 1, len(lines)):
        if re.match(r"^  \S", lines[index]) and not lines[index].startswith("    "):
            end = index
            break
    return lines[start:end]


caps = [
    line.strip()
    for line in job_block("checks-merge")
    if re.match(r"^    timeout-minutes:\s*\S+", line)
]
if not caps:
    sys.exit("FAIL: the `checks-merge` job carries no timeout-minutes")
value = caps[0].split(":", 1)[1].strip()
if value != "240":
    sys.exit(
        f"FAIL: `checks-merge` timeout-minutes is {value}, expected 240 "
        "(the merge queue's check_response_timeout_minutes is 300)"
    )
print(f"ok: `checks-merge` timeout-minutes is {value}")
PY
