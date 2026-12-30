#!/usr/bin/env python3
"""Is this evidence from a GitHub-hosted CI run of the same commit? (CON-08)

Rust is not compiled on local machines, so a verdict about compiled code comes from a hosted run.
A receipt or a CI evidence pin carries that run as one `hosted_run` record, copied from
`GET /repos/<repository>/actions/runs/<run_id>`:

    {
      "repository": "nonagenticai/conveyor",
      "workflow": ".github/workflows/ci-public.yml",
      "event": "merge_group",
      "run_id": "52677830646",
      "head_sha": "<40-hex>",
      "status": "completed",
      "conclusion": "success"
    }

`hosted_run_problems` is the one rule both readers use: `scripts/release-receipt.py` (the image
revision, S14) and `scripts/verify-project.py --hosted-run` (the loop verdict, T12). It is a pure
function over the recorded facts. It does not call GitHub, so it refuses a missing, local, failed
or wrong-commit record; it cannot detect a record that was typed by hand. `record_from_run` builds
the record from the API document, so a producer never writes one by hand.
"""

from __future__ import annotations

import re

REPOSITORY = "nonagenticai/conveyor"
#: The workflow that runs the suite. `preflight.yml` compiles and runs no suite, so it is no proof.
SUITE_WORKFLOW = ".github/workflows/ci-public.yml"

_SHA_RE = re.compile(r"[0-9a-f]{40}")
_RUN_ID_RE = re.compile(r"[1-9][0-9]*")


def record_from_run(document: dict) -> dict:
    """The `hosted_run` record of one Actions run API document."""
    repository = document.get("repository")
    return {
        "repository": str((repository if isinstance(repository, dict) else {}).get("full_name") or ""),
        "workflow": str(document.get("path") or "").split("@", 1)[0],
        "event": str(document.get("event") or ""),
        "run_id": str(document.get("id") or ""),
        "head_sha": str(document.get("head_sha") or ""),
        "status": str(document.get("status") or ""),
        "conclusion": str(document.get("conclusion") or ""),
    }


def hosted_run_problems(record: object, *, commit: str) -> list[str]:
    """Why `record` does not prove a passing hosted run of `commit` (empty = it does)."""
    if not isinstance(record, dict) or not record:
        return ["no hosted CI run is recorded (hosted_run)"]
    problems: list[str] = []
    if record.get("repository") != REPOSITORY:
        problems.append(f"the hosted run's repository is {record.get('repository')!r}, not {REPOSITORY!r}")
    if record.get("workflow") != SUITE_WORKFLOW:
        problems.append(f"the hosted run's workflow is {record.get('workflow')!r}, not {SUITE_WORKFLOW!r}")
    run_id = record.get("run_id")
    if isinstance(run_id, bool) or not _RUN_ID_RE.fullmatch(str(run_id or "")):
        problems.append(f"{run_id!r} is not a GitHub Actions run id")
    if record.get("status") != "completed" or record.get("conclusion") != "success":
        problems.append(
            f"the hosted run is {record.get('status')!r}/{record.get('conclusion')!r}, "
            "not completed/success"
        )
    head = str(record.get("head_sha") or "")
    if not _SHA_RE.fullmatch(str(commit or "")):
        problems.append(f"the evidence commit {commit!r} is not a full 40-hex commit")
    elif head != commit:
        problems.append(
            f"the hosted run is for commit {head or '<absent>'}, not {commit}: "
            "a run of another commit does not prove this one"
        )
    return problems
