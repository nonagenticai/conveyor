#!/usr/bin/env python3
"""Load the declared extraction links under `proof/links/*.toml`.

A link descriptor records what a proof needs from the shipped crate: the scenario's `@verify`
id, theorem, theory module, source file, and the Charon `--start-from` items. Extraction is
driven by the descriptors rather than by a hand-edited list in `proof/scripts/extract.sh`.

Schema `conveyor-extraction-link/v1`:

    schema = "conveyor-extraction-link/v1"
    kind = "legacy" | "rust-aeneas" | "generated-rules" | "trace-observer"
    verify = "svc-10.2"            # required unless kind = "legacy"
    theorem = "svc_10_2_holds"    # required unless kind = "legacy"
    theory = "Conveyor.Domain.Board"  # required unless kind = "legacy"
    source = "crates/proof-core/src/board.rs"
    items = ["conveyor_proof_core::board::decide_move"]

Every item is `module::path::name`; the last `::` segment must be declared as a
`pub fn`, `pub const`, `pub enum` or `pub struct` in its descriptor's `source` file. The
declaration may sit inside an `impl` block (`pub const ALL`), so the match is anywhere in the
file, not only at module level.

Commands:
  python3 scripts/proof/links.py --check
      Validate every descriptor (schema, unique verify ids, declared items) and exit 1 naming
      `<descriptor>: item <item> is absent from <source>` for the first missing declaration.
  python3 scripts/proof/links.py --start-from
      Validate, then print the ordered `--start-from` items to stdout, one per line:
      descriptors in filename order, items in declared order.

The default root is the repository root resolved from this file's location (never the current
directory); pass `--root <dir>` to validate another tree. Stdlib only, deterministic.
"""

from __future__ import annotations

import argparse
import re
import sys
import tomllib
from pathlib import Path

SCHEMA = "conveyor-extraction-link/v1"
KINDS = ("legacy", "rust-aeneas", "generated-rules", "trace-observer")
LINKS_DIR = Path("proof") / "links"

# Fields carried into the extraction index, when the descriptor declares them.
ROW_FIELDS = ("kind", "verify", "theorem", "items", "source", "theory")


class LinkError(Exception):
    """A descriptor is malformed or names something the source does not declare."""


def repo_root() -> Path:
    """The checkout root, from this file's location (`scripts/proof/links.py`)."""
    return Path(__file__).resolve().parents[2]


def descriptor_paths(root: Path) -> list[Path]:
    """Every `proof/links/*.toml`, sorted by path so the order never depends on the filesystem."""
    base = root / LINKS_DIR
    if not base.is_dir():
        return []
    return sorted(base.glob("*.toml"), key=lambda path: path.as_posix())


def _relative(root: Path, path: Path) -> str:
    try:
        return path.relative_to(root).as_posix()
    except ValueError:
        return path.as_posix()


def _require_string(descriptor: str, document: dict, key: str) -> str:
    value = document.get(key)
    if not isinstance(value, str) or not value.strip():
        raise LinkError(f"{descriptor}: missing or empty `{key}`")
    return value


def _parse_descriptor(root: Path, path: Path) -> dict:
    descriptor = _relative(root, path)
    try:
        with path.open("rb") as handle:
            document = tomllib.load(handle)
    except (OSError, tomllib.TOMLDecodeError) as error:
        raise LinkError(f"{descriptor}: cannot read TOML: {error}") from error

    schema = document.get("schema")
    if schema != SCHEMA:
        raise LinkError(f"{descriptor}: schema is {schema!r}, expected {SCHEMA!r}")

    kind = _require_string(descriptor, document, "kind")
    if kind not in KINDS:
        raise LinkError(f"{descriptor}: unknown kind {kind!r} (expected one of {', '.join(KINDS)})")

    source = _require_string(descriptor, document, "source")
    if Path(source).is_absolute() or ".." in Path(source).parts:
        raise LinkError(f"{descriptor}: source {source!r} must be a repository-relative path")

    items = document.get("items")
    if not isinstance(items, list) or not items:
        raise LinkError(f"{descriptor}: `items` must be a non-empty list")
    for item in items:
        if not isinstance(item, str) or not item.strip():
            raise LinkError(f"{descriptor}: every item must be a non-empty string")
        if "::" not in item or not item.rsplit("::", 1)[1]:
            raise LinkError(f"{descriptor}: item {item!r} is not a module::path::name item")
    if len(set(items)) != len(items):
        raise LinkError(f"{descriptor}: duplicate item in `items`")

    required = ("verify", "theorem", "theory") if kind != "legacy" else ()
    row: dict = {"descriptor": descriptor, "kind": kind}
    for key in required:
        row[key] = _require_string(descriptor, document, key)
    for key in ("verify", "theorem", "theory"):
        if key not in row and key in document:
            row[key] = _require_string(descriptor, document, key)
    row["items"] = list(items)
    row["source"] = source
    return row


def load_descriptors(root: Path) -> list[dict]:
    """Parse and structurally validate every descriptor, sorted by descriptor path.

    This does not read the source files (so the extraction index can record a descriptor whose
    kernel is still being built); `validate_sources` performs the declaration check.
    """
    descriptors: list[dict] = []
    seen_verify: dict[str, str] = {}
    for path in descriptor_paths(root):
        row = _parse_descriptor(root, path)
        verify = row.get("verify")
        if verify is not None:
            if verify in seen_verify:
                raise LinkError(
                    f"{row['descriptor']}: duplicate verify {verify!r} "
                    f"(also declared by {seen_verify[verify]})"
                )
            seen_verify[verify] = row["descriptor"]
        descriptors.append(row)
    return descriptors


def _declares(text: str, name: str) -> bool:
    """Whether `text` declares a `pub fn|const|enum|struct <name>` anywhere (impls included)."""
    pattern = rf"\bpub\s+(?:fn|const|enum|struct)\s+{re.escape(name)}\b"
    return re.search(pattern, text) is not None


def validate_sources(root: Path, descriptors: list[dict] | None = None) -> list[dict]:
    """Check every descriptor's items are declared in its source; return the descriptors."""
    if descriptors is None:
        descriptors = load_descriptors(root)
    cache: dict[str, str] = {}
    for row in descriptors:
        source = row["source"]
        if source not in cache:
            path = root / source
            try:
                cache[source] = path.read_text(encoding="utf-8")
            except OSError:
                cache[source] = ""
        text = cache[source]
        for item in row["items"]:
            name = item.rsplit("::", 1)[1]
            if not _declares(text, name):
                raise LinkError(
                    f"{row['descriptor']}: item {item} is absent from {source}"
                )
    return descriptors


def load(root: Path | None = None) -> list[dict]:
    """Load, structurally validate and source-check every descriptor."""
    root = root if root is not None else repo_root()
    return validate_sources(root)


def start_from(root: Path | None = None) -> list[str]:
    """The ordered Charon `--start-from` items: descriptor filename order, declared order."""
    items: list[str] = []
    for row in load(root):
        items.extend(row["items"])
    return items


def index_rows(root: Path | None = None) -> list[dict]:
    """The deterministic `links` rows for the extraction index (no source-file check)."""
    root = root if root is not None else repo_root()
    rows: list[dict] = []
    for descriptor in load_descriptors(root):
        row = {"descriptor": descriptor["descriptor"]}
        for field in ROW_FIELDS:
            if field in descriptor:
                row[field] = descriptor[field]
        rows.append(row)
    rows.sort(key=lambda row: (str(row.get("verify") or ""), row["descriptor"]))
    return rows


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawTextHelpFormatter
    )
    parser.add_argument(
        "--root",
        default=None,
        help="repository root (default: resolved from this script's location)",
    )
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument(
        "--check",
        action="store_true",
        help="validate every descriptor and its item declarations (the default)",
    )
    mode.add_argument(
        "--start-from",
        action="store_true",
        help="print the ordered Charon --start-from items, one per line",
    )
    args = parser.parse_args(argv)

    root = Path(args.root).resolve() if args.root else repo_root()
    try:
        descriptors = validate_sources(root)
    except LinkError as error:
        print(str(error), file=sys.stderr)
        return 1

    if args.start_from:
        for row in descriptors:
            for item in row["items"]:
                print(item)
    return 0


if __name__ == "__main__":
    sys.exit(main())
