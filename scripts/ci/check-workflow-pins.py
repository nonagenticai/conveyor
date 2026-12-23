#!/usr/bin/env python3
"""Static currency check for reusable-workflow SHA pins (issue #3261).

`.github/workflows/preflight.yml` delegates the repository's compile/lint verdict to a
SHA-pinned reusable workflow in `nonagenticai/ci-workflows`. A stale, unpinned or unrecorded
pin silently weakens that verdict. This check parses the `uses:` pin(s) from the workflow and
compares them with the checked-in recorded current SHA in `scripts/ci/workflow-pins.json`
(offline; no network lookup).

Exit codes:
  0  every pinned reusable workflow matches its recorded current SHA
  1  stale pin, absent workflow path/pin, unrecorded pin, or invalid pin/manifest
  2  bad usage / unreadable input
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

DEFAULT_WORKFLOW = ".github/workflows/preflight.yml"
DEFAULT_MANIFEST = "scripts/ci/workflow-pins.json"
CI_WORKFLOWS_PREFIX = "nonagenticai/ci-workflows/"
SHA_RE = re.compile(r"^[0-9a-f]{40}$")
USES_RE = re.compile(
    r"""^\s*(?:-\s*)?uses:\s*['"]?([^\s'"#]+)['"]?\s*(?:#.*)?$"""
)


def parse_uses(text: str) -> list[tuple[int, str, str | None]]:
    """Return (line_number, workflow_target, ref_or_None) for every reusable-workflow use."""
    uses: list[tuple[int, str, str | None]] = []
    for lineno, line in enumerate(text.splitlines(), start=1):
        match = USES_RE.match(line)
        if not match:
            continue
        value = match.group(1).strip()
        if value.startswith("./") or value.startswith("docker://"):
            continue
        if "@" in value:
            target, ref = value.rsplit("@", 1)
        else:
            target, ref = value, None
        uses.append((lineno, target, ref))
    return uses


def check(root: Path, workflow_rel: str, manifest_rel: str) -> list[str]:
    workflow_path = root / workflow_rel
    manifest_path = root / manifest_rel
    errors: list[str] = []

    if not workflow_path.is_file():
        return [f"workflow path absent: {workflow_rel} not found at {workflow_path}"]
    if not manifest_path.is_file():
        return [f"recorded pin source missing: {manifest_rel} not found at {manifest_path}"]

    try:
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        return [f"recorded pin source unreadable: {manifest_rel}: {exc}"]

    pins = manifest.get("pins") if isinstance(manifest, dict) else None
    if not isinstance(pins, dict) or not pins:
        return [f"recorded pin source malformed: {manifest_rel} has no non-empty 'pins' object"]

    for target, entry in pins.items():
        current = entry.get("current_sha") if isinstance(entry, dict) else None
        if not isinstance(current, str) or not SHA_RE.match(current):
            errors.append(
                f"recorded pin invalid: {manifest_rel} entry {target} has no 40-hex current_sha"
            )

    uses = parse_uses(workflow_path.read_text(encoding="utf-8"))
    by_target: dict[str, list[tuple[int, str | None]]] = {}
    for lineno, target, ref in uses:
        by_target.setdefault(target, []).append((lineno, ref))

    for target, entry in pins.items():
        current = entry.get("current_sha") if isinstance(entry, dict) else None
        if not isinstance(current, str) or not SHA_RE.match(current):
            continue
        seen = by_target.get(target, [])
        if not seen:
            errors.append(
                f"workflow path absent: {workflow_rel} has no `uses:` pin for {target} "
                f"(recorded current SHA {current})"
            )
            continue
        for lineno, ref in seen:
            where = f"{workflow_rel}:{lineno}"
            if ref is None:
                errors.append(
                    f"absent workflow pin: {where} uses {target} with no @SHA "
                    f"(recorded current SHA {current})"
                )
            elif not SHA_RE.match(ref):
                errors.append(
                    f"invalid workflow pin: {where} pins {target}@{ref}, not a 40-hex commit SHA "
                    f"(recorded current SHA {current})"
                )
            elif ref != current:
                errors.append(
                    f"stale workflow pin: {where} pins {target}@{ref}, "
                    f"recorded current SHA is {current}"
                )

    recorded = set(pins)
    for lineno, target, ref in uses:
        if target.startswith(CI_WORKFLOWS_PREFIX) and target not in recorded:
            errors.append(
                f"unrecorded workflow pin: {workflow_rel}:{lineno} uses {target}@{ref or '<no-ref>'}, "
                f"which has no recorded current SHA in {manifest_rel}"
            )

    return errors


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Check the preflight reusable-workflow SHA pin against the recorded current SHA."
    )
    parser.add_argument(
        "--root",
        help="repository/fixture root (default: this script's repository root)",
    )
    parser.add_argument("--workflow", default=DEFAULT_WORKFLOW, help="workflow path relative to root")
    parser.add_argument("--manifest", default=DEFAULT_MANIFEST, help="pin manifest path relative to root")
    args = parser.parse_args(argv)

    root = Path(args.root).resolve() if args.root else Path(__file__).resolve().parents[2]
    try:
        errors = check(root, args.workflow, args.manifest)
    except OSError as exc:
        print(f"FAIL: cannot read pin inputs under {root}: {exc}", file=sys.stderr)
        return 2

    if errors:
        for err in errors:
            print(f"FAIL: workflow pin: {err}", file=sys.stderr)
        return 1

    print(
        f"ok: workflow pin: {args.workflow} matches recorded current SHA "
        f"in {args.manifest}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
