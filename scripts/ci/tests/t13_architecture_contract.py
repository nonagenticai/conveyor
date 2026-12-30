#!/usr/bin/env python3
"""T13 WP0 (conveyor#4073, wp:f3bca681) — does the live record hold an approved T13 baseline?

@verify=T13.WP0.2 — an approved contract names T13's requirements, and the approved scope
baseline holds every T13 work package

It judges the live record, so no CI job runs it. Save three reads with the operator CLI
(input {"project_id": "<T13>"}) and pass them in this order:

    t13_architecture_contract.py <baselines.list> <architecture.contracts_list> <wbs.list>
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

REQUIREMENTS = ("CON-07", "CON-08", "RQ-07")


def live(paths: list[str]) -> list[str]:
    baselines, contracts, wbs = (json.loads(Path(p).read_text(encoding="utf-8"))["items"] for p in paths)
    errors = []
    packages = {row["id"]: row["title"] for row in wbs if row["kind"] == "work_package"}
    if not packages:
        errors.append("the WBS carries no work package")
    scope = [b for b in baselines if b["kind"] == "scope" and b.get("approved_by")]
    if scope:
        latest = max(scope, key=lambda row: row["taken_at"])
        frozen = json.dumps(latest["snapshot"])
        errors += [
            f"scope baseline {latest['id']} of {latest['taken_at'][:10]} lacks {title}"
            for key, title in sorted(packages.items())
            if key not in frozen
        ]
    else:
        errors.append("no approved scope baseline")
    approved = [c for c in contracts if c["status"] == "live" and c.get("approved_at")]
    # An older contract's body is prose and a newer one's an object, so both are read as text.
    if not any(all(name in json.dumps(c.get("body")) for name in REQUIREMENTS) for c in approved):
        errors.append(f"no approved contract names {', '.join(REQUIREMENTS)}")
    return errors


def main(argv: list[str]) -> int:
    if len(argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    errors = live(argv)
    for error in errors:
        print(f"FAIL: T13.WP0.2 {error}")
    if not errors:
        print("ok: T13.WP0.2")
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
