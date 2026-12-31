#!/usr/bin/env python3
"""Check the served design pack's claim record against the ledger (#2495 P5).

The design pack is published to `refs/heads/design-pack-live` and served at
https://conveyor.nonagentic.ai/design/. This command proves the served coverage document reports
the ledger's counts and never a stronger claim:

* the served per-kind verdict counts equal a fresh tally of `docs/evidence/claims.json` (P5.1);
* no `output-category` row outranks its sample: `sample.proven <= sample.size`, and a category is
  not `PROVEN` unless its sampled pages are all PROVEN; a category with no recorded sample fails
  the check naming it (`sample not recorded`) instead of passing silently (P5.2).

It reads the served `data/coverage.js` over the network by default; `--file` reads a local copy
and `--base-url` retargets the fetch, so the self-test and CI never need the network.

Usage:
    python3 -I scripts/ci/check-served-claims.py
    python3 -I scripts/ci/check-served-claims.py --self-test
    python3 -I scripts/ci/check-served-claims.py --file docs/design/data/coverage.js
"""

from __future__ import annotations

import argparse
import json
import pathlib
import sys
import urllib.error
import urllib.request

VERDICTS = ("PROVEN", "FALSE", "UNPROVEN", "MISSING", "HONEST-EMPTY")
DEFAULT_ROOT = pathlib.Path(__file__).resolve().parents[2]
DEFAULT_LEDGER = pathlib.PurePosixPath("docs/evidence/claims.json")
DEFAULT_BASE_URL = "https://conveyor.nonagentic.ai/design"
# The public edge refuses the default Python-urllib User-Agent (Cloudflare 1010); name the client.
USER_AGENT = "conveyor-check-served-claims/1"


def parse_coverage(text: str) -> dict:
    """A coverage document from its `window.CONVEYOR_COVERAGE = {...};` wrapper or raw JSON."""
    marker = "window.CONVEYOR_COVERAGE"
    index = text.find(marker)
    if index >= 0:
        equals = text.find("=", index)
        start = text.find("{", equals)
        end = text.rfind("}")
        if equals < 0 or start < 0 or end < start:
            raise SystemExit("check-served-claims: the coverage.js wrapper is not parseable")
        return json.loads(text[start : end + 1])
    return json.loads(text)


def ledger_counts(ledger: dict) -> dict[str, dict]:
    counts: dict[str, dict] = {}
    for row in ledger.get("rows", []):
        if not isinstance(row, dict) or not row.get("id"):
            continue
        kind = row.get("kind")
        verdict = row.get("verdict") or "UNPROVEN"
        entry = counts.setdefault(kind, {name: 0 for name in VERDICTS} | {"total": 0})
        entry[verdict] = entry.get(verdict, 0) + 1
        entry["total"] += 1
    return counts


def check(served: dict, ledger: dict) -> None:
    feed = served.get("claims")
    assert isinstance(feed, dict), "the served coverage document carries no claims feed"
    assert feed.get("schema") == "claims-feed/v1", feed.get("schema")

    expected = ledger_counts(ledger)
    served_counts = feed.get("counts") or {}
    assert set(served_counts) == set(expected), (
        f"served kinds {sorted(served_counts)} do not match the ledger {sorted(expected)}"
    )
    for kind, tally in expected.items():
        entry = served_counts[kind]
        for verdict in VERDICTS:
            assert entry.get(verdict, 0) == tally.get(verdict, 0), (
                f"served {kind} {verdict}: page {entry.get(verdict, 0)} ledger {tally.get(verdict, 0)}"
            )
        assert entry.get("total") == tally["total"], (
            f"served {kind} total: page {entry.get('total')} ledger {tally['total']}"
        )

    missing_samples = []
    for row in feed.get("rows", []):
        if row.get("kind") != "output-category":
            continue
        sample = row.get("sample")
        if sample is None:
            # A category with no recorded sample cannot be shown to be within one; the page says
            # so. Passing silently would present an unsampled category as if it were checked.
            missing_samples.append(row["id"])
            continue
        assert sample.get("proven", 0) <= sample.get("size", 0), (
            f"{row['id']}: sample proves {sample.get('proven')} of {sample.get('size')}"
        )
        if row.get("verdict") == "PROVEN":
            assert sample.get("proven") == sample.get("size"), (
                f"{row['id']} is PROVEN beyond its sample"
            )
    if missing_samples:
        raise SystemExit(
            "check-served-claims: sample not recorded for " + ", ".join(sorted(missing_samples))
        )

    categories = [row for row in feed.get("rows", []) if row.get("kind") == "output-category"]
    print(
        f"check-served-claims: served counts equal the ledger for {sorted(expected)} "
        f"({sum(tally['total'] for tally in expected.values())} rows); "
        f"{len(categories)} category row(s) within their sample"
    )


def load_served(args: argparse.Namespace) -> dict:
    if args.file:
        return parse_coverage(pathlib.Path(args.file).read_text(encoding="utf-8"))
    url = args.base_url.rstrip("/") + "/data/coverage.js"
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(request, timeout=15) as response:
        return parse_coverage(response.read().decode("utf-8"))


def self_test() -> None:
    """Offline fixtures: a matching page passes; a count or a sample that outranks is refused."""
    ledger = {
        "schema": "claims/v1",
        "rows": [
            {"id": "output:one", "kind": "output", "verdict": "PROVEN"},
            {"id": "output:two", "kind": "output", "verdict": "UNPROVEN"},
            {
                "id": "output-category:alpha",
                "kind": "output-category",
                "verdict": "UNPROVEN",
                "evidence": {"detail": {"sample": {"size": 5, "proven": 2}}},
            },
        ],
    }
    feed = {
        "schema": "claims-feed/v1",
        "counts": {
            "output": {"PROVEN": 1, "FALSE": 0, "UNPROVEN": 1, "MISSING": 0, "HONEST-EMPTY": 0, "total": 2, "issue": "#2414"},
            "output-category": {"PROVEN": 0, "FALSE": 0, "UNPROVEN": 1, "MISSING": 0, "HONEST-EMPTY": 0, "total": 1, "issue": "#2414"},
        },
        "rows": [
            {
                "id": "output-category:alpha",
                "kind": "output-category",
                "verdict": "UNPROVEN",
                "sample": {"size": 5, "proven": 2},
            }
        ],
    }
    served = {"claims": feed}

    # The wrapper the pack actually ships parses to the same document.
    wrapped = "window.CONVEYOR_COVERAGE = " + json.dumps(served) + ";\n"
    assert parse_coverage(wrapped) == served, "the coverage.js wrapper did not parse"
    check(served, ledger)  # the clean fixture passes

    def refuse(label: str, mutate, expect: str | None = None) -> None:
        copy = json.loads(json.dumps(served))
        mutate(copy["claims"])
        try:
            check(copy, ledger)
        except (AssertionError, SystemExit) as error:
            if expect is not None:
                assert expect in str(error), (label, error)
        else:  # pragma: no cover - the fixture must refuse
            raise AssertionError(f"{label} must be refused")

    refuse("a count that disagrees with the ledger",
           lambda claims: claims["counts"]["output"].update({"UNPROVEN": 0, "total": 1}))
    refuse("a category proving more than its sample",
           lambda claims: claims["rows"][0]["sample"].update({"proven": 6}),
           expect="sample proves")
    refuse("a category claimed PROVEN beyond its sample",
           lambda claims: claims["rows"][0].update({"verdict": "PROVEN"}),
           expect="PROVEN beyond its sample")
    refuse("a category with no recorded sample",
           lambda claims: claims["rows"][0].update({"sample": None}),
           expect="sample not recorded")
    print(
        "check-served-claims: self-test OK — the wrapper parses, the served counts hold to the "
        "ledger, a category outside its sample or shown PROVEN beyond it is refused, and a "
        "category with no recorded sample is refused as 'sample not recorded'"
    )


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", default=DEFAULT_ROOT, type=pathlib.Path)
    parser.add_argument("--ledger", help="override the ledger path (default docs/evidence/claims.json)")
    parser.add_argument("--file", help="read a local coverage.js instead of fetching")
    parser.add_argument("--base-url", default=DEFAULT_BASE_URL)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return
    root = pathlib.Path(args.root).resolve()
    ledger_path = pathlib.Path(args.ledger) if args.ledger else root / DEFAULT_LEDGER
    ledger = json.loads(ledger_path.read_text(encoding="utf-8"))
    try:
        served = load_served(args)
    except (urllib.error.URLError, OSError) as error:
        raise SystemExit(f"check-served-claims: cannot read the served pack: {error}")
    try:
        check(served, ledger)
    except AssertionError as error:
        raise SystemExit(f"check-served-claims: {error}")


if __name__ == "__main__":
    main()
