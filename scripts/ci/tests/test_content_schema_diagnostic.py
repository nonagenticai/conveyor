#!/usr/bin/env python3
"""The stored content/studio document marker diagnostic's acceptance (conveyor#4345).

Offline only: no network, no database, no build.
"""

from __future__ import annotations

import importlib.util
import json
import subprocess
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SCRIPT = ROOT / "scripts" / "ci" / "content_schema_diagnostic.py"


def load_diagnostic():
    spec = importlib.util.spec_from_file_location("content_schema_diagnostic", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class ContentSchemaDiagnosticTest(unittest.TestCase):
    # @verify=SCHEMADRIFT.3
    def test_self_test_matrix_passes(self) -> None:
        result = subprocess.run(
            [sys.executable, str(SCRIPT), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
        self.assertIn("13 markers", result.stdout)

    def test_export_reports_unknown_marker_and_missing_keys(self) -> None:
        diagnostic = load_diagnostic()
        findings = diagnostic.validate_export(
            {
                "items": [
                    {"id": "unknown", "meta": {"page_spec": {"schema": "site.page_spec/9"}}},
                    {
                        "id": "missing",
                        "meta": {
                            "page_spec": {
                                "schema": "site.page_spec/2",
                                "tenant": "dev-a",
                                "domain": "merqi.nl",
                                "channel": "website",
                            }
                        },
                    },
                ]
            }
        )
        issues = {(finding["document_id"], finding["issue"]) for finding in findings}
        self.assertIn(("unknown", "unknown_marker"), issues)
        self.assertIn(("missing", "missing_keys"), issues)

    def test_export_of_a_clean_document_reports_no_drift(self) -> None:
        diagnostic = load_diagnostic()
        findings = diagnostic.validate_export(
            {
                "items": [
                    {
                        "id": "clean",
                        "meta": {
                            "page_spec": {
                                "schema": "site.page_spec/2",
                                "tenant": "dev-a",
                                "domain": "merqi.nl",
                                "channel": "website",
                                "locale": "en-GB",
                                "i18n": "en_only",
                                "brief": {},
                                "target": {},
                                "blocks": [],
                                "review_status": "draft",
                            }
                        },
                    }
                ]
            }
        )
        self.assertEqual(findings, [])

    def test_cli_reports_drift_and_exits_one(self) -> None:
        import tempfile

        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "export.json"
            path.write_text(
                json.dumps(
                    {"items": [{"id": "x", "meta": {"page_spec": {"schema": "site.page_spec/9"}}}]}
                ),
                encoding="utf-8",
            )
            result = subprocess.run(
                [sys.executable, str(SCRIPT), "--input", str(path)],
                cwd=ROOT,
                capture_output=True,
                text=True,
            )
        self.assertEqual(result.returncode, 1, result.stderr + result.stdout)
        self.assertIn("unknown_marker", result.stdout)


if __name__ == "__main__":
    unittest.main()
