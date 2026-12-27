#!/usr/bin/env python3
"""Post and verify the 2026-12-27 work-package PR lineage migration notice.

Owner direction 2026-12-27 (ADR 0043, docs/decisions/0043-work-package-pr-lineage.md): a work
package is ONE PR — anchor issue (`work-package` + `wp:<uuid>`), branch
`wp/<project-key>-<wp8>-<slug>`, tasks as commits or nested `task` issues. In-flight sessions
that opened their lane before 2026-12-27T00:00:00Z keep the legacy protocol (grandfathered).

This script is the one idempotent notice loop: it posts the same short comment, carrying a
stable HTML marker, on every open PR and every open `status:claimed` issue, once. Nothing is
closed or relabelled. `--verify` exits 0 only when every target carries the marker comment;
`--record PATH` writes the recipient ledger (the evidence record).

Usage:
    work_package_migration_notice.py --message
    work_package_migration_notice.py --dry-run [--json]
    work_package_migration_notice.py --post [--record PATH] [--repo owner/name]
    work_package_migration_notice.py --verify [--record PATH] [--repo owner/name]
    work_package_migration_notice.py --self-test
Exit codes: 0 ok/all carry the marker, 1 missing marker or post/verify gap, 2 usage/input error.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import subprocess
import sys
from pathlib import Path

REPO = "nonagenticai/conveyor"
MARKER = "<!-- work-package-lineage-migration-2026-12-27 -->"
SCHEMA = "work-package-lineage-migration-notice/v1"

MESSAGE = f"""{MARKER}
**Migration notice — work-package PR lineage (owner direction 2026-12-27, ADR 0043)**

From 2026-12-27 new work is a **work package = ONE PR**: an anchor issue carrying `work-package` and its `wp:<uuid>` label, one branch `wp/<project-key>-<wp8>-<slug>`, many commits, one non-draft PR. Task issues (`task` + `wp:<uuid>`) nest under the anchor or land as commits on that branch and never get their own branch or PR. One work-package PR = one `ci-public` PR run + one `merge_group` run + at most one fix run.

What the owning session must do next:
- **Lane already in flight here (opened before 2026-12-27):** keep your `issue/<n>-<slug>` branch and this one PR. The legacy protocol is grandfathered — do not re-branch, re-PR, force-push or open a parallel branch; finish it under the protocol you claimed it under.
- **Starting new work:** claim the work-package anchor (`work-package` + `wp:<uuid>`), branch `wp/<project-key>-<wp8>-<slug>`, tasks as commits or nested sub-issues. Until the hooks and `preflight.yml` accept `wp/**`, open the anchor's one PR from the transitional `issue/<anchor>-<slug>` branch with `wp:<uuid>` on the anchor.

Details: `docs/decisions/0043-work-package-pr-lineage.md` · `docs/plans/work-package-pr-lineage.md`.
"""


def gh(args: list[str], *, stdin: str | None = None) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["gh", *args], input=stdin, capture_output=True, text=True, check=False
    )


def gh_json(args: list[str]):
    result = gh(args)
    if result.returncode != 0:
        raise RuntimeError(f"gh {' '.join(args[:3])} failed ({result.returncode}): {result.stderr.strip()}")
    return json.loads(result.stdout) if result.stdout.strip() else []


def open_prs(repo: str) -> list[dict]:
    raw = gh_json(
        [
            "api",
            "--paginate",
            "--slurp",
            f"repos/{repo}/pulls?state=open&per_page=100",
        ]
    )
    # --slurp wraps pages in a list of arrays
    pages = raw if raw and isinstance(raw[0], list) else [raw]
    rows: list[dict] = []
    for page in pages:
        for item in page:
            rows.append(
                {
                    "kind": "pr",
                    "number": int(item["number"]),
                    "head": (item.get("head") or {}).get("ref") or "",
                    "url": item.get("html_url") or "",
                    "title": item.get("title") or "",
                }
            )
    return sorted(rows, key=lambda row: row["number"])


def claimed_issues(repo: str) -> list[dict]:
    rows = gh_json(
        [
            "issue",
            "list",
            "--repo",
            repo,
            "--state",
            "open",
            "--label",
            "status:claimed",
            "--limit",
            "500",
            "--json",
            "number,title,url",
        ]
    )
    return sorted(
        (
            {
                "kind": "issue",
                "number": int(item["number"]),
                "title": item.get("title") or "",
                "url": item.get("url") or "",
            }
            for item in rows
        ),
        key=lambda row: row["number"],
    )


def marker_comment(repo: str, number: int) -> str | None:
    """The html_url of the marker comment on the issue/PR, or None."""
    result = gh(
        [
            "api",
            "--paginate",
            f"repos/{repo}/issues/{number}/comments?per_page=100",
            "--jq",
            f'.[] | select(.body | contains("{MARKER}")) | .html_url',
        ]
    )
    if result.returncode != 0:
        raise RuntimeError(
            f"gh comments {number} failed ({result.returncode}): {result.stderr.strip()}"
        )
    urls = [line.strip() for line in result.stdout.splitlines() if line.strip()]
    return urls[0] if urls else None


def post_comment(repo: str, number: int, message: str) -> str | None:
    payload = json.dumps({"body": message})
    result = gh(
        ["api", "-X", "POST", f"repos/{repo}/issues/{number}/comments", "--input", "-"],
        stdin=payload,
    )
    if result.returncode != 0:
        raise RuntimeError(
            f"post comment {number} failed ({result.returncode}): {result.stderr.strip()}"
        )
    try:
        return json.loads(result.stdout).get("html_url")
    except json.JSONDecodeError:
        return None


def run(repo: str, *, post: bool, record_path: str | None) -> int:
    prs = open_prs(repo)
    issues = claimed_issues(repo)
    targets = prs + issues
    posted = 0
    already = 0
    for target in targets:
        number = target["number"]
        url = marker_comment(repo, number)
        if url is None and post:
            post_comment(repo, number, MESSAGE)
            url = marker_comment(repo, number)
            if url is not None:
                posted += 1
        elif url is not None:
            already += 1
        target["comment_url"] = url

    missing = [t["number"] for t in targets if not t.get("comment_url")]
    ledger = {
        "schema": SCHEMA,
        "repo": repo,
        "marker": MARKER,
        "recorded_at": dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "open_prs": [
            {
                "number": t["number"],
                "head": t.get("head", ""),
                "url": t.get("url", ""),
                "comment_url": t.get("comment_url"),
                "marker_present": bool(t.get("comment_url")),
            }
            for t in prs
        ],
        "claimed_issues": [
            {
                "number": t["number"],
                "title": t.get("title", ""),
                "url": t.get("url", ""),
                "comment_url": t.get("comment_url"),
                "marker_present": bool(t.get("comment_url")),
            }
            for t in issues
        ],
        "counts": {
            "open_prs": len(prs),
            "claimed_issues": len(issues),
            "total": len(targets),
            "posted": posted,
            "already_present": already,
            "missing": len(missing),
        },
    }
    if record_path:
        path = Path(record_path)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(ledger, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    for target in targets:
        state = target.get("comment_url") or "MISSING"
        print(f"{target['kind']} #{target['number']} {state}")
    print(
        f"notice: {len(prs)} open PRs + {len(issues)} claimed issues = {len(targets)}; "
        f"posted {posted}, already present {already}, missing {len(missing)}"
    )
    return 0 if not missing else 1


def self_test() -> int:
    problems: list[str] = []
    for needle in (
        MARKER,
        "work-package",
        "wp:<uuid>",
        "wp/<project-key>-<wp8>-<slug>",
        "task",
        "legacy",
        "grandfathered",
        "0043-work-package-pr-lineage.md",
    ):
        if needle not in MESSAGE:
            problems.append(f"notice message missing {needle!r}")
    if not MESSAGE.rstrip().endswith("docs/plans/work-package-pr-lineage.md`."):
        problems.append("notice message does not end with the ADR/design links")
    if problems:
        for problem in problems:
            print(f"FAIL: self-test {problem}", file=sys.stderr)
        return 1
    print("ok: self-test work-package migration notice message")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--message", action="store_true", help="print the notice comment body")
    group.add_argument("--dry-run", action="store_true", help="list the notice targets")
    group.add_argument("--post", action="store_true", help="post the notice where it is missing")
    group.add_argument("--verify", action="store_true", help="require the marker on every target")
    group.add_argument("--self-test", action="store_true", help="offline message self-test")
    parser.add_argument("--repo", default=REPO)
    parser.add_argument("--record", metavar="PATH", help="write the recipient ledger JSON")
    parser.add_argument("--json", action="store_true", help="with --dry-run: JSON output")
    args = parser.parse_args(argv)
    if args.message:
        sys.stdout.write(MESSAGE)
        return 0
    if args.self_test:
        return self_test()
    try:
        if args.dry_run:
            targets = open_prs(args.repo) + claimed_issues(args.repo)
            if args.json:
                print(json.dumps(targets, indent=2, sort_keys=True))
            else:
                for target in targets:
                    print(f"{target['kind']} #{target['number']} {target.get('head') or target.get('title') or ''}")
                print(f"notice targets: {len(targets)}")
            return 0
        return run(args.repo, post=args.post, record_path=args.record)
    except RuntimeError as error:
        print(f"work_package_migration_notice: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
