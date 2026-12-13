"""The merge verdict and the `checks-shard` rules, ported from `merge_verdict.py` and
`gh_shards.py`.

The published entrypoints stay `scripts/ci/merge_verdict.py` (and `scripts/ci/gh_shards.py` for
its self-test); both are shims that delegate here. The contract is unchanged:

    the verdict is computed from the push run's `checks-shard` jobs, never from the `checks`
    aggregate; a failed, cancelled or skipped shard is red and is named with its run
    exit 0 green, 1 red, 2 unreadable input

`flatten_jobs` accepts the jobs API's `{"total_count": N, "jobs": [...]}` page wrapper, a slurped
list of pages, a bare page and a bare job dict — the first live verdict reded an all-green run
because only plain lists were flattened.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from . import ghx

__all__ = [
    "SCHEMA",
    "evaluate",
    "flatten_jobs",
    "load_run",
    "main",
    "select_shards",
    "shards_main",
    "shards_self_test",
    "verdict",
]

SCHEMA = "conveyor.merge-verdict/1"

SHARD_RE = re.compile(r"^checks-shard(?: \(\d+\))?$")
REQUIRED_CONCLUSION = "success"
DOCS_ONLY_CONCLUSIONS = frozenset({"success", "skipped"})


def _normalise(job: dict) -> dict:
    return {"name": str(job.get("name", "")), "conclusion": job.get("conclusion")}


def flatten_jobs(payload: Any) -> list[dict]:
    """The job records of a `/actions/runs/{id}/jobs` answer, whatever page shape it arrived in."""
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


def select_shards(jobs) -> list[dict]:
    """The `checks-shard` / `checks-shard (N)` jobs, in the order the run carried them."""
    return [job for job in jobs if SHARD_RE.match(str(job.get("name", "")).strip())]


def evaluate(
    jobs, *, run: Any, head_sha: str, docs_only: bool = False
) -> tuple[list[dict], list[str]]:
    """The shard list and every reason the run is not green (no reasons = green)."""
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
    Case("no shard job is not green", _jobs([]), "red", ("did not run",)),
    Case("a docs-only push with no shard job is green", _jobs([]), "green", docs_only=True),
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


def shards_self_test() -> int:
    failures = 0
    for case in CASES:
        shards, reasons = evaluate(
            flatten_jobs(case.payload),
            run=case.run,
            head_sha=case.head_sha,
            docs_only=case.docs_only,
        )
        verdict_name = "red" if reasons else "green"
        named = " ".join(reasons + [shard["name"] for shard in shards])
        if verdict_name != case.verdict or not all(n in named for n in case.expects):
            failures += 1
            print(
                f"FAIL: {case.name}: expected {case.verdict} naming {case.expects}, "
                f"got {verdict_name} naming [{named}]"
            )
        else:
            print(f"ok: {case.name}")
    print(f"gh_shards: {len(CASES)} cases, {failures} failed")
    return 1 if failures else 0


def shards_main(argv: list[str] | None = None) -> int:
    args = list(sys.argv[1:] if argv is None else argv)
    if args != ["--self-test"]:
        print((__doc__ or "").strip())
        return 2
    return shards_self_test()


def load_run(repo: str, run_id: str | None, commit: str | None, run_json: Path | None) -> dict:
    """A run record: {"id", "head_sha", "jobs": [{"name", "conclusion"}]}."""
    if run_json is not None:
        try:
            data = json.loads(run_json.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as error:
            raise SystemExit(f"merge_verdict: {run_json}: {error}") from error
        return {
            "id": data.get("id", "recorded"),
            "head_sha": data.get("head_sha") or "",
            "jobs": flatten_jobs(data.get("jobs") or []),
        }
    if commit:
        listing = ghx.gh_json(
            ["api", f"repos/{repo}/actions/runs?head_sha={commit}&event=push&per_page=10"]
        )
        runs = listing.get("workflow_runs") or []
        if not runs:
            raise SystemExit(f"merge_verdict: no push run at {commit} in {repo}")
        run_id = str(runs[0]["id"])
    if not run_id:
        raise SystemExit("merge_verdict: --run-id, --commit or --run-json is required")
    run = ghx.gh_json(["api", f"repos/{repo}/actions/runs/{run_id}"])
    jobs = flatten_jobs(
        ghx.gh_json(["api", f"repos/{repo}/actions/runs/{run_id}/jobs", "--paginate", "--slurp"])
    )
    return {"id": run.get("id", run_id), "head_sha": run.get("head_sha") or "", "jobs": jobs}


def verdict(
    repo: str, run_record: dict, label: str | None = None, docs_only: bool = False
) -> tuple[dict, int]:
    shards, reasons = evaluate(
        run_record["jobs"],
        run=run_record["id"],
        head_sha=run_record["head_sha"],
        docs_only=docs_only,
    )
    record = {
        "schema": SCHEMA,
        "repo": repo,
        "run": run_record["id"],
        "head_sha": run_record["head_sha"],
        "label": label or "",
        "docs_only": docs_only,
        "shards": [{"name": shard["name"], "conclusion": shard["conclusion"]} for shard in shards],
        "verdict": "red" if reasons else "green",
        "reasons": reasons,
    }
    return record, 1 if reasons else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="the merge verdict (#1475)")
    parser.add_argument("--repo", default="nonagenticai/conveyor")
    parser.add_argument("--run-id")
    parser.add_argument("--commit")
    parser.add_argument("--run-json", metavar="PATH")
    parser.add_argument("--json-out", metavar="PATH")
    parser.add_argument("--label", help="a name for the verdict (a merged PR number, say)")
    parser.add_argument(
        "--docs-only",
        default="false",
        help="the run's classify verdict: a docs-only push legitimately skips the test job",
    )
    args = parser.parse_args(argv)
    try:
        run_record = load_run(
            args.repo,
            args.run_id,
            args.commit,
            Path(args.run_json) if args.run_json else None,
        )
    except ghx.GhError as exc:
        raise SystemExit(f"merge_verdict: {exc}") from exc
    record, code = verdict(args.repo, run_record, args.label, docs_only=args.docs_only == "true")
    if args.json_out:
        path = Path(args.json_out)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(record, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    shards = (
        ", ".join(f"{shard['name']} {shard['conclusion']}" for shard in record["shards"]) or "none"
    )
    print(
        f"merge verdict: {record['verdict'].upper()} — run {record['run']} "
        f"at {record['head_sha'] or '?'}: {shards}"
    )
    for reason in record["reasons"]:
        print(f"not green: {reason}")
    return code
