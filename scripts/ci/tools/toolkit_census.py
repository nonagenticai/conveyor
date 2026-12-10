#!/usr/bin/env python3
"""TOOL.20 — the 2026-11-26 six-toolkit catalogue diverges from the live four-toolkit re-measure.

@verify=TOOL.20

The executed 2026-11-26 T14 wave published six toolkits (coding, speech, transcription,
image_gen, retrieval, scientific). The live 2026-11-27 re-measure the T14 closure records carries
four published (image_gen, transcription, speech, coding), four draft (worker_management,
billing, artifacts, retrieval) and no scientific_processor row. This census makes that divergence
a checked record rather than prose:

* the recorded catalogue is cross-checked against the machine-readable receipt
  `docs/evidence/t14/live/2026-11-26/00-publish.json`, so a hand-edited snapshot cannot pass;
* every toolkit present on 2026-11-26 and absent from the live published set must carry a
  disposition with a reason and a reference, and must appear as draft or absent in the live
  record — nothing may sit unclassified.

Data: `docs/evidence/t13/toolkit-census.json` (schema `conveyor-toolkit-census/v1`).

Usage:
    python3 -I scripts/ci/tools/toolkit_census.py --compare 2026-11-26

Exit 0 when the six-vs-four divergence is recorded and every missing toolkit is classified; exit
1 on an unknown date, snapshot/receipt drift, or an unclassified toolkit.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

SNAPSHOT = Path("docs/evidence/t13/toolkit-census.json")
RECEIPTS = {
    "2026-11-26": Path("docs/evidence/t14/live/2026-11-26/00-publish.json"),
}
SCHEMA = "conveyor-toolkit-census/v1"


def repo_root() -> Path:
    """The repository root, from this file's location (`scripts/ci/tools/`)."""
    return Path(__file__).resolve().parents[3]


def fail(message: str) -> int:
    print(f"TOOL.20 census: {message}", file=sys.stderr)
    return 1


def load_json(path: Path) -> object:
    return json.loads(path.read_text(encoding="utf-8"))


def check(root: Path, compare: str) -> int:
    snapshot_path = root / SNAPSHOT
    try:
        snapshot = load_json(snapshot_path)
    except FileNotFoundError:
        return fail(f"{SNAPSHOT} is missing")
    except json.JSONDecodeError as error:
        return fail(f"{SNAPSHOT} is not JSON: {error}")

    if snapshot.get("schema") != SCHEMA:
        return fail(
            f"{SNAPSHOT} schema is {snapshot.get('schema')!r}, expected {SCHEMA!r}"
        )

    catalogues = snapshot.get("catalogues") or {}
    if compare not in catalogues:
        known = ", ".join(sorted(catalogues)) or "none"
        return fail(f"no recorded catalogue for {compare!r}; known: {known}")

    recorded = catalogues[compare]
    live = snapshot.get("live") or {}
    dispositions = snapshot.get("dispositions") or {}

    recorded_published = set(recorded.get("published") or [])
    live_published = set(live.get("published") or [])
    live_draft = set(live.get("draft") or [])
    live_absent = set(live.get("absent") or [])

    receipt_path = RECEIPTS.get(compare)
    if receipt_path is None:
        return fail(f"no machine-readable receipt is pinned for {compare!r}")
    try:
        receipt = load_json(root / receipt_path)
    except FileNotFoundError:
        return fail(f"the receipt {receipt_path} is missing")
    except json.JSONDecodeError as error:
        return fail(f"the receipt {receipt_path} is not JSON: {error}")

    receipt_published = {
        entry.get("key")
        for entry in receipt.get("toolkits", [])
        if entry.get("status") == "published"
    }
    if receipt_published != recorded_published:
        return fail(
            "snapshot drifts from the receipt: recorded "
            f"{sorted(recorded_published)} vs receipt {sorted(receipt_published)}"
        )

    missing = sorted(recorded_published - live_published)
    added = sorted(live_published - recorded_published)

    failures: list[str] = []
    if len(recorded_published) != 6:
        failures.append(
            f"the {compare} catalogue is not six published toolkits "
            f"({len(recorded_published)})"
        )
    if len(live_published) != 4:
        failures.append(
            f"the live re-measure is not four published toolkits ({len(live_published)})"
        )

    print(
        f"TOOL.20 toolkit census — recorded {compare} ({recorded.get('state', '?')}, "
        f"{len(recorded_published)} published) vs live {live.get('measured_at', '?')} "
        f"({live.get('state', '?')}, {len(live_published)} published)"
    )
    print(f"  recorded: {', '.join(sorted(recorded_published)) or '—'}")
    print(f"  live:     {', '.join(sorted(live_published)) or '—'}")
    if added:
        print(f"  published only in the live re-measure (recorded, not missing): {', '.join(added)}")

    print(f"  missing from the live published set: {len(missing)}")
    for key in missing:
        state = "draft" if key in live_draft else "absent" if key in live_absent else ""
        disposition = dispositions.get(key)
        if not state:
            failures.append(f"{key} is neither draft nor absent in the live record")
            print(f"    {key:<12} UNCLASSIFIED  no live state")
            continue
        if not isinstance(disposition, dict):
            failures.append(f"{key} has no disposition")
            print(f"    {key:<12} {state:<6}      UNCLASSIFIED  no disposition")
            continue
        kind = disposition.get("kind")
        reason = disposition.get("reason")
        reference = disposition.get("reference")
        if not (
            isinstance(kind, str)
            and kind.strip()
            and isinstance(reason, str)
            and reason.strip()
            and isinstance(reference, str)
            and reference.strip()
        ):
            failures.append(f"{key} disposition lacks kind, reason or reference")
            print(f"    {key:<12} {state:<6}      UNCLASSIFIED  incomplete disposition")
            continue
        print(f"    {key:<12} {state:<6}      {kind}: {reason.strip()}")
        print(f"    {'':<12} {'':<6}      ref: {reference.strip()}")

    if dispositions.keys() - set(missing):
        stale = sorted(dispositions.keys() - set(missing))
        failures.append(f"dispositions name toolkits that are not missing: {', '.join(stale)}")

    if failures:
        for failure in failures:
            print(f"TOOL.20 census: {failure}", file=sys.stderr)
        return 1

    print(
        f"\nsix-vs-four divergence recorded: {len(recorded_published)} recorded vs "
        f"{len(live_published)} live; every missing toolkit carries a disposition"
    )
    return 0


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--compare",
        required=True,
        metavar="YYYY-MM-DD",
        help="the recorded catalogue date to compare against the live re-measure",
    )
    args = parser.parse_args(argv)
    return check(repo_root(), args.compare)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
