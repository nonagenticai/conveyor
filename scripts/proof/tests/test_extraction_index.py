"""The #2423 extraction index: derived from the manifests, never authored.

Two checks, tagged with the issue's `@verify` id:

- `CATA-XTRACTION` — the index is regenerated from every committed manifest, two runs are
  byte-identical, and an unmapped scenario stays a *gap* (with its reason and the manifest that
  named it) and is never rendered as a proof.
- the `--check` contract — an absent index and a stale/hand-edited one both fail, naming the
  file; the current bytes pass.
- the `links` array — the declared `proof/links/*.toml` descriptors are flattened deterministically
  beside `extractions`/`gaps`, with each descriptor's present fields and sorted order.

Run directly (`python3 scripts/proof/tests/test_extraction_index.py`) or under pytest.
"""

import importlib.util
import json
import pathlib
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts" / "proof"))

# The generator's name carries the hyphen the issue's `Verify:` line fixes; load it by path.
_MODULE = ROOT / "scripts" / "proof" / "extraction-index.py"
_SPEC = importlib.util.spec_from_file_location("extraction_index", _MODULE)
ei = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(ei)

PROVEN = {
    "verify": "PROOF-ORDER",
    "theorem": "proof_order",
    "statement": "forall s p, requires s = ok sl -> p in sl -> p < s",
    "link": {"backend": "extracted", "name": "Step.requires", "type": "Step -> Result"},
    "grade": "extracted",
    "evidence_command": "bash proof/scripts/check.sh",
    "lean_sha256": "a" * 64,
    "extracted_sha256": "b" * 64,
}

UNMAPPED = {
    "verify": "PROOF-LINK",
    "reason": 'no [[step]] in the vocabulary matches "the extracted definition"',
}


def _write_manifest(root: pathlib.Path, relative: str, scenarios: list, gaps: list) -> None:
    path = root / relative
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        json.dumps({"version": 1, "scenarios": scenarios, "gaps": gaps}, indent=2),
        encoding="utf-8",
    )


def _write_descriptor(root: pathlib.Path, relative: str, body: str) -> None:
    path = root / relative
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(body, encoding="utf-8")


def _fixture(root: pathlib.Path) -> None:
    _write_manifest(root, "proof/generated/manifest.json", [PROVEN], [UNMAPPED])
    # A second committed manifest (unit D's shape): the index merges every one it finds.
    second = {**PROVEN, "verify": "CATA-CERT", "theorem": "cata_cert"}
    _write_manifest(root, "proof/generated/extra/manifest.json", [second], [])
    # Declared extraction links (#2912): one legacy descriptor and one scenario descriptor.
    _write_descriptor(
        root,
        "proof/links/legacy.toml",
        'schema = "conveyor-extraction-link/v1"\n'
        'kind = "legacy"\n'
        'source = "crates/proof-core/src/lib.rs"\n'
        'items = ["conveyor_proof_core::Step::requires"]\n',
    )
    _write_descriptor(
        root,
        "proof/links/svc-10.2.toml",
        'schema = "conveyor-extraction-link/v1"\n'
        'kind = "rust-aeneas"\n'
        'verify = "svc-10.2"\n'
        'theorem = "svc_10_2_holds"\n'
        'source = "crates/proof-core/src/board.rs"\n'
        'theory = "Conveyor.Domain.Board"\n'
        'items = ["conveyor_proof_core::board::decide_move"]\n',
    )


def test_the_index_is_rebuilt_from_the_manifests_and_a_gap_stays_a_gap():
    """@verify=CATA-XTRACTION — regenerated, deterministic, and a gap is not a proof."""
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        _fixture(root)
        env = {"GITHUB_REPOSITORY": "org/repo", "GITHUB_RUN_ID": "42", "GITHUB_SHA": "cafe"}

        first, document = ei.write(root, environ=env)
        second, _ = ei.write(root, environ=env)

        assert first == second, "two runs over the same manifests are byte-identical"
        assert document["schema"] == ei.SCHEMA
        assert document["ci"] == {"repository": "org/repo", "run_id": "42", "sha": "cafe"}
        assert document["manifests"] == [
            "proof/generated/extra/manifest.json",
            "proof/generated/manifest.json",
        ]

        # Every extraction carries the manifest it came from and every named field.
        assert len(document["extractions"]) == 2
        for row in document["extractions"]:
            for field in ei.SCENARIO_FIELDS:
                assert field in row, field
            assert row["source"].endswith("manifest.json")
        by_verify = {row["verify"]: row for row in document["extractions"]}
        assert by_verify["PROOF-ORDER"]["source"] == "proof/generated/manifest.json"
        assert by_verify["CATA-CERT"]["source"] == "proof/generated/extra/manifest.json"
        # Sorted by (source, verify): the extra manifest's row precedes the root manifest's.
        assert document["extractions"][0]["verify"] == "CATA-CERT"

        # The unmapped scenario is a gap with its reason and source -- never an extraction.
        assert {"verify": "PROOF-LINK", "reason": UNMAPPED["reason"],
                "source": "proof/generated/manifest.json"} in document["gaps"]
        proven_ids = {row["verify"] for row in document["extractions"]}
        assert all(gap["verify"] not in proven_ids for gap in document["gaps"])

        # The CI identity is null when the variables are absent (a local run).
        local = ei.build(root, environ={})
        assert local["ci"] == {"repository": None, "run_id": None, "sha": None}

        # The declared link descriptors are flattened deterministically beside extractions/gaps.
        assert [row["descriptor"] for row in document["links"]] == [
            "proof/links/legacy.toml",
            "proof/links/svc-10.2.toml",
        ]
        legacy, board = document["links"]
        assert legacy == {
            "descriptor": "proof/links/legacy.toml",
            "kind": "legacy",
            "source": "crates/proof-core/src/lib.rs",
            "items": ["conveyor_proof_core::Step::requires"],
        }
        assert board == {
            "descriptor": "proof/links/svc-10.2.toml",
            "kind": "rust-aeneas",
            "verify": "svc-10.2",
            "theorem": "svc_10_2_holds",
            "source": "crates/proof-core/src/board.rs",
            "theory": "Conveyor.Domain.Board",
            "items": ["conveyor_proof_core::board::decide_move"],
        }


def test_check_refuses_an_absent_or_stale_index():
    """`--check` fails an absent or hand-edited index, naming the file (part of CATA-XTRACTION)."""
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        _fixture(root)
        out = root / ei.OUTPUT

        ok, reason = ei.check(root)
        assert not ok and reason == "absent", "no index yet"

        ei.write(root)
        ok, reason = ei.check(root)
        assert ok and reason == "current", reason

        # A hand edit changes one byte; the regenerated bytes no longer match.
        out.write_bytes(out.read_bytes().replace(b"proof_order", b"hand_edit"))
        ok, reason = ei.check(root)
        assert not ok and reason == "stale", reason


if __name__ == "__main__":
    test_the_index_is_rebuilt_from_the_manifests_and_a_gap_stays_a_gap()
    test_check_refuses_an_absent_or_stale_index()
    print("extraction-index tests: 2 passed")
