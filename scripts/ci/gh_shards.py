#!/usr/bin/env python3
"""The `checks-shard` rules of the merge verdict, in one place (conveyor#1475, redo #1656 P4).

WHY THIS FILE EXISTS
--------------------
The merge verdict's whole claim is that a merged change is green only when the push run at its
merge commit carries green `checks-shard` jobs. Two things were measured failing that claim: the
jobs API wraps every page as `{"total_count": N, "jobs": [...]}` (the first live verdict, run
47317139974, returned RED on an all-green run because only plain lists were flattened), and an
aggregate `checks` can be green because the test job was skipped. The flattener and the shard
selection lived inside `merge_verdict.py` while its harness re-stated the expectations as its own
fixtures, so a rule change could outrun its proof.

This module is the one home: `merge_verdict.py` calls `flatten_jobs`, `select_shards` and
`evaluate`; the harness runs this file's `--self-test`, whose case table is the refusal matrix
(red shard, skipped shard, no shard, the API page wrapper, docs-only, all green).

    python3 -I scripts/ci/gh_shards.py --self-test

Exit 0 every case matches, 1 a case drifted.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from typing import Any, Iterable

# The test jobs the workflow declares: `checks-shard` and its numbered siblings.
SHARD_RE = re.compile(r"^checks-shard(?: \(\d+\))?$")

# The only conclusion a shard may carry for a real push. A docs-only push legitimately records
# the shards as `skipped` (the aggregate short-circuits it too), so there that is expected.
REQUIRED_CONCLUSION = "success"
DOCS_ONLY_CONCLUSIONS = frozenset({"success", "skipped"})


def _normalise(job: dict) -> dict:
    return {"name": str(job.get("name", "")), "conclusion": job.get("conclusion")}


def flatten_jobs(payload: Any) -> list[dict]:
    """The job records of a `/actions/runs/{id}/jobs` answer, whatever page shape it arrived in.

    Accepted shapes: a slurped list of pages; a page that is a bare list; a page that is the
    API's `{"total_count": N, "jobs": [...]}` wrapper (the live shape); a single bare job dict.
    Anything that is not a job dict is ignored, so a malformed page can never read as a green
    shard.
    """
    if payload is None:
        return []
    pages = payload if isinstance(payload, (list, tuple)) else [payload]
    jobs: list[dict] = []
    for page in pages:
        if isinstance(page, list):
            jobs.extend(job for job in page if isinstance(job, dict))
        elif isinstance(page, dict) and isinstance(page.get("jobs"), list):
            jobs.extend(job for job in page["jobs"] if isinstance(job, dict))
        elif isinstance(page, dict):
            jobs.append(page)
    return [_normalise(job) for job in jobs]


def select_shards(jobs: Iterable[dict]) -> list[dict]:
    """The `checks-shard` / `checks-shard (N)` jobs, in the order the run carried them."""
    return [job for job in jobs if SHARD_RE.match(str(job.get("name", "")).strip())]


def evaluate(
    jobs: Iterable[dict], *, run: Any, head_sha: str, docs_only: bool = False
) -> tuple[list[dict], list[str]]:
    """The shard list and every reason the run is not green (no reasons = green).

    A missing shard job is red unless the push is docs-only. A shard is green only at `success`;
    docs-only additionally accepts the expected `skipped`. Each reason names the job and the run
    it came from, so a refused verdict can be traced without the log.
    """
    shards = select_shards(jobs)
    origin = f"run {run} at {head_sha or '?'}"
    reasons: list[str] = []
    if not docs_only and not shards:
        reasons.append(f"no checks-shard job in {origin}: the test job did not run")
    allowed = DOCS_ONLY_CONCLUSIONS if docs_only else frozenset({REQUIRED_CONCLUSION})
    for shard in shards:
        if shard["conclusion"] not in allowed:
            reasons.append(f"{shard['name']} finished {shard['conclusion']!r} in {origin}")
    return shards, reasons


@dataclass(frozen=True)
class Case:
    """One row of the refusal matrix: a run's jobs in, a verdict and its named reasons out."""

    name: str
    payload: Any
    verdict: str
    expects: tuple[str, ...] = ()
    docs_only: bool = False
    run: int = 9001
    head_sha: str = "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432"


def _jobs(conclusions: list[str]) -> list[dict]:
    return [
        {"name": "classify", "conclusion": "success"},
        {"name": "checks", "conclusion": "success"},
        *(
            {"name": f"checks-shard ({index})", "conclusion": conclusion}
            for index, conclusion in enumerate(conclusions, 1)
        ),
    ]


def _page(conclusions: list[str]) -> dict:
    jobs = _jobs(conclusions)
    return {"total_count": len(jobs), "jobs": jobs}


_GREEN = ["success", "success", "success", "success"]

CASES = (
    Case("the API page wrapper (the first live run's defect)", [_page(_GREEN)], "green"),
    Case(
        "a red shard is red and names the shard and its run",
        _jobs(["failure", "success", "success", "success"]),
        "red",
        ("checks-shard (1)", "failure", "9001"),
    ),
    Case(
        "a red shard inside the page wrapper is still red",
        [_page(["success", "failure", "success", "success"])],
        "red",
        ("checks-shard (2)", "failure"),
    ),
    Case(
        "a skipped test job is not green",
        _jobs(["success", "skipped", "success", "success"]),
        "red",
        ("checks-shard (2)", "skipped"),
    ),
    Case("every shard success is green", _jobs(_GREEN), "green"),
    Case(
        "no shard job is not green",
        _jobs([]),
        "red",
        ("did not run",),
    ),
    Case(
        "a docs-only push with no shard job is green",
        _jobs([]),
        "green",
        docs_only=True,
    ),
    Case(
        "a docs-only push's skipped shard is green",
        _jobs(["skipped", "skipped", "skipped", "skipped"]),
        "green",
        docs_only=True,
    ),
    Case(
        "a docs-only push's failed shard is still red",
        _jobs(["failure", "skipped", "skipped", "skipped"]),
        "red",
        ("checks-shard (1)", "failure"),
        docs_only=True,
    ),
)


def self_test() -> int:
    failures = 0
    for case in CASES:
        shards, reasons = evaluate(
            flatten_jobs(case.payload),
            run=case.run,
            head_sha=case.head_sha,
            docs_only=case.docs_only,
        )
        verdict = "red" if reasons else "green"
        named = " ".join(reasons + [shard["name"] for shard in shards])
        if verdict != case.verdict or not all(needle in named for needle in case.expects):
            failures += 1
            print(
                f"FAIL: {case.name}: expected {case.verdict} naming {case.expects}, "
                f"got {verdict} naming [{named}]"
            )
        else:
            print(f"ok: {case.name}")
    print(f"gh_shards: {len(CASES)} cases, {failures} failed")
    return 1 if failures else 0


def main(argv: list[str] | None = None) -> int:
    args = list(argv if argv is not None else sys.argv[1:])
    if args != ["--self-test"]:
        print(__doc__.strip())
        return 2
    return self_test()


if __name__ == "__main__":
    sys.exit(main())
