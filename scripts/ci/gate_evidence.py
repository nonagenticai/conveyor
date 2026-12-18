#!/usr/bin/env python3
"""Shared helpers for content-bound clause-gate evidence (owner decision D3).

Evidence records WHAT was exercised, not WHEN: ``--check`` compares the recorded
``test_files`` and ``source_files`` sha256 digests, the named ``filters``, the
recorded ``exit``/``tests_passed`` and the ``output_digest`` against the current
tree. ``commit`` is audit metadata only and is never compared to HEAD, so a
recorded run survives an unrelated commit or a squash merge and goes stale the
moment the tested tests or source files change.

Standard library only. The gate scripts load this file explicitly by path because
they run under ``python3 -I`` (isolated mode omits the script directory from
``sys.path``).
"""

from __future__ import annotations

import hashlib
import json
import re
import subprocess
from pathlib import Path

SCHEMA = "gate-evidence/v1"
DIGEST = re.compile(r"^sha256:[0-9a-f]{64}$")


def sha256_bytes(blob: bytes) -> str:
    return "sha256:" + hashlib.sha256(blob).hexdigest()


def sha256_file(path: Path) -> str:
    return sha256_bytes(path.read_bytes())


def file_digests(root: Path, paths) -> dict[str, str]:
    """sha256 digests of ``paths`` (repo-relative) under ``root``, in path order."""
    digests: dict[str, str] = {}
    for relative in paths:
        path = root / relative
        if not path.is_file():
            raise FileNotFoundError(f"{relative} is missing under {root}")
        digests[relative] = sha256_file(path)
    return digests


def output_digest(text: str) -> str:
    return sha256_bytes(text.encode("utf-8", "replace"))


def current_head(root: Path) -> str:
    """The recording commit; audit metadata only (never compared to HEAD)."""
    completed = subprocess.run(
        ["git", "rev-parse", "HEAD"],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if completed.returncode != 0:
        return ""
    return completed.stdout.strip()


def display_path(path: Path, root: Path) -> str:
    try:
        return str(path.resolve().relative_to(root.resolve()))
    except ValueError:
        return str(path)


def write_evidence(path: Path, evidence: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(evidence, indent=2) + "\n", encoding="utf-8")


def validation_problems(
    evidence: dict,
    *,
    filters,
    test_files: dict[str, str],
    source_files: dict[str, str],
) -> list[str]:
    """Compare a content-bound evidence object with the current gate and tree."""
    expected_filters = list(filters)
    problems: list[str] = []
    if evidence.get("schema") != SCHEMA:
        problems.append(
            f"the evidence schema is {evidence.get('schema')!r}, not {SCHEMA!r}"
        )
    if evidence.get("filters") != expected_filters:
        problems.append("the evidence's filters are not the gate's named tests")
    if evidence.get("exit") != 0:
        problems.append(f"the recorded run exited {evidence.get('exit')!r}, not 0")
    if evidence.get("tests_passed") != expected_filters:
        problems.append("the recorded run did not pass every named test")
    for field, expected, phrase in (
        ("test_files", test_files, "a test file has changed since the recorded run"),
        (
            "source_files",
            source_files,
            "a tested source file has changed since the recorded run",
        ),
    ):
        recorded = evidence.get(field)
        if not isinstance(recorded, dict):
            problems.append(f"the evidence carries no {field.replace('_', ' ')} digests")
        elif recorded != expected:
            problems.append(phrase)
    if not DIGEST.fullmatch(str(evidence.get("output_digest") or "")):
        problems.append("the evidence carries no sha256 output digest")
    return problems
