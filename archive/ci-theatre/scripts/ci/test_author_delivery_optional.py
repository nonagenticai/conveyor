#!/usr/bin/env python3
"""Tests for `scripts/author-delivery-optional.py` (#1491).

The four v4 Delivery templates are `document_authored`, so their optional sections are authored
into the body, never composed. This file carries the unit's five scenario ids:

* `delivery-opt.1` — the user-stories documents gain `Links` and `Notes`.
* `delivery-opt.2` — the definition-of-ready documents gain `Notes`.
* `delivery-opt.3` — the acceptance-criteria documents gain `Links`.
* `delivery-opt.4` — the definition-of-done documents gain `Links`.
* `delivery-opt.5` — the plan refuses an evidenced document and the check refuses a partial
  Delivery record; the record-level 208/0 assertion is the unit's DoD evidence.

Standalone: no database, no network, no Rust build. Each case prints one PASS line; the
process exits 0 only when every case passed.
"""

from __future__ import annotations

import importlib.util
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "author-delivery-optional.py"
CASES: list = []


def case(fn):
    CASES.append(fn)
    return fn


def module():
    spec = importlib.util.spec_from_file_location("author_delivery_optional", SCRIPT)
    loaded = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(loaded)
    return loaded


def fixture(tmp: Path) -> tuple[Path, Path, Path]:
    snapshot = tmp / "snapshot"
    snapshot.mkdir()
    out = tmp / "out"
    out.mkdir()
    (snapshot / "programme.json").write_text(json.dumps({
        "projects": [{"id": "p1", "key": "T99", "name": "Fixture project"}],
    }), encoding="utf-8")
    (snapshot / "issues.json").write_text(json.dumps({
        "issues": [
            {"number": 2, "title": "second", "labels": [{"name": "T99"}]},
            {"number": 1, "title": "first", "labels": [{"name": "T99"}]},
            {"number": 3, "title": "other", "labels": [{"name": "S01"}]},
        ],
    }), encoding="utf-8")
    documents = [
        {"id": f"d{i}", "category": category, "project_id": "p1"}
        for i, category in enumerate(
            ("user-stories", "acceptance-criteria", "definition-of-ready", "definition-of-done"), 1
        )
    ]
    (snapshot / "artefacts.json").write_text(json.dumps({"documents": documents}), encoding="utf-8")
    artefacts = []
    for i, (category, missing) in enumerate((
        ("user-stories", ["Links", "Notes"]),
        ("acceptance-criteria", ["Links"]),
        ("definition-of-ready", ["Notes"]),
        ("definition-of-done", ["Links"]),
    ), 1):
        sections = [{"heading": heading, "status": "partial", "required": False, "sources": []}
                    for heading in missing]
        sections.append({"heading": "Personas", "status": "evidenced", "required": True, "sources": []})
        artefacts.append({
            "id": f"std-delivery-{category}-t99", "standard": "Delivery", "category": category,
            "status": "partial", "subject": {"key": "T99"}, "sections": sections,
        })
    (out / "standards.json").write_text(json.dumps({"artefacts": artefacts}), encoding="utf-8")
    return snapshot, out, tmp / "journal.jsonl"


@case
def user_stories_gain_links_and_notes() -> None:
    # delivery-opt.1
    with tempfile.TemporaryDirectory() as tmp:
        snapshot, out, _ = fixture(Path(tmp))
        manifest = module().plan(snapshot, out)
        item = next(x for x in manifest["documents"] if x["category"] == "user-stories")
        assert item["missing"] == ["Links", "Notes"], item["missing"]
        text = "\n\n".join(item["sections"])
        assert "## Links" in text and "## Notes" in text
        assert "docs/SPEC_V2.md" in text and "output-d1.html" in text
        assert "#1 — first" in text and "#2 — second" in text, "units are listed in number order"
        assert "#3" not in text, "a unit of another project is not listed"
        assert "Scope: the stories of T99" in text
        body = (out / "bodies" / "d1.md").read_text(encoding="utf-8")
        assert "## Links" in body and "## Notes" in body


@case
def definition_of_ready_gains_notes() -> None:
    # delivery-opt.2
    with tempfile.TemporaryDirectory() as tmp:
        snapshot, out, _ = fixture(Path(tmp))
        manifest = module().plan(snapshot, out)
        item = next(x for x in manifest["documents"] if x["category"] == "definition-of-ready")
        assert item["missing"] == ["Notes"]
        text = "\n\n".join(item["sections"])
        assert "## Notes" in text and "INVEST" in text and "## Links" not in text


@case
def acceptance_criteria_gain_links() -> None:
    # delivery-opt.3
    with tempfile.TemporaryDirectory() as tmp:
        snapshot, out, _ = fixture(Path(tmp))
        manifest = module().plan(snapshot, out)
        item = next(x for x in manifest["documents"] if x["category"] == "acceptance-criteria")
        assert item["missing"] == ["Links"]
        assert "## Links" in "\n\n".join(item["sections"])


@case
def definition_of_done_gains_links() -> None:
    # delivery-opt.4
    with tempfile.TemporaryDirectory() as tmp:
        snapshot, out, _ = fixture(Path(tmp))
        manifest = module().plan(snapshot, out)
        item = next(x for x in manifest["documents"] if x["category"] == "definition-of-done")
        assert item["missing"] == ["Links"]
        assert "## Links" in "\n\n".join(item["sections"])


@case
def an_evidenced_document_is_not_planned_and_a_partial_record_fails_check() -> None:
    # delivery-opt.5
    with tempfile.TemporaryDirectory() as tmp:
        snapshot, out, _ = fixture(Path(tmp))
        standards = json.loads((out / "standards.json").read_text(encoding="utf-8"))
        for artefact in standards["artefacts"]:
            for section in artefact["sections"]:
                section["status"] = "evidenced"
            artefact["status"] = "evidenced"
        (out / "standards.json").write_text(json.dumps(standards), encoding="utf-8")
        assert module().plan(snapshot, out)["documents"] == []
        # A partial Delivery record fails the check by name.
        (out / "standards.json").write_text(json.dumps({
            "by_standard": {"Delivery": {"absent": 0, "artefacts": 208, "evidenced": 207, "partial": 1}},
        }), encoding="utf-8")
        proc = subprocess.run(
            [sys.executable, str(SCRIPT), "--check", "--out", str(out)],
            capture_output=True, text=True,
        )
        assert proc.returncode != 0, proc.stdout
        (out / "standards.json").write_text(json.dumps({
            "by_standard": {"Delivery": {"absent": 0, "artefacts": 208, "evidenced": 208, "partial": 0}},
        }), encoding="utf-8")
        proc = subprocess.run(
            [sys.executable, str(SCRIPT), "--check", "--out", str(out)],
            capture_output=True, text=True,
        )
        assert proc.returncode == 0, proc.stderr
        assert "208 evidenced" in proc.stdout


def main() -> int:
    failures = 0
    for fn in CASES:
        try:
            fn()
        except Exception as exc:  # noqa: BLE001 - the runner reports every failure, then exits 1.
            failures += 1
            print(f"FAIL {fn.__name__}: {exc!r}")
        else:
            print(f"PASS {fn.__name__}")
    print(f"{len(CASES)} cases, {failures} failed")
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
