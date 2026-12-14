#!/usr/bin/env python3
"""Derive the service-acceptance conformance corpus from the AS-*.md documents (#2581 P1).

The 14 service architecture documents under `docs/plans/architecture/services/` carry their
acceptance criteria as fenced Gherkin blocks (one `Scenario:` per `@verify=svc-*` tag) and a
`## Verification` table naming the command that checks each one. This script parses both into one
deterministic document at `proof/audit/corpus.json`:

* one row per scenario: `verify`, `service`, `feature`, `scenario`, ordered `steps` with their
  Gherkin keyword, the `verification` command from the table, and the `source` path plus its
  `source_sha256`;
* one `sources` entry per document with the file's sha256 and scenario count, so a changed or
  unparsed document is visible rather than silently dropped.

The corpus is derived, never authored. `--check` regenerates the bytes in memory from the
documents and fails an absent, stale or hand-edited `proof/audit/corpus.json`.

Run:
  python3 scripts/proof/conformance-corpus.py            # write proof/audit/corpus.json
  python3 scripts/proof/conformance-corpus.py --check    # exit 1 if absent or stale
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

SCHEMA = "conveyor-conformance-corpus/v1"
SERVICE_DIR = Path("docs") / "plans" / "architecture" / "services"
OUTPUT = Path("proof") / "audit" / "corpus.json"
STEP_KINDS = ("Given", "When", "Then", "And")


def repo_root() -> Path:
    """The checkout root, from this file's location (`scripts/proof/`)."""
    return Path(__file__).resolve().parents[2]


def _sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def _unwrap_code(cell: str) -> str:
    """Strip one pair of surrounding backticks from a markdown table cell, if present."""
    text = cell.strip()
    if len(text) >= 2 and text.startswith("`") and text.endswith("`"):
        return text[1:-1].strip()
    return text


def _parse_table(section: str) -> dict[str, str]:
    """Parse the `## Verification` markdown table into `{verify: command}`."""
    rows: dict[str, str] = {}
    for line in section.splitlines():
        stripped = line.strip()
        if not stripped.startswith("|"):
            continue
        cells = [cell.strip() for cell in stripped.strip("|").split("|")]
        if len(cells) < 2:
            continue
        verify = _unwrap_code(cells[0])
        if verify in ("@verify", "") or set(cells[0]) <= {"-", ":", " "}:
            continue
        if not re.fullmatch(r"svc-[0-9]+\.[0-9]+", verify):
            continue
        command = _unwrap_code(cells[1])
        if not command:
            raise ValueError(f"empty verification command for {verify}")
        if verify in rows:
            raise ValueError(f"duplicate Verification row for {verify}")
        rows[verify] = command
    return rows


def parse_document(path: Path, root: Path) -> tuple[dict, list[dict]]:
    """Parse one AS-*.md file into its source descriptor and scenario rows."""
    raw = path.read_bytes()
    text = raw.decode("utf-8")
    digest = _sha256(raw)
    relative = path.relative_to(root).as_posix()
    service = re.match(r"(AS-[0-9]+)", path.name)
    if not service:
        raise ValueError(f"{relative}: filename does not start with AS-<n>")
    service_id = service.group(1)

    scenarios: list[dict] = []
    feature = ""
    verify: str | None = None
    scenario_name = ""
    steps: list[dict] = []

    def finish() -> None:
        nonlocal verify, scenario_name, steps
        if verify is None:
            return
        if not scenario_name:
            raise ValueError(f"{relative}: {verify} has no Scenario line")
        if not any(step["kind"] == "Then" for step in steps):
            raise ValueError(f"{relative}: {verify} has no Then step")
        scenarios.append(
            {
                "verify": verify,
                "service": service_id,
                "feature": feature,
                "scenario": scenario_name,
                "steps": steps,
            }
        )
        verify = None
        scenario_name = ""
        steps = []

    in_block = False
    for line in text.splitlines():
        stripped = line.strip()
        if not in_block:
            if stripped == "```gherkin":
                in_block = True
                feature = ""
                verify = None
                scenario_name = ""
                steps = []
            continue
        if stripped == "```":
            finish()
            in_block = False
            continue
        if stripped.startswith("Feature:"):
            feature = stripped[len("Feature:") :].strip()
            continue
        tag = re.fullmatch(r"@verify=(svc-[0-9]+\.[0-9]+)", stripped)
        if tag:
            finish()
            verify = tag.group(1)
            continue
        if stripped.startswith("Scenario:"):
            scenario_name = stripped[len("Scenario:") :].strip()
            continue
        if stripped.startswith("#") or not stripped:
            continue
        kind, _, rest = stripped.partition(" ")
        if kind in STEP_KINDS:
            if verify is None:
                raise ValueError(f"{relative}: step outside a @verify scenario: {stripped}")
            steps.append({"kind": kind, "text": rest.strip()})
            continue
        raise ValueError(f"{relative}: unparsed gherkin line: {stripped}")
    if in_block:
        raise ValueError(f"{relative}: unterminated gherkin fence")

    section = re.search(r"^## Verification\s*$(.*?)(?=^## |\Z)", text, re.S | re.M)
    if not section:
        raise ValueError(f"{relative}: no ## Verification section")
    commands = _parse_table(section.group(1))

    seen = [row["verify"] for row in scenarios]
    if len(seen) != len(set(seen)):
        raise ValueError(f"{relative}: duplicate @verify id in Gherkin")
    missing = [row["verify"] for row in scenarios if row["verify"] not in commands]
    if missing:
        raise ValueError(f"{relative}: scenario(s) without a Verification row: {missing}")
    extra = [key for key in commands if key not in seen]
    if extra:
        raise ValueError(f"{relative}: Verification row(s) without a scenario: {extra}")

    for row in scenarios:
        row["verification"] = commands[row["verify"]]
        row["source"] = relative
        row["source_sha256"] = digest

    source = {"path": relative, "sha256": digest, "scenarios": len(scenarios)}
    return source, scenarios


def build(root: Path) -> dict:
    """Build the corpus document for `root`."""
    directory = root / SERVICE_DIR
    files = sorted(directory.glob("AS-*.md"))
    if not files:
        raise FileNotFoundError(f"no AS-*.md documents under {directory}")

    sources: list[dict] = []
    scenarios: list[dict] = []
    for path in files:
        source, rows = parse_document(path, root)
        sources.append(source)
        scenarios.extend(rows)

    verify_ids = [row["verify"] for row in scenarios]
    duplicates = sorted({vid for vid in verify_ids if verify_ids.count(vid) > 1})
    if duplicates:
        raise ValueError(f"duplicate @verify ids across documents: {duplicates}")

    return {
        "schema": SCHEMA,
        "source_count": len(sources),
        "scenario_count": len(scenarios),
        "sources": sources,
        "scenarios": scenarios,
    }


def render(document: dict) -> bytes:
    """Deterministic bytes: sorted keys, two-space indent, trailing newline."""
    return (json.dumps(document, indent=2, sort_keys=True, ensure_ascii=False) + "\n").encode("utf-8")


def generate(root: Path) -> tuple[bytes, dict]:
    document = build(root)
    return render(document), document


def corpus_path(root: Path) -> Path:
    return root / OUTPUT


def write(root: Path, out: Path | None = None) -> tuple[bytes, dict]:
    target = out if out is not None else corpus_path(root)
    payload, document = generate(root)
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(payload)
    return payload, document


def check(root: Path, out: Path | None = None) -> tuple[bool, str]:
    target = out if out is not None else corpus_path(root)
    payload, _ = generate(root)
    if not target.is_file():
        return False, "absent"
    if target.read_bytes() != payload:
        return False, "stale"
    return True, "current"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    parser.add_argument(
        "--check",
        action="store_true",
        help="exit 1 if proof/audit/corpus.json is absent, stale or hand-edited",
    )
    args = parser.parse_args(argv)
    root = repo_root()
    label = OUTPUT.as_posix()

    if args.check:
        try:
            ok, reason = check(root)
        except (ValueError, FileNotFoundError) as error:
            print(f"conformance-corpus: {error}", file=sys.stderr)
            return 1
        if not ok:
            if reason == "absent":
                print(
                    f"conformance-corpus: no corpus at {label}; run "
                    "`python3 scripts/proof/conformance-corpus.py` to generate it",
                    file=sys.stderr,
                )
            else:
                print(
                    f"conformance-corpus: {label} is stale or hand-edited; run "
                    "`python3 scripts/proof/conformance-corpus.py`",
                    file=sys.stderr,
                )
            return 1
        _, document = generate(root)
        print(
            f"conformance-corpus: {label} is current "
            f"({document['scenario_count']} scenario(s) from {document['source_count']} document(s))"
        )
        return 0

    try:
        _, document = write(root)
    except (ValueError, FileNotFoundError) as error:
        print(f"conformance-corpus: {error}", file=sys.stderr)
        return 1
    print(
        f"conformance-corpus: wrote {label} "
        f"({document['scenario_count']} scenario(s) from {document['source_count']} document(s))"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
