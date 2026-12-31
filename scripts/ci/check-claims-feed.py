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
* `rows` is exactly the set of non-PROVEN ledger rows (ids preserved) and `proven` is exactly
  the PROVEN rows as `{id, kind}` — together they cover every ledger row once (nothing dropped);
* every row carries `recorded_issue` (its own pointer) and `issue_overridden`, true only when a
  recorded issue the registry shows CLOSED yielded to the class's live unit; the feed still
  records the override visibly, but the check refuses any non-PROVEN row whose recorded owner is
  null, absent, CLOSED, or overridden — a gap must name an OPEN unit itself (#3043);
* every row's issue follows the resolution order — its own `remediation_issue` wins, else the
  class map's verdict-specific row, else its kind default — unless the registry shows that
  per-row issue CLOSED, when the class's live unit takes over (a closed issue cannot finish an
  open gap); a non-PROVEN row that resolves to nothing fails the build, named (P1.1);
* every resolved issue is an OPEN `unit` in the snapshot's embedded `issue_registry`
  (programme.json, P1.1). A gap whose owner is absent, closed or carries no unit label is not
  owned, and the refusal names the row.

`--self-test` proves P1.2 on fixtures (a row's own issue beats its class default) and the
refusals (a closed, absent or unowned recorded issue, an unresolved row and a stale feed),
with no network.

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
DEFAULT_PROGRAMME = pathlib.PurePosixPath("docs/design/data/programme.json")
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
        return f"#{number} is absent from the snapshot issue_registry"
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
    programme_path = root / DEFAULT_PROGRAMME
    issues: dict[int, dict] | None = None
    if programme_path.exists():
        programme_doc = read_json(programme_path)
        registry = programme_doc.get("issue_registry") if isinstance(programme_doc, dict) else None
        rows = registry.get("issues") if isinstance(registry, dict) else None
        if isinstance(rows, list):
            issues = {issue["number"]: issue for issue in rows}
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

    # 3. rows is exactly the non-PROVEN set, proven exactly the PROVEN set, and together they
    #    publish every ledger row once (nothing dropped); counts PROVEN agrees with the list.
    non_proven = {row["id"]: row for row in rows if row.get("verdict") != "PROVEN"}
    proven = {row["id"]: row for row in rows if row.get("verdict") == "PROVEN"}
    feed_ids = [row["id"] for row in feed["rows"]]
    proven_ids = [row["id"] for row in feed["proven"]]
    assert len(feed_ids) == len(set(feed_ids)), "the claims feed repeats a row id"
    assert len(proven_ids) == len(set(proven_ids)), "the proven list repeats a row id"
    assert set(feed_ids) == set(non_proven), (
        "the claims feed is not exactly the non-PROVEN ledger rows: "
        f"missing={sorted(set(non_proven) - set(feed_ids))} extra={sorted(set(feed_ids) - set(non_proven))}"
    )
    assert set(proven_ids) == set(proven), (
        "the proven list is not exactly the PROVEN ledger rows: "
        f"missing={sorted(set(proven) - set(proven_ids))} extra={sorted(set(proven_ids) - set(proven))}"
    )
    assert set(feed_ids) | set(proven_ids) == {row["id"] for row in rows}, (
        "the feed drops a ledger row: rows + proven must cover every ledger id"
    )
    assert not (set(feed_ids) & set(proven_ids)), "a row is both a gap and proven"
    for kind, entry in feed["counts"].items():
        listed = sum(1 for row in feed["proven"] if row.get("kind") == kind)
        assert entry.get("PROVEN", 0) == listed, (
            f"{kind}: counts PROVEN {entry.get('PROVEN', 0)} != proven list {listed}"
        )

    # 4. the resolution order and the visible override: the recorded issue is preserved, and
    #    `issue_overridden` is true exactly when a recorded (CLOSED) issue yielded to the class
    #    unit. #3043: a non-PROVEN row must itself name an OPEN unit in the registry — a null,
    #    absent, CLOSED or overridden recorded owner is refused, naming the row and the issue.
    for row in feed["rows"]:
        source = non_proven[row["id"]]
        assert row["issue"], f"{row['id']} is {row['verdict']} with no owning issue"
        recorded = normalise_issue(source.get("remediation_issue"))
        assert row.get("recorded_issue") == recorded, (
            f"{row['id']}: recorded_issue {row.get('recorded_issue')} != ledger {recorded}"
        )
        if recorded is None:
            raise SystemExit(
                f"check-claims-feed: {row['id']} is {row['verdict']} and names no owning issue; "
                "a non-PROVEN row must name an OPEN unit"
            )
        known = issues.get(int(recorded.lstrip("#"))) if issues is not None else None
        expected = builder.resolve_row_issue(source, mapping, issues or {})
        assert row["issue"] == expected, (
            f"{row['id']} resolved to {row['issue']}, expected {expected}"
        )
        was_overridden = recorded is not None and expected != recorded
        assert bool(row.get("issue_overridden")) == was_overridden, (
            f"{row['id']}: issue_overridden {row.get('issue_overridden')} != {was_overridden}"
        )
        if was_overridden:
            assert row["issue"] == builder.resolve_kind_issue(
                mapping, source.get("kind"), source.get("verdict")
            ), f"{row['id']} override did not fall back to its class default"
            state = known.get("state") if known is not None else "absent"
            raise SystemExit(
                f"check-claims-feed: {row['id']} is {row['verdict']} and names {state} issue "
                f"{recorded}; a non-PROVEN row must name an OPEN unit"
            )
        if issues is not None and known is not None and known.get("state") != "OPEN":
            raise SystemExit(
                f"check-claims-feed: {row['id']} is {row['verdict']} and names "
                f"{known.get('state')} issue {recorded}; a non-PROVEN row must name an OPEN unit"
            )

    # 5. every resolved issue is an OPEN unit in the committed registry, and a refusal names the
    #    row whose owner is absent, closed or carries no unit label.
    resolved: set[int] = set()
    problems: list[str] = []
    for row in feed["rows"]:
        number = int(row["issue"].lstrip("#"))
        resolved.add(number)
        if issues is not None:
            problem = open_unit_problem(issues, number)
            if problem is not None:
                problems.append(f"{row['id']} (issue {row['issue']}): {problem}")
    for kind, entry in feed["counts"].items():
        if not entry.get("issue"):
            continue
        number = int(entry["issue"].lstrip("#"))
        resolved.add(number)
        if issues is not None:
            problem = open_unit_problem(issues, number)
            if problem is not None:
                problems.append(f"{kind} counts issue {entry['issue']}: {problem}")
    if problems:
        raise SystemExit("check-claims-feed: " + "; ".join(problems))

    total_rows = sum(entry["total"] for entry in feed["counts"].values())
    print(
        f"check-claims-feed: {total_rows} ledger rows, {len(feed['rows'])} gaps, "
        f"{len(feed['proven'])} proven; every non-PROVEN row names an OPEN unit; "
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

        def put(name: pathlib.PurePosixPath, document: object) -> None:
            (root / name).write_text(json.dumps(document), encoding="utf-8")

        def build_and_write() -> dict:
            feed = builder.claims_feed(root)
            put(DEFAULT_COVERAGE, {"claims": feed})
            return feed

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
                "id": "output-category:beta",
                "kind": "output-category",
                "subject": "beta",
                "title": "1 beta outputs",
                "category": "beta",
                "verdict": "UNPROVEN",
                "reason": "member unproven",
                "remediation_issue": "#9999",
            },
            {
                "id": "output-category:gamma",
                "kind": "output-category",
                "subject": "gamma",
                "title": "3 gamma outputs",
                "category": "gamma",
                "verdict": "UNPROVEN",
                "reason": "no probe",
                "remediation_issue": "#9999",
            },
            {
                "id": "output:beta1",
                "kind": "output",
                "title": "beta member",
                "category": "beta",
                "verdict": "PROVEN",
                "remediation_issue": None,
            },
            {
                "id": "output:one",
                "kind": "output",
                "title": "one",
                "verdict": "UNPROVEN",
                "reason": "no probe",
                "remediation_issue": "#2414",
            },
            {
                "id": "output:two",
                "kind": "output",
                "title": "two",
                "verdict": "PROVEN",
                "remediation_issue": None,
            },
        ]
        put(DEFAULT_LEDGER, {"schema": "claims/v1", "rows": rows})
        put(
            DEFAULT_MAP,
            {
                "version": 1,
                "by_kind": {
                    "output": "#2414",
                    "output-category": "#9999",
                    "action": "#9997",
                },
                "by_kind_verdict": {},
            },
        )
        issues = {
            "issues": [
                {"number": 2414, "state": "OPEN", "labels": [{"name": "unit"}]},
                {"number": 9999, "state": "OPEN", "labels": [{"name": "unit"}]},
                {"number": 9997, "state": "OPEN", "labels": [{"name": "unit"}]},
                {"number": 9998, "state": "CLOSED", "labels": [{"name": "unit"}]},
            ]
        }
        put(DEFAULT_PROGRAMME, {"issue_registry": issues})

        feed = build_and_write()
        by_id = {row["id"]: row for row in feed["rows"]}
        # P1.2: an OPEN row issue (#2414) beats its class default (#9999).
        assert by_id["output-category:alpha"]["issue"] == "#2414", by_id["output-category:alpha"]
        assert by_id["output-category:alpha"]["recorded_issue"] == "#2414"
        assert by_id["output-category:alpha"]["issue_overridden"] is False
        assert by_id["output:one"]["issue"] == "#2414", by_id["output:one"]
        # Defect 1: PROVEN rows are published (not dropped) and counts agree per kind.
        proven = {row["id"] for row in feed["proven"]}
        assert proven == {"output:beta1", "output:two"}, proven
        assert feed["counts"]["output"]["PROVEN"] == len(feed["proven"]), feed["counts"]["output"]
        assert not (proven & set(by_id)), "a PROVEN row is also a gap"
        # Defect 3: evidence sample, derived ledger-members sample, and null — never {0,0}.
        assert by_id["output-category:alpha"]["sample"] == {
            "size": 5,
            "proven": 2,
            "source": "evidence",
        }, by_id["output-category:alpha"]["sample"]
        assert by_id["output-category:beta"]["sample"] == {
            "size": 1,
            "proven": 1,
            "source": "ledger members",
        }, by_id["output-category:beta"]["sample"]
        assert by_id["output-category:gamma"]["sample"] is None

        check(root)  # the clean fixture: every non-PROVEN row names an OPEN unit

        # A non-PROVEN row owned by a CLOSED issue: the builder still shows the visible override
        # to the class unit, and the checker REFUSES it naming the row and the closed issue.
        closed_rows = [dict(row) for row in rows] + [
            {
                "id": "action:closed",
                "kind": "action",
                "title": "closed pointer",
                "verdict": "UNPROVEN",
                "reason": "the named reminder unit closed",
                "remediation_issue": "#9998",
            }
        ]
        put(DEFAULT_LEDGER, {"schema": "claims/v1", "rows": closed_rows})
        closed_feed = build_and_write()
        closed_by_id = {row["id"]: row for row in closed_feed["rows"]}
        override = closed_by_id["action:closed"]
        assert override["issue"] == "#9997", override
        assert override["recorded_issue"] == "#9998", override
        assert override["issue_overridden"] is True, override
        try:
            check(root)
        except SystemExit as error:
            text = str(error)
            assert "action:closed" in text and "#9998" in text and "CLOSED" in text, text
        else:  # pragma: no cover - the fixture must refuse
            raise AssertionError("a CLOSED recorded owner must be refused")

        # A class default the registry shows CLOSED is refused naming its row too.
        put(DEFAULT_LEDGER, {"schema": "claims/v1", "rows": rows})
        put(
            DEFAULT_PROGRAMME,
            {
                "issue_registry": {"issues": [
                    {"number": 2414, "state": "CLOSED", "labels": [{"name": "unit"}]},
                    {"number": 9999, "state": "OPEN", "labels": [{"name": "unit"}]},
                    {"number": 9997, "state": "OPEN", "labels": [{"name": "unit"}]},
                    {"number": 9998, "state": "CLOSED", "labels": [{"name": "unit"}]},
                ]}
            },
        )
        closed_default_feed = build_and_write()
        closed_default_by_id = {row["id"]: row for row in closed_default_feed["rows"]}
        assert closed_default_by_id["output-category:alpha"]["issue"] == "#9999"
        assert closed_default_by_id["output-category:alpha"]["recorded_issue"] == "#2414"
        assert closed_default_by_id["output-category:alpha"]["issue_overridden"] is True
        try:
            check(root)
        except SystemExit as error:
            text = str(error)
            assert "output-category:alpha" in text and "#2414" in text and "CLOSED" in text, text
        else:  # pragma: no cover - the fixture must refuse
            raise AssertionError("a CLOSED resolved issue must be refused")
        put(DEFAULT_PROGRAMME, {"issue_registry": issues})

        # An ABSENT (not closed) recorded issue reds the gate naming the row and the issue.
        absent_rows = [dict(row) for row in rows]
        for row in absent_rows:
            if row["id"] == "output:one":
                row["remediation_issue"] = "#7777"
        put(DEFAULT_LEDGER, {"schema": "claims/v1", "rows": absent_rows})
        build_and_write()
        try:
            check(root)
        except SystemExit as error:
            text = str(error)
            assert "output:one" in text and "#7777" in text and "absent" in text, text
        else:  # pragma: no cover - the fixture must refuse
            raise AssertionError("an absent owning issue must be refused")

        # A non-PROVEN row with no recorded owner reds the gate naming the row.
        unowned_rows = [dict(row) for row in rows]
        for row in unowned_rows:
            if row["id"] == "output:one":
                row["remediation_issue"] = None
        put(DEFAULT_LEDGER, {"schema": "claims/v1", "rows": unowned_rows})
        build_and_write()
        try:
            check(root)
        except SystemExit as error:
            text = str(error)
            assert "output:one" in text and "no owning issue" in text, text
        else:  # pragma: no cover - the fixture must refuse
            raise AssertionError("a non-PROVEN row with no owner must be refused")

        # A non-PROVEN row that resolves to nothing fails the build, named.
        orphan_rows = rows + [{"id": "screen:orphan", "kind": "screen", "verdict": "UNPROVEN"}]
        put(DEFAULT_LEDGER, {"schema": "claims/v1", "rows": orphan_rows})
        try:
            builder.claims_feed(root)
        except SystemExit as error:
            assert "screen:orphan" in str(error) and "resolves to no issue" in str(error), error
        else:  # pragma: no cover - the fixture must refuse
            raise AssertionError("an unresolved non-PROVEN row must fail the build")

        # A stale feed (the ledger moved) is refused by the checker.
        put(DEFAULT_LEDGER, {"schema": "claims/v1", "rows": rows})
        build_and_write()
        stale_rows = [dict(row) for row in rows]
        for row in stale_rows:
            if row["id"] == "output:one":
                row["verdict"] = "PROVEN"
        put(DEFAULT_LEDGER, {"schema": "claims/v1", "rows": stale_rows})
        try:
            check(root)
        except SystemExit as error:
            assert "stale against the ledger" in str(error), error
        else:  # pragma: no cover - the fixture must refuse
            raise AssertionError("a stale feed must be refused")

    print(
        "check-claims-feed: self-test OK — an OPEN row issue beats its class default (P1.2); a "
        "CLOSED or absent recorded issue is refused, named; PROVEN rows are published; a "
        "category sample is evidence/members/null; an unresolved row and a stale feed are each "
        "refused"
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
