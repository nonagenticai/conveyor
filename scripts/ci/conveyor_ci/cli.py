"""The package entrypoint: `python3 -m conveyor_ci <command> [flags]`.

Each command keeps its published flags and exit codes. The package never parses another
command's flags itself; `argparse.REMAINDER` hands them through unchanged.
"""

from __future__ import annotations

import argparse
import json
import sys
from collections.abc import Callable
from pathlib import Path

from . import clock, selftest, timing, verdict
from .checks.registers import overdue_findings
from .report import InstrumentError, run

__all__ = ["COMMANDS", "main"]


def _selftest_main(argv: list[str]) -> int:
    args = list(argv)
    if args not in ([], ["--all"]):
        print("usage: conveyor_ci selftest [--all]", file=sys.stderr)
        return 2
    return selftest.run_all()


def _overdue_main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description="open issue rows past their review_at")
    parser.add_argument("--snapshot", required=True, help="a JSON snapshot holding register_items")
    parser.add_argument("--now", default=None, help="the UTC date or instant (default: today)")
    parser.add_argument("--report", default=None, help="write ci-report.json here")
    args = parser.parse_args(argv)
    today = clock.parse_date(args.now)

    def check():
        try:
            data = json.loads(Path(args.snapshot).read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as error:
            raise InstrumentError(f"{args.snapshot}: {error}") from error
        items = data.get("register_items") if isinstance(data, dict) else None
        if not isinstance(items, list):
            raise InstrumentError(f"{args.snapshot}: no register_items list")
        return overdue_findings(items, today)

    return run("overdue", check, now=today.isoformat(), report_path=args.report)


COMMANDS: dict[str, Callable[[list[str]], int]] = {
    "check-timing": timing.main,
    "merge-verdict": verdict.main,
    "overdue": _overdue_main,
    "selftest": _selftest_main,
}


def _parser() -> argparse.ArgumentParser:
    commands = ", ".join(sorted(COMMANDS))
    return argparse.ArgumentParser(
        prog="conveyor_ci",
        description="conveyor's CI tooling: one clock, one report, one gh/git layer.",
        epilog=f"commands: {commands}",
    )


def main(argv: list[str] | None = None) -> int:
    parser = _parser()
    parser.add_argument("command", choices=sorted(COMMANDS), help="the command to run")
    parser.add_argument("flags", nargs=argparse.REMAINDER, help="the command's own flags")
    args = parser.parse_args(argv)
    return COMMANDS[args.command](args.flags)
