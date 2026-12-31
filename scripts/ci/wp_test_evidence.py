#!/usr/bin/env python3
"""Execute a work package's own named tests on a GitHub runner and record what each one did.

A work package is accepted on a recorded run of its scenarios, and preflight.yml compiles without
running a test. `gate-evidence.yml` (dispatched with `wp_tests`) calls this for the branch under
review: it runs exactly the named tests, requires every one of them to report `ok`, and writes a
receipt bound to the repository, ref, commit, run and attempt. A name that matches no test, a failed
or ignored test, and a test that says it skipped itself are all red.

A green workflow run is not evidence by itself: gate-evidence.yml has other jobs, and a dispatch
without `wp_tests` runs none of this. Cite the `work-package-tests` job and its receipt.

libtest reports `ok` for a test that returns early, so what libtest captured from each test and
shows under `--show-output` is read for a skip notice (SKIP_RE). Output that bypasses the capture,
such as a child process writing to the inherited stderr, is not read. A test that cannot run here
announces it with a line starting `skipped:`; the other wordings in SKIP_RE are recognised too.

NOT detected: a test that returns early, or drops an assertion, without printing a notice. Two are
known: crates/auth/tests/job_token.rs:151 (when its variable is set) and
crates/walk-game/src/destinations/screen.rs:2502 (when the census is empty). Read the body of a test
before citing it.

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
RESULT_RE = re.compile(r"^test (?P<name>\S+)(?: - should panic)? \.\.\. (?P<result>ok|FAILED|ignored)(?:, .*)?$", re.M)
SUMMARY_RE = re.compile(
    r"^test result: (?P<state>ok|FAILED)\. (?P<passed>\d+) passed; (?P<failed>\d+) failed; "
    r"(?P<ignored>\d+) ignored; (?P<measured>\d+) measured; \d+ filtered out(?:; finished in \S+)?$",
    re.M,
)
#: The heading `--show-output` puts above what one test printed.
SECTION_RE = re.compile(r"---- (?P<name>\S+)(?: - should panic)? stdout ----")
SKIP_RE = re.compile(
    r"^\s*skipp(?:ed|ing)\b|[;,-] skipping\b|\bskip:|\[skipped\]|\btest was skipped\b|\breturning early\b|\bNOT[- ]RUN\b",
    re.I,
)


def parse_specs(raw: str) -> dict[tuple[str, str], list[str]]:
    """`package/target/test` words grouped by the one cargo call that runs them."""
    groups: dict[tuple[str, str], list[str]] = {}
    for word in raw.split():
        match = SPEC_RE.fullmatch(word)
        if match is None:
            raise ValueError(f"{word!r} is not <package>/<target>/<test path>")
        package, target, test = match.groups()
        names = groups.setdefault((package, target), [])
        if test in names:
            raise ValueError(f"{word!r} is named twice")
        names.append(test)
    if not groups:
        raise ValueError("no test was named")
    return groups


def self_skipped(names: list[str], output: str) -> set[str]:
    """The names whose own output says they skipped; a notice outside any section counts for all."""
    skipped: set[str] = set()
    current: str | None = None
    for line in output.splitlines():
        if section := SECTION_RE.fullmatch(line):
            current = section["name"]
        elif line.strip() not in names and SKIP_RE.search(line):
            skipped.update(names if current is None else [current])
    return skipped


def verdicts(names: list[str], output: str) -> dict[str, str]:
    """What each name did; one libtest never reported, or reported twice, is `absent`."""
    reported: dict[str, list[str]] = {}
    for match in RESULT_RE.finditer(output):
        reported.setdefault(match["name"], []).append(match["result"])
    skipped = self_skipped(names, output)
    result = {}
    for name in names:
        seen = reported.get(name, [])
        verdict = seen[0] if len(seen) == 1 else "absent"
        result[name] = "self-skipped" if verdict == "ok" and name in skipped else verdict
    return result


def summary_agrees(names: list[str], output: str) -> bool:
    """Exactly one libtest summary, counting every name as passed and nothing else."""
    found = list(SUMMARY_RE.finditer(output))
    if len(found) != 1:
        return False
    counts = [int(found[0][key]) for key in ("passed", "failed", "ignored", "measured")]
    return found[0]["state"] == "ok" and counts == [len(names), 0, 0, 0]


def command(package: str, target: str, names: list[str]) -> list[str]:
    selector = ["--lib"] if target == "lib" else ["--test", target]
    # One thread: libtest then prints each result on its own line, and the tests that set a
    # process-wide variable do not see each other's value.
    return ["cargo", "test", "--locked", "-p", package, *selector, "--", "--exact", "--show-output", "--test-threads=1", *names]


def self_test() -> int:
    names = ["a::passes", "a::breaks", "a::skips", "a::typo", "a::noisy"]
    output = "\n".join(
        ["running 4 tests", "test a::passes ... ok", "test a::breaks ... FAILED", "test a::skips ... ignored, why",
         "test a::noisy ... okay", "test a::noisy ... ok trailing"]
    )
    want = {"a::passes": "ok", "a::breaks": "FAILED", "a::skips": "ignored", "a::typo": "absent", "a::noisy": "absent"}
    assert verdicts(names, output) == want, verdicts(names, output)
    assert verdicts(["a"], "test a ... ok\ntest a ... ok") == {"a": "absent"}

    def run(notice: str) -> str:
        return (
            "running 2 tests\ntest a::real ... ok\ntest skipped::b ... ok\n\nsuccesses:\n\n"
            f"---- a::real stdout ----\nstream ledger write skipped once\n\n---- skipped::b stdout ----\n{notice}\n\n\n"
            "successes:\n    a::real\n    skipped::b\n\n"
            "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out; finished in 0.01s\n"
        )

    pair = ["a::real", "skipped::b"]
    # The wordings the tree uses today, then likely ones; libtest calls each of these tests `ok`.
    for notice in [
        "skipped: CONVEYOR_LIVE_LEAN4_URL / CONVEYOR_LIVE_LEAN4_TOKEN are unset",
        "ffmpeg/ffprobe not installed; skipping the end-to-end case",
        "no Chrome/Chromium binary; skipping the real-browser crawl (INSP.3)",
        "skipping blinding: TEST_DATABASE_URL is not set",
        "CONN.P2.2/CONN.P3.2 NOT-RUN: CONVEYOR_LIVE_GPU is not 1. Run: ...",
        "no database, skipping",
        "no database - skipping",
        "db SKIP: no database",
        "db [skipped] no database",
        "the test was skipped",
        "no database: returning early",
    ]:
        assert verdicts(pair, run(notice)) == {"a::real": "ok", "skipped::b": "self-skipped"}, notice
    assert verdicts(pair, run("42 rows")) == {"a::real": "ok", "skipped::b": "ok"}
    assert set(verdicts(pair, "skipped: no database\n" + run("")).values()) == {"self-skipped"}

    good = run("")
    assert summary_agrees(pair, good)
    assert not summary_agrees(pair[:1], good) and not summary_agrees([*pair, "c"], good)
    assert not summary_agrees(pair, good + good) and not summary_agrees(pair, "")
    for old, new in [("0 ignored", "1 ignored"), ("0 failed", "1 failed"), ("0 measured", "1 measured"), ("ok. 2", "FAILED. 2")]:
        assert not summary_agrees(pair, good.replace(old, new)), new
    assert parse_specs("p/lib/a::b p/lib/c p/integration/d") == {("p", "lib"): ["a::b", "c"], ("p", "integration"): ["d"]}
    hostile = [
        "", "p/lib", "p/lib/a/b", "p/lib/a;rm", "p/lib/$(x)", "p/lib/`x`", "p/lib/a&&b", "p/lib/a|b",
        "p/lib/a>b", "p/lib/'a'", 'p/lib/"a"', "p/lib/a\\", "p/lib/*", "p/lib/--ignored", "p/lib/a:",
        "--config/lib/a", "-p/lib/a", "p/--bin/a", "../lib/a", "p/lib/${IFS}a", "p/lib/caf\u00e9",
        # One hostile word refuses the whole request, wherever it stands and however it is separated.
        "p/lib/a ;rm", "p/lib/a\n--ignored", "p/lib/a\tp/lib/$(x)",
        "p/lib/a p/lib/a",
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
        done = subprocess.run(argv, stdout=subprocess.PIPE, text=True, check=False)
        print(done.stdout, flush=True)
        agrees = summary_agrees(names, done.stdout)
        for name, result in verdicts(names, done.stdout).items():
            rows.append({
                "package": package, "target": target, "test": name, "result": result,
                "cargo_exit": done.returncode, "summary_agrees": agrees,
            })
    passed = all(row["result"] == "ok" and row["cargo_exit"] == 0 and row["summary_agrees"] for row in rows)
    receipt = {
        "schema": "wp-test-evidence/v1",
        "repository": os.environ.get("GITHUB_REPOSITORY"),
        "ref": os.environ.get("GITHUB_REF"),
        "commit": subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip(),
        "run_id": os.environ.get("GITHUB_RUN_ID"),
        "run_attempt": os.environ.get("GITHUB_RUN_ATTEMPT"),
        "passed": passed,
        "tests": rows,
    }
    args.out.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    for row in rows:
        print(f"{row['result']}: {row['package']}/{row['target']}/{row['test']}" + ("" if row["summary_agrees"] else " (the libtest summary does not match the names)"))
    return 0 if passed else 1


if __name__ == "__main__":
    raise SystemExit(main())
