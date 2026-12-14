#!/usr/bin/env python3
"""Which changed paths require the heavy conditional jobs.

`design-pack` and `lean-model` cost runner minutes and run on every event today. This predicate
is the one place that decides whether their inputs changed; `classify` in
`.github/workflows/ci-public.yml` calls it and the two jobs gate on its answer.

Fail-safe: an absent, empty or unreadable diff prints `true`. A gate that cannot see the diff has
not seen that the paths are untouched, so it must run (the same rule as `image_needed`).
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

# @verify=ci-policy.gate.1 — the fail-safe and batch cases below are the tagged test.
DESIGN_PREFIXES = ("docs/design/", "docs/decisions/", "seed/")
DESIGN_FILES = ("scripts/ci/board.py", "scripts/ci/control_snapshot.py")
LEAN_PREFIXES = ("docs/spec/lean/", "scripts/lean/")
LEAN_FILES = ("scripts/ci/tests/lean_model_workflow.sh",)


def needed(kind: str, paths: list[str]) -> bool:
    """True when any path in ``paths`` is an input of the heavy job ``kind``."""
    if not paths:
        # Fail-safe: no readable diff means the gate has not seen the paths are untouched.
        return True
    if kind == "design":
        for path in paths:
            if path.startswith(DESIGN_PREFIXES) or path in DESIGN_FILES:
                return True
            if path.startswith("scripts/ci/") and "design-pack" in path and path.endswith((".sh", ".py")):
                return True
        return False
    if kind == "lean":
        return any(path.startswith(LEAN_PREFIXES) or path in LEAN_FILES for path in paths)
    raise ValueError(f"unknown kind: {kind}")


def read_paths(source: str | None) -> list[str]:
    if source is None:
        text = sys.stdin.read()
    else:
        text = Path(source).read_text(encoding="utf-8")
    return [line.strip() for line in text.splitlines() if line.strip()]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="which changed paths need a heavy CI job")
    parser.add_argument("kind", nargs="?", choices=("design", "lean"))
    parser.add_argument("--diff", default=None, help="changed-path list (default: stdin)")
    parser.add_argument("--self-test", action="store_true", help="run the fixture cases")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    if args.kind is None:
        parser.error("kind is required unless --self-test is given")
    try:
        paths = read_paths(args.diff)
    except OSError:
        # Fail-safe: an unreadable diff must keep the heavy job, never skip it.
        print("true")
        return 0
    print("true" if needed(args.kind, paths) else "false")
    return 0


def _cases() -> list[tuple[str, list[str], bool]]:
    return [
        ("design", ["docs/design/data/issues.json"], True),
        ("design", ["docs/design/architecture/a.mmd"], True),
        ("design", ["scripts/ci/design-pack.sh"], True),
        ("design", ["scripts/ci/board.py"], True),
        ("design", ["seed/programme.json"], True),
        ("design", ["src/main.rs"], False),
        ("design", ["docs/plans/readme.md"], False),
        ("design", [], True),
        ("lean", ["docs/spec/lean/DeliveryModel.lean"], True),
        ("lean", ["scripts/lean/check-model.sh"], True),
        ("lean", ["scripts/ci/tests/lean_model_workflow.sh"], True),
        ("lean", ["src/main.rs"], False),
        ("lean", [], True),
    ]


def self_test() -> int:
    failures: list[str] = []
    for kind, paths, want in _cases():
        got = needed(kind, paths)
        if got != want:
            failures.append(f"{kind} {paths!r}: got {got}, want {want}")
    # Mutation control: an inverted predicate must fail this test. If this stays green when
    # `needed` is flipped, the fixtures are not actually exercising it.
    original = globals()["needed"]
    globals()["needed"] = lambda kind, paths: not original(kind, paths)
    try:
        flipped = [c for c in _cases() if needed(c[0], c[1]) != c[2]]
    finally:
        globals()["needed"] = original
    if not flipped:
        failures.append("mutation control: the inverted predicate did not fail any case")
    if failures:
        for failure in failures:
            print(f"classify_paths: {failure}", file=sys.stderr)
        return 1
    print("classify_paths: self-test ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
