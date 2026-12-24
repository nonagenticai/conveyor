#!/usr/bin/env python3
"""Regenerate the derived files of the #3100 architecture document package.

Derived files: ALL-DOCUMENTS.md, MANIFEST.sha256, FILEPATHS.md and the generated
manifest block of INDEX.md.  Run from anywhere:

    python3 docs/conveyor-strategy-architecture-2026-12-19/build_package.py
"""
from __future__ import annotations

import hashlib
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent

TOP = [
    "ARCHITECTURE-VISION.md",
    "BUSINESS-ARCHITECTURE.md",
    "DECISION-REGISTER.md",
    "UNITS.md",
    "TRACEABILITY.md",
    "GLOSSARY.md",
    "CHANGELOG.md",
]
DIRS = ["00-decisions", "01-prior", "02-inputs", "03-sources", "05-model"]
DERIVED = {"INDEX.md", "ALL-DOCUMENTS.md", "FILEPATHS.md", "MANIFEST.sha256"}
SKIP_NAMES = {"check_package.py", "build_package.py"}


def _mds_in(directory: str) -> list[str]:
    d = ROOT / directory
    if not d.is_dir():
        return []
    return [f"{directory}/{p.name}" for p in sorted(d.glob("*.md"))]


def reading_order() -> list[str]:
    out = [p for p in TOP if (ROOT / p).is_file()]
    for d in DIRS:
        out.extend(_mds_in(d))
    return out


def manifest_files() -> list[str]:
    listed: set[str] = set()
    for d in DIRS:
        base = ROOT / d
        if not base.is_dir():
            continue
        for p in sorted(base.rglob("*")):
            if p.is_file() and p.suffix in {".md", ".json", ".pptx"}:
                listed.add(p.relative_to(ROOT).as_posix())
    for name in TOP:
        if (ROOT / name).is_file():
            listed.add(name)
    order = {p: i for i, p in enumerate(reading_order())}
    return sorted(listed, key=lambda p: (order.get(p, 10_000), p))


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def write_all_documents() -> None:
    parts = [
        "# ALL DOCUMENTS — conveyor strategy, motivation & business architecture review (2026-12-19)",
        "",
        "Concatenation in reading order of the markdown documents in this package. "
        "`INDEX.md` is the landing page and `MANIFEST.sha256` carries the hashes.",
        "",
    ]
    for rel in reading_order():
        parts += ["", "---", "", f"# ===== FILE: {rel} =====", "", (ROOT / rel).read_text().rstrip(), ""]
    (ROOT / "ALL-DOCUMENTS.md").write_text("\n".join(parts))


def manifest_lines() -> list[str]:
    return [f"{sha256(ROOT / rel)}  {rel}" for rel in manifest_files()]


def write_manifest() -> None:
    (ROOT / "MANIFEST.sha256").write_text("\n".join(manifest_lines()) + "\n")


def update_index() -> None:
    index = ROOT / "INDEX.md"
    if not index.is_file():
        return
    text = index.read_text()
    begin, end = "<!-- BEGIN GENERATED MANIFEST -->", "<!-- END GENERATED MANIFEST -->"
    if begin not in text or end not in text:
        print("INDEX.md has no generated-manifest markers; skipping", file=sys.stderr)
        return
    rows = ["| File | Bytes | SHA-256 (first 16) |", "|---|---:|---|"]
    for rel in manifest_files():
        p = ROOT / rel
        rows.append(f"| `{rel}` | {p.stat().st_size} | `{sha256(p)[:16]}…` |")
    block = begin + "\n" + "\n".join(rows) + "\n" + end
    head, rest = text.split(begin, 1)
    _, tail = rest.split(end, 1)
    index.write_text(head + block + tail)


def write_filepaths() -> None:
    rel = "docs/conveyor-strategy-architecture-2026-12-19/"
    lines = [
        "# FILEPATHS — package files in one place",
        "",
        "**GitHub rollup issue:** https://github.com/nonagenticai/conveyor/issues/3100 (#3100)",
        "",
        f"**Package root (repo-relative):** `{rel}`",
        "",
        "## Documents (reading order)",
        "",
    ]
    for p in reading_order():
        lines.append(f"- `{rel}{p}`")
    order = set(reading_order())
    all_files = sorted(
        p.relative_to(ROOT).as_posix()
        for p in ROOT.rglob("*")
        if p.is_file() and ".git" not in p.parts and "__pycache__" not in p.parts
    )
    model_files = [p for p in manifest_files() if p not in order]
    other = [p for p in all_files if p not in order and p not in model_files]
    lines += ["", "## Model and binary sources", ""]
    for p in model_files:
        lines.append(f"- `{rel}{p}`")
    lines += ["", "## Tooling, generated and index files", ""]
    for p in other:
        lines.append(f"- `{rel}{p}`")
    lines += [
        "",
        "## Outside the package",
        "",
        "- The current repository baseline is `origin/main`; verify a cited path with "
        "`git show origin/main:<path>` rather than a local checkout.",
        "- Repo paths named by the decisions are listed in `INDEX.md` and `03-sources/05-repo-evidence.md`.",
        "- Phase B business model source of record (conveyor-tool layout, offline draft): `docs/architecture/conveyor-strategy/` (`manifest.json`, `models/business_hld.archimate.json`, `artefacts/`).",
        "",
    ]
    (ROOT / "FILEPATHS.md").write_text("\n".join(lines))


def main() -> int:
    write_all_documents()
    write_manifest()
    update_index()
    write_filepaths()
    print(f"built {len(manifest_files())} manifest entries, {len(reading_order())} documents")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
