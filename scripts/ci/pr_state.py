#!/usr/bin/env python3
"""pr_state.py — read-only: why is this PR (not) entering the merge queue?

A PR can show every visible check green and still be refused: a ruleset `code_scanning` rule with
no CodeQL analysis on the head, or a required context that never reported, is invisible to
`gh pr checks` and to the PR page. This prints the whole picture in one GET-only pass:

  * state / mergeStateStatus / mergeable, and whether auto-merge is armed;
  * the merge-queue entry (position, state) via GraphQL — `--auto` can arm with no entry;
  * every context in the required set (fetched, never hard-coded): classic branch protection's
    `required_status_checks.contexts` on the base branch unioned with any ruleset
    `required_status_checks` contexts, each with its latest conclusion on the head SHA, ABSENT
    when no check run carries that name;
  * whether the ruleset's code-scanning tool (CodeQL) is present, pending or missing on the head;
  * divergence from the base branch (compare status + ahead/behind);
  * a deleted head ref as a named blocker, with every other section still printed.

Read-only by construction: it never arms, enqueues, dequeues, pushes or comments. It shells out to
`gh` (GET/GraphQL queries only) so it uses the caller's auth and honours GH_REPO.

Usage:
    python3 scripts/ci/pr_state.py 1896 [--repo nonagenticai/conveyor] [--json] [--gate]
    python3 scripts/ci/pr_state.py 1896 --wait 600

    --gate   exit 1 when the report names at least one blocker (default: always exit 0)
    --wait N re-check for up to N seconds (capped at 600) while every blocker is PENDING or
             ABSENT; one call, one final report. Exit 0 clean/queued, 1 a blocker that waiting
             cannot clear (a failed context, a conflict, an UNMERGEABLE queue entry), 124 the
             deadline. This is the ONE bounded check the owner's rule allows — not a poll loop.
"""

from __future__ import annotations

import argparse
import fnmatch
import json
import os
import re
import subprocess
import sys
import time

GRAPHQL_QUEUE = """
query($owner: String!, $name: String!, $number: Int!) {
  repository(owner: $owner, name: $name) {
    pullRequest(number: $number) {
      id
      mergeQueueEntry { position state enqueuedAt }
    }
  }
}
"""

PASSING = {"success", "neutral", "skipped"}

# A compare 404 means a ref is gone; `git ls-remote` confirms it is the head, not the base.
NOT_FOUND_RE = re.compile(r"\b404\b|Not Found", re.IGNORECASE)

# A wait is one bounded check, never a poll loop: the cap is the owner's ten minutes.
MAX_WAIT_SECONDS = 600
WAIT_INTERVAL_ENV = "PR_STATE_WAIT_INTERVAL"
DEFAULT_WAIT_INTERVAL = 10.0


def wait_interval() -> float:
    """Seconds between re-checks. The env override exists so the fixture runs in a second."""
    try:
        return max(0.0, float(os.environ.get(WAIT_INTERVAL_ENV, DEFAULT_WAIT_INTERVAL)))
    except ValueError:
        return DEFAULT_WAIT_INTERVAL


def waits_out(report: dict) -> bool:
    """True when every blocker is PENDING or ABSENT -- the only state another check can clear.

    A failed context, a conflict, or an UNMERGEABLE queue entry is terminal: the head must
    change, and waiting on it is the drift this instrument exists to stop.
    """
    if report.get("head_ref_deleted"):
        return False
    if report.get("mergeable") == "CONFLICTING":
        return False
    if (report.get("merge_queue") or {}).get("state", "").upper() == "UNMERGEABLE":
        return False
    if (report.get("code_scanning") or {}).get("state") == "failed":
        return False
    if (report.get("classic_protection") or {}).get("read_failed"):
        return False
    if (report.get("reviews") or {}).get("code_owner_required") and not (
        report.get("reviews") or {}
    ).get("satisfied"):
        return False
    return all(r["state"] in ("PASS", "PENDING", "ABSENT") for r in report["required_contexts"])


class GhError(RuntimeError):
    pass


def run(cmd: list[str], timeout: int = 120) -> subprocess.CompletedProcess:
    try:
        return subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
    except (OSError, subprocess.TimeoutExpired) as exc:
        # A hung or missing binary is an instrument failure (exit 2 via GhError), never an
        # uncaught traceback that exits 1 and reads as a blocker/red verdict.
        raise GhError(f"{cmd[0]}: {exc}") from exc


def gh_json(args: list[str]) -> object:
    cp = run(["gh", *args])
    if cp.returncode != 0:
        raise GhError(f"gh {' '.join(args[:3])} failed ({cp.returncode}): {cp.stderr.strip()[:400]}")
    try:
        return json.loads(cp.stdout)
    except json.JSONDecodeError as exc:
        raise GhError(f"gh {' '.join(args[:3])} returned non-JSON: {exc}") from exc


def default_repo() -> str:
    env = os.environ.get("GH_REPO", "").strip()
    if env:
        return env
    cp = run(["git", "remote", "get-url", "origin"])
    url = cp.stdout.strip() if cp.returncode == 0 else ""
    m = re.match(r"^(?:git@github\.com:|https?://github\.com/)(?P<owner>[^/]+)/(?P<name>.+?)(?:\.git)?$", url)
    if not m:
        raise GhError("cannot infer the repo from origin; pass --repo OWNER/NAME")
    return f"{m.group('owner')}/{m.group('name')}"


def latest_check_runs(repo: str, sha: str) -> dict[str, dict]:
    """The newest check run per name on the head SHA (a re-run supersedes by id)."""
    runs: list[dict] = []
    page = 1
    while True:
        data = gh_json(["api", f"repos/{repo}/commits/{sha}/check-runs?per_page=100&page={page}"])
        batch = data.get("check_runs", []) if isinstance(data, dict) else []
        runs.extend(batch)
        if not batch or len(runs) >= int(data.get("total_count", 0)):
            break
        page += 1
    latest: dict[str, dict] = {}
    for r in runs:
        name = r.get("name", "")
        if name not in latest or int(r.get("id", 0)) > int(latest[name].get("id", 0)):
            latest[name] = r
    return latest


def check_state(run_obj: dict | None) -> str:
    """PASS / PENDING / FAIL for a check run, ABSENT when there is none."""
    if run_obj is None:
        return "ABSENT"
    if run_obj.get("status") != "completed":
        return "PENDING"
    conclusion = (run_obj.get("conclusion") or "").lower()
    if conclusion in PASSING:
        return "PASS"
    if conclusion in {"failure", "timed_out", "action_required", "startup_failure"}:
        return "FAIL"
    return conclusion.upper() if conclusion else "PENDING"


def remote_head_state(branch: str) -> str:
    """Whether the head ref still exists on origin: 'present' / 'absent' / 'unknown'.

    Best effort and read-only; 'unknown' when git cannot answer (no remote, offline). The compare
    404 stays the primary signal; this confirms the missing ref is the head, not the base.
    """
    if not branch:
        return "unknown"
    try:
        cp = run(["git", "ls-remote", "--heads", "origin", f"refs/heads/{branch}"], timeout=60)
    except GhError:
        return "unknown"
    if cp.returncode != 0:
        return "unknown"
    return "present" if cp.stdout.strip() else "absent"


def ruleset_facts(detail: dict) -> tuple[list[str], list[str], bool]:
    contexts: list[str] = []
    tools: list[str] = []
    merge_queue = False
    for rule in detail.get("rules", []):
        params = rule.get("parameters") or {}
        if rule.get("type") == "required_status_checks":
            for c in params.get("required_status_checks", []):
                if c.get("context"):
                    contexts.append(c["context"])
        elif rule.get("type") == "code_scanning":
            tools = [t.get("tool", "") for t in params.get("code_scanning_tools", []) if t.get("tool")]
        elif rule.get("type") == "merge_queue":
            merge_queue = True
    return contexts, tools, merge_queue


def dedupe(items: list[str]) -> list[str]:
    """Preserve first-seen order while dropping blanks and duplicates."""
    seen: set[str] = set()
    out: list[str] = []
    for item in items:
        if item and item not in seen:
            seen.add(item)
            out.append(item)
    return out


def classic_protection(repo: str, branch: str) -> tuple[list[str], bool, str | None]:
    """Classic branch protection's required contexts and code-owner review flag for `branch`.

    The live `main` protection is classic (ruleset `main` carries only the merge queue), so the
    ruleset alone reports zero required contexts. A branch without classic protection (404) is
    an empty set, not a reporter failure; the error is surfaced in the report.
    """
    try:
        data = gh_json(["api", f"repos/{repo}/branches/{branch}/protection"])
    except GhError as exc:
        return [], False, str(exc)
    reviews = data.get("required_pull_request_reviews") if isinstance(data, dict) else None
    code_owner = bool(isinstance(reviews, dict) and reviews.get("require_code_owner_reviews"))
    req = data.get("required_status_checks") if isinstance(data, dict) else None
    if not isinstance(req, dict):
        return [], code_owner, None
    contexts: list[str] = []
    for c in req.get("contexts") or []:
        if isinstance(c, str):
            contexts.append(c)
    # The modern API repeats the same names under `checks`; include any new-style-only entries.
    for c in req.get("checks") or []:
        if isinstance(c, dict) and c.get("context"):
            contexts.append(c["context"])
    return dedupe(contexts), code_owner, None


def load_codeowners(root: str = ".") -> list[tuple[str, list[str]]]:
    """The repository's `.github/CODEOWNERS` rules as (pattern, owners); empty when absent."""
    try:
        with open(os.path.join(root, ".github", "CODEOWNERS"), encoding="utf-8") as handle:
            text = handle.read()
    except OSError:
        return []
    rules: list[tuple[str, list[str]]] = []
    for line in text.splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split()
        if len(parts) < 2:
            continue
        owners = [p for p in parts[1:] if p.startswith("@")]
        if owners:
            rules.append((parts[0], owners))
    return rules


def _codeowner_match(pattern: str, path: str) -> bool:
    path = path.lstrip("/")
    if pattern.startswith("/"):
        return fnmatch.fnmatchcase("/" + path, pattern)
    if "/" in pattern:
        return fnmatch.fnmatchcase(path, pattern)
    return fnmatch.fnmatchcase(path.rsplit("/", 1)[-1], pattern)


def code_owner_owners(paths: list[str], root: str = ".") -> list[str]:
    """The CODEOWNERS owners of `paths` (last matching rule per path, unioned across paths)."""
    rules = load_codeowners(root)
    owners: list[str] = []
    for path in paths:
        matched: list[str] = []
        for pattern, rule_owners in rules:
            if _codeowner_match(pattern, path):
                matched = rule_owners
        owners.extend(matched)
    return dedupe(owners)


def scanning_state(tools: list[str], latest: dict[str, dict]) -> tuple[str, list[str]]:
    """The code-scanning tool's state on the head. The aggregate check is the tool name; the
    per-language `Analyze (...)` jobs count too (a successful analysis is what the rule reads)."""
    wanted = {t.lower() for t in tools}
    hits = sorted(
        name for name in latest
        if name.lower() in wanted or name.lower().startswith("analyze")
    )
    if not hits:
        return "missing", []
    states = [check_state(latest[name]) for name in hits]
    if any(s == "FAIL" for s in states):
        return "failed", hits
    if any(s == "PENDING" for s in states):
        return "pending", hits
    return "success", hits


def collect(pr: int, repo: str, ruleset_name: str) -> dict:
    owner, name = repo.split("/", 1)
    view = gh_json([
        "pr", "view", str(pr), "--repo", repo,
        "--json", "state,mergeStateStatus,mergeable,headRefOid,headRefName,baseRefName,url,title,"
        "autoMergeRequest,files,reviews,author",
    ])
    head_sha = view.get("headRefOid", "")
    base_ref = view.get("baseRefName") or "main"

    gql = gh_json([
        "api", "graphql", "-f", f"query={GRAPHQL_QUEUE}",
        "-F", f"owner={owner}", "-F", f"name={name}", "-F", f"number={pr}",
    ])
    pull = ((gql or {}).get("data") or {}).get("repository", {}).get("pullRequest") or {}
    entry = pull.get("mergeQueueEntry")

    rulesets = gh_json(["api", f"repos/{repo}/rulesets"])
    chosen = next((r for r in rulesets if r.get("name") == ruleset_name), None) if isinstance(rulesets, list) else None
    if chosen is None:
        raise GhError(f"no ruleset named {ruleset_name!r} on {repo}")
    detail = gh_json(["api", f"repos/{repo}/rulesets/{chosen['id']}"])
    ruleset_required, scan_tools, has_merge_queue = ruleset_facts(detail)
    classic_required, code_owner_required, classic_error = classic_protection(repo, base_ref)
    # A 404 means the branch has no classic protection (empty set). Any other read failure
    # dropped the required contexts without saying so; that must block instead of reading ready.
    classic_read_failed = bool(classic_error and not NOT_FOUND_RE.search(classic_error))
    required = dedupe([*classic_required, *ruleset_required])

    latest = latest_check_runs(repo, head_sha) if head_sha else {}

    head_ref = view.get("headRefName") or ""
    compare: dict | None = None
    compare_error: str | None = None
    try:
        compare = gh_json(["api", f"repos/{repo}/compare/{base_ref}...{head_ref}"])
    except GhError as exc:
        compare_error = str(exc)

    if compare is not None:
        divergence = {
            "base": base_ref,
            "status": compare.get("status"),
            "ahead_by": compare.get("ahead_by"),
            "behind_by": compare.get("behind_by"),
        }
    else:
        divergence = {
            "base": base_ref,
            "status": "unavailable",
            "ahead_by": None,
            "behind_by": None,
            "error": compare_error,
        }

    # #3674: classic protection requires a code-owner review on the paths .github/CODEOWNERS owns
    # (.github/workflows/**, scripts/ci/**). GitHub refuses the queue with HTTP 422 "Waiting on code
    # owner review from <team>" while every visible check is green; report it as a blocker.
    changed = [
        item.get("path") for item in (view.get("files") or [])
        if isinstance(item, dict) and isinstance(item.get("path"), str)
    ]
    author_login = str(((view.get("author") or {}).get("login") or "")).lower()
    approvals = [
        item for item in (view.get("reviews") or [])
        if isinstance(item, dict)
        and str(item.get("state") or "").upper() == "APPROVED"
        and str(((item.get("author") or {}).get("login") or "")).lower() != author_login
    ]
    owners = code_owner_owners(changed) if (code_owner_required and changed) else []
    sensitive = [path for path in changed if code_owner_owners([path])] if code_owner_required else []
    review_satisfied = (not code_owner_required) or (not owners) or bool(approvals)

    auto = view.get("autoMergeRequest")
    report = {
        "pr": pr,
        "url": view.get("url"),
        "title": view.get("title"),
        "repo": repo,
        "state": view.get("state"),
        "head_sha": head_sha,
        "head_ref": view.get("headRefName"),
        "base_ref": base_ref,
        "mergeable": view.get("mergeable"),
        "merge_state_status": view.get("mergeStateStatus"),
        "auto_merge": {
            "armed": bool(auto),
            "enabled_at": (auto or {}).get("enabledAt"),
            "enabled_by": ((auto or {}).get("enabledBy") or {}).get("login"),
        },
        "merge_queue": (
            {
                "queued": True,
                "position": entry.get("position"),
                "state": entry.get("state"),
                "enqueued_at": entry.get("enqueuedAt"),
            }
            if entry else {"queued": False}
        ),
        "ruleset": {
            "name": chosen.get("name"),
            "id": chosen.get("id"),
            "required_contexts": ruleset_required,
            "code_scanning_tools": scan_tools,
            "merge_queue_rule": has_merge_queue,
        },
        "classic_protection": {
            "branch": base_ref,
            "required_contexts": classic_required,
            "error": classic_error,
            "read_failed": classic_read_failed,
        },
        "required_contexts": [],
        "code_scanning": {},
        "reviews": {
            "code_owner_required": code_owner_required,
            "sensitive_paths": sensitive,
            "teams": [owner.lstrip("@") for owner in owners],
            "satisfied": review_satisfied,
        },
        "divergence": divergence,
        "blockers": [],
        "verdict": "",
    }

    for ctx in required:
        run_obj = latest.get(ctx)
        report["required_contexts"].append({
            "context": ctx,
            "state": check_state(run_obj),
            "conclusion": (run_obj or {}).get("conclusion"),
            "link": (run_obj or {}).get("html_url"),
        })

    if scan_tools:
        scan_state, scan_hits = scanning_state(scan_tools, latest)
        report["code_scanning"] = {"state": scan_state, "tools": scan_tools, "checks": scan_hits}

    blockers: list[str] = []
    head_ref_deleted = False
    if classic_read_failed:
        blockers.append(
            f"classic branch protection ({base_ref}) could not be read: {classic_error}"
        )
    if compare_error is not None:
        remote = remote_head_state(head_ref)
        if remote == "absent" or (remote == "unknown" and NOT_FOUND_RE.search(compare_error)):
            head_ref_deleted = True
            blockers.append(
                f"head ref {head_ref} is deleted (the merge queue cannot build a group; "
                f"restore it: git push origin {head_sha}:refs/heads/{head_ref})"
            )
        else:
            blockers.append(f"compare {base_ref}...{head_ref} failed: {compare_error}")
    for row in report["required_contexts"]:
        state = row["state"]
        if state == "ABSENT":
            blockers.append(f"required context '{row['context']}' is ABSENT on the head")
        elif state == "PENDING":
            blockers.append(f"required context '{row['context']}' is PENDING on the head")
        elif state != "PASS":
            blockers.append(f"required context '{row['context']}' is {state} on the head")
    if scan_tools and report["code_scanning"]["state"] != "success":
        blockers.append(
            f"code scanning ({', '.join(scan_tools)}) is "
            f"{report['code_scanning']['state']} on the head"
        )
    if code_owner_required and owners and not approvals:
        teams = ", ".join(owner.lstrip("@") for owner in owners)
        shown = ", ".join(sensitive[:3])
        blockers.append(
            f"waiting on code owner review from {teams} (CODEOWNERS covers {shown}); "
            "the merge queue refuses the enqueue until a maintainer approves"
        )
    if report["mergeable"] == "CONFLICTING":
        blockers.append("the branch does not merge cleanly into its base (mergeable=CONFLICTING)")
    if (entry or {}).get("state", "").upper() == "UNMERGEABLE":
        blockers.append(
            "the merge-queue entry is UNMERGEABLE (it sits behind a head); dequeue, push the "
            "fixed head, re-enqueue"
        )
    report["blockers"] = blockers
    report["head_ref_deleted"] = head_ref_deleted
    if head_ref_deleted:
        report["verdict"] = "blocked"
    elif entry:
        report["verdict"] = "queued"
    elif blockers:
        report["verdict"] = "blocked"
    else:
        report["verdict"] = "ready"
    return report


def render(report: dict) -> str:
    lines: list[str] = []
    lines.append(f"PR #{report['pr']}  {report['head_ref']} -> {report['base_ref']}")
    if report.get("title"):
        lines.append(f"  {report['title']}")
    lines.append(
        f"  state: {report['state']}  mergeable: {report['mergeable']}  "
        f"mergeStateStatus: {report['merge_state_status']}"
    )
    lines.append(f"  head: {report['head_sha']}")
    auto = report["auto_merge"]
    if auto["armed"]:
        lines.append(f"  auto-merge: ARMED since {auto['enabled_at']} by {auto['enabled_by']}")
    else:
        lines.append("  auto-merge: not armed")
    q = report["merge_queue"]
    if q["queued"]:
        lines.append(
            f"  merge queue: position {q['position']}, state {q['state']}, "
            f"enqueued {q['enqueued_at']}"
        )
    else:
        lines.append("  merge queue: NOT QUEUED (auto-merge armed is not an entry)")
    d = report["divergence"]
    if d.get("status") == "unavailable":
        lines.append(
            f"  divergence from {d['base']}: unavailable "
            f"(compare failed: {d.get('error', 'unknown')})"
        )
    else:
        lines.append(
            f"  divergence from {d['base']}: {d['status']} "
            f"(ahead {d['ahead_by']}, behind {d['behind_by']})"
        )
    rs = report["ruleset"]
    lines.append(
        f"  ruleset {rs['name']} (#{rs['id']}): required contexts ({len(rs['required_contexts'])}), "
        f"code_scanning ({', '.join(rs['code_scanning_tools']) or 'none'}), "
        f"merge_queue rule {'yes' if rs['merge_queue_rule'] else 'no'}"
    )
    cp = report.get("classic_protection") or {}
    if cp:
        cp_detail = f"required contexts ({len(cp.get('required_contexts', []))})"
        if cp.get("error"):
            cp_detail += f", read failed: {cp['error']}"
        lines.append(f"  classic branch protection ({cp.get('branch')}): {cp_detail}")
    lines.append("  required contexts (classic protection + ruleset, latest on the head):")
    for row in report["required_contexts"]:
        lines.append(f"    {row['state']:<8} {row['context']}")
    scan = report.get("code_scanning") or {}
    if scan:
        detail = f" ({', '.join(scan.get('checks', []))})" if scan.get("checks") else ""
        lines.append(f"  code scanning: {', '.join(scan.get('tools', []))} — {scan.get('state')}{detail}")
    rev = report.get("reviews") or {}
    if rev.get("code_owner_required"):
        if rev.get("satisfied"):
            lines.append("  code owner review: satisfied")
        else:
            lines.append(
                "  code owner review: WAITING on "
                + (", ".join(rev.get("teams", [])) or "a code owner")
            )
    lines.append(f"  verdict: {report['verdict']}")
    if report["blockers"]:
        lines.append("  blockers:")
        for b in report["blockers"]:
            lines.append(f"    - {b}")
    if any(r["state"] == "ABSENT" for r in report["required_contexts"]):
        lines.append(
            "  note: ABSENT means no check run of that name exists on the head; a context the "
            "merge-group run produces is absent here by design — read the queue entry for those."
        )
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Read-only merge-queue state for one PR.")
    parser.add_argument("pr", type=int, help="pull request number")
    parser.add_argument("--repo", default=None, help="OWNER/NAME (default: GH_REPO or origin)")
    parser.add_argument("--ruleset", default="main", help="ruleset name (default: main)")
    parser.add_argument("--json", action="store_true", help="machine-readable output")
    parser.add_argument("--gate", action="store_true", help="exit 1 when the report names a blocker")
    parser.add_argument(
        "--wait", type=int, default=0, metavar="SECONDS",
        help=f"re-check until no blocker or the deadline (capped at {MAX_WAIT_SECONDS}s); "
             "one call, one report",
    )
    args = parser.parse_args(argv)

    wait = max(0, args.wait)
    if wait > MAX_WAIT_SECONDS:
        print(f"pr_state: --wait {wait} capped at {MAX_WAIT_SECONDS}s", file=sys.stderr)
        wait = MAX_WAIT_SECONDS
    deadline = time.monotonic() + wait
    started = time.monotonic()

    try:
        while True:
            report = collect(args.pr, args.repo or default_repo(), args.ruleset)
            if wait <= 0 or report["verdict"] != "blocked" or not waits_out(report):
                break
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                break
            time.sleep(min(wait_interval(), remaining))
    except GhError as exc:
        print(f"pr_state: {exc}", file=sys.stderr)
        return 2

    if args.json:
        print(json.dumps(report, indent=2))
    else:
        print(render(report))
    if wait > 0:
        waited = int(time.monotonic() - started)
        print(
            f"pr_state: waited {waited}s of a {wait}s bound; verdict {report['verdict']}",
            file=sys.stderr,
        )
        if report["verdict"] != "blocked":
            return 0
        return 1 if not waits_out(report) else 124
    if args.gate and report["verdict"] == "blocked":
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
