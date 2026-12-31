#!/usr/bin/env python3
"""The non-Rust files that are Rust inputs, derived from the tracked sources (#4588).

`classify` in ci-public.yml skips the compile, the tests, clippy and the served-spec lock for a
diff made only of documentation or generated data. Some of those files are compiled into the
binaries (`include_str!` of a prompt, a catalogue, `seed/programme.json`), so changing one changes
Rust behaviour. This names them, from the sources, on every run; there is no stored list.

  rust_inputs.py --range BASE...HEAD   print `true` when the diff touches a Rust input, else `false`
  rust_inputs.py --list                every input with the source line that uses it
  rust_inputs.py --check               every input form in the tree is one this script can resolve

An input is the path of an include_str!/include_bytes!/include! (a literal, or one below
CARGO_MANIFEST_DIR), or a `rerun-if-changed` path of a build script.

Not covered: files that a Rust test only reads at run time. Measured 2026-12-30 over the last 400
merges on main, 53 took the fast path. Compiled inputs would have moved 0 of them to the full suite,
files named by tests 21 and directories listed by tests 51, nearly all of them the automated
registry refresh.

Exit codes: 0 answered · 2 not answered (unreadable tree, bad range, or an input form this script
cannot resolve). The caller must treat 2 as "touches a Rust input".
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys

# A plain scan on purpose: an include quoted in a string only adds an input, while a parser that
# lost its place could hide one. Only whole-line `//` comments are left out.
INCLUDE = re.compile(
    r"""\binclude(?:_str|_bytes)?\s*!\s*[(\[{]\s*
        (?P<arg>"(?:[^"\\]|\\.)*"
          | concat!\s*\(\s*env!\s*\(\s*"(?P<env>\w+)"\s*\)\s*,\s*(?P<tail>"(?:[^"\\]|\\.)*")\s*,?\s*\)
        )?""",
    re.X,
)
RERUN = re.compile(r"cargo::?rerun-if-changed=([^\"\\{]+)")


class Unresolved(Exception):
    """The inputs could not be derived; the caller must not skip anything."""


def git(root: str, *args: str) -> str:
    done = subprocess.run(["git", "-C", root, *args], capture_output=True, text=True, check=False)
    if done.returncode != 0:
        raise Unresolved(f"git {args[0]} exited {done.returncode}: {done.stderr.strip()[:200]}")
    return done.stdout


def literal(token: str, where: str) -> str:
    if "\\" in token:
        raise Unresolved(f"{where}: a path literal with an escape: {token[:80]}")
    return token[1:-1]


class Inputs:
    def __init__(self, root: str):
        self.root = root
        self.tracked = {path for path in git(root, "ls-files", "-z").split("\0") if path}
        if not any(path.endswith(".rs") for path in self.tracked):
            raise Unresolved("no tracked Rust source")
        self.files: dict[str, str] = {}
        for source in sorted(path for path in self.tracked if path.endswith(".rs")):
            self.scan(source)

    def package(self, source: str) -> str:
        folder = os.path.dirname(source)
        while folder and f"{folder}/Cargo.toml" not in self.tracked:
            folder = os.path.dirname(folder)
        return folder

    def scan(self, source: str) -> None:
        try:
            with open(os.path.join(self.root, source), encoding="utf-8") as handle:
                text = handle.read()
        except (OSError, UnicodeDecodeError) as error:
            raise Unresolved(f"{source}: {error}") from error
        build = os.path.basename(source) == "build.rs" and self.package(source) == os.path.dirname(source)
        if build:
            for path in RERUN.findall(text):
                self.add(os.path.join(self.package(source), path.strip()), f"{source} (rerun-if-changed)")
        if "include" not in text:
            return
        for match in INCLUDE.finditer(text):
            line_start = text.rfind("\n", 0, match.start()) + 1
            if not text[line_start:match.start()].lstrip().startswith("//"):
                line = text.count("\n", 0, match.start()) + 1
                self.include(source, f"{source}:{line}", match)

    def include(self, source: str, where: str, match: re.Match) -> None:
        if match.group("arg") is None:
            raise Unresolved(f"{where}: an include whose path is not a literal")
        if match.group("env") is None:
            self.add(os.path.join(os.path.dirname(source), literal(match.group("arg"), where)), where)
        elif match.group("env") == "CARGO_MANIFEST_DIR":
            tail = literal(match.group("tail"), where)
            self.add(self.package(source) + "/" + tail.lstrip("/"), where)
        elif match.group("env") != "OUT_DIR":  # OUT_DIR is a build script's output, not an input
            raise Unresolved(f"{where}: an include below ${match.group('env')}")

    def add(self, path: str, where: str) -> None:
        self.files.setdefault(os.path.normpath(path), where)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--range", dest="diff_range")
    mode.add_argument("--list", action="store_true")
    mode.add_argument("--check", action="store_true")
    parser.add_argument("--root", default=".")
    args = parser.parse_args(argv)
    try:
        inputs = Inputs(args.root)
        if args.list or args.check:
            if args.list:
                for path in sorted(inputs.files):
                    print(f"{path}\t{inputs.files[path]}")
            print(f"rust-inputs: {len(inputs.files)} inputs, every form resolved", file=sys.stderr)
            return 0
        # --no-renames: a moved input must show its old path, which is the one the source names.
        names = git(args.root, "diff", "--name-only", "--no-renames", "-z", args.diff_range, "--")
    except Unresolved as error:
        print(f"rust-inputs: UNRESOLVED — {error}", file=sys.stderr)
        return 2
    hits = [(path, inputs.files[path]) for path in names.split("\0") if path in inputs.files]
    for path, where in hits[:20]:
        print(f"rust-inputs: {path} is used by {where}", file=sys.stderr)
    print("true" if hits else "false")
    return 0


if __name__ == "__main__":
    sys.exit(main())
