#!/usr/bin/env python3
"""Refuse a walk coverage record that does not prove every registered route.

`summary.routes_registered` counts routes whose spec did NOT pass (status `registered`), not
the routes registered in the router; the registered denominator is `routes_total -
routes_absent`. The P6-green record must verify all of them.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path


def main(argv: list[str]) -> int:
    record = Path(argv[1] if len(argv) > 1 else "docs/evidence/walk-coverage.json")
    summary = json.loads(record.read_text(encoding="utf-8"))["summary"]
    registered = summary["routes_total"] - summary["routes_absent"]
    verified = summary["routes_verified"]
    if verified <= 0 or verified != registered:
        print(
            f"walk coverage: {verified} verified of {registered} registered routes; "
            "refusing to publish",
            file=sys.stderr,
        )
        return 1
    print(f"walk coverage: {verified}/{registered} routes verified")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
