#!/usr/bin/env python3
"""The published timing entrypoint; the implementation is `conveyor_ci.timing`.

The shim exists so the workflow and the recorded fixtures keep their path. The package itself
carries no `sys.path` statement; this file adds its own directory only so a `-I` invocation (the
harness runs one) can import the package.
"""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from conveyor_ci import timing

if __name__ == "__main__":
    sys.exit(timing.main())
