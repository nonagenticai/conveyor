#!/usr/bin/env python3
"""The delivery record of the OpenPlanner v2 demo package (project OPENPLANNER-V2-DEMO-PACKAGE-ASSE).

Reads the committed record only: no network, no database. It checks the record of a delivery that
already happened; it does not re-run the packaging and does not open the film or the deck.

ODP.1 every packaged file is accounted for in the delivery manifest, by id, size and hash
ODP.2 the exported documents are the output of the run that succeeded on this project
ODP.3 the package's known open items stay recorded as open
"""

import copy
import json
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
RECORD = ROOT / "docs/evidence/rework/OPENPLANNER-V2-DEMO-PACKAGE-ASSE/delivery-record.json"
HEX64 = re.compile(r"^[0-9a-f]{64}$")
EXPORTS = ("zip", "manifest", "index")
MARKS_PATH = "film/marks.json"
EMPTY_LIST_SHA256 = "4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945"


def file_problems(record):
    entries = {e["document_id"]: e for e in record["delivery_manifest"]["entries"]}
    files = record["package"]["files"]
    problems = [] if files else ["the package lists no file"]
    if len({f["path"] for f in files}) != len(files):
        problems.append("a path is listed twice")
    for item in files:
        entry = entries.get(item["document_id"])
        if entry is None:
            problems.append(f"{item['path']}: absent from the delivery manifest")
        elif not HEX64.match(item["content_hash"]):
            problems.append(f"{item['path']}: no sha256")
        elif any(item[k] != entry[k] for k in ("size_bytes", "content_hash")):
            problems.append(f"{item['path']}: differs from the delivery manifest")
    return problems


def run_problems(record):
    entries = {e["document_id"]: e for e in record["delivery_manifest"]["entries"]}
    run = record["run"]
    problems = [] if run["status"] == "succeeded" else [f"the run is {run['status']}"]
    for export in EXPORTS:
        entry = entries.get(run["output"][f"{export}_document_id"])
        if entry is None or entry["content_hash"] != run["output"][f"{export}_content_hash"]:
            problems.append(f"the {export} export is not the run's output")
    return problems


def open_item_problems(record):
    items = {i["key"]: i["status"] for i in record["open_items"]}
    needed = ["OA-1", "G-2"]
    if record["package"]["selector_totals"]["pending"]:
        needed.append("G-1")
    marks = [f for f in record["package"]["files"] if f["path"] == MARKS_PATH]
    if any(f["content_hash"] == EMPTY_LIST_SHA256 for f in marks):
        needed.append("F-1")
    return [f"{key} is not recorded as open" for key in needed if items.get(key) != "open"]


class DemoPackageRecordTests(unittest.TestCase):
    def setUp(self):
        self.record = json.loads(RECORD.read_text())
        self.broken = copy.deepcopy(self.record)

    def test_odp_1_files_match_the_delivery_manifest(self):  # @verify=ODP.1
        self.assertEqual(file_problems(self.record), [])
        self.broken["package"]["files"][0]["content_hash"] = "0" * 64
        self.assertEqual(len(file_problems(self.broken)), 1)
        dropped = self.broken["package"]["files"][1]["document_id"]
        manifest = self.broken["delivery_manifest"]
        manifest["entries"] = [e for e in manifest["entries"] if e["document_id"] != dropped]
        self.assertEqual(len(file_problems(self.broken)), 2)

    def test_odp_2_exports_are_the_succeeded_runs_output(self):  # @verify=ODP.2
        self.assertEqual(run_problems(self.record), [])
        self.broken["run"]["status"] = "failed"
        self.broken["run"]["output"]["zip_content_hash"] = "0" * 64
        self.assertEqual(len(run_problems(self.broken)), 2)

    def test_odp_3_open_items_stay_open(self):  # @verify=ODP.3
        self.assertEqual(open_item_problems(self.record), [])
        self.broken["open_items"] = []
        self.assertEqual(len(open_item_problems(self.broken)), 4)


if __name__ == "__main__":
    unittest.main()
