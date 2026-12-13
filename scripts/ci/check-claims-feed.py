#!/usr/bin/env python3
"""Check the claim feed inside the published coverage document (#2495 P1).

`python3 scripts/build-coverage.py` writes a `claims` feed into `docs/design/data/coverage.json`
and its `coverage.js` wrapper: per-kind verdict counts and every non-PROVEN ledger row with the
issue that will finish its gap. This checker holds the feed to the ledger and the registry,
offline:

* the feed is `claims-feed/v1`, carries the sha256 of `docs/evidence/claims.json`, and its
  `ledger_sha256` equals that file's bytes;
* the per-kind counts equal an independent tally of the ledger, and every kind the ledger has is
  present (a fully PROVEN kind is still counted);
* `rows` is exactly the set of non-PROVEN ledger rows, ids preserved;
* every row's issue follows the resolution order — its own `remediation_issue` wins, else the
  class map's verdict-specific row, else its kind default — unless the registry shows that
  per-row issue CLOSED, when the class's live unit takes over (a closed issue cannot finish an
  open gap); a non-PROVEN row that resolves to nothing fails the build, named (P1.1);
* every resolved issue is an OPEN `unit` in `docs/design/data/issues.json` (P1.1). A gap whose
  owner is absent or closed is not owned.

`--self-test` proves P1.2 on fixtures (a row's own issue beats its class default) and the
refusals (a closed issue, an unresolved row), with no network.

Usage:
    python3 -I scripts/ci/check-claims-feed.py
    python3 -I scripts/ci/check-claims-feed.py --self-test
    python3 -I scripts/ci/check-claims-feed.py --coverage <f> --issues <f> --root <dir>
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import pathlib
import sys
import tempfile

VERDICTS = ("PROVEN", "FALSE", "UNPROVEN", "MISSING", "HONEST-EMPTY")
DEFAULT_ROOT = pathlib.Path(__file__).resolve().parents[2]
DEFAULT_COVERAGE = pathlib.PurePosixPath("docs/design/data/coverage.json")
DEFAULT_ISSUES = pathlib.PurePosixPath("docs/design/data/issues.json")
DEFAULT_LEDGER = pathlib.PurePosixPath("docs/evidence/claims.json")
DEFAULT_MAP = pathlib.PurePosixPath("scripts/claims/remediation-map.json")


def load_builder(root: pathlib.Path):
    path = root / "scripts" / "build-coverage.py"
    spec = importlib.util.spec_from_file_location("build_coverage_2495", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def read_json(path: pathlib.Path) -> object:
    return json.loads(path.read_text(encoding="utf-8"))


def normalise_issue(value) -> str | None:
    if value is None:
        return None
    text = str(value).strip()
    if not text:
        return None
    digits = text.lstrip("#").strip()
    if not digits.isdigit():
        raise SystemExit(f"check-claims-feed: {value!r} is not an issue number")
    return f"#{int(digits)}"


def independent_counts(rows: list[dict]) -> dict[str, dict]:
    counts: dict[str, dict] = {}
    for row in rows:
        if not isinstance(row, dict) or not row.get("id"):
            continue
        kind = row.get("kind")
        verdict = row.get("verdict") or "UNPROVEN"
        entry = counts.setdefault(
            kind, {name: 0 for name in VERDICTS} | {"total": 0}
        )
        entry[verdict] = entry.get(verdict, 0) + 1
        entry["total"] += 1
    return counts


def open_unit_problem(issues: dict[int, dict], number: int) -> str | None:
    issue = issues.get(number)
    if issue is None:
        return f"#{number} is absent from issues.json"
    if issue.get("state") != "OPEN":
        return f"#{number} is {issue.get('state')}, not OPEN"
    if "unit" not in {label.get("name") for label in issue.get("labels", [])}:
        return f"#{number} carries no unit label"
    return None


def check(root: pathlib.Path) -> None:
    # The builder always lives with the checker; `root` carries the data (a fixture or the repo).
    builder = load_builder(DEFAULT_ROOT)
    ledger = read_json(root / DEFAULT_LEDGER)
    mapping = read_json(root / DEFAULT_MAP) if (root / DEFAULT_MAP).exists() else {}
    issues_document = read_json(root / DEFAULT_ISSUES)
    issues = {issue["number"]: issue for issue in issues_document["issues"]}
    coverage = read_json(root / DEFAULT_COVERAGE)

    feed = coverage.get("claims")
    assert isinstance(feed, dict), "coverage.json carries no claims feed"
    assert feed.get("schema") == "claims-feed/v1", feed.get("schema")

    # 1. The feed is the production builder's output for this ledger — same sha, counts, rows.
    fresh = builder.claims_feed(root)
    if fresh != feed:
        differing = [key for key in fresh if fresh.get(key) != feed.get(key)]
        raise SystemExit(
            f"check-claims-feed: the feed is stale against the ledger (differs in {differing}); "
            "regenerate with `python3 scripts/build-coverage.py`"
        )

    # 2. The counts equal an independent tally of the ledger (not the builder's own count).
    rows = [
        row
        for row in ledger.get("rows", [])
        if isinstance(row, dict) and row.get("id")
    ]
    tally = independent_counts(rows)
    assert set(feed["counts"]) == set(tally), (
        f"counts cover {sorted(feed['counts'])} but the ledger has {sorted(tally)}"
    )
    for kind, expected in tally.items():
        entry = feed["counts"][kind]
        for verdict in VERDICTS:
            assert entry.get(verdict, 0) == expected.get(verdict, 0), (
                f"{kind} {verdict}: feed {entry.get(verdict, 0)} ledger {expected.get(verdict, 0)}"
            )
        assert entry.get("total") == expected["total"], (
            f"{kind} total: feed {entry.get('total')} ledger {expected['total']}"
        )
        assert entry.get("issue") == normalise_issue(
            (mapping.get("by_kind") or {}).get(kind)
        ), f"{kind} claim-issue disagrees with the class map"

    # 3. rows is exactly the non-PROVEN set, with the resolution order applied per row.
    non_proven = {row["id"]: row for row in rows if row.get("verdict") != "PROVEN"}
    feed_ids = [row["id"] for row in feed["rows"]]
    assert len(feed_ids) == len(set(feed_ids)), "the claims feed repeats a row id"
    assert set(feed_ids) == set(non_proven), (
        "the claims feed is not exactly the non-PROVEN ledger rows: "
        f"missing={sorted(set(non_proven) - set(feed_ids))} extra={sorted(set(feed_ids) - set(non_proven))}"
    )
    for row in feed["rows"]:
        source = non_proven[row["id"]]
        assert row["issue"], f"{row['id']} is {row['verdict']} with no owning issue"
        expected = builder.resolve_row_issue(source, mapping, issues)
        assert row["issue"] == expected, (
            f"{row['id']} resolved to {row['issue']}, expected {expected}"
        )

    # 4. every resolved issue is an OPEN unit in the committed registry.
    resolved = {int(entry["issue"].lstrip("#")) for entry in feed["counts"].values() if entry.get("issue")}
    resolved |= {int(row["issue"].lstrip("#")) for row in feed["rows"]}
    problems = [
        problem
        for number in sorted(resolved)
        if (problem := open_unit_problem(issues, number)) is not None
    ]
    if problems:
        raise SystemExit("check-claims-feed: " + "; ".join(problems))

    total_rows = sum(entry["total"] for entry in feed["counts"].values())
    print(
        f"check-claims-feed: {total_rows} ledger rows, {len(feed['rows'])} gaps, "
        f"{len(resolved)} owning issue(s) resolve OPEN unit "
        f"({', '.join(sorted(feed['counts']))})"
    )


def self_test() -> None:
    """P1.2 precedence and the refusals, on a fixture root with no network."""
    builder = load_builder(DEFAULT_ROOT)
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        (root / "docs/evidence").mkdir(parents=True)
        (root / "docs/design/data").mkdir(parents=True)
        (root / "scripts/claims").mkdir(parents=True)

        rows = [
            {
                "id": "output-category:alpha",
                "kind": "output-category",
                "subject": "alpha",
                "title": "5 alpha outputs",
                "category": "alpha",
                "verdict": "UNPROVEN",
                "reason": "sample not fully proven",
                "remediation_issue": "#2414",
                "evidence": {"detail": {"sample": {"size": 5, "proven": 2}}},
            },
            {
                "id": "output:one",
                "kind": "output",
                "title": "one",
                "verdict": "UNPROVEN",
                "reason": "no probe",
                "remediation_issue": None,
            },
            {
                "id": "output:two",
                "kind": "output",
                "title": "two",
                "verdict": "PROVEN",
                "remediation_issue": None,
            },
        ]
        (root / DEFAULT_LEDGER).write_text(json.dumps({"schema": "claims/v1", "rows": rows}))
        (root / DEFAULT_MAP).write_text(
            json.dumps(
                {
                    "version": 1,
                    "by_kind": {"output": "#2414", "output-category": "#9999"},
                    "by_kind_verdict": {},
                }
            )
        )
        issues = {
            "issues": [
                {"number": 2414, "state": "OPEN", "labels": [{"name": "unit"}]},
                {"number": 9999, "state": "OPEN", "labels": [{"name": "unit"}]},
            ]
        }
        (root / DEFAULT_ISSUES).write_text(json.dumps(issues))

        feed = builder.claims_feed(root)
        by_id = {row["id"]: row for row in feed["rows"]}
        # P1.2: the row's own issue (#2414) beats its class default (#9999).
        assert by_id["output-category:alpha"]["issue"] == "#2414", by_id["output-category:alpha"]
        assert by_id["output:one"]["issue"] == "#2414", by_id["output:one"]
        assert "output:two" not in by_id, "a PROVEN row must not be a gap"
        assert by_id["output-category:alpha"]["sample"] == {"size": 5, "proven": 2}
        assert feed["counts"]["output"]["PROVEN"] == 1 and feed["counts"]["output"]["total"] == 2

        (root / DEFAULT_COVERAGE).write_text(json.dumps({"claims": feed}))
        check(root)  # the clean fixture passes

        # A per-row issue the registry shows CLOSED no longer owns the gap — a closed issue cannot
        # finish an open gap, so the class's live unit takes over. #2414 closed => the category
        # row falls back to #9999 (open), while output:one's class default IS #2414, which is now
        # closed, so the open-check refuses it.
        (root / DEFAULT_ISSUES).write_text(
            json.dumps(
                {
                    "issues": [
                        {"number": 2414, "state": "CLOSED", "labels": [{"name": "unit"}]},
                        {"number": 9999, "state": "OPEN", "labels": [{"name": "unit"}]},
                    ]
                }
            )
        )
        fallback = builder.claims_feed(root)
        fallback_by_id = {row["id"]: row for row in fallback["rows"]}
        assert fallback_by_id["output-category:alpha"]["issue"] == "#9999", fallback_by_id[
            "output-category:alpha"
        ]
        assert fallback_by_id["output:one"]["issue"] == "#2414", fallback_by_id["output:one"]
        (root / DEFAULT_COVERAGE).write_text(json.dumps({"claims": fallback}))
        try:
            check(root)
        except SystemExit as error:
            assert "#2414 is CLOSED" in str(error), error
        else:  # pragma: no cover - the fixture must refuse
            raise AssertionError("a closed resolved issue must be refused")
        (root / DEFAULT_COVERAGE).write_text(json.dumps({"claims": feed}))
        (root / DEFAULT_ISSUES).write_text(json.dumps(issues))

        # A non-PROVEN row that resolves to nothing fails the build, named.
        rows.append({"id": "screen:orphan", "kind": "screen", "verdict": "UNPROVEN"})
        (root / DEFAULT_LEDGER).write_text(json.dumps({"schema": "claims/v1", "rows": rows}))
        try:
            builder.claims_feed(root)
        except SystemExit as error:
            assert "screen:orphan" in str(error) and "resolves to no issue" in str(error), error
        else:  # pragma: no cover - the fixture must refuse
            raise AssertionError("an unresolved non-PROVEN row must fail the build")

        # A stale feed (counts disagree with the ledger) is refused by the checker.
        rows.pop()
        changed = [dict(row) for row in rows]
        for row in changed:
            if row["id"] == "output:one":
                row["verdict"] = "PROVEN"
        (root / DEFAULT_LEDGER).write_text(
            json.dumps({"schema": "claims/v1", "rows": changed})
        )
        try:
            check(root)
        except SystemExit as error:
            assert "stale against the ledger" in str(error), error
        else:  # pragma: no cover - the fixture must refuse
            raise AssertionError("a stale feed must be refused")

    print(
        "check-claims-feed: self-test OK — a row's own issue beats its class default (P1.2); "
        "a closed owner, an unresolved row and a stale feed are each refused"
    )


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", default=DEFAULT_ROOT, type=pathlib.Path)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return
    check(pathlib.Path(args.root).resolve())


if __name__ == "__main__":
    main()
