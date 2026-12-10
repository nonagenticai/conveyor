#!/usr/bin/env python3
"""TOOL.20 suite binding — run the toolkit census tool and assert the recorded divergence.

@verify=TOOL.20

The acceptance command is `python3 -I scripts/ci/tools/toolkit_census.py --compare 2026-11-26`;
this test runs exactly that command against the repo tree, so the suite reds if the tool, the
recorded snapshot or the receipt regresses.
"""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
REQUIRED = ("6 published", "4 published", "retrieval", "scientific", "divergence recorded")


def main() -> int:
    result = subprocess.run(
        [sys.executable, "-I", "scripts/ci/tools/toolkit_census.py", "--compare", "2026-11-26"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        sys.stderr.write(result.stdout + result.stderr)
        return 1
    missing = [token for token in REQUIRED if token not in result.stdout]
    if missing:
        print(f"TOOL.20: the census output lacks {missing}", file=sys.stderr)
        return 1
    print("TOOL.20 ok: the six-vs-four divergence is recorded with dispositions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
