"""The #2581 conformance audit: corpus, verdicts and typed publication.

Three `@verify` scenarios:

- `AUDIT-CORPUS` — the 44 AS documents parse to 177 scenarios with unique verify ids and their
  Verification commands; a second write is byte-identical and a hand edit fails `--check`.
- `AUDIT-VERDICTS` — every corpus scenario has exactly one verdict with its evidence; each
  `contradicted` verdict carries a witness that fails at the head, each `unimplemented` verdict
  an absence command that reproduces, and `bash proof/scripts/audit-witnesses.sh` passes.
- `AUDIT-PUBLISH` — the extraction index merges the audit's `conformance.json` rows into `gaps`
  with `{verify, reason, kind, source, evidence}`, never shadows an extraction, remains
  byte-deterministic and fails `--check` on a hand edit.

Run directly (`python3 scripts/proof/tests/test_conformance.py`) or under pytest.
"""

from __future__ import annotations

import importlib.util
import json
import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts" / "proof"))

CLASSES = ("proven", "extraction-wall", "unimplemented", "contradicted", "spec-mismatch")


def _load(name: str, relative: str):
    path = ROOT / relative
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


corpus = _load("conformance_corpus", "scripts/proof/conformance-corpus.py")
ei = _load("extraction_index", "scripts/proof/extraction-index.py")
result = _load("conformance_result", "scripts/proof/conformance-result.py")


def _fixture_doc(root: pathlib.Path, name: str, verify: str, command: str = "cargo test") -> None:
    path = root / corpus.SERVICE_DIR / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        "---\ndocument: architecture/services/AS-99-x\n---\n\n"
        "# AS-99 — Example\n\n## Gherkin acceptance\n\n"
        "```gherkin\n"
        "Feature: Example service\n"
        "  # source: capability-model.md\n\n"
        f"  @verify={verify}\n"
        "  Scenario: one example\n"
        "    Given a condition\n"
        "    When an action is invoked\n"
        "    Then the outcome holds\n"
        "    And a secondary outcome holds\n"
        "```\n\n"
        "## Verification\n\n"
        "| @verify | Verify |\n|---|---|\n"
        f"| `{verify}` | `{command}` |\n",
        encoding="utf-8",
    )


# ── AUDIT-CORPUS ────────────────────────────────────────────────────────────────────────────


def test_corpus_is_177_unique_scenarios_with_their_verification_commands():
    """@verify=AUDIT-CORPUS — every AS scenario parsed once with its Verify command."""
    document = corpus.build(ROOT)
    assert document["schema"] == corpus.SCHEMA
    assert document["source_count"] == 44, "the 44 service architecture documents"
    assert document["scenario_count"] == 177, "177 @verify=svc-* scenarios"
    rows = document["scenarios"]
    assert len(rows) == 177
    ids = [row["verify"] for row in rows]
    assert len(set(ids)) == 177, "verify ids are unique"
    assert all(verify.startswith("svc-") for verify in ids)

    for row in rows:
        assert row["service"].startswith("AS-")
        assert row["feature"], row["verify"]
        assert row["scenario"], row["verify"]
        assert row["verification"], f"{row['verify']} has a Verify command"
        assert row["source"].startswith("docs/plans/architecture/services/AS-")
        assert len(row["source_sha256"]) == 64
        kinds = [step["kind"] for step in row["steps"]]
        assert "Given" in kinds and "When" in kinds and "Then" in kinds, row["verify"]

    # Both command forms of the Verification cell survive: a backticked cargo command, and a
    # backticked bash harness command.
    by_id = {row["verify"]: row for row in rows}
    assert by_id["svc-10.1"]["verification"] == "cargo test -p conveyor-actions --test integration board"
    assert by_id["svc-31.1"]["verification"] == (
        "cargo test -p conveyor-actions --test integration "
        "campaign_lead::a_brief_writes_one_campaign_and_one_typed_lead"
    )
    assert by_id["svc-04.3"]["verification"] == "bash scripts/ci/tests/arch_benefits_trace.sh CU5.2"

    # Every source sha256 is the digest of the document on disk at the lane head.
    for source in document["sources"]:
        data = (ROOT / source["path"]).read_bytes()
        assert source["sha256"] == corpus._sha256(data), source["path"]
        assert source["scenarios"] >= 4


def test_corpus_write_is_deterministic_and_check_refuses_hand_edits():
    """@verify=AUDIT-CORPUS — a second run is byte-identical; a hand edit fails `--check`."""
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        _fixture_doc(root, "AS-99-example.md", "svc-99.1")
        out = root / corpus.OUTPUT

        first, document = corpus.write(root)
        second, _ = corpus.write(root)
        assert first == second, "two writes are byte-identical"
        assert document["scenario_count"] == 1
        assert corpus.check(root) == (True, "current")

        out.write_bytes(out.read_bytes().replace(b"one example", b"hand edited"))
        assert corpus.check(root) == (False, "stale")

        out.unlink()
        assert corpus.check(root) == (False, "absent")

        ok, reason = corpus.check(ROOT)
        assert ok and reason == "current", "the committed corpus matches the documents"

    # A document whose scenario lacks a Verification row is a parse error, not a silent drop.
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        _fixture_doc(root, "AS-99-example.md", "svc-99.1")
        doc = root / corpus.SERVICE_DIR / "AS-99-example.md"
        doc.write_text(doc.read_text().replace("| `svc-99.1` | `cargo test` |", ""), encoding="utf-8")
        try:
            corpus.build(root)
        except ValueError as error:
            assert "without a Verification row" in str(error)
        else:
            raise AssertionError("a scenario without a Verification row must fail")


# ── AUDIT-VERDICTS ──────────────────────────────────────────────────────────────────────────


def _verdicts() -> dict:
    return json.loads((ROOT / "proof/audit/verdicts.json").read_text(encoding="utf-8"))


def _conformance() -> dict:
    return json.loads((ROOT / "proof/audit/conformance.json").read_text(encoding="utf-8"))


def test_every_scenario_has_one_evidence_backed_verdict():
    """@verify=AUDIT-VERDICTS — one verdict per scenario; defects carry witnesses."""
    corpus_doc = corpus.build(ROOT)
    verdict_doc = _verdicts()
    rows = verdict_doc["verdicts"]
    corpus_ids = [row["verify"] for row in corpus_doc["scenarios"]]
    verdict_ids = [row["verify"] for row in rows]
    assert len(verdict_ids) == len(set(verdict_ids)) == 177
    assert set(verdict_ids) == set(corpus_ids)

    for row in rows:
        assert row["classification"] in CLASSES, row["verify"]
        assert row["summary"], row["verify"]
        assert row["evidence"], f"{row['verify']} carries evidence"
        assert row["source"].startswith("docs/plans/architecture/services/AS-"), row["verify"]
        if row["classification"] == "contradicted":
            witness = row.get("witness")
            assert witness and witness.get("path") and witness.get("command"), row["verify"]
            assert witness.get("expect_exit", 0) != 0, "the witness fails at the head"
        if row["classification"] == "unimplemented":
            absence = row.get("absence")
            assert absence and absence.get("command"), row["verify"]
        if row["classification"] == "proven":
            assert row.get("theorem"), row["verify"]
        if row["classification"] == "extraction-wall":
            assert row.get("blocker"), row["verify"]

    counts = {kind: sum(1 for row in rows if row["classification"] == kind) for kind in CLASSES}
    assert verdict_doc["counts"] == counts
    assert sum(counts.values()) == 177


def test_witness_suite_passes():
    """@verify=AUDIT-VERDICTS — the falsifiability gate runs every witness and absence check."""
    result = subprocess.run(
        ["bash", "proof/scripts/audit-witnesses.sh"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    assert result.returncode == 0, f"stdout:\n{result.stdout}\nstderr:\n{result.stderr}"
    assert "AUDIT-VERDICTS" in result.stdout


# ── AUDIT-PUBLISH ───────────────────────────────────────────────────────────────────────────


def test_extraction_index_merges_audit_gaps_with_kind_and_evidence():
    """@verify=AUDIT-PUBLISH — audited scenarios absent from extractions become typed gaps."""
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        manifest = {
            "version": 1,
            "scenarios": [
                {
                    "verify": "PROOF-ORDER",
                    "theorem": "proof_order",
                    "statement": "s",
                    "link": {},
                    "grade": "extracted",
                    "evidence_command": "bash proof/scripts/check.sh",
                    "lean_sha256": "a" * 64,
                    "extracted_sha256": "b" * 64,
                }
            ],
            "gaps": [{"verify": "PROOF-LINK", "reason": "no step"}],
        }
        manifest_path = root / "proof/generated/manifest.json"
        manifest_path.parent.mkdir(parents=True, exist_ok=True)
        manifest_path.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
        audit = {
            "schema": "conveyor-conformance-result/v1",
            "scenarios": [
                {
                    "verify": "svc-10.1",
                    "reason": "blocked by Postgres",
                    "kind": "extraction-wall",
                    "source": "docs/plans/architecture/services/AS-10-board-and-card.md",
                    "evidence": [{"ref": "crates/actions/tests/board.rs:1"}],
                },
                {
                    "verify": "PROOF-ORDER",
                    "reason": "should not shadow the extraction",
                    "kind": "proven",
                    "source": "docs/plans/architecture/services/AS-99-example.md",
                    "evidence": [],
                },
            ],
        }
        audit_path = root / ei.AUDIT_CONFORMANCE
        audit_path.parent.mkdir(parents=True, exist_ok=True)
        audit_path.write_text(json.dumps(audit, indent=2), encoding="utf-8")

        first, document = ei.write(root, environ={})
        second, _ = ei.write(root, environ={})
        assert first == second, "the merged index is byte-deterministic"
        audit_gap = next(gap for gap in document["gaps"] if gap["verify"] == "svc-10.1")
        assert audit_gap == {
            "verify": "svc-10.1",
            "reason": "blocked by Postgres",
            "kind": "extraction-wall",
            "source": "docs/plans/architecture/services/AS-10-board-and-card.md",
            "evidence": [{"ref": "crates/actions/tests/board.rs:1"}],
        }
        assert all(gap["verify"] != "PROOF-ORDER" for gap in document["gaps"]), (
            "an audited verify with an extraction never becomes a gap"
        )
        assert {"verify": "PROOF-LINK", "reason": "no step", "source": "proof/generated/manifest.json"} in document["gaps"]

        out = root / ei.OUTPUT
        assert ei.check(root, environ={}) == (True, "current")
        out.write_bytes(out.read_bytes().replace(b"Postgres", b"hand edited"))
        assert ei.check(root, environ={}) == (False, "stale")


def test_committed_conformance_publishes_every_scenario_as_a_typed_gap():
    """@verify=AUDIT-PUBLISH — the committed audit appears verbatim under the index gaps."""
    assert result.check(ROOT) == (True, "current"), "conformance.json is derived from verdicts.json"
    conformance = _conformance()
    rows = conformance["scenarios"]
    assert len(rows) == 177
    for row in rows:
        for field in ei.AUDIT_GAP_FIELDS:
            assert field in row, (row.get("verify"), field)
        assert row["kind"] in CLASSES

    document = ei.build(ROOT, environ={})
    proven_ids = {row["verify"] for row in document["extractions"]}
    gaps_by_verify = {gap["verify"]: gap for gap in document["gaps"] if gap.get("kind") is not None}
    assert len(gaps_by_verify) == 177, "each audited scenario appears once as a typed gap"
    for row in rows:
        gap = gaps_by_verify[row["verify"]]
        for field in ei.AUDIT_GAP_FIELDS:
            assert gap[field] == row[field], (row["verify"], field)
        if row["verify"] in proven_ids:
            assert False, "an audit gap must not shadow an extraction"


def test_absence_probe_is_contract_derived():
    """The contract-derived absence probe (PBC-4) derives action and fields from the contract."""
    import importlib.util

    path = ROOT / "scripts/proof/absence.py"
    spec = importlib.util.spec_from_file_location("proof_absence", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)

    text = path.read_text(encoding="utf-8")
    for stale in ("PublishStartIn", "campaign.outbound_step", "crates/actions/src/publish.rs",
                  "ARCH_ACTION", "publish_checks", "contract_metadata_check"):
        assert stale not in text, f"absence.py still hardcodes {stale}"

    contracts = json.loads((ROOT / "proof/contracts/contracts.json").read_text(encoding="utf-8"))
    by_id = {contract["verify"]: contract for contract in contracts["contracts"]}
    assert by_id["svc-40.1"]["action"] == "site.publish_page"
    assert by_id["svc-31.4"]["action"] == "messages.send"
    assert by_id["svc-06.3"]["action"] == "architecture.contracts_request"

    # #2911 ran on main before this branch's #2719 implementation of AS-06.3 contract metadata
    # validation and the AS-31.4 outbound consent gate; at the merged tree both capabilities
    # exist, so the contract-derived probes report PRESENT/STALE (rc 1, "re-audit").
    rc, problems = module.check_one("svc-06.3", by_id["svc-06.3"], ROOT)
    assert rc == 1 and any("purpose, scope, review_date" in p for p in problems), (
        "svc-06.3 metadata validation is implemented; the probe reports PRESENT/STALE"
    )
    rc, problems = module.check_one("svc-31.4", by_id["svc-31.4"], ROOT)
    assert rc == 1 and any("consent" in p for p in problems), (
        "svc-31.4 consent gate is implemented; the probe reports PRESENT/STALE"
    )
    rc, _ = module.check_one("svc-40.1", by_id["svc-40.1"], ROOT)
    assert rc == 1, "site.publish_page exists; the contract-derived probe reports PRESENT/STALE"

    classification = json.loads((ROOT / "proof/classification.json").read_text(encoding="utf-8"))
    expected = sorted(
        row["verify"] for row in classification["scenarios"] if row["status"] == "unimplemented"
    )
    assert module.probe_list() == expected, "probe list derives from the classification, not evidence keys"


if __name__ == "__main__":
    tests = [
        test_corpus_is_177_unique_scenarios_with_their_verification_commands,
        test_corpus_write_is_deterministic_and_check_refuses_hand_edits,
        test_every_scenario_has_one_evidence_backed_verdict,
        test_witness_suite_passes,
        test_extraction_index_merges_audit_gaps_with_kind_and_evidence,
        test_committed_conformance_publishes_every_scenario_as_a_typed_gap,
        test_absence_probe_is_contract_derived,
    ]
    for test in tests:
        test()
    print(f"conformance tests: {len(tests)} passed")
