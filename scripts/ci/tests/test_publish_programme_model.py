#!/usr/bin/env python3
"""Tests of scripts/publish-programme-model.py and of the metadata the model loader stores (#3151).

Offline. The product is a stand-in that keeps rows and versions in memory and refuses what the real
actions refuse: a stale version, an unknown id and a publication of a stale model version. The
committed programme model itself is loaded, from the state the live model was in on 2027-01-02.

    python3 -I scripts/ci/tests/test_publish_programme_model.py
"""

from __future__ import annotations

import contextlib
import hashlib
import importlib.util
import io
import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location(
    "publish_programme_model", ROOT / "scripts" / "publish-programme-model.py")
publisher = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = publisher
spec.loader.exec_module(publisher)
loader = publisher.loader

COMMITTED = ROOT / "docs" / "architecture" / "programme"
NEW = {"c-11", "c-23", "c-24", "o-01", "o-02", "o-04", "o-06", "o-07", "o-09", "o-10", "o-12"}


class Killed(Exception):
    """The run stops here, as if the process died."""


class Stand:
    """The model actions over rows in memory."""

    def __init__(self, model_id: str, programme_id: str, title: str) -> None:
        self.number = 0
        self.writes: list[str] = []
        self.kill_after: int | None = None
        self.findings: list = []
        self.model = {"id": model_id, "programme_id": programme_id, "title": title,
                      "description": "", "meta": {"authoring_key": "programme-model-core"},
                      "version": 1, "published_revision_id": None}
        self.rows = {name: {} for name in ("model_elements", "model_relationships", "model_views",
                                           "view_objects", "view_connections")}
        self.revisions: dict[str, str] = {}

    def new_id(self) -> str:
        self.number += 1
        return f"00000000-0000-7000-8000-{self.number:012d}"

    def graph_hash(self) -> str:
        graph = [{k: v for k, v in self.model.items() if k in ("title", "description", "meta")},
                 self.rows]
        return hashlib.sha256(json.dumps(graph, sort_keys=True).encode()).hexdigest()

    def pages(self, action: str, payload: dict) -> list:
        return [dict(row) for row in self.rows[action.split(".")[0]].values()]

    def check_version(self, row: dict, if_match: int | None) -> None:
        if if_match is None:
            raise publisher.Refusal("428 a version is required")
        if row["version"] != if_match:
            raise publisher.StaleRow(row["version"])

    def call(self, action: str, payload: dict, if_match: int | None = None):
        family, verb = action.split(".")
        if action == "models.get":
            return dict(self.model)
        if action == "models.export_xmi":
            return {"xml": self.export()}
        if action == "models.compare":
            return {"to_content_hash": self.revisions[payload["to_revision_id"]]}
        if action == "models.traceability":
            keys = {(row["meta"] or {}).get("key") for row in self.rows["model_elements"].values()}
            missing = [f"c-{n:02d}" for n in range(1, 25) if f"c-{n:02d}" not in keys]
            return {"bindings": {"element_counts": {"complete": not missing, "missing_keys": missing}}}
        if self.kill_after is not None and len(self.writes) >= self.kill_after:
            raise Killed
        self.writes.append(action)
        if action == "models.validate":
            self.model["latest_validation_run"] = {
                "status": "failed" if self.findings else "ok",
                "content_hash": self.graph_hash(), "findings": self.findings}
            return {"queued": True, "content_hash": self.graph_hash()}
        if family == "models":
            self.check_version(self.model, if_match)
            self.model["version"] += 1
            if verb == "update":
                self.model.update({k: v for k, v in payload.items() if k != "id"})
                return dict(self.model)
            revision = self.new_id()
            self.revisions[revision] = self.graph_hash()
            self.model["published_revision_id"] = revision
            return {"revision_id": revision, "content_hash": self.revisions[revision]}
        if verb == "create":
            row = {"id": self.new_id(), "version": 1, **json.loads(json.dumps(payload))}
            self.rows[family][row["id"]] = row
            return dict(row)
        assert verb == "update", action
        row = self.rows[family][payload["id"]]
        self.check_version(row, if_match)
        row.update(json.loads(json.dumps(payload)))
        row["version"] += 1
        return dict(row)

    def export(self) -> str:
        space = "http://www.opengroup.org/xsd/archimate/3.0/"
        out = [f'<model xmlns="{space}">']
        for view in self.rows["model_views"].values():
            out.append(f'<view identifier="v-{view["id"]}">')
            for item in self.rows["view_objects"].values():
                if item["view_id"] == view["id"]:
                    sides = " ".join(f'{side}="{item["bounds"][side]}"' for side in "xywh")
                    out.append(f'<node identifier="o-{item["id"]}" '
                               f'elementRef="e-{item["element_id"]}" {sides}/>')
            for item in self.rows["view_connections"].values():
                if item["view_id"] == view["id"]:
                    out.append(f'<connection identifier="c-{item["id"]}" '
                               f'relationshipRef="r-{item["relationship_id"]}"/>')
            out.append("</view>")
        return "".join(out + ["</model>"])


class Case(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp)
        shutil.copytree(COMMITTED / "models", self.tmp / "models")
        self.manifest = self.tmp / "manifest.json"
        before = json.loads((COMMITTED / "manifest.json").read_text())
        before.update({"published_revision_id": "earlier", "board_decision_id": "earlier decision",
                       "content_hash": "0" * 64, "model_state": "ahead-of-published"})
        self.manifest.write_text(json.dumps(before))
        self.document = json.loads((self.tmp / before["model"]).read_text())
        self.stand = Stand(before["model_id"], before["programme_id"], self.document["title"])
        self.load_as_the_old_loader_did()

    def load_as_the_old_loader_did(self) -> None:
        """Elements without `meta.key` and `meta.type`, and without what was added since."""
        stand, ids = self.stand, {}
        for element in self.document["elements"]:
            if element["key"] in NEW:
                continue
            ids[element["key"]] = stand.call("model_elements.create", {
                "kind": element["kind"], "name": element["name"],
                "documentation": element["documentation"],
                "meta": {"authoring_key": element["key"], "layer": "motivation"}})["id"]
        edges = {}
        for edge in self.document["relationships"]:
            if edge["source"] in NEW:
                continue
            edges[edge["key"]] = stand.call("model_relationships.create", {
                "kind": edge["kind"], "source_id": ids[edge["source"]],
                "target_id": ids[edge["target"]], "meta": {"authoring_key": edge["key"]}})["id"]
        for view in self.document["views"]:
            view_id = stand.call("model_views.create", {
                "kind": view["kind"], "name": view["name"],
                "meta": {**view["meta"], "authoring_key": view["key"]}})["id"]
            for item in view["objects"]:
                if item["element"] not in NEW:
                    bounds = {**item["bounds"], "x": item["bounds"]["x"] + 5}
                    stand.call("view_objects.create", {
                        "view_id": view_id, "element_id": ids[item["element"]], "bounds": bounds})
            for name in view["connections"]:
                if name in edges:
                    stand.call("view_connections.create",
                               {"view_id": view_id, "relationship_id": edges[name]})
        stand.call("models.publish", {"id": stand.model["id"]}, 1)
        stand.writes.clear()

    def run_it(self, write: bool) -> str:
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertEqual(publisher.run(self.stand, self.manifest, write), 0)
        return out.getvalue()


class StoredMetadata(unittest.TestCase):
    """@verify=ARCHPK.120 the loader stores an element's canonical key and its type."""

    def test_the_loader_stores_the_source_metadata_with_its_own_fields(self) -> None:
        stage = {"key": "st-01", "meta": {"key": "st-01", "type": "stage", "source": "§3.10"}}
        self.assertEqual(loader.element_meta(stage, "strategy"), {
            "key": "st-01", "type": "stage", "source": "§3.10",
            "authoring_key": "st-01", "layer": "strategy"})
        self.assertEqual(loader.element_meta({"key": "a-1"}, None),
                         {"key": "a-1", "authoring_key": "a-1"})
        self.assertEqual(loader.relationship_meta({"key": "rel-001", "meta": {"source": "§4"}}),
                         {"source": "§4", "authoring_key": "rel-001"})

    def test_a_synchronised_element_reaches_the_product_with_its_canonical_key(self) -> None:
        class Live:
            sent: list = []

            def read(self, action, payload):
                return {"items": [{"id": "e1", "kind": "value_stream", "name": "ST-01",
                                   "version": 4, "meta": {"authoring_key": "st-01",
                                                          "layer": "strategy"}}]}

            def write(self, action, payload, **kwargs):
                self.sent.append((action, payload, kwargs.get("if_match")))
                return {"id": "e1"}

        class Profiles:
            layers = {"value_stream": "strategy"}

        model = {"language": "archimate", "authoring_key": "m", "_path": ROOT / "m.json",
                 "elements": [{"key": "st-01", "kind": "value_stream", "name": "ST-01",
                               "meta": {"key": "st-01", "type": "stage"}}]}
        loader.sync_elements(Live(), model, "m1", Profiles())
        [(action, payload, if_match)] = Live.sent
        self.assertEqual((action, if_match), ("model_elements.update", 4))
        self.assertEqual(payload["meta"], {"key": "st-01", "type": "stage",
                                           "authoring_key": "st-01", "layer": "strategy"})


class Publication(Case):
    """@verify=ARCHPK.121 the committed model becomes the next published revision."""

    def test_a_dry_run_writes_nothing(self) -> None:
        before = self.manifest.read_bytes()
        said = self.run_it(write=False)
        self.assertEqual(self.stand.writes, [])
        self.assertEqual(self.manifest.read_bytes(), before)
        self.assertIn("would model_elements.create c-11", said)
        self.assertIn("would model_elements.update st-01", said)
        self.assertIn("nothing was written", said)

    def test_the_run_publishes_the_committed_model_and_records_what_was_returned(self) -> None:
        self.run_it(write=True)
        stored = {row["meta"]["key"]: row for row in self.stand.rows["model_elements"].values()}
        self.assertEqual(set(stored), {e["key"] for e in self.document["elements"]})
        for element in self.document["elements"]:
            kept = stored[element["key"]]["meta"]
            self.assertEqual({name: kept.get(name) for name in element["meta"]}, element["meta"])
        self.assertEqual(sum(1 for row in stored.values() if row["meta"].get("type") == "stage"), 14)

        after = json.loads(self.manifest.read_text())
        revision = self.stand.model["published_revision_id"]
        self.assertEqual(after["published_revision_id"], revision)
        self.assertEqual(after["content_hash"], self.stand.revisions[revision])
        self.assertEqual(after["content_hash"], self.stand.graph_hash())
        self.assertEqual(after["published_version"], self.stand.model["version"])
        self.assertEqual(after["model_state"], "published")
        self.assertEqual(after["counts"]["capability_active"], 24)
        self.assertEqual(after["counts"]["stage"], 14)
        # The Board decided on the earlier revision, not on this one.
        self.assertIsNone(after["board_decision_id"])

    def test_a_second_run_writes_no_row_and_publishes_nothing(self) -> None:
        self.run_it(write=True)
        revision, mirror = self.stand.model["published_revision_id"], self.manifest.read_bytes()
        self.stand.writes.clear()
        self.assertIn("already published", self.run_it(write=True))
        self.assertEqual(self.stand.writes, ["models.validate"])
        self.assertEqual(self.stand.model["published_revision_id"], revision)
        self.assertEqual(self.manifest.read_bytes(), mirror)


class Resumption(Case):
    """@verify=ARCHPK.122 a run that stops half-way is finished by the next one."""

    def test_an_interrupted_run_is_completed_without_a_double_row(self) -> None:
        planned = len(publisher.make_plan(
            self.document, publisher.read_live(self.stand, self.stand.model["id"]),
            loader.archimate_layers()))
        earlier = self.stand.model["published_revision_id"]
        written = 0
        # Inside the elements, inside the view contents, and after the last row before publication.
        for stop in (100, planned - 110, 10):
            self.stand.writes.clear()
            self.stand.kill_after = stop
            with self.assertRaises(Killed):
                self.run_it(write=True)
            written += stop
            self.assertEqual(self.stand.model["published_revision_id"], earlier)
        self.assertEqual(written, planned)
        self.stand.kill_after = None
        self.stand.writes.clear()
        self.run_it(write=True)
        self.assertEqual(self.stand.writes, ["models.validate", "models.publish"])
        self.assertEqual(len(self.stand.rows["model_elements"]), len(self.document["elements"]))
        self.assertEqual(len(self.stand.rows["model_relationships"]),
                         len(self.document["relationships"]))
        self.assertEqual(len(self.stand.rows["view_objects"]),
                         sum(len(view["objects"]) for view in self.document["views"]))

    def test_a_publication_whose_mirror_was_not_written_is_not_repeated(self) -> None:
        mirror = self.manifest.read_bytes()
        self.run_it(write=True)
        finished, revision = self.manifest.read_bytes(), self.stand.model["published_revision_id"]
        self.manifest.write_bytes(mirror)
        self.run_it(write=True)
        self.assertEqual(self.stand.model["published_revision_id"], revision)
        self.assertEqual(self.manifest.read_bytes(), finished)


class Refused(Case):
    """@verify=ARCHPK.123 nothing is published that the product or the document contradicts."""

    def refused(self, reason: str) -> None:
        earlier, mirror = self.stand.model["published_revision_id"], self.manifest.read_bytes()
        with self.assertRaisesRegex(publisher.Refusal, reason):
            self.run_it(write=True)
        self.assertEqual(self.stand.model["published_revision_id"], earlier)
        self.assertEqual(self.manifest.read_bytes(), mirror)

    def test_a_live_element_the_document_does_not_have_stops_the_run_before_any_write(self) -> None:
        self.stand.call("model_elements.create", {"kind": "goal", "name": "GO-13", "documentation": "",
                                                  "meta": {"authoring_key": "go-13"}})
        self.stand.writes.clear()
        self.refused(r"does not have: \['go-13'\]")
        self.assertEqual(self.stand.writes, [])

    def test_a_graph_over_the_revision_limit_stops_the_run_before_any_write(self) -> None:
        limit = publisher.REVISION_MAX_BYTES
        self.addCleanup(setattr, publisher, "REVISION_MAX_BYTES", limit)
        publisher.REVISION_MAX_BYTES = 100_000
        self.refused("over the limit")
        self.assertEqual(self.stand.writes, [])

    def test_a_failed_validation_is_not_published(self) -> None:
        self.stand.findings = [{"code": "illegal_relationship_endpoints"}]
        self.refused("illegal_relationship_endpoints")


if __name__ == "__main__":
    unittest.main()
