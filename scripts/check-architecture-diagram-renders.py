#!/usr/bin/env python3
"""STUD.3 (conveyor#3344): fail when a pre-rendered architecture diagram SVG is stale against
its `.mmd` source.

The renderer (`docs/design/scripts/build-architecture-diagrams.sh`) records each diagram
source's SHA-256 in `<key>.source.sha256` beside the light/dark SVGs. A `.mmd` edited without
re-running the renderer leaves that recorded digest stale; this check fails naming the diagram
key and the stale render.

    python3 -I scripts/check-architecture-diagram-renders.py [--root PATH]

Exit 0: every checked diagram has a digest matching its `.mmd` and both theme renders exist.
Exit 1: a named stale/missing render. Exit 2: usage.
"""
from __future__ import annotations

import argparse
import hashlib
import sys
from pathlib import Path

KEYS = (
    "data-full-scope",
    "data-lineage-chain",
    "data-master-metadata",
    "data-maturity-roadmap",
)
DIAGRAMS = Path("docs/design/architecture/diagrams")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parent.parent)
    args = parser.parse_args()
    root = args.root.resolve()
    diagrams = root / DIAGRAMS
    failures: list[str] = []
    for key in KEYS:
        mmd = diagrams / f"{key}.mmd"
        digest_path = diagrams / f"{key}.source.sha256"
        if not mmd.is_file():
            failures.append(f"{key}: missing source {mmd.relative_to(root)}")
            continue
        actual = hashlib.sha256(mmd.read_bytes()).hexdigest()
        if not digest_path.is_file():
            failures.append(
                f"{key}: stale render: {digest_path.relative_to(root)} is missing; "
                "re-run docs/design/scripts/build-architecture-diagrams.sh"
            )
        else:
            recorded = digest_path.read_text(encoding="utf-8").strip().split()[0]
            if recorded != actual:
                failures.append(
                    f"{key}: stale render: .mmd sha256 {actual} != recorded {recorded}; "
                    "re-run docs/design/scripts/build-architecture-diagrams.sh"
                )
        for theme in ("light", "dark"):
            svg = diagrams / f"{key}.{theme}.svg"
            if not svg.is_file() or svg.stat().st_size < 1000:
                failures.append(f"{key}: stale render: missing or empty {svg.relative_to(root)}")
    if failures:
        for failure in failures:
            print(f"FAIL: {failure}")
        return 1
    print(f"ok: {len(KEYS)} architecture diagram renders match their .mmd sources")
    return 0


if __name__ == "__main__":
    sys.exit(main())
