#!/usr/bin/env python3
"""Execute a work package's own named tests on a GitHub runner and record what each one did.

A work package is accepted on a recorded run of its scenarios, and preflight.yml compiles without
running a test. `gate-evidence.yml` (dispatched with `wp_tests`) calls this for the branch under
review: it runs exactly the named tests, requires every one of them to report `ok`, and writes a
receipt bound to the commit and the run. A name that matches no test, a skipped test and a failed
test are all red, so a typo cannot read as a pass.

    wp_test_evidence.py --tests "<package>/<target>/<test path> ..." --out receipt.json
    wp_test_evidence.py --self-test

`<target>` is `lib` for a unit test, otherwise the `--test` target. The script compiles, so it
refuses to run anywhere but GitHub Actions (CON-08: no local Rust compilation).

Exit 0 every named test passed, 1 at least one did not, 2 refused or unreadable input.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

#: ASCII letters, digits, `_`, `-` (never first) and `::`. Nothing a shell, cargo or libtest would
#: read as anything but a name, so a word can become neither an option nor a second command.
SPEC_RE = re.compile(r"([a-z0-9][a-z0-9_-]*)/([a-z0-9][a-z0-9_]*)/([A-Za-z0-9_]+(?:::[A-Za-z0-9_]+)*)")
RESULT_RE = re.compile(r"^test (?P<name>\S+)(?: - should panic)? \.\.\. (?P<result>ok|FAILED|ignored)", re.M)


def parse_specs(raw: str) -> dict[tuple[str, str], list[str]]:
    """`package/target/test` words grouped by the one cargo call that runs them."""
    groups: dict[tuple[str, str], list[str]] = {}
    for word in raw.split():
        match = SPEC_RE.fullmatch(word)
        if match is None:
            raise ValueError(f"{word!r} is not <package>/<target>/<test path>")
        package, target, test = match.groups()
        groups.setdefault((package, target), []).append(test)
    if not groups:
        raise ValueError("no test was named")
    return groups


def verdicts(names: list[str], output: str) -> dict[str, str]:
    """What libtest reported for each name; a name it never printed is `absent`."""
    reported = {match["name"]: match["result"] for match in RESULT_RE.finditer(output)}
    return {name: reported.get(name, "absent") for name in names}


def command(package: str, target: str, names: list[str]) -> list[str]:
    selector = ["--lib"] if target == "lib" else ["--test", target]
    # One thread: libtest then prints each result on its own line, and the tests that set a
    # process-wide variable do not see each other's value.
    return ["cargo", "test", "--locked", "-p", package, *selector, "--", "--exact", "--test-threads=1", *names]


def self_test() -> int:
    output = "\n".join(
        ["running 3 tests", "test a::passes ... ok", "test a::breaks ... FAILED", "test a::skips ... ignored, why"]
    )
    got = verdicts(["a::passes", "a::breaks", "a::skips", "a::typo"], output)
    want = {"a::passes": "ok", "a::breaks": "FAILED", "a::skips": "ignored", "a::typo": "absent"}
    assert got == want, got
    assert parse_specs("p/lib/a::b p/lib/c p/integration/d") == {("p", "lib"): ["a::b", "c"], ("p", "integration"): ["d"]}
    hostile = [
        "", "p/lib", "p/lib/a/b", "p/lib/a;rm", "p/lib/$(x)", "p/lib/`x`", "p/lib/a&&b", "p/lib/a|b",
        "p/lib/a>b", "p/lib/'a'", 'p/lib/"a"', "p/lib/a\\", "p/lib/*", "p/lib/--ignored", "p/lib/a:",
        "--config/lib/a", "-p/lib/a", "p/--bin/a", "../lib/a", "p/lib/${IFS}a", "p/lib/caf\u00e9",
        # One hostile word refuses the whole request, wherever it stands and however it is separated.
        "p/lib/a ;rm", "p/lib/a\n--ignored", "p/lib/a\tp/lib/$(x)",
    ]
    for bad in hostile:
        try:
            parse_specs(bad)
        except ValueError:
            continue
        raise AssertionError(f"{bad!r} was accepted")
    assert "--lib" in command("p", "lib", ["a"]) and "integration" in command("p", "integration", ["a"])
    env = {key: value for key, value in os.environ.items() if key != "GITHUB_ACTIONS"}
    local = subprocess.run(
        [sys.executable, "-I", __file__, "--tests", "p/lib/a", "--out", os.devnull],
        env=env, capture_output=True, text=True, check=False,
    )
    assert local.returncode == 2 and "preflight" in local.stderr, local
    print("wp_test_evidence self-test: ok")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--tests", default="")
    parser.add_argument("--out", type=Path)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if os.environ.get("GITHUB_ACTIONS") != "true":
        print("refused: this compiles Rust; dispatch gate-evidence.yml, and read preflight.yml for the compile verdict", file=sys.stderr)
        return 2
    try:
        groups = parse_specs(args.tests)
    except ValueError as error:
        print(f"refused: {error}", file=sys.stderr)
        return 2
    if args.out is None:
        parser.error("--out is required")

    rows = []
    for (package, target), names in groups.items():
        argv = command(package, target, names)
        print("+ " + " ".join(argv), flush=True)
        done = subprocess.run(argv, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, check=False)
        print(done.stdout, flush=True)
        for name, result in verdicts(names, done.stdout).items():
            rows.append({"package": package, "target": target, "test": name, "result": result, "cargo_exit": done.returncode})
    passed = all(row["result"] == "ok" and row["cargo_exit"] == 0 for row in rows)
    receipt = {
        "schema": "wp-test-evidence/v1",
        "commit": subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip(),
        "run_id": os.environ.get("GITHUB_RUN_ID"),
        "passed": passed,
        "tests": rows,
    }
    args.out.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    for row in rows:
        print(f"{row['result']}: {row['package']}/{row['target']}/{row['test']}")
    return 0 if passed else 1


if __name__ == "__main__":
    raise SystemExit(main())
