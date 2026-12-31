#!/usr/bin/env bash
# @verify=DORDISPATCH-1.1 — a dispatched run resolves the issue number from the input
# @verify=DORDISPATCH-1.2 — the issues event keeps its original trigger and resolution
#
# Pins the dispatchable issue-dor trigger: two issue-dor runs were stuck queued with no jobs
# since 2026-12-07 (run 47900786035) and GitHub refuses to cancel them (HTTP 409 "Cannot cancel
# a workflow run that has not been queued yet"). The workflow now accepts workflow_dispatch with
# a required string `issue_number` input; the concurrency group and the checked NUMBER both use
# the dispatch-or-event fallback so a dispatched run and an issues event resolve the same way.
# Offline and seconds: the workflow file is parsed directly, no network, no compilation.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

WORKFLOW=.github/workflows/issue-dor.yml

python3 - "$WORKFLOW" <<'PY'
import re
import sys

path = sys.argv[1]
lines = open(path, encoding="utf-8").read().splitlines()
fail = False
ok_lines = []


def fail_msg(message):
    global fail
    print(f"FAIL: {message}", file=sys.stderr)
    fail = True


def top_block(name):
    """Lines under a column-0 `<name>:` key, stopping at the next top-level key."""
    start = None
    for index, line in enumerate(lines):
        if line == f"{name}:":
            start = index + 1
            break
    if start is None:
        fail_msg(f"{path} has no `{name}:` block")
        return []
    end = len(lines)
    for index in range(start, len(lines)):
        if lines[index] and not lines[index].startswith((" ", "\t", "#")):
            end = index
            break
    return lines[start:end]


def indented(line, spaces):
    return line.startswith(" " * spaces) and line[spaces] != " "


EXPECTED = "${{ inputs.issue_number || github.event.issue.number }}"

# DORDISPATCH-1.1 / DORDISPATCH-1.2: the `on:` triggers.
on_block = top_block("on")
issues_index = next(
    (i for i, line in enumerate(on_block) if indented(line, 2) and line.strip() == "issues:"),
    None,
)
if issues_index is None:
    fail_msg("`on:` has no `issues:` trigger")
else:
    types = []
    for line in on_block[issues_index + 1 :]:
        if indented(line, 2):
            break
        match = re.match(r"^\s{4}types:\s*\[(.*)\]\s*$", line)
        if match:
            types = [item.strip() for item in match.group(1).split(",") if item.strip()]
            break
    if set(types) != {"opened", "edited", "reopened"}:
        fail_msg(
            f"`issues` trigger types are {types!r}, expected opened, edited, reopened"
        )
    else:
        ok_lines.append("ok: DORDISPATCH-1.2 issues trigger keeps opened, edited, reopened")

dispatch_index = next(
    (
        i
        for i, line in enumerate(on_block)
        if indented(line, 2) and line.strip() == "workflow_dispatch:"
    ),
    None,
)
if dispatch_index is None:
    fail_msg("`on:` has no `workflow_dispatch:` trigger")
else:
    fields = {}
    in_issue_number = False
    for line in on_block[dispatch_index + 1 :]:
        if indented(line, 2):
            break
        if indented(line, 6) and line.strip() == "issue_number:":
            in_issue_number = True
            continue
        if in_issue_number:
            if re.match(r"^\s{6}\S", line):
                in_issue_number = False
                continue
            match = re.match(r"^\s{8}([a-z_]+):\s*(.*?)\s*$", line)
            if match:
                fields[match.group(1)] = match.group(2).strip().strip('"')
    if not fields:
        fail_msg("`workflow_dispatch` declares no `issue_number` input")
    else:
        if fields.get("type") != "string":
            fail_msg(
                f"`workflow_dispatch.inputs.issue_number.type` is {fields.get('type')!r}, "
                "expected string"
            )
        if fields.get("required") != "true":
            fail_msg(
                f"`workflow_dispatch.inputs.issue_number.required` is "
                f"{fields.get('required')!r}, expected true"
            )
        if not fields.get("description"):
            fail_msg("`workflow_dispatch.inputs.issue_number` has no description")
        if not fail:
            ok_lines.append(
                "ok: DORDISPATCH-1.1 workflow_dispatch declares required string issue_number input"
            )

# DORDISPATCH-1.1 / DORDISPATCH-1.2: both the concurrency group and NUMBER carry the fallback.
group_lines = [
    line.strip()
    for line in top_block("concurrency")
    if line.strip().startswith("group:")
]
expected_group = f"group: issue-dor-{EXPECTED}"
if group_lines != [expected_group]:
    fail_msg(
        f"concurrency group is {group_lines!r}, expected {[expected_group]!r}"
    )
else:
    ok_lines.append(f"ok: DORDISPATCH-1.1 concurrency group is issue-dor-{EXPECTED}")
    ok_lines.append(
        f"ok: DORDISPATCH-1.2 issue number fallback is {EXPECTED}"
    )

jobs_block = top_block("jobs")
job_start = next(
    (i for i, line in enumerate(jobs_block) if indented(line, 2) and line.strip() == "contract:"),
    None,
)
if job_start is None:
    fail_msg("jobs has no `contract:` job")
else:
    job_block = []
    for line in jobs_block[job_start + 1 :]:
        if indented(line, 2):
            break
        job_block.append(line)
    if any(re.match(r"^\s{4}if:\s*", line) for line in job_block):
        fail_msg("the `contract` job gained a job-level `if:`, changing issues-event behaviour")
    number_lines = [line.strip() for line in job_block if line.strip().startswith("NUMBER:")]
    expected_number = f"NUMBER: {EXPECTED}"
    if number_lines != [expected_number]:
        fail_msg(f"contract job NUMBER is {number_lines!r}, expected {[expected_number]!r}")
    else:
        ok_lines.append(f"ok: DORDISPATCH-1.1 contract job NUMBER is {EXPECTED}")

if fail:
    sys.exit(1)
for line in ok_lines:
    print(line)
print("ok: issue-dor workflow_dispatch input and fallback expressions pinned")
PY
