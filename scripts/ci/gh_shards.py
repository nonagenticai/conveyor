#!/usr/bin/env python3
"""The shard-rule self-test entrypoint; the rules live in `conveyor_ci.verdict`.

`scripts/ci/tests/merge_verdict.sh` runs this file's `--self-test` under `-I`, so the shim adds
its own directory before importing the package.
"""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from conveyor_ci.verdict import (
    CASES,
    evaluate,
    flatten_jobs,
    select_shards,
    shards_main,
)

__all__ = ["CASES", "evaluate", "flatten_jobs", "select_shards", "shards_main"]

if __name__ == "__main__":
    sys.exit(shards_main())
