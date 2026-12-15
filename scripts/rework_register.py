#!/usr/bin/env python3
"""Build the one rework register from a snapshot, for every reader that needs it.

The register is derived, never stored: the conformance audit, the fresh standards findings
and the checked-in finding ledgers are merged by `audit-programme-conformance.py
--rework-out`. `verify-project.py` already built it per receipt; the rework factory needs
the same document, against its own post-write snapshot, to know which of a project's rework
cards the audit now reports as cleared. One implementation, so the receipt and the card
discharge can never disagree about what is open.

Usage:
    python3 scripts/rework_register.py --snapshot /tmp/snap/data --out /tmp/rework.json
"""

from __future__ import annotations

import argparse
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
AUDIT = ROOT / "scripts" / "audit-programme-conformance.py"
GENERATOR = ROOT / "scripts" / "generate-standards.py"
V1_LEDGER = ROOT / "docs" / "evidence" / "v1-conformance-findings.json"
DEEP_REVIEWS = (
    ROOT / "docs" / "evidence" / "record-w3" / "deep-review-findings.json",
    ROOT / "docs" / "evidence" / "record-w4" / "deep-review-findings.json",
)
# `actions.json` (the served action registry) and `issues.json` (the issue register) are the
# branch's tracked record inputs, not database projections: the design pack carries them beside
# the projection, and the standards' computed `action_registry` source and the audit's issue
# coverage read them. A live snapshot has neither, so a live measurement could never evidence the
# MSP blueprint's mandatory `Action registry and data model` section (issue #2411).
TRACKED_INPUTS = ("actions.json", "issues.json")
TRACKED_INPUT_DIR = ROOT / "docs" / "design" / "data"


class RegisterError(RuntimeError):
    """The register could not be derived from the snapshot."""


def _run(command: list[str], label: str) -> None:
    completed = subprocess.run(command, capture_output=True, text=True, check=False)
    if completed.returncode != 0:
        detail = completed.stderr.strip() or completed.stdout.strip()
        raise RegisterError(f"{label}: {detail[:300]}")


def tracked_input_view(
    snapshot: Path, work: Path, tracked_dir: Path = TRACKED_INPUT_DIR
) -> Path:
    """A snapshot view that also carries the tracked record inputs it is missing.

    `actions.json` and `issues.json` are the branch's tracked inputs (see `fetch-design-pack.sh`):
    the design pack carries them, so the pack-derived register evidences the MSP blueprint's
    `Action registry and data model` section while a live-derived register cannot. Measured
    2026-12-12: the same snapshot derives 40 packages without the registry and 39 with it, the
    only difference being `std-msp-blueprint-*:PLATFORM`.

    A file the snapshot already carries always wins: the recorded input is never overridden. When
    nothing is missing, the snapshot directory itself is returned, so a pack build is unchanged.
    """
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
    """The rework register for one snapshot.

    `outputs_dir` is the rendered page directory beside the snapshot (`<root>/docs`); the
    standards generator reads it to tell a published document from one with no page.
    """
    snapshot = Path(snapshot_dir).resolve()
    if not (snapshot / "programme.json").is_file():
        raise RegisterError(f"{snapshot} is not a snapshot directory")
    outputs = Path(outputs_dir).resolve() if outputs_dir else snapshot.parent / "docs"
    work = Path(tempfile.mkdtemp(prefix="rework-register-"))
    try:
        # The view is not the snapshot's sibling, so the rendered index is named explicitly
        # rather than left to the audit's `snapshot.parent/docs` default.
        snapshot = tracked_input_view(snapshot, work)
        outputs_js = outputs / "outputs.js"
        conformance = work / "conformance"
        conformance.mkdir()
        _run(
            [
                sys.executable,
                str(AUDIT),
                "--snapshot",
                str(snapshot),
                "--out",
                str(conformance),
                "--snapshot-label",
                "docs/design/data",
                "--outputs",
                str(outputs_js),
                "--report",
            ],
            "the conformance audit failed",
        )
        standards = work / "standards-findings.json"
        _run(
            [
                sys.executable,
                str(GENERATOR),
                "--snapshot",
                str(snapshot),
                "--outputs-dir",
                str(outputs),
                "--gaps",
                str(conformance / "conformance-gap-register.json"),
                "--findings-out",
                str(standards),
            ],
            "the standards generator failed",
        )
        register_path = work / "rework.json"
        register_out = work / "register-conformance"
        register_out.mkdir()
        command = [
            sys.executable,
            str(AUDIT),
            "--snapshot",
            str(snapshot),
            "--out",
            str(register_out),
            "--snapshot-label",
            "docs/design/data",
            "--outputs",
            str(outputs_js),
            "--path-label",
            f"{standards}=docs/evidence/standards-findings.json",
            "--report",
            "--rework-out",
            str(register_path),
            "--findings",
            str(V1_LEDGER),
            "--findings",
            str(standards),
        ]
        for ledger in DEEP_REVIEWS:
            command += ["--deep-review", str(ledger)]
        _run(command, "the rework register failed")
        return json.loads(register_path.read_text(encoding="utf-8"))
    finally:
        shutil.rmtree(work, ignore_errors=True)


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
