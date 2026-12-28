#!/usr/bin/env python3
# @verify=RIVER.9 -- the verdict-pool contract for `classify` and `checks`.
# @verify=RIVER.10 -- a body edit is not a `ci` trigger, so it cannot supersede a suite.
# @verify=RIVER.11 -- the alarm runs off the suite pool (`queue-alarm` on `arc-small`).
"""The runner pool of the merge gate, asserted from the workflow as text.

The required merge-gate context `checks` must run on the org's trusted self-hosted pool for a
same-repo PR and every push/merge_group run, and stay on GitHub-hosted for a fork PR (a fork can
edit `runs-on`). #2964: `classify` always runs on GitHub-hosted ubuntu-latest for every event, so
`cargo metadata` works and it never waits on the estate pool. A body edit must not be an event
trigger: a replacement run would cancel the in-flight suite. Stdlib only, no network; the
workflow is read as text so the assertions do not depend on a YAML library.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
WORKFLOW = ROOT / ".github" / "workflows" / "ci-public.yml"
EXPECTED_RUNS_ON = (
    "${{ (github.event_name == 'push' || "
    "(github.event_name == 'pull_request' && "
    "github.event.pull_request.head.repo.full_name == github.repository)) "
    "&& 'arc-medium' || 'ubuntu-latest' }}"
)

failures = 0


def check(name: str, ok: bool, detail: str) -> None:
    global failures
    print(f"{'ok' if ok else 'FAIL'}: {name}{(' -- ' + detail) if detail else ''}")
    if not ok:
        failures += 1


def section(lines: list[str], key: str) -> list[str] | None:
    """The two-space block for `key:`, ending at the next two-space key."""
    starts = [i for i, line in enumerate(lines) if re.fullmatch(rf"  {re.escape(key)}:\s*", line)]
    if len(starts) != 1:
        return None
    start = starts[0]
    end = next(
        (
            i
            for i in range(start + 1, len(lines))
            if re.fullmatch(r"  [A-Za-z0-9_-]+:\s*", lines[i])
        ),
        len(lines),
    )
    return lines[start:end]


def runs_on_of(lines: list[str], job: str) -> str | None:
    block = section(lines, job)
    if block is None:
        return None
    for line in block:
        match = re.fullmatch(r"\s*runs-on:\s*(.*?)\s*", line)
        if match:
            return match.group(1)
    return None


def main() -> int:
    text = WORKFLOW.read_text(encoding="utf-8")
    lines = text.splitlines()

    # (a) the pull_request trigger must not fire on a body edit.
    types = None
    for line in section(lines, "pull_request") or []:
        match = re.fullmatch(r"\s*types:\s*\[(.*)\]\s*", line)
        if match:
            types = [item.strip().strip("'\"") for item in match.group(1).split(",")]
            break
    types_ok = types is not None and "edited" not in types
    check("pull_request types exclude a body edit", types_ok, f"types={types}")

    # (b) checks declares the trusted-pool expression; classify always uses ubuntu-latest (#2964).
    got = runs_on_of(lines, "checks")
    check("checks runs on the trusted pool for same-repo runs", got == EXPECTED_RUNS_ON, f"runs-on={got}")
    got = runs_on_of(lines, "classify")
    check("classify runs on ubuntu-latest for every event", got == "ubuntu-latest", f"runs-on={got}")

    # (c) no dead edited-only mode survives.
    check("edited_only is absent from the workflow", "edited_only" not in text, "")

    # (d) the alarm must not compete with the suites it polices.
    alarm = (ROOT / ".github" / "workflows" / "queue-alarm.yml").read_text(encoding="utf-8")
    alarm_job = runs_on_of(alarm.splitlines(), "alarm")
    check("queue-alarm runs off the suite pool", alarm_job == "arc-small", f"runs-on={alarm_job}")

    if failures:
        print(f"verdict-pool: {failures} check(s) failed")
        return 1
    print("verdict-pool: all checks passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
