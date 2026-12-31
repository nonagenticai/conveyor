#!/usr/bin/env python3
"""queue_sweep.py — cancel older cumulative merge-group generations proven covered by a newer head.

WHY THIS EXISTS
---------------
Under the merge queue's cumulative grouping, GitHub dispatches one `merge_group` build per
queued entry and chains each entry's synthetic commit on the previous entry's (measured
2026-12-15: a 5-entry queue produced four cumulative builds; fixtures under
`scripts/ci/tests/fixtures/queue_batch/`). A newer generation's head provably contains the
older generation's commit, so the older generation's build is wasted work — every older
`merge_group` run that is still queued or in progress is superseded.

WHAT IT DOES
------------
`select_superseded(runs, current_run_id, compare_fn)` is pure and fail-closed:

  * it considers ONLY `event == "merge_group"` runs of the `ci`, `web` or `walk` workflows on
    `gh-readonly-queue/main/...` refs, grouped by queue lineage (the ref base branch);
  * the newest head in a lineage is the head of the newest run (by `created_at`, then id);
  * the newest generation's run(s) must all be active (queued/in_progress/waiting/pending/
    requested) or completed successfully — a newer failed, cancelled or otherwise terminal
    non-success run blocks superseding older generations in that lineage (cancelling the only
    active green older generation under a failed/cancelled newer head would lose validation);
  * it never selects the newest head, the run whose id is `current_run_id` (arg or
    `GITHUB_RUN_ID`), a non-`merge_group` run, an unknown workflow, a ref outside the main
    queue, or a terminal run (`status` not queued/in_progress/waiting/pending/requested — a
    completed run cannot be cancelled and its work is already spent);
  * an older head H_old is selected only when `compare_fn(H_old, H_new)` proves H_old is
    contained in the newest head H_new: `merge_base_commit.sha == H_old` or compare status
    `ahead`/`identical` with no contradicting field (`behind_by > 0`, a different merge base,
    status `behind`/`diverged`, a missing/non-dict response, or a raised exception all mean
    NO cancel — fail closed);
  * the result is deterministic: selected run dicts sorted by (`created_at`, id).

CLI:
    python3 scripts/ci/queue_sweep.py --repo owner/name                 # dry-run (default)
    python3 scripts/ci/queue_sweep.py --repo owner/name --apply         # cancel selected runs
    python3 scripts/ci/queue_sweep.py --repo owner/name --run-id 12345 --limit 100

Ruleset gate: before selecting or cancelling anything the CLI reads the live ruleset
(`--ruleset-id`, default 27178695) and refuses to sweep unless its `merge_queue` rule is the
#2917 target tuple `grouping_strategy: HEADGREEN` with `max_entries_to_build: 1`. The live
ruleset 27178695 was moved to HEADGREEN/build 1 on 2026-12-27 (owner decision ADR-0043-5), so
the gate opens the sweep; rolling back to ALLGREEN/build 3 gates it inert; an unreadable ruleset
or malformed payload fails closed (no cancel, exit 2). This script never changes the ruleset.

Dry-run prints the plan and calls no cancel endpoint. `--apply` cancels only the selected
merge_group run ids with `gh api -X POST repos/<repo>/actions/runs/<id>/cancel`, reports each
failure to stderr, continues with the other selected runs, and exits non-zero if any cancel
failed. A cancel that GitHub rejects because the run already completed or is already cancelling
(409 / already-completed/cancelling response) is non-fatal: concurrent sweeps serialise on the
workflow's single `queue-sweep` concurrency group and a second sweep must not red the job. It
never cancels a `push` run, the newest head, the current run id, or an unverified run.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import queue_alarm  # noqa: E402  (same directory: reuse sh/gh_json/_compare conventions)

WORKFLOWS = frozenset({"ci", "web", "walk"})
QUEUE_BASE = "main"
ACTIVE_STATUSES = frozenset({"queued", "in_progress", "waiting", "pending", "requested"})
RULESET_ID_DEFAULT = "27178695"
REQUIRED_GROUPING = "HEADGREEN"
REQUIRED_MAX_ENTRIES_TO_BUILD = 1
REF_RE = re.compile(
    r"^gh-readonly-queue/(?P<base>[^/]+)/pr-(?P<n>[0-9]+)-(?P<sha>[0-9a-f]{7,40})$"
)
SHA_RE = re.compile(r"^[0-9a-f]{7,40}$")
NONFATAL_CANCEL_RE = re.compile(
    r"already\s+(?:being\s+)?(?:cancell?ed|cancell?ing|completed|finished)"
    r"|cannot cancel (?:a )?(?:workflow )?run that (?:is|has)\s+(?:already\s+)?(?:been\s+|being\s+)?"
    r"(?:cancell?ed|cancell?ing|completed|finished)"
    r"|run is\s+(?:already\s+)?(?:being\s+)?(?:cancell?ed|cancell?ing|completed|finished)"
    r"|HTTP 409\b",
    re.IGNORECASE,
)


def _run_id(run: dict):
    value = run.get("id", run.get("databaseId"))
    if value is None or value == "":
        return None
    return value


def _run_int_id(run: dict) -> int:
    """Numeric id for deterministic ordering; unparseable/missing ids sort first (-1)."""
    value = _run_id(run)
    try:
        return int(value)
    except (TypeError, ValueError):
        return -1


def _same_id(a, b) -> bool:
    if a is None or b is None:
        return False
    sa, sb = str(a).strip(), str(b).strip()
    return bool(sa) and sa == sb


def _run_event(run: dict) -> str:
    return str(run.get("event") or "").strip().lower()


def _run_ref(run: dict) -> str:
    return str(run.get("head_branch") or run.get("headBranch") or "").strip()


def _run_head(run: dict) -> str:
    return str(run.get("head_sha") or run.get("headSha") or "").strip().lower()


def _run_status(run: dict) -> str:
    return str(run.get("status") or "").strip().lower()


def _run_workflow(run: dict) -> str:
    return str(
        run.get("name")
        or run.get("workflow_name")
        or run.get("workflowName")
        or ""
    ).strip().lower()


def _run_conclusion(run: dict) -> str:
    return str(run.get("conclusion") or "").strip().lower()


def _order_key(run: dict) -> tuple[str, int]:
    created = str(run.get("created_at") or run.get("createdAt") or "")
    return (created, _run_int_id(run))


def newest_generation_live_or_green(runs: list[dict]) -> bool:
    """True only when every run of the newest generation is active or completed successfully.

    A newer failed, cancelled, timed-out or otherwise non-success run must not justify
    cancelling an older generation that may still be the only green validation."""
    if not runs:
        return False
    for run in runs:
        status = _run_status(run)
        if status in ACTIVE_STATUSES:
            continue
        if status == "completed" and _run_conclusion(run) == "success":
            continue
        return False
    return True


def ruleset_sweep_gate(payload: object,
                       ruleset_id: str = RULESET_ID_DEFAULT) -> tuple[bool, str]:
    """Whether the live ruleset proves the #2917 HEADGREEN target tuple.

    Fail-closed: anything malformed, missing, or other than grouping_strategy HEADGREEN +
    max_entries_to_build 1 (the target; ALLGREEN/build 3 is the recorded rollback) refuses the
    sweep. Returns `(allowed, detail)`; detail states the observed tuple or the failure."""
    if not isinstance(payload, dict):
        return False, f"ruleset {ruleset_id} payload is unreadable"
    rules = payload.get("rules")
    if not isinstance(rules, list):
        return False, f"ruleset {ruleset_id} has no rules list"
    params = None
    for rule in rules:
        if isinstance(rule, dict) and rule.get("type") == "merge_queue":
            params = rule.get("parameters")
            break
    if not isinstance(params, dict):
        return False, f"ruleset {ruleset_id} has no readable merge_queue rule"
    strategy = str(params.get("grouping_strategy") or "").strip().upper()
    build = params.get("max_entries_to_build")
    observed = (f"ruleset {ruleset_id} merge_queue grouping_strategy={strategy or '?'} "
                f"max_entries_to_build={build!r}")
    allowed = (
        strategy == REQUIRED_GROUPING
        and isinstance(build, int) and not isinstance(build, bool)
        and build == REQUIRED_MAX_ENTRIES_TO_BUILD
    )
    if not allowed:
        return False, (
            f"{observed}; sweep requires {REQUIRED_GROUPING}/"
            f"max_entries_to_build {REQUIRED_MAX_ENTRIES_TO_BUILD} "
            "(#2917 P3 live ruleset change deferred)"
        )
    return True, observed


def cancel_error_is_nonfatal(detail: str) -> bool:
    """A cancel rejected because the run already completed or is already cancelling is benign."""
    return bool(NONFATAL_CANCEL_RE.search(detail or ""))


def _lineage(run: dict) -> str | None:
    """The queue lineage (base branch) for an eligible merge_group run, else None."""
    if not isinstance(run, dict):
        return None
    if _run_event(run) != "merge_group":
        return None
    if _run_workflow(run) not in WORKFLOWS:
        return None
    m = REF_RE.match(_run_ref(run))
    if not m or m.group("base") != QUEUE_BASE:
        return None
    head = _run_head(run)
    if not SHA_RE.match(head):
        return None
    if _run_id(run) is None:
        return None
    return m.group("base")


def compare_proves_ancestor(payload: object, older_head: str) -> bool:
    """True only when a GitHub compare payload proves `older_head` is contained in the newer
    head. Anything missing, malformed or contradictory fails closed (False)."""
    if not isinstance(payload, dict):
        return False
    older = str(older_head or "").strip().lower()
    if not older:
        return False
    status = str(payload.get("status") or "").strip().lower()
    if status and status not in ("ahead", "identical"):
        # `behind`/`diverged`/unknown status never proves containment.
        return False
    behind = payload.get("behind_by")
    if behind is not None:
        try:
            if int(behind) > 0:
                return False
        except (TypeError, ValueError):
            return False
    ahead = payload.get("ahead_by")
    if status == "ahead" and ahead is not None:
        try:
            if int(ahead) <= 0:
                return False
        except (TypeError, ValueError):
            return False
    if "merge_base_commit" in payload and payload.get("merge_base_commit") is not None:
        merge_base = payload.get("merge_base_commit")
        if not isinstance(merge_base, dict):
            return False
        mb_sha = str(merge_base.get("sha") or "").strip().lower()
        if mb_sha:
            return mb_sha == older
    # No merge base in the response: only an explicit `ahead`/`identical` status proves it.
    return status in ("ahead", "identical")


def select_superseded(runs: list[dict], current_run_id,
                      compare_fn) -> list[dict]:
    """Select older active merge_group generations proven covered by a newer head.

    Returns the selected run dicts in deterministic (`created_at`, id) order. `compare_fn`
    is called as `compare_fn(older_head, newer_head)` and must return the GitHub compare
    response payload (or None/raise on failure); only a proving payload selects the run.
    """
    by_lineage: dict[str, list[dict]] = {}
    for run in runs or []:
        lineage = _lineage(run)
        if lineage is None:
            continue
        by_lineage.setdefault(lineage, []).append(run)

    selected: list[dict] = []
    seen_ids: set[str] = set()
    compare_cache: dict[tuple[str, str], object] = {}
    for lineage in sorted(by_lineage):
        lineage_runs = sorted(by_lineage[lineage], key=_order_key)
        if not lineage_runs:
            continue
        newest_head = _run_head(lineage_runs[-1])
        if not newest_head:
            continue
        newest_generation = [r for r in lineage_runs if _run_head(r) == newest_head]
        if not newest_generation_live_or_green(newest_generation):
            # A newer failed/cancelled/terminal non-success head does not supersede older
            # generations: the older active run may be the only green validation left.
            continue
        for run in lineage_runs:
            rid = _run_id(run)
            if _same_id(rid, current_run_id):
                continue
            head = _run_head(run)
            if not head or head == newest_head:
                # Never select the newest head (nor a malformed/empty head).
                continue
            if _run_status(run) not in ACTIVE_STATUSES:
                # Terminal runs (completed success/failure/cancelled, or unknown statuses)
                # cannot be cancelled or are not worth cancelling: skip them.
                continue
            if str(rid) in seen_ids:
                continue
            key = (head, newest_head)
            if key not in compare_cache:
                try:
                    compare_cache[key] = compare_fn(head, newest_head)
                except Exception:  # noqa: BLE001 — any compare failure fails closed
                    compare_cache[key] = None
            if not compare_proves_ancestor(compare_cache[key], head):
                continue
            seen_ids.add(str(rid))
            selected.append(run)
    selected.sort(key=_order_key)
    return selected


def fetch_ruleset(repo: str, ruleset_id: str) -> dict:
    """Read the live ruleset JSON; raises when unreadable (caller fails closed)."""
    data = queue_alarm.gh_json(
        ["api", f"repos/{repo}/rulesets/{ruleset_id}"],
        timeout=120,
    )
    if not isinstance(data, dict):
        raise RuntimeError("gh api returned no ruleset object")
    return data


def fetch_runs(repo: str, limit: int = 100) -> list[dict]:
    """List recent merge_group workflow runs for `repo` via the REST API."""
    data = queue_alarm.gh_json(
        ["api", f"repos/{repo}/actions/runs?event=merge_group&per_page={limit}"],
        timeout=120,
    )
    if not isinstance(data, dict) or not isinstance(data.get("workflow_runs"), list):
        raise RuntimeError("gh api returned no workflow_runs list")
    return [r for r in data["workflow_runs"] if isinstance(r, dict)]


def compare_via_gh(repo: str):
    """A compare_fn backed by GitHub's compare API, fail-closed to None."""
    def _compare(older: str, newer: str):
        return queue_alarm._compare(repo, older, newer)
    return _compare


def cancel_run(repo: str, run_id) -> tuple[bool, str]:
    cp = queue_alarm.sh(
        ["gh", "api", "-X", "POST", f"repos/{repo}/actions/runs/{run_id}/cancel"],
        timeout=120,
    )
    if cp.returncode != 0:
        detail = (cp.stderr or cp.stdout or "").strip()[:300]
        return False, detail or f"gh exited {cp.returncode}"
    return True, ""


def _describe(run: dict) -> str:
    return (f"run {_run_id(run)} workflow={_run_workflow(run) or '?'} "
            f"head={_run_head(run)} ref={_run_ref(run)}")


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(prog="queue_sweep.py")
    ap.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY", ""),
                    help="owner/name of the repository")
    ap.add_argument("--apply", action="store_true",
                    help="cancel the selected runs (default: dry-run, no cancel calls)")
    ap.add_argument("--run-id", default=os.environ.get("GITHUB_RUN_ID", ""),
                    help="the triggering/current run id, never selected")
    ap.add_argument("--limit", type=int, default=100,
                    help="how many recent merge_group runs to list (1..100)")
    ap.add_argument("--ruleset-id",
                    default=os.environ.get("QUEUE_SWEEP_RULESET_ID", RULESET_ID_DEFAULT),
                    help="live ruleset id that must prove HEADGREEN/build 1 before any cancel")
    args = ap.parse_args(argv)

    if not args.repo:
        ap.error("--repo is required (or set GITHUB_REPOSITORY)")
    if args.limit < 1 or args.limit > 100:
        ap.error("--limit must be between 1 and 100")

    try:
        ruleset_payload = fetch_ruleset(args.repo, args.ruleset_id)
    except (RuntimeError, json.JSONDecodeError) as exc:
        print(f"queue_sweep: cannot read live ruleset {args.ruleset_id}: {exc}; "
              "refusing to cancel (fail closed)", file=sys.stderr)
        return 2
    allowed, ruleset_detail = ruleset_sweep_gate(ruleset_payload, args.ruleset_id)
    if not allowed:
        print(f"queue_sweep: gated — {ruleset_detail}; no cancel")
        return 0

    try:
        runs = fetch_runs(args.repo, args.limit)
    except (RuntimeError, json.JSONDecodeError) as exc:
        print(f"queue_sweep: cannot list merge_group runs: {exc}", file=sys.stderr)
        return 2

    current_id = args.run_id or None
    try:
        selected = select_superseded(runs, current_id, compare_via_gh(args.repo))
    except RuntimeError as exc:
        print(f"queue_sweep: selection failed: {exc}", file=sys.stderr)
        return 2

    if not selected:
        print("queue_sweep: no superseded merge-group runs")
        return 0

    if not args.apply:
        for run in selected:
            print(f"dry-run: would cancel {_describe(run)}")
        print(f"queue_sweep: {len(selected)} superseded run(s) selected; "
              "dry-run only (pass --apply to cancel)")
        return 0

    failed = 0
    for run in selected:
        rid = _run_id(run)
        # Defence in depth: never cancel the current run or a non-merge_group run even if a
        # future selector regression selected one.
        if _same_id(rid, current_id) or _run_event(run) != "merge_group":
            continue
        ok, detail = cancel_run(args.repo, rid)
        if ok:
            print(f"cancelled {_describe(run)}")
        elif cancel_error_is_nonfatal(detail):
            print(f"queue_sweep: run {rid} already completed or cancelling; non-fatal")
        else:
            failed += 1
            print(f"queue_sweep: cancel failed for run {rid}: {detail}", file=sys.stderr)
    if failed:
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
