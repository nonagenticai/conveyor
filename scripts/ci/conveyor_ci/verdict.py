"""The merge verdict and the `checks-shard` rules, ported from `merge_verdict.py` and
`gh_shards.py`.

The published entrypoints stay `scripts/ci/merge_verdict.py` (and `scripts/ci/gh_shards.py` for
its self-test); both are shims that delegate here. The contract is unchanged:

    the verdict is computed from the push run's `checks-shard` jobs, never from the `checks`
    aggregate; a failed, cancelled or skipped shard is red and is named with its run
    exit 0 green, 1 red, 2 unreadable input

Since #2635 a push to main skips `checks-shard` (the merge queue already proved the planned
shards on the merged commit). With `--push-main-skip`, an absent or all-skipped push-run shard is
not treated as green by itself: the verdict then requires the `merge_group` `ci` run at the same
head SHA, with the queue's `checks-merge` aggregate successful and either every planned shard
successful or all skipped (the generated-only path the aggregate accepts). A failed shard in the
push run stays red, a partial skip stays red, and a missing merge-queue verdict is red.

Since #4845 a push that no merge-queue run proved runs the suite itself. Then the verdict is that
suite: every planned shard, `checks-build` and `checks-doc` must be a success. A build or doctest
job that ran on the push and did not pass is red in every case, so a merge-queue run cannot hide it.

Since #2805 the expected shard set comes from the `shard-plan (full)` marker job (classify's
plan); a docs-only merge-queue entry carries `shard-plan (docs-only)` and its eight skipped
shards. Every plan-bound run must carry exactly one marker; a missing or unknown marker, a missing
planned shard, an extra/unplanned shard, or a duplicate is red. Since #1893 the full plan requires
all eight archive-consuming shards (`checks-shard (1..8)`). The generated-only all-skipped path
still passes only with its marker and `checks-merge` green; on the queue GitHub may report it as
one unnumbered `checks-shard` job skipped before matrix expansion (or the eight numbered jobs
skipped), and only the missing numbered shards are waived.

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
    "InputError",
    "evaluate",
    "flatten_jobs",
    "load_merge_group_run",
    "load_run",
    "main",
    "select_shards",
    "shards_main",
    "shards_self_test",
    "verdict",
]

SCHEMA = "conveyor.merge-verdict/1"


class InputError(RuntimeError):
    """The verdict could not read its input (unreadable/malformed JSON, missing run)."""


SHARD_RE = re.compile(r"^checks-shard(?: \((\d+)\))?$")
PLAN_RE = re.compile(r"^shard-plan \((full|docs-only)\)$")
FULL_SHARDS = frozenset(range(1, 9))
REQUIRED_CONCLUSION = "success"
DOCS_ONLY_CONCLUSIONS = frozenset({"success", "skipped"})
# The test jobs beside the shards (#4845).
SUITE_JOBS = ("checks-build", "checks-doc")


def is_docs_only_plan(label: str | None) -> bool:
    """True only for the explicit `shard-plan (docs-only)` marker label."""
    return label == "docs-only"


def _normalise(job: dict) -> dict:
    return {"name": str(job.get("name", "")), "conclusion": job.get("conclusion")}


def flatten_jobs(payload: Any) -> list[dict]:
    """The job records of a `/actions/runs/{id}/jobs` answer, whatever page shape it arrived in."""
    if payload is None:
        return []
    pages = payload if isinstance(payload, list | tuple) else [payload]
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


def parse_plan(jobs) -> tuple[str | None, set[int] | None, dict | None, list[str]]:
    """The single `shard-plan (full)` marker: label, expected shards, reasons."""
    markers = [job for job in jobs if str(job.get("name", "")).strip().startswith("shard-plan")]
    if not markers:
        return None, None, None, ["no shard-plan marker job in the run"]
    if len(markers) > 1:
        names = ", ".join(str(job.get("name", "")) for job in markers)
        return None, None, None, [f"multiple shard-plan marker jobs in the run: {names}"]
    marker = markers[0]
    name = str(marker.get("name", "")).strip()
    match = PLAN_RE.match(name)
    if not match:
        return None, None, marker, [f"unknown shard-plan marker {name!r}"]
    label = match.group(1)
    expected = set(FULL_SHARDS)
    reasons: list[str] = []
    allowed_marker = (
        DOCS_ONLY_CONCLUSIONS if label == "docs-only" else frozenset({REQUIRED_CONCLUSION})
    )
    if marker.get("conclusion") not in allowed_marker:
        reasons.append(f"{name} finished {marker.get('conclusion')!r}")
    return label, expected, marker, reasons


def _shard_set_reasons(
    shards: list[dict],
    label: str | None,
    expected: set[int] | None,
    origin: str,
    *,
    allow_missing: bool = False,
) -> list[str]:
    """Reasons the observed shard jobs are not exactly the planned set.

    `allow_missing` waives only the missing planned shards — the generated-only queue path skips
    `checks-shard` before matrix expansion, so GitHub reports one unnumbered job instead of the
    planned numbered shards. Duplicate, unplanned and malformed jobs stay red.
    """
    if expected is None:
        return []
    reasons: list[str] = []
    seen: dict[int, str] = {}
    for shard in shards:
        name = str(shard.get("name", "")).strip()
        match = SHARD_RE.match(name)
        if not match:
            reasons.append(f"{name} is not a numbered checks-shard job in {origin}")
            continue
        number = int(match.group(1)) if match.group(1) else 1
        if number in seen:
            reasons.append(f"checks-shard ({number}) appears more than once in {origin}")
        else:
            seen[number] = name
    missing = sorted(expected - set(seen))
    extra = sorted(set(seen) - expected)
    if not allow_missing:
        for number in missing:
            reasons.append(f"missing planned checks-shard ({number}) for plan {label} in {origin}")
    for number in extra:
        reasons.append(f"unplanned checks-shard ({number}) for plan {label} in {origin}")
    return reasons


def _evaluate_merge_queue(merge_queue: dict | None, head_sha: str) -> tuple[list[dict], list[str]]:
    """The merge-queue verdict at the push head SHA: shards and reasons (empty = green)."""
    if merge_queue is None:
        at = head_sha or "?"
        return [], [
            f"checks-shard was skipped on the push and no merge-queue verdict exists at {at}"
        ]
    mq_shards = select_shards(merge_queue["jobs"])
    mq_origin = (
        f"merge-queue run {merge_queue.get('id', '?')} "
        f"at {merge_queue.get('head_sha') or head_sha or '?'}"
    )
    reasons: list[str] = []
    mq_sha = merge_queue.get("head_sha") or ""
    if head_sha and mq_sha and mq_sha != head_sha:
        reasons.append(f"merge-queue run {merge_queue.get('id')} is at {mq_sha}, not {head_sha}")
    merge_job = next(
        (job for job in merge_queue["jobs"] if str(job.get("name", "")).strip() == "checks-merge"),
        None,
    )
    if merge_job is None:
        reasons.append(f"no checks-merge job in {mq_origin}: the queue aggregate did not run")
    elif merge_job["conclusion"] != REQUIRED_CONCLUSION:
        reasons.append(f"checks-merge finished {merge_job['conclusion']!r} in {mq_origin}")
    label, expected, _marker, plan_reasons = parse_plan(merge_queue["jobs"])
    reasons.extend(plan_reasons)
    all_skipped = bool(mq_shards) and all(shard["conclusion"] == "skipped" for shard in mq_shards)
    # A generated-only merge-queue run skips `checks-shard` before matrix expansion, so GitHub
    # reports ONE unnumbered `checks-shard` job instead of the planned numbered shards (older
    # runs carried the four numbered jobs skipped). Waive the missing planned shards only for
    # that collapsed shape; partial numbered sets, duplicates, extra/unplanned shards and every
    # plan-marker or checks-merge refusal stay red.
    collapsed_skip = (
        all_skipped
        and len(mq_shards) == 1
        and str(mq_shards[0].get("name", "")).strip() == "checks-shard"
    )
    # A shard-plane skip is waived only for the generated-only path (all planned shards
    # skipped, checks-merge proves the classification) or for a VALID docs-only marker:
    # `shard-plan (docs-only)`. A missing, unknown or non-docs marker on a skipped-shard run
    # stays red through parse_plan/_shard_set_reasons; partial skips stay red below.
    docs_only_plan = is_docs_only_plan(label)
    reasons.extend(
        _shard_set_reasons(mq_shards, label, expected, mq_origin, allow_missing=collapsed_skip)
    )
    if mq_shards:
        # The docs-only/generated-only queue path skips every planned shard; checks-merge itself
        # proves the classification before exiting 0. Otherwise every planned shard must be
        # success. A partial skip stays red.
        if not all_skipped:
            for shard in mq_shards:
                if shard["conclusion"] != REQUIRED_CONCLUSION:
                    reasons.append(
                        f"{shard['name']} finished {shard['conclusion']!r} in {mq_origin}"
                    )
        elif not docs_only_plan and not collapsed_skip:
            # all_skipped with a full/affected marker is the generated-only queue path; that is
            # proven by checks-merge (required above) and kept for backwards compatibility.
            pass
    else:
        reasons.append(f"no checks-shard job in {mq_origin}: the merged tree was not tested")
    return mq_shards, reasons


def _suite_reasons(jobs, origin: str, *, ran: bool) -> list[str]:
    """Why the build and the doctests of a push run are not green. `ran`: the shards ran here."""
    found = {str(job.get("name", "")).strip(): job.get("conclusion") for job in jobs}
    reasons: list[str] = []
    for name in SUITE_JOBS:
        if name not in found:
            if ran:
                reasons.append(f"no {name} job in {origin}")
        elif found[name] != REQUIRED_CONCLUSION and (ran or found[name] != "skipped"):
            reasons.append(f"{name} finished {found[name]!r} in {origin}")
    return reasons


def evaluate(
    jobs,
    *,
    run: Any,
    head_sha: str,
    docs_only: bool = False,
    push_main_skip: bool = False,
    merge_queue: dict | None = None,
) -> tuple[list[dict], list[str]]:
    """The shard list and every reason the run is not green (no reasons = green)."""
    shards = select_shards(jobs)
    origin = f"run {run} at {head_sha or '?'}"
    reasons: list[str] = []
    if docs_only:
        # A push to main skips the plan marker by design, so absence is allowed here; a marker
        # that is present must still be valid so the docs-only shortcut cannot mask a bad plan.
        marker_present = any(
            str(job.get("name", "")).strip().startswith("shard-plan") for job in jobs
        )
        if marker_present:
            _label, _expected, _marker, plan_reasons = parse_plan(jobs)
            reasons.extend(plan_reasons)
        allowed = DOCS_ONLY_CONCLUSIONS
        for shard in shards:
            if shard["conclusion"] not in allowed:
                reasons.append(f"{shard['name']} finished {shard['conclusion']!r} in {origin}")
        return shards, reasons
    if push_main_skip and (not shards or all(shard["conclusion"] == "skipped" for shard in shards)):
        queue_shards, queue_reasons = _evaluate_merge_queue(merge_queue, head_sha)
        return queue_shards, _suite_reasons(jobs, origin, ran=False) + queue_reasons
    if push_main_skip:
        reasons.extend(_suite_reasons(jobs, origin, ran=True))
    label, expected, _marker, plan_reasons = parse_plan(jobs)
    reasons.extend(plan_reasons)
    if not shards:
        reasons.append(f"no checks-shard job in {origin}: the test job did not run")
    reasons.extend(_shard_set_reasons(shards, label, expected, origin))
    allowed = frozenset({REQUIRED_CONCLUSION})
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


def _jobs(conclusions: list[str], plan: str = "full") -> list[dict]:
    return [
        {"name": "classify", "conclusion": "success"},
        {"name": "checks", "conclusion": "success"},
        {"name": f"shard-plan ({plan})", "conclusion": "success"},
        *(
            {"name": f"checks-shard ({index})", "conclusion": conclusion}
            for index, conclusion in enumerate(conclusions, 1)
        ),
    ]


def _page(conclusions: list[str], plan: str = "full") -> dict:
    jobs = _jobs(conclusions, plan)
    return {"total_count": len(jobs), "jobs": jobs}


_GREEN = ["success", "success", "success", "success", "success", "success", "success", "success"]


def _without_marker(jobs: list[dict]) -> list[dict]:
    return [job for job in jobs if not job["name"].startswith("shard-plan")]


CASES = (
    Case("the API page wrapper (the first live run's defect)", [_page(_GREEN)], "green"),
    Case(
        "a red shard is red and names the shard and its run",
        _jobs(
            ["failure", "success", "success", "success", "success", "success", "success", "success"]
        ),
        "red",
        ("checks-shard (1)", "failure", "9001"),
    ),
    Case(
        "a red shard inside the page wrapper is still red",
        [
            _page(
                [
                    "success",
                    "failure",
                    "success",
                    "success",
                    "success",
                    "success",
                    "success",
                    "success",
                ]
            )
        ],
        "red",
        ("checks-shard (2)", "failure"),
    ),
    Case(
        "a skipped test job is not green",
        _jobs(
            ["success", "skipped", "success", "success", "success", "success", "success", "success"]
        ),
        "red",
        ("checks-shard (2)", "skipped"),
    ),
    Case("every shard success is green", _jobs(_GREEN), "green"),
    Case("no shard job is not green", _jobs([], "full"), "red", ("did not run",)),
    Case(
        "a full plan with fewer than eight shards is red and names the missing shard",
        _jobs(["success", "success"], "full"),
        "red",
        ("missing planned checks-shard (3)", "missing planned checks-shard (8)"),
    ),
    Case(
        "a full plan with an extra unplanned shard is red and names it",
        _jobs([*_GREEN, "success"], "full"),
        "red",
        ("unplanned checks-shard (9)",),
    ),
    Case(
        "a missing plan marker is red and named",
        _without_marker(_jobs(_GREEN, "full")),
        "red",
        ("no shard-plan marker",),
    ),
    Case(
        "an unknown plan marker is red and named",
        [
            {"name": "shard-plan (affected:9)", "conclusion": "success"},
            *_without_marker(_jobs(_GREEN, "full")),
        ],
        "red",
        ("unknown shard-plan marker",),
    ),
    Case(
        "a red plan marker is red and named",
        [
            {"name": "shard-plan (full)", "conclusion": "failure"},
            *_without_marker(_jobs(_GREEN, "full")),
        ],
        "red",
        ("shard-plan (full)", "failure"),
    ),
    Case(
        "a duplicate shard job is red",
        [*_jobs(_GREEN, "full"), {"name": "checks-shard (1)", "conclusion": "success"}],
        "red",
        ("appears more than once",),
    ),
    Case(
        "a stray checks-shard job beyond the eight is red",
        [*_jobs(_GREEN, "full"), {"name": "checks-shard (9)", "conclusion": "success"}],
        "red",
        ("unplanned checks-shard (9)",),
    ),
    Case("a docs-only push with no shard job is green", _jobs([], "full"), "green", docs_only=True),
    Case(
        "a docs-only push with no plan marker is green",
        _without_marker(_jobs([], "full")),
        "green",
        docs_only=True,
    ),
    Case(
        "a docs-only push's skipped shard is green",
        _jobs(["skipped"] * 8),
        "green",
        docs_only=True,
    ),
    Case(
        "a docs-only push's failed shard is still red",
        _jobs(["failure"] + ["skipped"] * 7),
        "red",
        ("checks-shard (1)", "failure"),
        docs_only=True,
    ),
    Case(
        "a docs-only run's failed plan marker is red",
        [{"name": "shard-plan (full)", "conclusion": "failure"}],
        "red",
        ("shard-plan (full)", "failure"),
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


def _load_run_json(run_json: Path) -> dict:
    try:
        data = json.loads(run_json.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise InputError(f"{run_json}: {error}") from error
    if not isinstance(data, dict):
        raise InputError(f"{run_json}: expected a JSON object")
    jobs = data.get("jobs") or []
    if not isinstance(jobs, (list, dict)):
        raise InputError(f"{run_json}: jobs must be a JSON array or object")
    return {
        "id": data.get("id", "recorded"),
        "head_sha": data.get("head_sha") or "",
        "jobs": flatten_jobs(jobs),
    }


def load_run(repo: str, run_id: str | None, commit: str | None, run_json: Path | None) -> dict:
    """A run record: {"id", "head_sha", "jobs": [{"name", "conclusion"}]}."""
    if run_json is not None:
        return _load_run_json(run_json)
    if commit:
        listing = ghx.gh_json(
            ["api", f"repos/{repo}/actions/runs?head_sha={commit}&event=push&per_page=10"]
        )
        if not isinstance(listing, dict):
            raise InputError(f"actions runs for {commit}: expected a JSON object")
        runs = listing.get("workflow_runs") or []
        if not runs:
            raise InputError(f"no push run at {commit} in {repo}")
        run_id = str(runs[0]["id"])
    if not run_id:
        raise InputError("--run-id, --commit or --run-json is required")
    run = ghx.gh_json(["api", f"repos/{repo}/actions/runs/{run_id}"])
    if not isinstance(run, dict):
        raise InputError(f"run {run_id}: expected a JSON object")
    jobs = flatten_jobs(
        ghx.gh_json(["api", f"repos/{repo}/actions/runs/{run_id}/jobs", "--paginate", "--slurp"])
    )
    return {"id": run.get("id", run_id), "head_sha": run.get("head_sha") or "", "jobs": jobs}


def load_merge_group_run(repo: str, head_sha: str, workflow: str = "ci") -> dict | None:
    """The `workflow` merge_group run at `head_sha`, with its jobs; None when it never ran."""
    if not head_sha:
        return None
    listing = ghx.gh_json(
        [
            "api",
            f"repos/{repo}/actions/runs?head_sha={head_sha}&event=merge_group&per_page=20",
        ]
    )
    if not isinstance(listing, dict):
        raise InputError(f"merge_group actions runs for {head_sha}: expected a JSON object")
    runs = [
        run
        for run in (listing.get("workflow_runs") or [])
        if isinstance(run, dict) and run.get("name") == workflow and run.get("id") is not None
    ]
    if not runs:
        return None
    run = runs[0]
    run_id = run["id"]
    jobs = flatten_jobs(
        ghx.gh_json(["api", f"repos/{repo}/actions/runs/{run_id}/jobs", "--paginate", "--slurp"])
    )
    return {
        "id": run.get("id", run_id),
        "head_sha": run.get("head_sha") or head_sha,
        "status": run.get("status"),
        "conclusion": run.get("conclusion"),
        "jobs": jobs,
    }


def _push_uses_merge_queue(run_record: dict, docs_only: bool, push_main_skip: bool) -> bool:
    if not push_main_skip or docs_only:
        return False
    push_shards = select_shards(run_record["jobs"])
    return not push_shards or all(shard["conclusion"] == "skipped" for shard in push_shards)


def verdict(
    repo: str,
    run_record: dict,
    label: str | None = None,
    docs_only: bool = False,
    *,
    push_main_skip: bool = False,
    merge_queue_record: dict | None = None,
) -> tuple[dict, int]:
    uses_merge_queue = _push_uses_merge_queue(run_record, docs_only, push_main_skip)
    shards, reasons = evaluate(
        run_record["jobs"],
        run=run_record["id"],
        head_sha=run_record["head_sha"],
        docs_only=docs_only,
        push_main_skip=push_main_skip,
        merge_queue=merge_queue_record if uses_merge_queue else None,
    )
    plan_jobs = (
        merge_queue_record["jobs"]
        if uses_merge_queue and merge_queue_record
        else run_record["jobs"]
    )
    plan_label, planned, _marker, _plan_reasons = parse_plan(plan_jobs)
    record = {
        "schema": SCHEMA,
        "repo": repo,
        "run": run_record["id"],
        "head_sha": run_record["head_sha"],
        "label": label or "",
        "docs_only": docs_only,
        "push_main_skip": push_main_skip,
        "source": "merge_queue" if uses_merge_queue else "push",
        "plan": plan_label or "",
        "planned_shards": sorted(planned or []),
        "shards": [{"name": shard["name"], "conclusion": shard["conclusion"]} for shard in shards],
        "merge_queue": (
            {
                "run": merge_queue_record.get("id") if merge_queue_record else None,
                "head_sha": merge_queue_record.get("head_sha") if merge_queue_record else None,
                "shards": [
                    {"name": shard["name"], "conclusion": shard["conclusion"]}
                    for shard in select_shards(merge_queue_record["jobs"])
                ]
                if merge_queue_record
                else [],
            }
            if uses_merge_queue
            else None
        ),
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
    parser.add_argument(
        "--push-main-skip",
        action="store_true",
        help="a push to main: judge its own suite, or when it skipped checks-shard the merge_group "
        "run at the same head SHA",
    )
    parser.add_argument(
        "--merge-group-run-json",
        metavar="PATH",
        help="offline: the merge_group run record used to verify a push-main skip",
    )
    args = parser.parse_args(argv)
    docs_only = args.docs_only == "true"
    try:
        run_record = load_run(
            args.repo,
            args.run_id,
            args.commit,
            Path(args.run_json) if args.run_json else None,
        )
        merge_queue_record: dict | None = None
        if _push_uses_merge_queue(run_record, docs_only, args.push_main_skip):
            if args.merge_group_run_json:
                merge_queue_record = _load_run_json(Path(args.merge_group_run_json))
            elif args.run_json is None:
                merge_queue_record = load_merge_group_run(args.repo, run_record["head_sha"])
    except (ghx.GhError, InputError) as exc:
        print(f"merge_verdict: {exc}", file=sys.stderr)
        return 2
    record, code = verdict(
        args.repo,
        run_record,
        args.label,
        docs_only=docs_only,
        push_main_skip=args.push_main_skip,
        merge_queue_record=merge_queue_record,
    )
    if args.json_out:
        path = Path(args.json_out)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(record, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    shards = (
        ", ".join(f"{shard['name']} {shard['conclusion']}" for shard in record["shards"]) or "none"
    )
    via = (
        f" via merge queue run {record['merge_queue']['run']}"
        if record.get("merge_queue") and record["merge_queue"].get("run") is not None
        else ""
    )
    print(
        f"merge verdict: {record['verdict'].upper()} — run {record['run']} "
        f"at {record['head_sha'] or '?'}{via}: {shards}"
    )
    for reason in record["reasons"]:
        print(f"not green: {reason}")
    return code
