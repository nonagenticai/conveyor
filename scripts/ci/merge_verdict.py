#!/usr/bin/env python3
"""The merge verdict — the push run at the merge commit and its `checks-shard` jobs (conveyor#1475).

WHY THIS FILE EXISTS
--------------------
The audit measured 14 merged pull requests that were red at `merge_commit_sha` and 83 with no
surviving run, while the aggregate `checks` context can be green because a test job was skipped
(the pull-request path skips the shards by design, and a docs-only push skips them too). A merge
that reads green on an aggregate it did not earn is the failure this verdict names.

The verdict for a merged change is computed from the push run at the merge commit, never from an
aggregate that may hide a skipped shard: every `checks-shard (N)` job must be `success`; a failed,
cancelled or skipped shard is red and is named with its run and commit. The jobs-page flattening
and the shard selection live in `scripts/ci/gh_shards.py`, whose `--self-test` case table the
harness runs; this file is the API/CLI half only.

CLI
---
    merge_verdict.py --repo OWNER/NAME --run-id ID [--docs-only true]
    merge_verdict.py --repo OWNER/NAME --commit SHA          # resolves the push run itself
    merge_verdict.py --run-json PATH                          # offline recorded run
        [--json-out PATH] [--label NAME]

Exit: 0 every shard green, 1 any red/missing/skipped shard, 2 unreadable input.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path
from typing import Any

# This module's own directory carries `gh_shards`; an isolated (`-I`) interpreter does not put
# the script directory on `sys.path` (the same pattern as `board.py`).
sys.path.insert(0, str(Path(__file__).resolve().parent))

import gh_shards

SCHEMA = "conveyor.merge-verdict/1"


def run(command: list[str]) -> str:
    result = subprocess.run(command, capture_output=True, text=True, check=False)
    if result.returncode != 0:
        raise SystemExit(f"{' '.join(command)}: {result.stderr.strip()}")
    return result.stdout


def gh_json(args: list[str]) -> Any:
    return json.loads(run(["gh", *args]))


def load_run(repo: str, run_id: str | None, commit: str | None, run_json: Path | None) -> dict:
    """A run record: {"id", "head_sha", "jobs": [{"name", "conclusion"}]}."""
    if run_json is not None:
        try:
            data = json.loads(run_json.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as error:
            raise SystemExit(f"merge_verdict: {run_json}: {error}")
        return {
            "id": data.get("id", "recorded"),
            "head_sha": data.get("head_sha") or "",
            "jobs": gh_shards.flatten_jobs(data.get("jobs") or []),
        }
    if commit:
        listing = gh_json(
            [
                "api",
                f"repos/{repo}/actions/runs?head_sha={commit}&event=push&per_page=10",
            ]
        )
        runs = listing.get("workflow_runs") or []
        if not runs:
            raise SystemExit(
                f"merge_verdict: no push run at {commit} in {repo}"
            )
        run_id = str(runs[0]["id"])
    if not run_id:
        raise SystemExit("merge_verdict: --run-id, --commit or --run-json is required")
    run = gh_json(["api", f"repos/{repo}/actions/runs/{run_id}"])
    jobs = gh_shards.flatten_jobs(
        gh_json(
            [
                "api",
                f"repos/{repo}/actions/runs/{run_id}/jobs",
                "--paginate",
                "--slurp",
            ]
        )
    )
    return {
        "id": run.get("id", run_id),
        "head_sha": run.get("head_sha") or "",
        "jobs": jobs,
    }


def verdict(
    repo: str, run_record: dict, label: str | None = None, docs_only: bool = False
) -> tuple[dict, int]:
    shards, reasons = gh_shards.evaluate(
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
        "shards": [
            {"name": shard["name"], "conclusion": shard["conclusion"]} for shard in shards
        ],
        "verdict": "red" if reasons else "green",
        "reasons": reasons,
    }
    return record, 1 if reasons else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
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
    run_record = load_run(
        args.repo,
        args.run_id,
        args.commit,
        Path(args.run_json) if args.run_json else None,
    )
    record, code = verdict(
        args.repo, run_record, args.label, docs_only=args.docs_only == "true"
    )
    if args.json_out:
        path = Path(args.json_out)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(
            json.dumps(record, indent=2, sort_keys=True) + "\n", encoding="utf-8"
        )
    shards = ", ".join(
        f"{shard['name']} {shard['conclusion']}" for shard in record["shards"]
    ) or "none"
    print(
        f"merge verdict: {record['verdict'].upper()} — run {record['run']} "
        f"at {record['head_sha'] or '?'}: {shards}"
    )
    for reason in record["reasons"]:
        print(f"not green: {reason}")
    return code


if __name__ == "__main__":
    sys.exit(main())
