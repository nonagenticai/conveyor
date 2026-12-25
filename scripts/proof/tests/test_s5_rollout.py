#!/usr/bin/env python3
"""S5 rollout controls: plan truth, verifier-record ingestion and the trace producer.

Run directly (`python3 scripts/proof/tests/test_s5_rollout.py`) or under pytest.
"""

from __future__ import annotations

import contextlib
import hashlib
import importlib.util
import io
import json
import pathlib
import shutil
import sys
import tempfile
import unittest
import uuid
from types import SimpleNamespace

ROOT = pathlib.Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts" / "proof"))

_INGEST_SPEC = importlib.util.spec_from_file_location(
    "conveyor_proof_ingest", ROOT / "scripts" / "proof" / "ingest.py"
)
assert _INGEST_SPEC and _INGEST_SPEC.loader
ingest = importlib.util.module_from_spec(_INGEST_SPEC)
_INGEST_SPEC.loader.exec_module(ingest)

_TRACE_SPEC = importlib.util.spec_from_file_location(
    "conveyor_proof_trace", ROOT / "scripts" / "proof" / "trace.py"
)
assert _TRACE_SPEC and _TRACE_SPEC.loader
trace = importlib.util.module_from_spec(_TRACE_SPEC)
_TRACE_SPEC.loader.exec_module(trace)

PILOT_TRACE = ROOT / "proof" / "trace" / "pilot" / "svc-10.2.jsonl"
PILOT_SCENARIO = ROOT / "proof" / "trace" / "pilot" / "svc-10.2.scenario.json"
TRACE_MODEL = ROOT / "proof" / "trace" / "TraceModel.lean"


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def copy_proof_tree(root: pathlib.Path) -> None:
    """Copy the files `certificate.py` reads into a temporary tree."""
    shutil.copytree(
        ROOT / "proof",
        root / "proof",
        ignore=shutil.ignore_patterns(".elan", ".lake", ".cache", ".tmp", "home", "aeneas-lean"),
    )
    shutil.copytree(ROOT / "crates" / "proof-core" / "src", root / "crates" / "proof-core" / "src")
    spec_dir = root / "docs"
    spec_dir.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(ROOT / "docs" / "SPEC_V2.md", spec_dir / "SPEC_V2.md")
    script_dir = root / "scripts" / "proof"
    script_dir.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(
        ROOT / "scripts" / "proof" / "certificate.py", script_dir / "certificate.py"
    )


class PlanAndClassificationTests(unittest.TestCase):
    # @verify=PROOF-ING.1
    def test_s5_is_defined_with_the_schema_grade_vocabulary(self) -> None:
        """@verify=REM.3 — S5 scope/acceptance exists and grades match migration 0173."""
        text = (ROOT / "docs" / "plans" / "proof-bridge.md").read_text(encoding="utf-8")
        collapsed = " ".join(text.split())
        self.assertIn("## S5", text)
        self.assertIn("assumed < traced < extracted", collapsed)
        self.assertNotIn("assumed < traced < refined", collapsed)
        self.assertNotIn("1 of the 57 proven", collapsed)
        self.assertNotIn("43 extraction-wall, 12 unimplemented", collapsed)
        for phrase in (
            "proof_policy",
            "required_link_grade",
            "proof_seed_policy",
            "scripts/proof/ingest.py",
            "scripts/proof/trace.py",
            "proofs.catalogue",
            "F (studio proofs pane",
            "G (the product `/proofs` screen)",
            "prover image",
        ):
            self.assertIn(phrase, collapsed, f"S5 plan is missing {phrase!r}")

        classification = json.loads(
            (ROOT / "proof" / "classification.json").read_text(encoding="utf-8")
        )
        self.assertEqual(
            classification["counts"],
            {
                "contradicted": 0,
                "extraction-wall": 174,
                "proved": 2,
                "spec-mismatch": 1,
                "traced": 0,
                "unformalised": 0,
                "unimplemented": 0,
            },
        )
        for token in ("proved 2", "extraction-wall 174", "contradicted 0", "spec-mismatch 1", "traced 0"):
            self.assertIn(token, text, f"the plan must state the measured {token!r} count")

        # No traced certificate is claimed: the only committed certificates are refined ones.
        for path in sorted((ROOT / "proof" / "certificates").glob("*.json")):
            cert = json.loads(path.read_text(encoding="utf-8"))
            self.assertEqual(cert.get("grade"), "refined", path.name)
            self.assertNotEqual(cert.get("kind"), "trace", path.name)


class IngestTests(unittest.TestCase):
    # @verify=PROOF-ING.2
    def test_verified_certificates_get_extracted_and_refused_ones_get_no_grade(self) -> None:
        """@verify=REM.3 — only fresh verifier-record-backed refined certificates are extracted."""
        verified, refused, fatal = ingest.verified_certificates(ROOT)
        self.assertIsNone(fatal)
        self.assertEqual(refused, [])
        self.assertEqual(len(verified), 3)
        by_verify = {}
        for entry in verified:
            self.assertEqual(entry["link_grade"], "extracted")
            self.assertEqual(entry["certificate_grade"], "refined")
            self.assertEqual(entry["link"]["kind"], "verifier_record")
            self.assertTrue(entry["link"]["valid"])
            self.assertEqual(
                entry["certificate_sha256"],
                sha((ROOT / entry["certificate"]).read_bytes()),
            )
            self.assertEqual(
                entry["verifier_record_sha256"],
                sha((ROOT / entry["verifier_record"]).read_bytes()),
            )
            self.assertTrue(entry["verifier_record"].startswith("proof/verifier/"))
            if "verify" in entry:
                by_verify[entry["verify"]] = entry
            if "name" in entry:
                by_verify[entry["name"]] = entry
        self.assertEqual(set(by_verify), {"svc-08.2", "svc-10.2", "verify_route"})
        self.assertEqual(by_verify["svc-10.2"]["method"], "aeneas")
        self.assertEqual(by_verify["verify_route"]["method"], "generated-rules")

        document = ingest.build_document(ROOT)
        self.assertEqual(document["schema"], ingest.SCHEMA)
        self.assertEqual(
            ingest.canonical(document), ingest.canonical(ingest.build_document(ROOT))
        )

    # @verify=PROOF-ING.2
    def test_stale_or_tampered_proof_tree_never_yields_extracted(self) -> None:
        """@verify=REM.3 — a stale record, tampered axiom or edited proof is refused, not graded."""
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            copy_proof_tree(root)
            verified, refused, fatal = ingest.verified_certificates(root)
            self.assertIsNone(fatal)
            self.assertEqual(len(verified), 3, refused)

            # A missing verifier record: the certificate is refused with no link grade.
            record = root / "proof" / "verifier" / "svc_08_2_holds.json"
            original_record = record.read_bytes()
            record.unlink()
            verified, refused, fatal = ingest.verified_certificates(root)
            self.assertIsNone(fatal)
            self.assertEqual([entry["certificate"] for entry in verified],
                             ["proof/certificates/svc-10.2.json", "proof/certificates/verify_route.json"])
            refused_by_path = {entry["certificate"]: entry for entry in refused}
            self.assertIn("proof/certificates/svc-08.2.json", refused_by_path)
            self.assertNotIn("link_grade", refused_by_path["proof/certificates/svc-08.2.json"])
            self.assertTrue(
                any("missing" in reason for reason in refused_by_path["proof/certificates/svc-08.2.json"]["reasons"])
            )
            record.write_bytes(original_record)

            # A verifier record carrying a non-standard axiom is refused.
            tampered = json.loads(original_record)
            tampered["axioms"] = [*tampered["axioms"], "sorryAx"]
            record.write_text(json.dumps(tampered), encoding="utf-8")
            verified, refused, _ = ingest.verified_certificates(root)
            self.assertEqual(len(verified), 2)
            entry = next(e for e in refused if e["certificate"] == "proof/certificates/svc-08.2.json")
            self.assertTrue(any("non-standard axioms" in reason for reason in entry["reasons"]))
            self.assertNotIn("link_grade", entry)
            record.write_bytes(original_record)

            # A certificate whose axiom list disagrees with its record is refused.
            cert_path = root / "proof" / "certificates" / "svc-10.2.json"
            original_cert = cert_path.read_bytes()
            cert = json.loads(original_cert)
            cert["axioms"] = ["propext"]
            cert_path.write_text(json.dumps(cert), encoding="utf-8")
            verified, refused, _ = ingest.verified_certificates(root)
            self.assertEqual(len(verified), 2)
            entry = next(e for e in refused if e["certificate"] == "proof/certificates/svc-10.2.json")
            self.assertTrue(any("axioms" in reason for reason in entry["reasons"]))
            self.assertNotIn("link_grade", entry)
            cert_path.write_bytes(original_cert)

            # An edited proof makes every verifier record stale: nothing is extracted.
            proof_path = root / "proof" / "Proof.lean"
            proof_path.write_text(
                proof_path.read_text(encoding="utf-8") + "\n-- edited\n", encoding="utf-8"
            )
            verified, refused, _ = ingest.verified_certificates(root)
            self.assertEqual(verified, [])
            self.assertEqual(len(refused), 3)


class TraceProducerTests(unittest.TestCase):
    # @verify=PROOF-ING.3
    def test_pilot_facts_and_certify_require_the_engine_traced_grade(self) -> None:
        """@verify=REM.3 — the trace path sends a trace facts document and never fakes traced."""
        facts, spec_name = trace.build_facts(PILOT_TRACE, PILOT_SCENARIO)
        self.assertEqual(facts["kind"], "trace")
        self.assertEqual(facts["verify"], "svc-10.2")
        self.assertEqual(spec_name, "docs/SPEC_V2.md")
        self.assertEqual(facts["spec_sha256"], sha((ROOT / "docs" / "SPEC_V2.md").read_bytes()))
        self.assertEqual(facts["model_sha256"], sha(TRACE_MODEL.read_bytes()))
        self.assertEqual([event["seq"] for event in facts["events"]], [1, 2, 3])
        scenario = json.loads(PILOT_SCENARIO.read_text(encoding="utf-8"))
        self.assertEqual(facts["requirements"], scenario["requirements"])
        first, _ = trace.build_facts(PILOT_TRACE, PILOT_SCENARIO)
        self.assertEqual(trace.canonical(first), trace.canonical(facts))
        pinned = (ROOT / "proof" / "trace" / "pilot" / "svc-10.2.facts.json").read_text(
            encoding="utf-8"
        )
        self.assertTrue(pinned.endswith("\n"), "the facts snapshot carries a trailing newline")
        self.assertEqual(
            pinned.rstrip("\n"), trace.canonical(facts), "the pilot facts snapshot is current"
        )

        calls: list[tuple[str, str, dict]] = []

        class StubEngine:
            grade = "traced"

            def __init__(self, _url: str, _token: str) -> None:
                pass

            def call(self, action: str, payload: dict, key: str) -> dict:
                calls.append((action, key, payload))
                if action == "proofs.render":
                    rendered = trace.render_lean(facts, "trace_ok")
                    return {
                        "output": {
                            "lean_source": rendered,
                            "facts_sha256": sha(trace.canonical(facts).encode()),
                            "model_sha256": facts["model_sha256"],
                            "spec_sha256": facts["spec_sha256"],
                        }
                    }
                if action == "lean4.check":
                    return {"output": {"valid": True, "computation_time_ms": 1.0}}
                return {
                    "output": {
                        "id": str(uuid.uuid4()),
                        "certificate_sha256": "c" * 64,
                        "verdict": "proven",
                        "link_grade": StubEngine.grade,
                        "trust": "kernel",
                    }
                }

        args = SimpleNamespace(
            trace=PILOT_TRACE,
            scenario=PILOT_SCENARIO,
            theorem="trace_ok",
            url="http://stub",
            token="t",
            token_file=None,
            subject_type="card",
            subject_id=str(uuid.uuid4()),
            spec_name=None,
            key_prefix=None,
        )
        saved = trace.Engine
        trace.Engine = StubEngine
        try:
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(trace.certify(args), 0)
            self.assertEqual([call[0] for call in calls], ["proofs.render", "lean4.check", "proofs.record"])
            record_payload = calls[2][2]
            self.assertEqual(record_payload["action"], "lean4.check")
            self.assertEqual(record_payload["theorem"], "trace_ok")
            self.assertEqual(record_payload["trust"], "kernel")
            recorded_facts = json.loads(record_payload["facts_canonical"])
            self.assertEqual(recorded_facts["kind"], "trace")
            self.assertNotIn("link_grade", record_payload)
            self.assertNotIn("link_grade", recorded_facts)

            # An engine that records the wrong grade is a refusal, never a silent success.
            calls.clear()
            StubEngine.grade = "assumed"
            with contextlib.redirect_stdout(io.StringIO()):
                with self.assertRaises(trace.TraceError):
                    trace.certify(args)
        finally:
            trace.Engine = saved


class StatusSurfaceTests(unittest.TestCase):
    # @verify=PROOF-ING.3
    def test_status_surface_states_the_measured_counts_and_zero_traced(self) -> None:
        """@verify=REM.3 — the repo-visible proofs surface reports the measured classification."""
        surface = ingest.status_document(ROOT)
        self.assertEqual(surface["schema"], ingest.SURFACE_SCHEMA)
        classification = json.loads(
            (ROOT / "proof" / "classification.json").read_text(encoding="utf-8")
        )
        self.assertEqual(surface["classification"]["counts"], classification["counts"])
        self.assertEqual(len(surface["certificates"]["verified"]), 3)
        self.assertEqual(surface["certificates"]["refused"], [])
        self.assertEqual(surface["traced_certificates"], 0)
        self.assertTrue(surface["pilot_trace"]["present"])
        self.assertFalse(surface["pilot_trace"]["certificate_recorded"])


if __name__ == "__main__":
    unittest.main()
