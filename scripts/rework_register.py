"""Read the one rework register for the verifier.

The conformance audit that derived the register was cut in conveyor#4369. The verifier reads
the published register (`rework.json` beside the snapshot, else docs/evidence/rework-register.json).
A missing register is an error: an empty list would say that no repair is open.

Usage:
    python3 scripts/rework_register.py --snapshot /tmp/snap/data --out /tmp/rework.json
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
# `actions.json` (the served action registry) is the branch's tracked record input, not a
# database projection: the design pack carries it beside the projection. A live snapshot has
# neither, so a live measurement could never evidence the MSP blueprint's mandatory `Action
# registry and data model` section (issue #2411). The committed issues.json was retired in
# conveyor#4369 and is kept in the tuple only so an old snapshot fixture still reads cleanly.
TRACKED_INPUTS = ("actions.json", "issues.json")
TRACKED_INPUT_DIR = ROOT / "docs" / "design" / "data"


class RegisterError(RuntimeError):
    """The register could not be derived from the snapshot."""


def tracked_input_view(
    snapshot: Path, work: Path, tracked_dir: Path = TRACKED_INPUT_DIR
) -> Path:
    """A snapshot view that also carries the tracked record inputs it is missing."""
    source = Path(tracked_dir)
    missing = [
        name
        for name in TRACKED_INPUTS
        if not (snapshot / name).is_file() and (source / name).is_file()
    ]
    if not missing:
        return snapshot
    view = work / "snapshot"
    view.mkdir()
    for entry in snapshot.iterdir():
        (view / entry.name).symlink_to(entry.resolve())
    for name in missing:
        (view / name).symlink_to((source / name).resolve())
    return view


def build(snapshot_dir: Path, outputs_dir: Path | None = None) -> dict[str, Any]:
    """The rework register for one snapshot, read from the published file when present."""
    snapshot = Path(snapshot_dir).resolve()
    if not (snapshot / "programme.json").is_file():
        raise RegisterError(f"{snapshot} is not a snapshot directory")
    for candidate in (
        snapshot / "rework.json",
        ROOT / "docs" / "evidence" / "rework-register.json",
    ):
        if candidate.is_file():
            try:
                document = json.loads(candidate.read_text(encoding="utf-8"))
            except (OSError, json.JSONDecodeError) as error:
                raise RegisterError(f"{candidate}: {error}") from error
            if isinstance(document, dict):
                return document
            raise RegisterError(f"{candidate}: the list of open repairs is not a JSON object")
    raise RegisterError(
        "the list of open repairs is missing: the record publishes no rework.json and "
        "docs/evidence/rework-register.json does not exist"
    )


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--snapshot", type=Path, required=True)
    parser.add_argument("--outputs-dir", type=Path, default=None)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    try:
        register = build(args.snapshot, args.outputs_dir)
    except RegisterError as error:
        print(f"rework_register: {error}", file=sys.stderr)
        return 1
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(
        json.dumps(register, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    summary = register.get("summary") or {}
    print(
        f"rework_register: {summary.get('packages', 0)} package(s), "
        f"{summary.get('open', 0)} open"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
