#!/usr/bin/env python3
"""Refuse a GitHub-release download that does not retry a transient failure.

Why: a bare `curl -fsSL` of the pinned cargo-audit asset failed the required `checks`
context with `curl: (22) ... error: 618` (main run 46510454989, 2026-11-30T21:24:28Z;
GitHub's transient download-unavailable response). `--retry` alone does not cover 618:
the transfer needs `--retry-all-errors` on top of a positive `--retry` count.

Scope: every `curl` in this repository's workflows, shell scripts and Dockerfile whose URL
is a `github.com/.../releases/download/...` asset. The URL may sit on a continuation line or
be held in a variable defined earlier in the same file.

A second rule keeps the leptos fix honest: the `wasm-bindgen` version pinned in `web.yml`
and the Dockerfile must equal `Cargo.lock`'s `wasm-bindgen` version. cargo-leptos uses a
binary found on PATH without checking its version, so a bump in `Cargo.lock` that leaves
the pin behind would silently build the wasm bundle with the wrong tool.

Usage:
    python3 scripts/ci/check-release-fetch.py [--root DIR]
    python3 scripts/ci/check-release-fetch.py --self-test
"""

from __future__ import annotations

import argparse
import re
import sys
import tempfile
from pathlib import Path

RELEASE = "releases/download"
RETRY = re.compile(r"--retry(?:=|\s+)(\d+)")
VAR = re.compile(r"\$\{?([A-Za-z_][A-Za-z0-9_]*)\}?")
ASSIGN = re.compile(r"^\s*(?:export\s+)?([A-Za-z_][A-Za-z0-9_]*)=(.*)$")

# The wasm-bindgen pin (the musl release asset used in web.yml, the CLI version in the
# Dockerfile) and Cargo.lock's version of the crate.
WASM_URL = re.compile(r"wasm-bindgen-(\d+\.\d+\.\d+)-x86_64-unknown-linux-(?:musl|gnu)\.tar\.gz")
WASM_CLI = re.compile(r"wasm-bindgen-cli --version (\d+\.\d+\.\d+)")
WASM_LOCK = re.compile(
    r'\[\[package\]\]\nname = "wasm-bindgen"\nversion = "(\d+\.\d+\.\d+)"'
)


def _logical_lines(text: str) -> list[tuple[int, str]]:
    """Join backslash continuations, drop comment-only lines, keep the first line number."""
    out: list[tuple[int, str]] = []
    buf = ""
    start = 0
    for number, raw in enumerate(text.splitlines(), 1):
        stripped = raw.strip()
        if not stripped:
            continue
        if stripped.startswith("#"):
            # A comment line inside a multi-line command is not shell content.
            continue
        if not buf:
            start = number
        if raw.rstrip().endswith("\\"):
            buf += raw.rstrip()[:-1] + " "
            continue
        buf += raw
        out.append((start, buf))
        buf = ""
    if buf:
        out.append((start, buf))
    return out


def _commands(logical: tuple[int, str]) -> list[tuple[int, str]]:
    """Split one logical line into simple commands on the shell separators we use."""
    number, text = logical
    parts = re.split(r"\s*(?:&&|\|\||;|\|)\s*", text)
    return [(number, part.strip()) for part in parts if part.strip()]


def scan_file(path: Path) -> tuple[int, list[str]]:
    text = path.read_text(encoding="utf-8", errors="replace")
    variables: dict[str, str] = {}
    for _, line in _logical_lines(text):
        match = ASSIGN.match(line)
        if match:
            variables[match.group(1)] = match.group(2)

    checked = 0
    violations: list[str] = []
    for logical in _logical_lines(text):
        for number, command in _commands(logical):
            if not re.search(r"(^|[\s;&|(])curl(\s|$)", command):
                continue
            # The URL is either in the command or in a variable it references.
            blob = command
            for name in VAR.findall(command):
                if name in variables:
                    blob += " " + variables[name]
            if RELEASE not in blob:
                continue
            checked += 1
            retry = RETRY.search(command)
            if (
                retry is None
                or int(retry.group(1)) <= 0
                or "--retry-all-errors" not in command
            ):
                violations.append(
                    f"{path}:{number}: release download without --retry N (N>0) and "
                    f"--retry-all-errors: {command[:160]}"
                )
    return checked, violations


def scan_root(root: Path) -> tuple[int, list[str]]:
    found: list[Path] = []
    workflows = root / ".github" / "workflows"
    if workflows.is_dir():
        found += sorted(
            p for p in workflows.rglob("*") if p.suffix in {".yml", ".yaml"}
        )
    scripts = root / "scripts"
    if scripts.is_dir():
        found += sorted(scripts.rglob("*.sh"))
    dockerfile = root / "Dockerfile"
    if dockerfile.is_file():
        found.append(dockerfile)

    checked = 0
    violations: list[str] = []
    for path in found:
        count, bad = scan_file(path)
        checked += count
        violations += bad
    return checked, violations


def tool_version_gaps(root: Path) -> list[str]:
    """The wasm-bindgen pins that do not equal Cargo.lock's version ([] when consistent)."""
    lock = root / "Cargo.lock"
    if not lock.is_file():
        return []
    match = WASM_LOCK.search(lock.read_text(encoding="utf-8", errors="replace"))
    if not match:
        return []
    want = match.group(1)

    gaps: list[str] = []
    web = root / ".github" / "workflows" / "web.yml"
    if web.is_file():
        for version in sorted(set(WASM_URL.findall(web.read_text(encoding="utf-8", errors="replace")))):
            if version != want:
                gaps.append(f"{web}: wasm-bindgen pin {version} != Cargo.lock {want}")
    dockerfile = root / "Dockerfile"
    if dockerfile.is_file():
        text = dockerfile.read_text(encoding="utf-8", errors="replace")
        for version in sorted(set(WASM_CLI.findall(text)) | set(WASM_URL.findall(text))):
            if version != want:
                gaps.append(f"{dockerfile}: wasm-bindgen pin {version} != Cargo.lock {want}")
    return gaps


def self_test() -> int:
    """Prove the checker both refuses and accepts, so a passing scan means something."""
    fixtures = {
        "good.yml": (
            "on: push\njobs:\n  a:\n    steps:\n      - run: |\n"
            "          curl -fsSL --retry 5 --retry-all-errors -o x \\\n"
            '            "https://github.com/o/r/releases/download/v1/a.tgz"\n'
        ),
        "bare.yml": (
            "on: push\njobs:\n  a:\n    steps:\n      - run: |\n"
            "          curl -fsSL -o x \\\n"
            '            "https://github.com/o/r/releases/download/v1/a.tgz"\n'
        ),
        "var.sh": (
            'url="https://github.com/o/r/releases/download/v1/a.tgz"\n'
            'curl -fsSL --retry 5 --retry-all-errors -o x "$url"\n'
        ),
        "plain.sh": "curl -fsSL -o x https://example.com/plain.tgz\n",
        "Dockerfile": (
            "RUN apt-get update \\\n"
            "    && curl -fsSL --retry 5 --retry-all-errors -o /tmp/a.tgz \\\n"
            '       "https://github.com/o/r/releases/download/v1/a.tgz"\n'
        ),
    }
    failures = 0
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / ".github" / "workflows").mkdir(parents=True)
        (root / "scripts").mkdir()
        for name, body in fixtures.items():
            if name.endswith(".yml"):
                target = root / ".github" / "workflows" / name
            elif name == "Dockerfile":
                target = root / "Dockerfile"
            else:
                target = root / "scripts" / name
            target.write_text(body, encoding="utf-8")

        checked, violations = scan_root(root)
        # Four release downloads: good.yml, bare.yml, var.sh, Dockerfile. plain.sh is not one.
        if checked != 4:
            print(f"SELFTEST FAIL: checked {checked} downloads, wanted 4", file=sys.stderr)
            failures += 1
        else:
            print("PASS: four release downloads recognised (literal, variable, Dockerfile)")
        if len(violations) != 1 or "bare.yml" not in violations[0]:
            print(
                f"SELFTEST FAIL: wanted exactly the bare.yml violation, got {violations}",
                file=sys.stderr,
            )
            failures += 1
        else:
            print("PASS: the bare curl is refused; the retried forms are accepted")

    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / ".github" / "workflows").mkdir(parents=True)
        (root / "Cargo.lock").write_text(
            '[[package]]\nname = "wasm-bindgen"\nversion = "0.2.130"\n', encoding="utf-8"
        )
        (root / "Dockerfile").write_text(
            "RUN cargo install wasm-bindgen-cli --version 0.2.130 --locked\n",
            encoding="utf-8",
        )
        web = root / ".github" / "workflows" / "web.yml"
        web.write_text(
            "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/0.2.130/"
            "wasm-bindgen-0.2.130-x86_64-unknown-linux-musl.tar.gz\n",
            encoding="utf-8",
        )
        if tool_version_gaps(root):
            print(
                f"SELFTEST FAIL: matching pins reported as drift: {tool_version_gaps(root)}",
                file=sys.stderr,
            )
            failures += 1
        else:
            print("PASS: matching wasm-bindgen pins are accepted")

        (root / "Cargo.lock").write_text(
            '[[package]]\nname = "wasm-bindgen"\nversion = "0.2.131"\n', encoding="utf-8"
        )
        gaps = tool_version_gaps(root)
        if len(gaps) != 2:
            print(f"SELFTEST FAIL: drift wanted 2 gaps, got {len(gaps)}: {gaps}", file=sys.stderr)
            failures += 1
        else:
            print("PASS: a Cargo.lock bump without the pin is refused (web.yml and Dockerfile)")
    return 1 if failures else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--root",
        default=str(Path(__file__).resolve().parents[2]),
        help="repository root to scan (default: this script's repository)",
    )
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    if args.self_test:
        return self_test()

    root = Path(args.root)
    checked, violations = scan_root(root)
    violations += tool_version_gaps(root)
    for violation in violations:
        print(violation, file=sys.stderr)
    if violations:
        print(
            f"release-fetch retry: {checked} release download(s) checked, "
            f"{len(violations)} violation(s)",
            file=sys.stderr,
        )
        return 1
    print(f"release-fetch retry: {checked} release download(s) checked, 0 violations")
    return 0


if __name__ == "__main__":
    sys.exit(main())
