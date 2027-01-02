#!/usr/bin/env python3
"""The tests of `checks-fast` and `policy` that a diff can turn red, for the local gate (#4626).

  affected_ci_tests.py --base REV --head REV     one command per line, as ci-public.yml runs it
  affected_ci_tests.py --changed FILE...         the same for a given list of files

These jobs compile nothing, but the gate ran only a few of their tests. On 2026-12-31 a changed
`rollup_scenarios.py` passed the gate while `test_sync_main.py`, which CI runs, was red.

A check is a command on a file of a `tests/` folder, or on another script with `--check` or `--self-test`.
It is selected when its script is changed itself, when it names a changed file by its path, or when a script
that it names or imports imports a changed one, at any depth. A check that reaches a file in another way
(a name it puts together, a folder it walks) is not found; CI still runs it.
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from functools import cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
JOBS = ("checks-fast", "policy")
COMMAND_RE = re.compile(r"^\s*(?:- )?(?:run: )?((?:bash|python3(?: -I)?) ((?:scripts|\.claude/hooks)/\S*tests?/\S+\.(?:sh|py))(?: [\w.:=/ -]+)?)\s*$", re.M)
# The same for a script outside a `tests/` folder that checks the tree or itself. Arguments with a variable
# of the job are not taken: they mean nothing here.
CHECK_RE = re.compile(r"^\s*(?:- )?(?:run: )?((?:bash|python3(?: -I)?) ((?:scripts|\.claude/hooks)/[\w./-]+\.(?:sh|py))(?= [^\n]*--(?:check|self-test)\b) [\w.:=/ -]+)\s*$", re.M)
PATH_RE = re.compile(r"(?:\.claude/hooks|\.github/workflows|scripts)/[\w./-]+\.(?:py|sh|yml|json)")
IMPORT_RE = re.compile(r"^\s*(?:import|from)\s+([\w., ]+)", re.M)


def commands(root: Path) -> dict[str, str]:
    """Each test command of the two jobs, with the script it runs."""
    text = (root / ".github/workflows/ci-public.yml").read_text(encoding="utf-8")
    jobs = dict(zip((parts := re.split(r"(?m)^  ([\w-]+):\n", text))[1::2], parts[2::2]))
    found = {match[1].strip(): match[2] for job in JOBS for shape in (COMMAND_RE, CHECK_RE) for match in shape.finditer(jobs[job])}
    if not found:
        raise ValueError(f"ci-public.yml names no test in {' or '.join(JOBS)}")
    return found


def reads(root: Path):
    """What a file rests on: a test on every path it names, a script on what it imports."""
    @cache
    def direct(name: str) -> frozenset[str]:
        path = root / name
        if not path.is_file() or path.suffix not in (".py", ".sh"):
            return frozenset()
        text = path.read_text(encoding="utf-8", errors="replace")
        out = set()
        if path.suffix == ".sh" or "/tests/" in name:
            out |= {one for one in PATH_RE.findall(text) if (root / one).is_file()}
        for names in IMPORT_RE.findall(text):
            for module in re.split(r"[,\s]+", names.split(" import ")[0]):
                out |= {f"{folder}/{module}.py" for folder in ("scripts/ci", str(path.parent.relative_to(root))) if (root / folder / f"{module}.py").is_file()}
        return frozenset(out)
    return direct


def select(root: Path, changed: set[str]) -> list[str]:
    direct, picked = reads(root), []
    for command, test in commands(root).items():
        seen, queue = set(), [test]
        while queue:
            name = queue.pop()
            if name not in seen:
                seen.add(name)
                queue += direct(name)
        text = (root / test).read_text(encoding="utf-8", errors="replace") if (root / test).is_file() else ""
        if seen & changed or any(name in text for name in changed):
            picked.append(command)
    return picked


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--base")
    parser.add_argument("--head", default="HEAD")
    parser.add_argument("--changed", nargs="+")
    parser.add_argument("--root", type=Path, default=ROOT)
    args = parser.parse_args(argv)
    if bool(args.base) == bool(args.changed):
        parser.error("pass --base or --changed")
    try:
        changed = set(args.changed or subprocess.run(["git", "diff", "--name-only", "-z", f"{args.base}...{args.head}"], cwd=args.root,
                                                     check=True, capture_output=True, text=True).stdout.split("\0")) - {""}
        print("\n".join(select(args.root, changed)))
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        print(f"affected-ci-tests: {type(error).__name__}: {error}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
