#!/usr/bin/env python3
"""Check and render the strategy artefacts of the conveyor programme (conveyor#3116).

The content is docs/architecture/programme/strategy/strategy-artefacts.json. Every cell holds
statements with a source, or names an open question for the owner. A source is a file with the
words it says, or a live read with its date and reading. The Markdown beside the JSON is what
`strategy.artefact_set` records.

    python3 scripts/strategy-artefacts.py --check   report every rule that is broken
    python3 scripts/strategy-artefacts.py --write   render the Markdown
"""

from __future__ import annotations

import json
import re
import sys
from datetime import date
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
FOLDER = "docs/architecture/programme/strategy"
CONTENT = f"{FOLDER}/strategy-artefacts.json"
STANDARD = "seed/output-standard.json"


def flat(text: str) -> str:
    """The text with every run of white space as one space."""
    return " ".join(text.split())


def source_error(source: dict[str, Any], root: Path) -> str | None:
    """Why the source does not support a statement."""
    if "live" in source:
        try:
            date.fromisoformat(source.get("read_at", ""))
        except ValueError:
            return f"the live read {source['live']!r} has no date"
        return None if source.get("reading") else f"the live read {source['live']!r} has no reading"
    path, quote = source.get("path", ""), flat(source.get("quote", ""))
    if not path or not (root / path).is_file():
        return f"the source file {path!r} does not exist"
    if not quote:
        return f"the source {path} has no quote"
    if quote not in flat((root / path).read_text(encoding="utf-8")):
        return f"{path} does not say {quote!r}"
    return None


def errors(document: dict[str, Any], root: Path = ROOT) -> list[str]:
    """Every broken rule in the strategy content."""
    found: list[str] = []
    asked: set[str] = set()
    templates = json.loads((root / STANDARD).read_text(encoding="utf-8"))["templates"]
    for artefact in document["artefacts"]:
        category = artefact["category"]
        names = [section["section"] for section in artefact["sections"]]
        found += [
            f"{category}: the section {name!r} is missing"
            for name in templates[category]["required"]
            if name not in names
        ]
        for section in artefact["sections"]:
            for cell in section["cells"]:
                place = " / ".join(filter(None, [category, section["section"], cell["label"]]))
                if not cell["content"]:
                    found.append(f"{place}: neither content nor an open question")
                for entry in cell["content"]:
                    if "question" in entry:
                        asked.add(entry["question"])
                        if entry["question"] not in document["questions"]:
                            found.append(f"{place}: unknown question {entry['question']!r}")
                        continue
                    if not entry["text"].strip() or re.search(r"\bGAP\b", entry["text"]):
                        found.append(f"{place}: a statement without content")
                    if not entry["sources"]:
                        found.append(f"{place}: a statement without a source: {entry['text']!r}")
                    for source in entry["sources"]:
                        if error := source_error(source, root):
                            found.append(f"{place}: {error}")
    found += [
        f"nothing asks question {name}" for name in sorted(set(document["questions"]) - asked)
    ]
    return found


def cited(source: dict[str, Any]) -> str:
    if "live" in source:
        return f"live `{source['live']}`, {source['read_at']}"
    return f"`{source['path']}`"


def render(artefact: dict[str, Any], questions: dict[str, str]) -> str:
    """The Markdown body of one artefact."""
    lines = [f"# {artefact['title']}", "", artefact["intro"]]
    asked: list[str] = []
    for section in artefact["sections"]:
        lines += ["", f"## {section['section']}"]
        for cell in section["cells"]:
            if cell["label"]:
                lines += ["", f"**{cell['label']}**"]
            lines.append("")
            for entry in cell["content"]:
                if "question" in entry:
                    lines.append(f"- Open question {entry['question']}.")
                    if entry["question"] not in asked:
                        asked.append(entry["question"])
                else:
                    sources = "; ".join(dict.fromkeys(map(cited, entry["sources"])))
                    lines.append(f"- {entry['text']} (Source: {sources})")
    if asked:
        lines += ["", "## Open questions", ""]
        lines += [f"- **{name}** {questions[name]}" for name in sorted(asked)]
    return "\n".join(lines) + "\n"


def bodies(document: dict[str, Any]) -> dict[str, str]:
    """The Markdown body of every artefact, by category."""
    return {
        artefact["category"]: render(artefact, document["questions"])
        for artefact in document["artefacts"]
    }


def main(mode: str) -> int:
    document = json.loads((ROOT / CONTENT).read_text(encoding="utf-8"))
    found = errors(document)
    for category, body in bodies(document).items():
        path = ROOT / FOLDER / f"{category}.md"
        if mode == "--write":
            path.write_text(body, encoding="utf-8")
        elif not path.is_file() or path.read_text(encoding="utf-8") != body:
            found.append(f"{path.relative_to(ROOT)} is stale; run with --write")
    for error in found:
        print(f"FAIL: {error}")
    return 1 if found else 0


if __name__ == "__main__":
    if sys.argv[1:] not in (["--check"], ["--write"]):
        sys.exit(__doc__)
    sys.exit(main(sys.argv[1]))
