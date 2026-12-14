#!/usr/bin/env python3
"""The published merge-verdict entrypoint; the implementation is `conveyor_ci.verdict`.

Kept at this path for the workflow and `scripts/ci/tests/merge_verdict.sh`. The shim adds its own
directory so an isolated (`-I`) invocation can import the package.
"""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from conveyor_ci import verdict

if __name__ == "__main__":
    sys.exit(verdict.main())
