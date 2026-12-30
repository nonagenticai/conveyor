#!/usr/bin/env python3
"""Offline checks over the committed evidence of the 2026-12-26 demo package re-issue.

Everything is recomputed from the stored manifests. Nothing here contacts a live system, and a
pass says nothing about the archive bytes, which were not re-hashed.
"""

from __future__ import annotations

import hashlib
import json
import re
import sys
from pathlib import Path

KEY = "OPENPLANNER-V2-DEMO-PACKAGE-ASSE-2"
ROOT = Path(__file__).resolve().parents[3]
EVIDENCE = ROOT / "docs/evidence/rework" / KEY
CURRENT = "package-manifest-2026-12-26.json"
PREVIOUS = "package-manifest-2026-12-25.json"


def raw(name: str) -> bytes:
    return (EVIDENCE / name).read_bytes()


def load(name: str):
    return json.loads(raw(name))


def equal(actual, expected, what: str) -> None:
    if actual != expected:
        raise AssertionError(f"{what}: expected {expected!r}, got {actual!r}")


def manifest_is_complete() -> None:
    """@verify=OPDP2.1"""
    record = load("reissue-record.json")
    digest = hashlib.sha256(raw(CURRENT)).hexdigest()
    equal(digest, record["run"]["manifest_content_hash"], "manifest sha256")
    manifest = load(CURRENT)
    equal((manifest["name"], manifest["version"]), ("openplanner-e2e-demo-v2", "2.0.0"), "package")
    files = manifest["file_map"]
    equal(len(files), 82, "file count")
    equal(len({item["path"] for item in files}), 82, "distinct paths")
    for item in files:
        if not re.fullmatch(r"[0-9a-f]{64}", item["content_hash"]):
            raise AssertionError(f"{item['path']}: no sha256")
        if not item["document_id"] or item["size_bytes"] <= 0:
            raise AssertionError(f"{item['path']}: no document id or size")
    for name, path in (
        ("film-verification.json", "film/verification.json"),
        ("film-marks.json", "film/marks.json"),
    ):
        member = next(item for item in files if item["path"] == path)
        equal(hashlib.sha256(raw(name)).hexdigest(), member["content_hash"], path)


def only_the_approval_changed() -> None:
    """@verify=OPDP2.2"""
    record = load("reissue-record.json")
    digest = hashlib.sha256(raw(PREVIOUS)).hexdigest()
    equal(digest, record["previous"]["manifest_content_hash"], "previous manifest sha256")
    before, after = load(PREVIOUS), load(CURRENT)
    old = {item["path"]: item["content_hash"] for item in before["file_map"]}
    new = {item["path"]: item["content_hash"] for item in after["file_map"]}
    equal(set(old), set(new), "file paths")
    changed = [path for path in new if old[path] != new[path]]
    equal(changed, ["technical/readiness.md"], "changed files")
    fields = sorted(field for field in after if before.get(field) != after[field])
    equal(
        fields,
        ["date", "file_map", "next_version", "owner_actions", "readiness"],
        "changed manifest fields",
    )
    states = [
        {item["key"]: item["status"] for item in manifest["owner_actions"]}
        for manifest in (before, after)
    ]
    equal(states, [{"OA-1": "open"}, {"OA-1": "approved"}], "owner action")


def computed_findings() -> dict[str, tuple[str, ...]]:
    """Each finding the files show, with the figures its text must state."""
    manifest = load(CURRENT)
    found: dict[str, tuple[str, ...]] = {}
    totals = manifest["selector_totals"]
    if totals["pending"]:
        found["G-1"] = (f"{totals['pending']} of {totals['total']}",)
    if any(gap["key"] == "G-2" and gap["status"] == "open" for gap in manifest["gaps"]):
        found["G-2"] = ("SU16", "404")
    if load("film-marks.json") == [] and any(
        "marks" in check for check in manifest["e2e"]["checks"]
    ):
        found["MARKS-EMPTY"] = ("empty list",)
    scenes = manifest["films"][0]["scenes"]
    total = sum(scene["duration_seconds"] for scene in scenes)
    film = load("film-verification.json")["duration_seconds"]
    if abs(total - film) > 1:
        found["SCENE-DURATIONS"] = (f"{len(scenes)} scene", f"{total} s", f"{film} s")
    known = {"G-1", "G-2"}
    for gap in manifest["gaps"]:
        if gap["status"] == "open" and gap["key"] not in known:
            found[gap["key"]] = ()
    return found


def every_gap_is_recorded() -> None:
    """@verify=OPDP2.3"""
    recorded = {item["id"]: item["text"] for item in load("reissue-record.json")["findings"]}
    computed = computed_findings()
    equal(sorted(recorded), sorted(computed), "recorded findings")
    for identifier, figures in computed.items():
        for figure in figures:
            if figure not in recorded[identifier]:
                raise AssertionError(f"{identifier}: the record does not state {figure!r}")


SCENARIOS = {
    "OPDP2.1": manifest_is_complete,
    "OPDP2.2": only_the_approval_changed,
    "OPDP2.3": every_gap_is_recorded,
}


def main(argv: list[str]) -> int:
    wanted = argv or list(SCENARIOS)
    failed = False
    for identifier in wanted:
        check = SCENARIOS.get(identifier)
        if check is None:
            print(f"FAIL: unknown scenario {identifier}")
            return 2
        try:
            check()
        except (AssertionError, KeyError, OSError, StopIteration, ValueError) as error:
            print(f"FAIL: {identifier} {type(error).__name__}: {error}")
            failed = True
        else:
            print(f"ok: {identifier}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
