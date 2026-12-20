#!/usr/bin/env python3
# @verify=T0-REC.1 @verify=T0-REC.2 @verify=T0-REC.3
"""Acceptance for T0-REC.1..3 — the regenerated records and their generators (#3130).

    python3 -I scripts/ci/tests/test_record_generators.py [T0-REC.1|T0-REC.2|T0-REC.3]

With no scenario argument every scenario runs. Each scenario exits 0 on pass and 1 on failure,
naming the refused/expected subject.
"""

from __future__ import annotations

import copy
import importlib.util
import json
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def load(name: str, relative: str):
    path = ROOT / relative
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise SystemExit(f"cannot load {path}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def check(condition: bool, message: str) -> None:
    if not condition:
        raise AssertionError(message)


NO_ITEM_PREFIX = re.compile(r"^(?:none\b|no open items\b)", re.IGNORECASE)


def scenario_rec1() -> None:
    """T0-REC.1 — closure open items deduped case-insensitively; None. sections dropped."""
    module = load("closure_open_items", "scripts/closure-open-items.py")

    # A section that says None. and then explains no open items is zero items.
    check(
        module.extract_items(
            "<p>None.</p><p>No open items are recorded against the S05 closure: all gates pass.</p>"
        )
        == [],
        "a None. section with an explanatory paragraph yielded an item",
    )
    check(
        module.extract_items("<p>None owned by T3. The B3 benefit waits on T6.</p>") == [],
        "a prose no-open-items statement yielded an item",
    )
    check(
        bool(module.extract_items("<p>None.</p><p>1. one leftover</p>")),
        "a None. statement followed by a numbered item must keep the item",
    )
    # Items are deduplicated case-insensitively within a section.
    items = module.extract_items(
        "<ol><li>Alpha item</li><li>alpha ITEM</li><li>Beta item</li></ol>"
    )
    check(
        [item.lower() for item in items] == ["alpha item", "beta item"],
        f"case-insensitive dedupe in a section failed: {items!r}",
    )

    with tempfile.TemporaryDirectory() as tmp:
        outputs = Path(tmp) / "docs"
        outputs.mkdir(parents=True)

        def write_review(review_id: str, heading: str, body: str) -> None:
            (outputs / f"output-{review_id}.html").write_text(
                '<!doctype html><html><body><main class="doc-body" '
                'data-provenance-kind="closure-review"><h1>' + heading + "</h1>"
                "<h2>Open items</h2>" + body + "</main></body></html>",
                encoding="utf-8",
            )

        write_review("one", "Closure Review — One", "<ol><li>Alpha #1</li><li>Beta #1</li></ol>")
        write_review("two", "Closure Review — Two", "<ol><li>ALPHA #1</li><li>Gamma #1</li></ol>")
        newer: list[str] = []
        for index in range(16):
            review_id = f"new-{index:02d}"
            newer.append(f"output-{review_id}")
            write_review(
                review_id,
                f"Closure Review — Newer {index:02d}",
                "<p>None.</p><p>No open items are recorded against this closure.</p>",
            )
        # #3042: a cited `issue:#N` carrier must be OPEN in the issue list; the fixture cites
        # #1, so supply it as OPEN. No committed ledger is supplied (None).
        issues_path = Path(tmp) / "issues.json"
        issues_path.write_text(
            json.dumps([{"number": 1, "state": "OPEN", "body": ""}]),
            encoding="utf-8",
        )
        seed, uncarried = module.build_seed(str(outputs), str(issues_path), None)
        check(not uncarried, f"the fixture build left items uncarried: {uncarried!r}")
        by_review = {row["review"]: row for row in seed["reviews"]}
        check(
            all(review_id in by_review for review_id in newer),
            "the 16 newer None. reviews are missing from the rebuilt ledger",
        )
        all_texts = [item["text"].strip().lower() for row in seed["reviews"] for item in row["items"]]
        check(
            len(all_texts) == len(set(all_texts)),
            f"the rebuilt ledger carries duplicate items: {all_texts!r}",
        )
        check(
            not any(NO_ITEM_PREFIX.match(text) for text in all_texts),
            f"the rebuilt ledger carries a None. item: {all_texts!r}",
        )
        check(
            all(not row["items"] for row in seed["reviews"] if row["review"] in newer),
            "a newer None. review still carries an item",
        )

    ledger = json.loads((ROOT / "docs/evidence/closure-open-items.json").read_text(encoding="utf-8"))
    reviews = ledger["reviews"]
    ids = [row["review"] for row in reviews]
    check(len(ids) == len(set(ids)), "the committed ledger repeats a review row")
    check(len(ids) >= 133, f"the committed ledger carries {len(ids)} reviews, expected every current review (133)")
    texts = [item["text"].strip().lower() for row in reviews for item in row["items"]]
    check(len(texts) == len(set(texts)), f"the committed ledger carries duplicate items ({len(texts)} total, {len(set(texts))} distinct)")
    check(
        not any(NO_ITEM_PREFIX.match(text) for text in texts),
        "the committed ledger still carries a None. / no-open-items entry: "
        + repr(next((text for text in texts if NO_ITEM_PREFIX.match(text)), "")),
    )
    check(
        any(not row["items"] for row in reviews),
        "no None. review is present with its empty item list",
    )
    print(f"ok: T0-REC.1 closure ledger — {len(ids)} reviews, {len(texts)} distinct items")


def scenario_rec2() -> None:
    """T0-REC.2 — v2 coverage sees every served action and requires the V2 table shape."""
    module = load("build_v2_coverage", "scripts/build-v2-coverage.py")
    names = set(module.action_names())
    for action in (
        "produce.asset",
        "tools.call",
        "tools.resume",
        "queues.position",
        "queues.working_set",
        "queues.team",
    ):
        check(action in names, f"action_names() missed the served action {action}")

    def verdict(sql: str) -> tuple[str, list[str]]:
        return module.table_verdict("alpha", sql)

    bare = verdict("CREATE TABLE alpha (id uuid PRIMARY KEY, tenant_id uuid);")
    check(bare[0] != "exists", f"a bare CREATE TABLE was reported exists: {bare!r}")
    bare_id = verdict("CREATE TABLE alpha (id uuid);")
    check(bare_id[0] != "exists", f"a one-column CREATE TABLE was reported exists: {bare_id!r}")
    rls = verdict(
        "CREATE TABLE alpha (id uuid PRIMARY KEY);"
        "ALTER TABLE alpha ENABLE ROW LEVEL SECURITY;"
        "ALTER TABLE alpha FORCE ROW LEVEL SECURITY;"
    )
    check(rls[0] != "exists", f"RLS-only ALTERs were read as the V2 shape: {rls!r}")
    proper = verdict(
        "CREATE TABLE alpha (id uuid PRIMARY KEY, tenant_id uuid, key text NOT NULL, "
        "name text NOT NULL DEFAULT '');"
        "ALTER TABLE alpha ENABLE ROW LEVEL SECURITY;"
    )
    check(proper[0] == "exists", f"a V2-shaped table was not exists: {proper!r}")
    altered = verdict(
        "CREATE TABLE alpha (id uuid PRIMARY KEY, tenant_id uuid);"
        "ALTER TABLE alpha ADD COLUMN name text NOT NULL;"
    )
    check(altered[0] == "exists", f"a table shaped by ALTER ADD COLUMN was not exists: {altered!r}")
    drift = verdict(
        "CREATE TABLE alpha (id uuid PRIMARY KEY, tenant_id uuid, name text NOT NULL);"
        "ALTER TABLE alpha DROP COLUMN name;"
    )
    check(drift[0] != "exists", f"a table whose V2 column was dropped was reported exists: {drift!r}")

    document = json.loads((ROOT / "docs/evidence/v2-coverage.json").read_text(encoding="utf-8"))
    for row in document["rows"]:
        if row["kind"] != "actions":
            continue
        missing = " ".join(line for line in row["evidence"] if "missing" in line)
        for action in ("produce.asset", "tools.call", "queues."):
            check(
                action not in missing,
                f"{row['id']} still reports {action} missing: {missing}",
            )
    production = next(row for row in document["rows"] if row["id"] == "actions:production")
    check(
        "produce.asset" not in " ".join(
            line for line in production["evidence"] if "missing" in line
        ),
        f"actions:production still names produce.asset as missing: {production['evidence']!r}",
    )
    queues = next(row for row in document["rows"] if row["id"] == "actions:queues")
    check(
        queues["verdict"] == "exists" and "queues.position" in " ".join(queues["evidence"]),
        f"actions:queues lost its served queues.* actions: {queues!r}",
    )
    print("ok: T0-REC.2 v2 coverage — served action spellings seen and the V2 table shape checked")


def scenario_rec3() -> None:
    """T0-REC.3 — standards evidence counts only approved current rows."""
    module = load("generate_standards", "scripts/generate-standards.py")

    snap = {
        "msp": {
            "benefit_profiles": [
                {"id": "b-draft", "reference": "B-LOOP", "status": "draft", "title": "draft"},
                {"id": "b-active", "reference": "B1", "status": "active", "title": "approved"},
                {"id": "b-realized", "reference": "B2", "status": "realized", "title": "realized"},
            ]
        }
    }
    source = {
        "kind": "rows",
        "file": "msp.json",
        "pointer": "/benefit_profiles",
        "match": {"reference": "$subject_key"},
    }
    draft_subject = {"kind": "benefit", "id": "b-draft", "key": "B-LOOP", "programme_id": "pg"}
    approved_subject = {"kind": "benefit", "id": "b-active", "key": "B1", "programme_id": "pg"}
    check(
        module.rows_for(snap, source, draft_subject, "benefit-evaluation", None) == [],
        "a draft benefit profile was accepted as a row",
    )
    approved = module.rows_for(snap, source, approved_subject, "benefit-evaluation", None)
    check(len(approved) == 1 and approved[0]["status"] == "active", f"an active row was not accepted: {approved!r}")

    arch = {
        "architecture": {
            "profiles": [{"artifact_requirements": {"a": {"psa": ["stakeholder_map"]}}}],
            "standard": [{"key": "stakeholder_map", "name": "Stakeholder Map", "phase_code": "a"}],
            "artifacts": [
                {"id": "a-draft", "artifact_kind": "stakeholder_map", "phase_code": "a", "status": "draft"},
                {"id": "a-super", "artifact_kind": "stakeholder_map", "phase_code": "a", "status": "superseded"},
                {"id": "a-ok", "artifact_kind": "stakeholder_map", "phase_code": "a", "status": "approved"},
            ],
        }
    }
    rows = module.computed_rows(
        "phase_artefacts",
        {"phase": "a"},
        arch,
        {"kind": "phase", "id": "p1:a", "project_id": "p1", "phase": "a"},
        {},
    )
    check(
        len(rows) == 1 and rows[0]["evidence"] == 1,
        f"phase_artefacts counted draft/superseded artefacts: {rows!r}",
    )
    arch["architecture"]["artifacts"] = [
        {"id": "a-draft", "artifact_kind": "stakeholder_map", "phase_code": "a", "status": "draft"},
        {"id": "a-super", "artifact_kind": "stakeholder_map", "phase_code": "a", "status": "superseded"},
    ]
    rows = module.computed_rows(
        "phase_artefacts",
        {"phase": "a"},
        arch,
        {"kind": "phase", "id": "p1:a", "project_id": "p1", "phase": "a"},
        {},
    )
    check(rows == [], f"phase_artefacts counted only superseded/draft artefacts: {rows!r}")

    with tempfile.TemporaryDirectory() as tmp:
        outputs = Path(tmp)
        template = {"sources": {"Waivers": [{"kind": "computed", "name": "waiver_status"}]}}
        subject = {"kind": "project", "id": "p1", "project_id": "p1"}
        section = module.resolve_section(
            "Waivers", template, "compliance-review", subject,
            {"architecture": {"waivers": []}}, outputs, {"pg": {"p1"}},
        )
        check(
            section["status"] != "evidenced",
            f"the explicit None recorded — 0 waivers row evidenced the section: {section!r}",
        )
        waived = {
            "architecture": {
                "waivers": [{
                    "id": "w1", "project_id": "p1", "reason": "legacy",
                    "reassess_at": "2026-12-15", "status": "active",
                }]
            }
        }
        section = module.resolve_section(
            "Waivers", template, "compliance-review", subject, waived, outputs, {"pg": {"p1"}},
        )
        check(section["status"] == "evidenced", f"a recorded waiver did not evidence the section: {section!r}")

    std = json.loads((ROOT / "seed/output-standard.json").read_text(encoding="utf-8"))
    fixture = module.self_test_fixture()
    snap = copy.deepcopy(fixture)
    snap["msp"]["benefit_profiles"] = [{
        "id": "b-loop", "reference": "B-LOOP", "status": "draft",
        "description": "The loop", "baseline": {"value": 10}, "target": {"value": 15},
    }]
    snap["msp"]["benefit_transitions"] = [{
        "id": "tr1", "benefit_id": "b-loop", "baseline_value": 10, "post_value": 14,
    }]
    with tempfile.TemporaryDirectory() as tmp:
        outputs = Path(tmp)
        instances, _ = module.build_instances(std, snap, outputs)
        artefact = next(
            (row for row in instances if row["id"] == "std-msp-benefit-evaluation-b-loop"), None
        )
        check(artefact is not None, "the benefit-evaluation artefact for B-LOOP is absent")
        sections = {section["heading"]: section for section in artefact["sections"]}
        check(
            sections["Baseline and target"]["status"] != "evidenced"
            and sections["Measurement method"]["status"] != "evidenced",
            f"a draft benefit profile evidenced the benefit-evaluation standard: {sections!r}",
        )
        check(artefact["status"] != "evidenced", f"the draft benefit-evaluation artefact is evidenced: {artefact['status']}")

        snap["msp"]["benefit_profiles"][0]["status"] = "active"
        instances, _ = module.build_instances(std, snap, outputs)
        artefact = next(
            row for row in instances if row["id"] == "std-msp-benefit-evaluation-b-loop"
        )
        check(
            artefact["status"] == "evidenced",
            f"an approved benefit profile did not evidence the benefit-evaluation standard: {artefact['sections']!r}",
        )
    print("ok: T0-REC.3 standards evidence — draft rows and explicit-none rows refused, approved rows count")


SCENARIOS = {
    "T0-REC.1": scenario_rec1,
    "T0-REC.2": scenario_rec2,
    "T0-REC.3": scenario_rec3,
}


def main(argv: list[str]) -> int:
    selected = argv[0] if argv else None
    if selected is not None and selected not in SCENARIOS:
        print(f"usage: {argv[0] if argv else 'test_record_generators.py'} [{'|'.join(SCENARIOS)}]", file=sys.stderr)
        return 2
    failures = 0
    for name, fn in SCENARIOS.items():
        if selected is not None and name != selected:
            continue
        try:
            fn()
        except AssertionError as error:
            print(f"FAIL: {name}: {error}", file=sys.stderr)
            failures += 1
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
