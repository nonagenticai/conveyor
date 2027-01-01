"""The files of a public pack, read from a directory or from the public address (#4720).

Shared by the three commands that read a pack back: check-public-cards.py,
check-public-approval-meta.py and check-public-replaced.py. They print numbers and kinds of finding
and never a value. A file that is missing, redirected or unreadable is a failure, not a zero.
"""

from __future__ import annotations

import argparse
import json
import re
import urllib.request
from collections import Counter
from collections.abc import Callable, Iterable
from pathlib import Path
from typing import Any

UNREADABLE = (OSError, ValueError, RecursionError)
Sections = dict[str, Any]


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *_args: Any, **_kwargs: Any) -> None:
        return None


class Source:
    """A pack directory (docs/design/data, with docs/design/docs beside it) or a public address."""

    def __init__(self, pack: Path | None, base: str | None) -> None:
        self.pack, self.base = pack, (base or "").rstrip("/")

    def text(self, name: str, half: str = "data") -> str:
        if self.pack:
            folder = self.pack if half == "data" else self.pack.parent / half
            return (folder / name).read_text(encoding="utf-8")
        request = urllib.request.Request(
            f"{self.base}/design/{half}/{name}",
            headers={"User-Agent": "public-pack-check", "Cache-Control": "no-cache"},
        )
        with urllib.request.build_opener(NoRedirect).open(request, timeout=120) as response:
            if response.status != 200:
                raise OSError("no content")
            return str(response.read().decode("utf-8"))

    def content(self, name: str, half: str = "data") -> Any:
        """A JSON file, or a script file that assigns JSON."""
        text = self.text(name, half)
        if name.endswith(".js"):
            match = re.fullmatch(r"\s*window\.[A-Z_]+\s*=\s*(.*?);?\s*", text, re.S)
            if match is None:
                raise ValueError("not a data script")
            text = match[1]
        return json.loads(text)


def rows(section: Any, key: str) -> list[dict[str, Any]]:
    value = section.get(key) if isinstance(section, dict) else None
    if not isinstance(value, list) or not all(isinstance(row, dict) for row in value):
        raise ValueError(f"{key} is not a list of rows")
    return value


def parser(doc: str | None) -> argparse.ArgumentParser:
    made = argparse.ArgumentParser(description=(doc or "").splitlines()[0])
    source = made.add_mutually_exclusive_group(required=True)
    source.add_argument("--pack", type=Path, help="a pack directory (docs/design/data)")
    source.add_argument("--base-url", help="the public origin, read without credentials")
    return made


def read(source: Source, names: Iterable[str]) -> tuple[list[tuple[str, Sections]], bool]:
    """The sections as the files have them and as snapshot.js has them, and whether all were read."""
    names, complete = list(names), True
    files: Sections = {}
    found = [("the files", files)]
    for name in [*names, None]:
        file = f"{name}.json" if name else "snapshot.js"
        try:
            content = source.content(file)
            if not isinstance(content, dict):
                raise ValueError("not an object")
        except UNREADABLE as error:
            complete = False
            print(f"FAIL {file}: cannot be read ({type(error).__name__})")
            continue
        if name:
            files[name] = content
        else:
            found.append((file, {name: content.get(name) for name in names}))
    return found, complete


def report(
    source: Source, names: Iterable[str], check: Callable[[Sections, Counter[str]], str]
) -> int:
    """Run `check` on both forms of the sections and print its findings; the exit code."""
    found, good = read(source, names)
    for name, sections in found:
        findings: Counter[str] = Counter()
        summary = ""
        try:
            summary = check(sections, findings)
        except (AttributeError, KeyError, TypeError, ValueError) as error:
            findings[f"unreadable rows ({type(error).__name__})"] += 1
        if findings:
            good = False
            listed = "; ".join(f"{kind} x{number}" for kind, number in sorted(findings.items()))
            print(f"FAIL {name}: {listed}")
        else:
            print(f"ok   {name}: {summary}")
    return 0 if good else 1
