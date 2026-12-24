#!/usr/bin/env python3
"""Tell whether one checks-shard invocation runs the real-S3 wire proof targets.

Two shard shapes exist:

* `--archive` (or the legacy `--partition S/N`) — the compile-once archive (#1893/#3374): each
  shard runs a balanced filter list of the whole workspace, not a package subset, so any shard
  can carry `s3_wire` or `tool_job_storage`; the helper answers 0 so every shard starts RustFS
  and the endpoint is available wherever a wire test lands.
* stdin argv lines — the legacy package-selection shape (`scripts/ci/shard_packages.py --shard
  S --of N [--packages ...]`) and the local gate's selection: exits 0 when the invocation
  selects `conveyor-actions`' wire proof, either through the whole package or through the
  `integration` Cargo test target that carries `mod s3_wire;` and `mod tool_job_storage;`
  (`crates/actions/Cargo.toml` sets `autotests = false`; `tests/all.rs` is that target's path),
  or a target/module named directly for the wire modules; otherwise 1.

The ci-public `checks-shard` job invokes the helper before the RustFS step and the T13 gate
binds the CI wiring to the helper rather than to a hard-coded shard number.
"""

from __future__ import annotations

import sys
from pathlib import Path

WIRE_PACKAGE = "conveyor-actions"
# The wire proof modules are `crates/actions/tests/s3_wire.rs` and
# `crates/actions/tests/tool_job_storage.rs`. `crates/actions/Cargo.toml` sets `autotests =
# false` and declares the `integration` test target at `tests/all.rs`, which includes both via
# `mod s3_wire;` / `mod tool_job_storage;`; the module names are accepted as explicit targets
# too so a future `[[test]] s3_wire` keeps working.
WIRE_TARGETS = frozenset({"integration", "s3_wire", "tool_job_storage"})


def selects_wire(lines: list[str]) -> bool:
    for line in lines:
        tokens = line.split()
        tests: list[str] = []
        packages: list[str] = []
        index = 0
        while index < len(tokens):
            token = tokens[index]
            if token == "--test" and index + 1 < len(tokens):
                tests.append(tokens[index + 1])
                index += 2
                continue
            if token == "-p" and index + 1 < len(tokens):
                packages.append(tokens[index + 1])
                index += 2
                continue
            index += 1
        if tests:
            # Cargo's target-selection flags are global, so the target only runs the wire proof
            # when the invocation also names the wire package (a line that names no package is
            # judged conservatively by the target name alone).
            if WIRE_TARGETS & set(tests) and (not packages or WIRE_PACKAGE in packages):
                return True
        elif WIRE_PACKAGE in packages:
            # A whole-package invocation selects every integration test target, including the
            # one carrying the two wire modules.
            return True
    return False


def main(argv: list[str] | None = None) -> int:
    args = list(sys.argv[1:] if argv is None else argv)
    if args:
        if args == ["--archive"] or (len(args) == 2 and args[0] == "--partition"):
            # archive shards have no package assignment; every shard may carry the wire tests,
            # so every shard gets the real endpoint.
            return 0
        print(f"usage: {Path(__file__).name} [--archive|--partition S/N]", file=sys.stderr)
        return 2
    lines = [line.strip() for line in sys.stdin.read().splitlines() if line.strip()]
    return 0 if selects_wire(lines) else 1


if __name__ == "__main__":
    raise SystemExit(main())
