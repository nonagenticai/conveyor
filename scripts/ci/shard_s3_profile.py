#!/usr/bin/env python3
"""Tell whether one checks-shard invocation runs the real-S3 wire proof targets.

Reads the nextest argv lines for a shard on stdin (the output of
`scripts/ci/shard_packages.py --shard S --of N [--packages ...]`) and exits 0 when the shard
selects `conveyor-actions`' `s3_wire` or `tool_job_storage` test target — either directly by
name, or through the whole `conveyor-actions` package selection. Otherwise exits 1.

The ci-public `checks-shard` job uses this before the RustFS step so the real S3 endpoint starts
only on the shards that actually run the un-ignored wire tests, whatever the shard plan (full or
affected) puts there. The T13 gate runs the same helper over the planned shards to bind the CI
wiring to the shard assignment rather than to a comment.
"""

from __future__ import annotations

import sys

WIRE_TARGETS = frozenset({"s3_wire", "tool_job_storage"})
WIRE_PACKAGE = "conveyor-actions"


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
            if WIRE_TARGETS & set(tests):
                return True
        elif WIRE_PACKAGE in packages:
            # A whole-package invocation selects every integration test target, including the
            # two wire tests.
            return True
    return False


def main(argv: list[str] | None = None) -> int:
    _ = argv
    lines = [line.strip() for line in sys.stdin.read().splitlines() if line.strip()]
    return 0 if selects_wire(lines) else 1


if __name__ == "__main__":
    raise SystemExit(main())
