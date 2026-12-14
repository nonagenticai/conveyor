"""`python3 -m conveyor_ci` — see `conveyor_ci.cli`."""

from __future__ import annotations

import sys

from .cli import main

if __name__ == "__main__":
    sys.exit(main())
