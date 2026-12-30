"""Read the one rework register for the verifier.

`scripts/derive_rework_register.py` produces the register; this module only reads it. The
register beside the snapshot (`rework.json`) is read first, else the installed pack's ledger
copy (docs/evidence/rework-register.json). A register that is missing, unreadable, empty,
changed after it was derived, another snapshot's or silent about the projects it covers raises
`RegisterError`: "no register" is never "no open package". A project without an open package
passes only because the register names it in `covers.projects`.

Usage:
    python3 scripts/rework_register.py --snapshot /tmp/snap/data --out /tmp/rework.json
"""

from __future__ import annotations

import argparse
import hashlib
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
SCHEMA = "conveyor-rework/v1"
LEDGER = ROOT / "docs" / "evidence" / "rework-register.json"
PRODUCER = "python3 scripts/derive_rework_register.py"


class RegisterError(RuntimeError):
    """The snapshot has no usable register."""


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


def load(path: Path) -> dict[str, Any]:
    """One JSON object, or an error that names the file."""
    try:
        text = path.read_text(encoding="utf-8")
        document = json.loads(text) if text.strip() else None
    except (OSError, ValueError) as error:
        raise RegisterError(f"{path} is unreadable: {error}") from error
    if document is None:
        raise RegisterError(f"{path} is empty")
    if not isinstance(document, dict):
        raise RegisterError(f"{path} is not a JSON object")
    return document


def snapshot_identity(snapshot: Path) -> dict[str, str]:
    """Which snapshot this is: the commit and the time its manifest records."""
    manifest = load(Path(snapshot) / "manifest.json")
    identity = {name: manifest.get(name) for name in ("git_sha", "generated_at")}
    if not all(isinstance(value, str) and value for value in identity.values()):
        raise RegisterError(f"{snapshot}/manifest.json names no git_sha and generated_at")
    return identity


def project_keys(snapshot: Path) -> set[str]:
    """Every project the snapshot carries, as its readers look them up."""
    rows = load(Path(snapshot) / "programme.json").get("projects")
    return {
        str(row["key"]) for row in (rows if isinstance(rows, list) else [])
        if isinstance(row, dict) and row.get("key")
    }


def content_digest(register: dict[str, Any]) -> str:
    """The digest of everything a register says, whatever its key order or spacing."""
    body = {name: value for name, value in register.items() if name != "derivation"}
    body["inputs"] = (register.get("derivation") or {}).get("inputs")
    text = json.dumps(body, sort_keys=True, ensure_ascii=False, separators=(",", ":"))
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def validate(register: dict[str, Any], identity: dict[str, str], name: object) -> None:
    """Refuse a register that cannot answer for this snapshot."""
    if register.get("schema") != SCHEMA:
        raise RegisterError(f"{name}: schema is {register.get('schema')!r}, expected {SCHEMA!r}")
    packages = register.get("packages")
    if not isinstance(packages, list):
        raise RegisterError(f"{name} has no package list")
    # Only the producer writes this marker, after the rules ran to their end. Without it an empty
    # list is a register that was never derived.
    audit = register.get("audit")
    if not isinstance(audit, dict) or audit.get("ran") is not True:
        if not packages:
            raise RegisterError(f"{name} is empty: it lists no package and no audit that ran")
        raise RegisterError(f"{name} does not say that the audit ran")
    if audit.get("found") != len(packages):
        raise RegisterError(
            f"{name}: the audit found {audit.get('found')}, the register lists {len(packages)}"
        )
    covers = register.get("covers")
    projects = covers.get("projects") if isinstance(covers, dict) else None
    if not isinstance(projects, list) or not projects:
        raise RegisterError(f"{name} does not say which projects it covers")
    keys = [package.get("key") if isinstance(package, dict) else None for package in packages]
    if not all(isinstance(key, str) and key for key in keys):
        raise RegisterError(f"{name} has a package without a key")
    if len(set(keys)) != len(keys):
        raise RegisterError(f"{name} repeats a package key")
    summary = register.get("summary")
    counted = summary.get("packages") if isinstance(summary, dict) else None
    if counted != len(packages):
        raise RegisterError(f"{name}: the summary counts {counted}, it lists {len(packages)}")
    for field, expected in identity.items():
        if register.get(field) != expected:
            raise RegisterError(
                f"{name} is for another snapshot: {field} is {register.get(field)!r}, "
                f"the snapshot's is {expected!r}"
            )


    derivation = register.get("derivation")
    if not isinstance(derivation, dict) or not derivation.get("content"):
        raise RegisterError(f"{name} has no content digest to prove it whole")
    if derivation["content"] != content_digest(register):
        raise RegisterError(f"{name} was changed after it was derived: its content digest differs")


def check_register(register: dict[str, Any], snapshot: Path, path: Path) -> None:
    """The register read from `path` is this snapshot's, whole, and covers its every project."""
    validate(register, snapshot_identity(snapshot), path)
    covers = register["covers"]
    named = {str(key) for key in (*covers["projects"], *(covers.get("excluded") or []))}
    missing = sorted(project_keys(snapshot) - named)
    if missing:
        raise RegisterError(
            f"{path} does not cover {len(missing)} project(s) of the snapshot: "
            + ", ".join(missing[:5])
        )
    if path.resolve().parent == Path(snapshot).resolve():
        files = load(Path(snapshot) / "manifest.json").get("files") or []
        listed = next((entry for entry in files if entry.get("path") == path.name), None)
        if listed and listed.get("sha256") != hashlib.sha256(path.read_bytes()).hexdigest():
            raise RegisterError(f"{path} is not the file its manifest names: its sha256 differs")


def read_register(snapshot: Path) -> dict[str, Any]:
    """The register of exactly this snapshot. A broken one is never replaced by the ledger."""
    path = snapshot / "rework.json"
    if not path.is_file():
        path = LEDGER
    if not path.is_file():
        raise RegisterError(f"no register at {snapshot / 'rework.json'} or {LEDGER}")
    register = load(path)
    check_register(register, snapshot, path)
    return register


def build(snapshot_dir: Path, outputs_dir: Path | None = None) -> dict[str, Any]:
    """The register for one snapshot, or an error that says how to produce it."""
    snapshot = Path(snapshot_dir).resolve()
    if not (snapshot / "programme.json").is_file():
        raise RegisterError(f"{snapshot} is not a snapshot directory")
    try:
        return read_register(snapshot)
    except RegisterError as error:
        raise RegisterError(
            f"{error}; produce it with `{PRODUCER} --snapshot {snapshot} "
            f"--out {snapshot / 'rework.json'}`"
        ) from error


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
