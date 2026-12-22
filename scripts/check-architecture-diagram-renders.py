#!/usr/bin/env python3
"""STUD.3 (conveyor#3344): fail when a pre-rendered architecture diagram SVG is stale against
its `.mmd` source.

The renderer (`docs/design/scripts/build-architecture-diagrams.sh`) stamps every rendered SVG
with the source digest (`<!-- conveyor-architecture-diagram source-sha256=<hex> -->`) and
records the source and both theme renders in `<key>.source.sha256`. This check walks every
`.mmd` under `docs/design/architecture/diagrams/` and fails naming the diagram key when:

* the `.mmd` source digest differs from the sidecar's recorded source digest;
* either theme SVG is missing/empty, carries a different source digest, or its bytes differ
  from the recorded render digest.

Editing a `.mmd` and its `.source.sha256` sidecar without re-rendering therefore still fails:
the stale SVG carries the old source digest and render digest.

    python3 -I scripts/check-architecture-diagram-renders.py [--root PATH]
    python3 -I scripts/check-architecture-diagram-renders.py --self-test

Exit 0: every checked diagram has matching source/render digests and both theme renders exist.
Exit 1: a named stale/missing render. Exit 2: usage.
"""
from __future__ import annotations

import argparse
import hashlib
import re
import sys
import tempfile
from pathlib import Path

DIAGRAMS = Path("docs/design/architecture/diagrams")
THEMES = ("light", "dark")
RERENDER = "docs/design/scripts/build-architecture-diagrams.sh"
MARKER_PREFIX = "<!-- conveyor-architecture-diagram source-sha256="
MARKER_SUFFIX = " -->"
SVG_OPEN = re.compile(r'<svg\b(?:[^>"\']|"[^"]*"|\'[^\']*\')*>')


def sha256_file(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def parse_sidecar(path: Path) -> dict[str, str]:
    values: dict[str, str] = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        parts = line.strip().split()
        if len(parts) == 1:
            # Legacy STUD.3 format: a bare source digest with no render digests.
            values.setdefault("source_sha256", parts[0])
        elif len(parts) == 2:
            values[parts[0]] = parts[1]
    return values


def check_root(root: Path, keys: list[str] | None = None) -> tuple[list[str], int]:
    diagrams = root / DIAGRAMS
    failures: list[str] = []
    if keys is None:
        if not diagrams.is_dir():
            return [f"missing diagram directory {DIAGRAMS}"], 0
        keys = sorted(path.stem for path in diagrams.glob("*.mmd"))
        if not keys:
            return [f"no .mmd diagram sources found under {DIAGRAMS}"], 0
    for key in keys:
        mmd = diagrams / f"{key}.mmd"
        sidecar = diagrams / f"{key}.source.sha256"
        if not mmd.is_file():
            failures.append(f"{key}: missing source {mmd.relative_to(root)}")
            continue
        actual_source = sha256_file(mmd)
        recorded: dict[str, str] = {}
        if not sidecar.is_file():
            failures.append(
                f"{key}: stale render: {sidecar.relative_to(root)} is missing; re-run {RERENDER}"
            )
        else:
            recorded = parse_sidecar(sidecar)
            recorded_source = recorded.get("source_sha256")
            if recorded_source != actual_source:
                failures.append(
                    f"{key}: stale render: .mmd sha256 {actual_source} != recorded "
                    f"{recorded_source}; re-run {RERENDER}"
                )
        marker = f"{MARKER_PREFIX}{actual_source}{MARKER_SUFFIX}"
        for theme in THEMES:
            svg = diagrams / f"{key}.{theme}.svg"
            if not svg.is_file() or svg.stat().st_size < 1000:
                failures.append(
                    f"{key}: stale render: missing or empty {svg.relative_to(root)}"
                )
                continue
            actual_render = sha256_file(svg)
            recorded_render = recorded.get(f"{theme}_sha256")
            if recorded_render != actual_render:
                failures.append(
                    f"{key}: stale render: {svg.name} sha256 {actual_render} != recorded "
                    f"{recorded_render}; re-run {RERENDER}"
                )
            text = svg.read_text(encoding="utf-8", errors="replace")
            if marker not in text:
                failures.append(
                    f"{key}: stale render: {svg.name} does not carry the current source digest "
                    f"{actual_source}; re-run {RERENDER}"
                )
    return failures, len(keys)


def write_fixture(diagrams: Path, key: str, source: str) -> None:
    mmd = diagrams / f"{key}.mmd"
    mmd.write_text(source, encoding="utf-8")
    source_sha = sha256_file(mmd)
    marker = f"{MARKER_PREFIX}{source_sha}{MARKER_SUFFIX}"
    padding = "<!-- padding -->\n" * 100
    for theme in THEMES:
        svg = diagrams / f"{key}.{theme}.svg"
        svg.write_text(
            f'<svg xmlns="http://www.w3.org/2000/svg" role="img">{marker}\n{padding}</svg>\n',
            encoding="utf-8",
        )
    lines = [f"source_sha256 {source_sha}"]
    for theme in THEMES:
        lines.append(f"{theme}_sha256 {sha256_file(diagrams / f'{key}.{theme}.svg')}")
    (diagrams / f"{key}.source.sha256").write_text("\n".join(lines) + "\n", encoding="utf-8")


def self_test() -> int:
    with tempfile.TemporaryDirectory(prefix="arch-diagram-renders-") as raw:
        root = Path(raw)
        diagrams = root / DIAGRAMS
        diagrams.mkdir(parents=True)
        key = "fixture"
        write_fixture(diagrams, key, "flowchart LR\n  A --> B\n")
        failures, count = check_root(root)
        if failures or count != 1:
            print(f"self-test: positive fixture failed: {failures}", file=sys.stderr)
            return 1

        # The confirmed defect: edit the source and update its sidecar digest, but do not
        # re-render the SVGs. The stale SVGs still carry the old source digest.
        mmd = diagrams / f"{key}.mmd"
        mmd.write_text("flowchart LR\n  A --> C\n", encoding="utf-8")
        sidecar = diagrams / f"{key}.source.sha256"
        new_source = sha256_file(mmd)
        lines = [
            f"source_sha256 {new_source}" if line.startswith("source_sha256 ") else line
            for line in sidecar.read_text(encoding="utf-8").splitlines()
        ]
        sidecar.write_text("\n".join(lines) + "\n", encoding="utf-8")
        failures, _ = check_root(root)
        if not any(key in item and "stale render" in item for item in failures):
            print(
                "self-test: stale SVG accepted after editing .mmd and its sidecar digest",
                file=sys.stderr,
            )
            return 1

        # Tampering with SVG content without touching the source must fail on the render digest.
        write_fixture(diagrams, key, "flowchart LR\n  A --> B\n")
        svg = diagrams / f"{key}.light.svg"
        svg.write_text(
            svg.read_text(encoding="utf-8").replace('role="img"', 'role="graphics-document"'),
            encoding="utf-8",
        )
        failures, _ = check_root(root)
        if not any(key in item and "stale render" in item for item in failures):
            print("self-test: edited SVG content accepted", file=sys.stderr)
            return 1

        # A missing theme render must fail.
        write_fixture(diagrams, key, "flowchart LR\n  A --> B\n")
        (diagrams / f"{key}.dark.svg").unlink()
        failures, _ = check_root(root)
        if not any(key in item and "stale render" in item for item in failures):
            print("self-test: missing dark render accepted", file=sys.stderr)
            return 1

        # A legacy source-only sidecar (no render digests or SVG provenance) must fail.
        write_fixture(diagrams, key, "flowchart LR\n  A --> B\n")
        sidecar.write_text(f"{sha256_file(mmd)}\n", encoding="utf-8")
        failures, _ = check_root(root)
        if not any(key in item and "stale render" in item for item in failures):
            print("self-test: legacy sidecar without render digests accepted", file=sys.stderr)
            return 1
    print(
        "ok: self-test refused stale source+sidecar, edited SVG, missing render and legacy sidecar"
    )
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parent.parent)
    parser.add_argument(
        "--self-test", action="store_true", help="run the negative fixtures and exit"
    )
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    root = args.root.resolve()
    failures, count = check_root(root)
    if failures:
        for failure in failures:
            print(f"FAIL: {failure}")
        return 1
    print(f"ok: {count} architecture diagram renders match their .mmd sources")
    return 0


if __name__ == "__main__":
    sys.exit(main())
