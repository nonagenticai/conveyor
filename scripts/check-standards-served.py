#!/usr/bin/env python3
"""The served standards record and its pages are one set (#1214 P3).

`docs/design/data/standards.json` is the record the studio's `#standards` destination renders,
and every row links `docs/standards/<id>.html` beside `studio.html` (v2.js's `standardsPage`).
A record row with no served page, a served page with no record row, or a record whose declared
total disagrees with its rows is a gate failure, not a live surprise: the reader followed a count
and got a 404.

The default `#standards` page applies no filter — `standardsPage` takes its four segments from the
route and `pick` returns "" when a segment is absent — so its "Showing N of M" is N = M = the
record's artefact list. That is the count asserted here against `summary.artefacts`; the rendered
half of the same property is the browser check in `docs/design/scripts/check-v2.cjs` ("the
Standards page lists every artefact").

Run: python3 scripts/check-standards-served.py
     python3 scripts/check-standards-served.py --self-test
"""

from __future__ import annotations

import argparse
import json
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PACK = ROOT / "docs" / "design"


def validate(record: object, pack: Path) -> list[str]:
    """Every defect that makes the served page set disagree with the record, named."""
    if not isinstance(record, dict):
        return ["the record is not an object"]
    artefacts = record.get("artefacts")
    if not isinstance(artefacts, list) or not artefacts:
        return ["the record carries no artefacts"]

    errors: list[str] = []
    summary = record.get("summary") or {}
    if summary.get("artefacts") != len(artefacts):
        errors.append(
            "the default #standards count is one row per artefact, but summary.artefacts is "
            f"{summary.get('artefacts')!r} and the record has {len(artefacts)} rows"
        )

    root = pack.resolve()
    expected_pages: set[str] = set()
    for artefact in artefacts:
        artefact_id = str((artefact or {}).get("id") or "?")
        expected_pages.add(f"{artefact_id}.html")
        raw = str(((artefact or {}).get("document") or {}).get("path") or "")
        expected = f"docs/standards/{artefact_id}.html"
        if not raw:
            errors.append(f"{artefact_id}: no document.path")
            continue
        if raw != expected:
            # The row link is built from the id, never from this field; a different path here is
            # a page the record proves but the reader cannot reach.
            errors.append(f"{artefact_id}: document.path {raw!r} is not the served link {expected!r}")
        page = (root / raw).resolve()
        if not page.is_relative_to(root):
            errors.append(f"{artefact_id}: document.path {raw!r} escapes docs/design/")
        elif not page.is_file():
            errors.append(f"{artefact_id}: page {raw} is absent under docs/design/")

    served = {path.name for path in (pack / "docs" / "standards").glob("*.html")}
    served.discard("index.html")
    for name in sorted(expected_pages - served)[:10]:
        errors.append(f"the record names an artefact whose page is not served: {name}")
    for name in sorted(served - expected_pages)[:10]:
        errors.append(f"a page is served with no record row: {name}")
    return errors


def self_test() -> int:
    """Prove the check refuses a missing page, an orphan page and a wrong total."""
    page = "<!doctype html><h1>fixture</h1>"
    with tempfile.TemporaryDirectory(prefix="standards-served-") as tmp:
        pack = Path(tmp)
        (pack / "data").mkdir()
        (pack / "docs" / "standards").mkdir(parents=True)
        record = {
            "summary": {"artefacts": 1},
            "artefacts": [
                {
                    "id": "std-msp-vision-x",
                    "document": {"path": "docs/standards/std-msp-vision-x.html"},
                }
            ],
        }
        page_path = pack / "docs" / "standards" / "std-msp-vision-x.html"
        page_path.write_text(page, encoding="utf-8")

        failures = 0

        def expect(label: str, errors: list[str], wanted: str | None) -> None:
            nonlocal failures
            if wanted is None and not errors:
                print(f"PASS {label}")
                return
            if wanted is not None and any(wanted in error for error in errors):
                print(f"PASS {label}")
                return
            failures += 1
            print(f"FAIL {label}: {errors}")

        expect("a record and its served pages agree", validate(record, pack), None)

        page_path.unlink()
        expect("a missing page fails and names the artefact", validate(record, pack), "absent under docs/design/")
        page_path.write_text(page, encoding="utf-8")

        (pack / "docs" / "standards" / "orphan.html").write_text(page, encoding="utf-8")
        expect("a page with no record row fails", validate(record, pack), "no record row: orphan.html")
        (pack / "docs" / "standards" / "orphan.html").unlink()

        broken = json.loads(json.dumps(record))
        broken["summary"]["artefacts"] = 2
        expect("a total that disagrees with the rows fails", validate(broken, pack), "default #standards count")

        escaped = json.loads(json.dumps(record))
        escaped["artefacts"][0]["id"] = ".."
        escaped["artefacts"][0]["document"]["path"] = "../escape.html"
        expect("a path that escapes docs/design/ fails", validate(escaped, pack), "escapes docs/design/")

    print(f"standards-served self-test: failed={failures}")
    return 0 if failures == 0 else 1


def main() -> int:
    parser = argparse.ArgumentParser(description="the served standards record and its pages are one set")
    parser.add_argument("--pack", default=str(PACK), help="the pack root (default: docs/design)")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()

    pack = Path(args.pack)
    record_path = pack / "data" / "standards.json"
    if not record_path.is_file():
        print(f"check-standards-served: no record at {record_path}", file=sys.stderr)
        return 1
    errors = validate(json.loads(record_path.read_text(encoding="utf-8")), pack)
    if errors:
        for error in errors:
            print(f"check-standards-served: {error}", file=sys.stderr)
        return 1
    print("check-standards-served: every artefact has its served page; the default count is the record total")
    return 0


if __name__ == "__main__":
    sys.exit(main())
