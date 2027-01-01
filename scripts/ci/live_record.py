#!/usr/bin/env python3
"""The newest published programme record, for judging a roll-up (#4626).

  live_record.py --repo OWNER/NAME --out DIR

A package is accepted after its pull request has merged. The snapshot a branch pins
(`docs/evidence/design-pack-snapshot-pin.json`) is older than that by nature, and a newer pin can need
regenerated files, so it is a work package itself. A roll-up therefore counts accepted packages in the
record that `publish-pack.yml` published last, at the time of the check. Every other check keeps the
pinned snapshot.

The branch name alone proves nothing. GitHub's own log must say that the publisher's app pushed the
commit, and that it did so during a successful run of `publish-pack.yml` on main. The files must have
the hashes their manifest names.

Writes msp.json, programme.json and live-record.json (the commit and its date) to DIR. Exit 0 written, 1 refused, 2 an unreadable fact.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import pr_facts  # noqa: E402

REF = "refs/heads/design-pack-live"
APP = "nonagenticai-ci-bot[bot]"
DATA = "docs/design/data"
STAMP = "live-record.json"


def refusal(repo: str, commit: str) -> str | None:
    """Why this commit does not count as published from main (None = it does)."""
    log = pr_facts.gh_object("the push log of the record", f"repos/{repo}/activity?ref={REF}&per_page=1",
                             "--jq", "{pushes: .}")["pushes"]
    push = log[0] if log else {}
    if push.get("after") != commit or (push.get("actor") or {}).get("login") != APP:
        return f"`record_not_published`: GitHub does not say that {APP} pushed {commit[:12]} to {REF}"
    runs = pr_facts.gh_object("the publisher's runs", f"repos/{repo}/actions/workflows/publish-pack.yml/runs"
                              "?branch=main&status=success&per_page=30")["workflow_runs"]
    pushed = pr_facts.when(push["timestamp"])
    if not any(pr_facts.when(run["run_started_at"]) <= pushed <= pr_facts.when(run["updated_at"])
               and run["head_branch"] == "main" and run["conclusion"] == "success" for run in runs):
        return (f"`record_not_published`: no successful run of publish-pack.yml on main covers the push of "
                f"{commit[:12]} at {push['timestamp']}; if that run has just ended, run this check again")
    return None


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repo", required=True)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args(argv)
    try:
        commit = pr_facts.gh_object("the published record", f"repos/{args.repo}/git/ref/heads/design-pack-live")["object"]["sha"]
        said = refusal(args.repo, commit)

        def read(name: str) -> bytes:
            return pr_facts.gh(f"{name} of the record", "-H", "Accept: application/vnd.github.raw+json",
                               f"repos/{args.repo}/contents/{DATA}/{name}?ref={commit}").encode()

        if said is None:
            manifest = json.loads(read("manifest.json"))
            hashes = {row["path"]: row["sha256"] for row in manifest["files"]}
            files = {name: read(name) for name in ("msp.json", "programme.json")}
            for name, content in files.items():
                if hashlib.sha256(content).hexdigest() != hashes.get(name):
                    said = f"`record_hash_mismatch`: {name} of {commit[:12]} is not what its manifest names"
        if said is not None:
            print(f"live-record: refused: {said}")
            return 1
        args.out.mkdir(parents=True, exist_ok=True)
        for name, content in files.items():
            (args.out / name).write_bytes(content)
        (args.out / STAMP).write_text(json.dumps({"commit": commit, "generated_at": manifest["generated_at"]}))
    except (pr_facts.Unreadable, OSError, ValueError, KeyError, TypeError) as error:
        print(f"live-record: unreadable: {type(error).__name__}: {error}", file=sys.stderr)
        return 2
    print(f"live-record: {commit} of {manifest['generated_at']}, published from main")
    return 0


if __name__ == "__main__":
    sys.exit(main())
