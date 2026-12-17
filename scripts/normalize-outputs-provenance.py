#!/usr/bin/env python3
"""Record the snapshot commit on output pages whose provenance predates the write path.

The snapshot renders each published output with `provenance.commit` from the commit the record is
published from (`docs/design/data/manifest.json`'s `git_sha`). Rows rendered before the output
write path carried provenance have `commit: null` in `docs/design/docs/outputs.js` and
`data-provenance-commit="unrecorded"` on their page. This script fills that one field from the
snapshot manifest that produced the pack — the same value a fresh snapshot now writes — and
rewrites the matching page attribute. It never invents a gate, a hash, an owner or a commit that
the manifest does not name; an entry that already carries a commit is left untouched.

It is a build-pack step (`scripts/ci/build-design-pack.sh`), run after `build-docs.py` and before
`publish-standards.sh` re-pins the manifest. Idempotent: a second run writes nothing.

Usage:
    python3 -I scripts/normalize-outputs-provenance.py [--pack docs/design] [--check]
    python3 -I scripts/normalize-outputs-provenance.py --self-test
"""

from __future__ import annotations

import argparse
import json
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_PACK = ROOT / "docs" / "design"


def parse_index(text: str) -> dict:
    """Parse the published index (`window.CONVEYOR_OUTPUTS = {…};`)."""
    start = text.rfind("window.CONVEYOR_OUTPUTS")
    if start < 0:
        raise ValueError("outputs.js carries no CONVEYOR_OUTPUTS assignment")
    body = text[text.index("=", start) + 1 :]
    end = body.rfind(";")
    if end >= 0:
        body = body[:end]
    value = json.loads(body.strip())
    if value is None:
        return {"outputs": []}
    if not isinstance(value, dict) or not isinstance(value.get("outputs"), list):
        raise ValueError("outputs.js does not carry an outputs array")
    return value


def serialise_index(value: dict) -> str:
    """Byte-compatible with the Rust writer: compact `serde_json::to_string`, trailing newline."""
    return "window.CONVEYOR_OUTPUTS = " + json.dumps(
        value, separators=(",", ":"), ensure_ascii=False
    ) + ";\n"


def normalize(pack: Path, check: bool = False) -> tuple[int, int, list[str]]:
    """Fill missing commits; return (entries filled, pages filled, missing pages)."""
    manifest = json.loads((pack / "data" / "manifest.json").read_text(encoding="utf-8"))
    commit = str(manifest.get("git_sha") or "").strip()
    if not commit:
        raise ValueError("manifest.json names no git_sha")
    index_path = pack / "docs" / "outputs.js"
    value = parse_index(index_path.read_text(encoding="utf-8"))
    entries = value.get("outputs", [])
    pending: list[dict] = []
    for entry in entries:
        provenance = entry.get("provenance")
        if not isinstance(provenance, dict):
            provenance = {}
            entry["provenance"] = provenance
        if not provenance.get("commit"):
            pending.append(entry)
    old_attr = 'data-provenance-commit="unrecorded"'
    new_attr = f'data-provenance-commit="{commit}"'
    old_text = "<div><dt>Rendered from</dt><dd>unrecorded</dd></div>"
    new_text = f"<div><dt>Rendered from</dt><dd>{commit}</dd></div>"
    pages = 0
    missing: list[str] = []
    for entry in pending:
        rel = entry.get("path")
        if not isinstance(rel, str) or not rel:
            continue
        page = (pack / rel).resolve()
        try:
            page.relative_to(pack.resolve())
        except ValueError:
            missing.append(rel)
            continue
        if not page.is_file():
            missing.append(rel)
            continue
        html = page.read_text(encoding="utf-8")
        if old_unrecorded(html):
            pages += 1
            if not check:
                page.write_text(
                    html.replace(old_attr, new_attr).replace(old_text, new_text), encoding="utf-8"
                )
    filled = len(pending)
    if not check and filled:
        for entry in pending:
            entry["provenance"]["commit"] = commit
        index_path.write_text(serialise_index(value), encoding="utf-8")
    return filled, pages, missing


def old_unrecorded(html: str) -> bool:
    return 'data-provenance-commit="unrecorded"' in html


def self_test() -> int:
    failures: list[str] = []
    with tempfile.TemporaryDirectory() as tmp:
        pack = Path(tmp) / "pack"
        (pack / "data").mkdir(parents=True)
        (pack / "docs").mkdir(parents=True)
        (pack / "data" / "manifest.json").write_text(
            json.dumps({"git_sha": "abc123"}), encoding="utf-8"
        )
        index = {
            "schema": "design-outputs/v1",
            "generated_at": "2026-12-15T00:00:00+00:00",
            "outputs": [
                {
                    "id": "o1",
                    "path": "docs/output-o1.html",
                    "provenance": {"gate": "g-1", "commit": None, "status": "active"},
                },
                {
                    "id": "o2",
                    "path": "docs/output-o2.html",
                    "provenance": {"gate": "g-2", "commit": "already", "status": "active"},
                },
            ],
        }
        (pack / "docs" / "outputs.js").write_text(serialise_index(index), encoding="utf-8")
        for name, commit in (("o1", "unrecorded"), ("o2", "already")):
            (pack / "docs" / f"output-{name}.html").write_text(
                f'<dl data-provenance-commit="{commit}">'
                f"<div><dt>Rendered from</dt><dd>{commit}</dd></div></dl>",
                encoding="utf-8",
            )
        filled, pages, missing = normalize(pack)
        if (filled, pages, missing) != (1, 1, []):
            failures.append(f"first pass filled {filled} entries, {pages} pages, missing {missing}")
        value = parse_index((pack / "docs" / "outputs.js").read_text(encoding="utf-8"))
        commits = [entry["provenance"]["commit"] for entry in value["outputs"]]
        if commits != ["abc123", "already"]:
            failures.append(f"commits not filled as expected: {commits}")
        gate = value["outputs"][0]["provenance"]["gate"]
        if gate != "g-1":
            failures.append(f"gate was changed: {gate}")
        o1 = (pack / "docs" / "output-o1.html").read_text(encoding="utf-8")
        if 'data-provenance-commit="abc123"' not in o1 or "<dd>abc123</dd>" not in o1:
            failures.append(f"page o1 not stamped: {o1}")
        again = normalize(pack)
        if again != (0, 0, []):
            failures.append(f"second pass was not idempotent: {again}")
        # No git_sha in the manifest: refuse rather than invent a commit.
        (pack / "data" / "manifest.json").write_text(json.dumps({"git_sha": ""}), encoding="utf-8")
        try:
            normalize(pack)
            failures.append("a manifest without git_sha was not refused")
        except ValueError:
            pass
    for failure in failures:
        print(f"FAIL {failure}")
    print(f"normalize-outputs-provenance: self-test {6 - len(failures)}/6 passed")
    return 1 if failures else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--pack", type=Path, default=DEFAULT_PACK)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    try:
        filled, pages, missing = normalize(args.pack, check=args.check)
    except (OSError, ValueError, json.JSONDecodeError) as error:
        print(f"normalize-outputs-provenance: {error}", file=sys.stderr)
        return 2
    if missing:
        print(
            "normalize-outputs-provenance: missing output pages: " + ", ".join(missing[:6]),
            file=sys.stderr,
        )
        return 2
    if args.check:
        print(
            f"normalize-outputs-provenance: {filled} entry commit(s) and {pages} page(s) unrecorded"
        )
        return 1 if filled or pages else 0
    print(
        f"normalize-outputs-provenance: filled {filled} entry commit(s) and {pages} page(s)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
