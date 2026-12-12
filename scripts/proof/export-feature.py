#!/usr/bin/env python3
"""Export the fenced Gherkin blocks of a conveyor issue into committed feature files.

Usage: export-feature.py <issue-number> [--out-dir proof/features]

Every ```gherkin fenced block in the issue body must carry exactly one ``Feature:`` line and at
least one ``@verify=<id>`` tag, and all of a block's ``@verify`` tags must name the same id. The
block is written to ``<out-dir>/<verify-id>.feature`` with a two-line provenance header naming
the issue and the SHA-256 of the whole body. The id is lowered and every non-alphanumeric run
becomes ``-``. Blocks are written in sorted id order so the output is deterministic.

The script reads the issue body through ``gh issue view N --json body`` and needs an
authenticated ``gh``. It creates ``--out-dir`` when absent and overwrites files it owns.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

FENCE_OPEN = re.compile(r"^```gherkin\s*$")
FENCE_CLOSE = re.compile(r"^```\s*$")
VERIFY = re.compile(r"@verify=(\S+)")


def issue_body(number: int) -> str:
    completed = subprocess.run(
        ["gh", "issue", "view", str(number), "--json", "body"],
        check=True,
        capture_output=True,
        text=True,
    )
    return json.loads(completed.stdout)["body"]


def gherkin_blocks(body: str) -> list[list[str]]:
    blocks: list[list[str]] = []
    current: list[str] | None = None
    for line in body.splitlines():
        if current is None:
            if FENCE_OPEN.match(line):
                current = []
            continue
        if FENCE_CLOSE.match(line):
            blocks.append(current)
            current = None
            continue
        current.append(line)
    if current is not None:
        raise SystemExit("export-feature: an unterminated ```gherkin block")
    return blocks


def verify_slug(verify: str) -> str:
    slug = re.sub(r"[^a-z0-9]+", "-", verify.lower()).strip("-")
    if not slug:
        raise SystemExit(f"export-feature: @verify id {verify!r} has no filename characters")
    return slug


def exported(block: list[str], number: int, body_sha: str) -> tuple[str, str]:
    text = "\n".join(block).strip("\n")
    features = [line for line in block if line.startswith("Feature:")]
    if len(features) != 1:
        raise SystemExit(
            f"export-feature: a gherkin block carries {len(features)} Feature: lines, expected 1"
        )
    verifies = VERIFY.findall(text)
    if not verifies:
        raise SystemExit("export-feature: a gherkin block carries no @verify=<id> tag")
    ids = sorted(set(verifies))
    if len(ids) != 1:
        raise SystemExit(
            "export-feature: a gherkin block names more than one @verify id "
            f"({', '.join(ids)}); one block must export one file"
        )
    document = (
        f"# source: conveyor#{number}\n"
        f"# body-sha256: {body_sha}\n"
        f"\n{text}\n"
    )
    return verify_slug(ids[0]), document


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("issue", type=int, help="the GitHub issue number")
    parser.add_argument(
        "--out-dir",
        type=Path,
        default=Path("proof/features"),
        help="directory for the exported .feature files (default: proof/features)",
    )
    args = parser.parse_args()

    body = issue_body(args.issue)
    body_sha = hashlib.sha256(body.encode("utf-8")).hexdigest()

    files: dict[str, str] = {}
    for block in gherkin_blocks(body):
        slug, document = exported(block, args.issue, body_sha)
        if slug in files:
            raise SystemExit(f"export-feature: two blocks export {slug}.feature")
        files[slug] = document
    if not files:
        raise SystemExit("export-feature: the issue body holds no ```gherkin block")

    args.out_dir.mkdir(parents=True, exist_ok=True)
    for slug in sorted(files):
        path = args.out_dir / f"{slug}.feature"
        path.write_bytes(files[slug].encode("utf-8"))
        print(path)
    return 0


if __name__ == "__main__":
    sys.exit(main())
