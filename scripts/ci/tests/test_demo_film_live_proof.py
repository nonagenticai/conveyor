#!/usr/bin/env python3
"""#3444 DFHARDEN-3.1 / DFHARDEN-3.2 — offline regression harness for
`scripts/ci/tests/demo_film_live_proof.py`.

Stubs both `kubectl` (the operator action path) and `ffprobe` (the independent local probe), so
the live-proof script's staging/atomic-swap behaviour, recorded probe mode/arguments and
assertion-gated `passed` are exercised without a cluster:

  DFHARDEN-3.1  a mid-run failure leaves the previous `raw/` and `live-proof.json` byte-identical
                (no mixed old proof and new raw files); a successful run swaps both atomically
                from its staging location.
  DFHARDEN-3.2  the evidence records the selected `--probe-evidence` mode and invocation
                arguments, the report's `probe_source` agrees with the mode, and `passed` is true
                only when verdict, zero findings, acceptance shape/duration/marks/captions/
                checked documents all hold; otherwise the script exits non-zero and writes no
                passing `live-proof.json`.

Run: python3 -I scripts/ci/tests/test_demo_film_live_proof.py [DFHARDEN-3.1|DFHARDEN-3.2]
"""

from __future__ import annotations

import argparse
import json
import os
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SCRIPT = ROOT / "scripts" / "ci" / "tests" / "demo_film_live_proof.py"
PPTX_TYPE = "application/vnd.openxmlformats-officedocument.presentationml.presentation"

STUB_FFPROBE = """#!/usr/bin/env python3
import json
print(json.dumps({
    "streams": [
        {"codec_type": "video", "codec_name": "h264", "profile": "High", "pix_fmt": "yuv420p",
         "width": 1920, "height": 1080, "display_aspect_ratio": "16:9",
         "avg_frame_rate": "30/1", "r_frame_rate": "30/1", "duration": "4.026000"},
        {"codec_type": "audio", "codec_name": "aac", "sample_rate": "48000", "channels": 2,
         "duration": "4.026000"},
        {"codec_type": "subtitle", "codec_name": "mov_text"}
    ],
    "format": {"format_name": "mov,mp4,m4a,3gp,3g2,mj2", "duration": "4.026000"}
}))
"""

STUB_KUBECTL_TEMPLATE = r'''#!/usr/bin/env python3
import base64
import hashlib
import io
import json
import sys
import uuid
import zipfile
from pathlib import Path

CONFIG = __CONFIG__
STATE_PATH = Path(__STATE__)
PPTX_TYPE = "application/vnd.openxmlformats-officedocument.presentationml.presentation"


def load():
    if STATE_PATH.exists():
        return json.loads(STATE_PATH.read_text(encoding="utf-8"))
    return {"docs": {}, "narrations": {}}


def save(state):
    STATE_PATH.parent.mkdir(parents=True, exist_ok=True)
    STATE_PATH.write_text(json.dumps(state), encoding="utf-8")


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def store(state, content_type, data, title=""):
    doc_id = str(uuid.uuid4())
    state["docs"][doc_id] = {
        "content_type": content_type,
        "content": base64.b64encode(data).decode("ascii"),
        "title": title,
        "hash": sha256(data),
        "size": len(data),
    }
    return doc_id, sha256(data), len(data)


def output_of(action, payload, state):
    if action == "media.capabilities":
        return {"actions": ["media.verify_recording", "produce.demo_film"]}
    if action == "produce.blueprints":
        return {
            "blueprints": [{
                "key": "demo_video",
                "phases": [
                    {"id": "film_storyboard", "action": "produce.film_storyboard"},
                    {"id": "vo_pack", "action": "produce.vo_pack"},
                    {"id": "film_timeline", "action": "produce.film_timeline"},
                    {"id": "demo_film", "action": "produce.demo_film"},
                    {"id": "verify_recording", "action": "media.verify_recording"},
                    {"id": "package", "action": "produce.package"},
                ],
            }],
            "unresolved": [],
        }
    if action == "procedures.get":
        return {
            "id": "01a2a322-782b-7581-8aec-94d867195c35",
            "key": payload.get("key"),
            "status": "published",
        }
    if action == "processes.get":
        return {
            "id": "01a2a322-4b5e-7863-85d5-c4c15f6f27d2",
            "key": payload.get("key"),
            "status": "published",
            "version": 1,
            "steps": [{"position": 1}],
        }
    if action == "produce.film_storyboard":
        scenes = [
            {
                "id": scene.get("id"),
                "index": index,
                "seconds": scene.get("seconds"),
                "duration_ms": int(round(float(scene.get("seconds") or 0) * 1000)),
                "kind": scene.get("kind"),
                "slide": scene.get("slide"),
                "source": scene.get("source"),
                "visual": "visual for %s" % scene.get("id"),
                "on_screen_text": scene.get("on_screen_text") or "",
                "narration": scene.get("narration") or "",
            }
            for index, scene in enumerate(payload.get("scenes") or [])
        ]
        patch = CONFIG.get("storyboard_patch") or {}
        if "scene_ids" in patch:
            scenes = [s for s in scenes if s.get("id") in patch["scene_ids"]]
        if "schema" in patch:
            schema = patch["schema"]
        else:
            schema = "film.storyboard/1"
        storyboard = {
            "schema": schema,
            "brief": payload.get("brief"),
            "target_duration_ms": payload.get("target_duration_ms"),
            "total_duration_ms": sum(s["duration_ms"] for s in scenes),
            "scenes": scenes,
        }
        raw = json.dumps(storyboard, sort_keys=True).encode("utf-8")
        doc_id, digest, size = store(state, "application/json", raw, "storyboard")
        return {
            "document_id": doc_id,
            "total_duration_ms": storyboard["total_duration_ms"],
            "scene_count": len(scenes),
            "bytes": size,
        }
    if action == "documents.create":
        data = base64.b64decode(payload.get("content_base64") or "")
        title = payload.get("title") or ""
        doc_id, digest, size = store(state, payload.get("content_type"), data, title)
        if "narration S01" in title:
            state["narrations"]["S01"] = doc_id
        if "narration S02" in title:
            state["narrations"]["S02"] = doc_id
        return {"id": doc_id, "content_hash": digest, "byte_len": size, "size_bytes": size}
    if action == "documents.download":
        doc = state["docs"].get(payload.get("id"))
        if doc is None:
            raise RuntimeError("unknown document %r" % (payload.get("id"),))
        return {
            "content_base64": doc["content"],
            "content_hash": doc["hash"],
            "byte_len": doc["size"],
        }
    if action == "produce.vo_pack":
        return {"timing_document_id": str(uuid.uuid4()), "chapters": []}
    if action == "produce.film_timeline":
        chapters = []
        for chapter in payload.get("chapters") or []:
            key = chapter.get("key")
            chapters.append({
                "key": key,
                "kind": chapter.get("kind"),
                "narration_key": chapter.get("narration_key"),
                "narration_document": state.get("narrations", {}).get(key),
                "marks": chapter.get("marks") or [],
                "captions": chapter.get("captions"),
                "seconds": chapter.get("seconds"),
                "slide": chapter.get("slide"),
                "image": chapter.get("image"),
            })
        patch = CONFIG.get("timeline_patch") or {}
        for chapter in chapters:
            if chapter.get("key") in patch:
                chapter.update(patch[chapter["key"]])
        timeline = {"schema": "conveyor.film_timeline/1", "chapters": chapters}
        raw = json.dumps(timeline, sort_keys=True).encode("utf-8")
        doc_id, digest, size = store(state, "application/json", raw, "timeline")
        return {"document_id": doc_id, "content_hash": digest, "byte_len": size}
    if action == "produce.demo_film":
        film_id, _, _ = store(
            state, "video/mp4", b"\x00\x00\x00\x18ftypisom\x00\x00\x02\x00", "film"
        )
        marks_id, _, _ = store(
            state,
            "application/json",
            json.dumps([
                {"key": "intro", "at_seconds": 1.0},
                {"key": "outro", "at_seconds": 2.5},
            ]).encode("utf-8"),
            "marks",
        )
        captions_id, _, _ = store(
            state,
            "application/x-subrip",
            b"1\n00:00:00,000 --> 00:00:02,000\nOpening caption\n"
            b"2\n00:00:02,000 --> 00:00:04,000\nClosing caption\n",
            "captions",
        )
        deck_id, _, _ = store(state, PPTX_TYPE, b"PK\x03\x04deck", "deck")
        return {
            "film_document_id": film_id,
            "duration_s": 4.026,
            "marks_document_id": marks_id,
            "captions_srt_document_id": captions_id,
            "deck_pptx_document_id": deck_id,
        }
    if action == "media.verify_recording":
        source = "supplied" if "probe_evidence" in payload else "ffprobe"
        shape = {
            "width": 1920,
            "height": 1080,
            "display_aspect_ratio": "16:9",
            "aspect": "16:9",
            "fps": 30.0,
            "video_codec": "h264",
            "video_profile": "High",
            "pix_fmt": "yuv420p",
            "audio_codec": "aac",
            "audio_sample_rate": 48000,
            "audio_channels": 2,
            "subtitle_codec": "mov_text",
            "duration_seconds": 4.026,
        }
        out = {
            "verdict": "pass",
            "findings": [],
            "shape": shape,
            "duration_seconds": 4.026,
            "expected_duration_seconds": 4.0,
            "checked_documents": ["film", "captions", "deck", "marks"],
            "scan_findings": 0,
            "probe_source": source,
        }
        overrides = CONFIG.get("report") or {}
        for key, value in overrides.items():
            if key == "shape":
                shape.update(value)
            else:
                out[key] = value
        report = {
            "schema": "conveyor.verify_recording/1",
            "verdict": out["verdict"],
            "film_document_id": payload.get("film_document"),
            "probe_source": out["probe_source"],
            "findings": out["findings"],
            "shape": out["shape"],
            "duration_seconds": out["duration_seconds"],
            "expected_duration_seconds": out["expected_duration_seconds"],
            "scan": {"findings": out["scan_findings"]},
            "checked_documents": out["checked_documents"],
        }
        raw = json.dumps(report, sort_keys=True).encode("utf-8")
        report_id, digest, size = store(state, "application/json", raw, "report")
        out.update({
            "report_document_id": report_id,
            "report_content_hash": digest,
            "report_size_bytes": size,
        })
        return out
    if action == "decks.render":
        data = b"%PDF-1.4\n1 0 obj\n<<>>\nendobj\ntrailer\n<<>>\n%%EOF\n"
        doc_id, digest, size = store(state, "application/pdf", data, "deck")
        return {
            "document_id": doc_id,
            "format": "pdf",
            "media_type": "application/pdf",
            "pages": 1,
            "sha256": digest,
            "byte_len": size,
        }
    if action == "produce.package":
        corpus = state["docs"][payload["selector_corpus_document"]]
        entries = []
        zip_buffer = io.BytesIO()
        with zipfile.ZipFile(zip_buffer, "w", zipfile.ZIP_STORED) as archive:
            for key in ("file_map", "shared_files"):
                for entry in payload.get(key) or []:
                    doc = state["docs"][entry["document_id"]]
                    raw = base64.b64decode(doc["content"])
                    entries.append({
                        "path": entry["path"],
                        "document_id": entry["document_id"],
                        "content_type": doc["content_type"],
                        "size_bytes": len(raw),
                        "content_hash": sha256(raw),
                        "shared": key == "shared_files",
                    })
                    archive.writestr(entry["path"], raw)
        archive_bytes = zip_buffer.getvalue()
        manifest = {
            "schema": "conveyor.package/1",
            "name": payload.get("name"),
            "version": payload.get("version"),
            "date": payload.get("date"),
            "file_map": entries,
            "shared_files": [e["path"] for e in entries if e["shared"]],
            "scan": {"findings": [], "scanned_entries": len(entries) + 2},
        }
        manifest_raw = json.dumps(manifest, sort_keys=True).encode("utf-8")
        manifest_id, manifest_hash, manifest_size = store(
            state, "application/json", manifest_raw, "package manifest"
        )
        index_raw = b"# Package index\n"
        index_id, index_hash, index_size = store(
            state, "text/markdown", index_raw, "package index"
        )
        delivery = {
            "schema": "conveyor.delivery/1",
            "source_hash": sha256(manifest_raw),
            "entries": [{"path": "package-manifest.json"}],
        }
        delivery_raw = json.dumps(delivery, sort_keys=True).encode("utf-8")
        delivery_id, delivery_hash, delivery_size = store(
            state, "application/json", delivery_raw, "delivery manifest"
        )
        zip_id, zip_hash, zip_size = store(
            state, "application/zip", archive_bytes, "package zip"
        )
        out = {
            "manifest_document_id": manifest_id,
            "manifest_content_hash": manifest_hash,
            "index_document_id": index_id,
            "index_content_hash": index_hash,
            "zip_document_id": zip_id,
            "zip_content_hash": zip_hash,
            "zip_size_bytes": zip_size,
            "delivery_manifest_document_id": delivery_id,
            "delivery_source_hash": delivery["source_hash"],
            "scan_findings": 0,
        }
        patch = CONFIG.get("package_patch") or {}
        for key, value in patch.items():
            out[key] = value
        _ = (corpus, manifest_size, index_size, delivery_hash, delivery_size)
        return out
    raise RuntimeError("stub kubectl: unknown action %r" % (action,))


def main(argv):
    if any("/version" in arg for arg in argv):
        names = [
            "produce.film_storyboard", "produce.vo_pack", "produce.film_timeline",
            "produce.demo_film", "media.verify_recording", "decks.render",
            "produce.package", "produce.blueprints", "procedures.get", "processes.get",
            "process_runs.start", "documents.create", "documents.download",
        ]
        print(json.dumps({
            "git_sha": "2389a9f0e0f096227887f3befdd169557f41d6c6",
            "build_time": "2026-12-23T11:31:33Z",
            "actions": [
                {"name": name, "version": 1, "kind": "internal"} for name in names
            ],
        }))
        return 0
    if "get" in argv and "pods" in argv:
        print(json.dumps({"items": [{
            "metadata": {"name": "conveyor-0", "creationTimestamp": "2026-12-23T00:00:00Z"},
            "spec": {"containers": [{"image": "conveyor:test"}]},
        }]}))
        return 0
    if "--name" not in argv:
        print("stub kubectl: no --name in %r" % (argv,), file=sys.stderr)
        return 2
    action = argv[argv.index("--name") + 1]
    raw = sys.stdin.read()
    envelope = json.loads(raw) if raw.strip() else {}
    payload = envelope.get("input", envelope)
    if CONFIG.get("fail_action") == action:
        print("stub kubectl: injected failure for %s" % action, file=sys.stderr)
        return 1
    state = load()
    out = output_of(action, payload, state)
    save(state)
    print(json.dumps({
        "request_id": str(uuid.uuid4()),
        "duration_ms": 1,
        "output": out,
    }))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
'''


def write_executable(path: Path, content: str) -> Path:
    path.write_text(content, encoding="utf-8")
    path.chmod(path.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
    return path


class Stubs:
    def __init__(self, workdir: Path, config: dict | None = None):
        self.workdir = workdir
        self.stubs = workdir / "stubs"
        self.stubs.mkdir(parents=True, exist_ok=True)
        self.state = self.stubs / "state.json"
        if self.state.exists():
            self.state.unlink()
        self.kubectl = write_executable(
            self.stubs / "kubectl",
            STUB_KUBECTL_TEMPLATE.replace("__CONFIG__", repr(config or {})).replace(
                "__STATE__", repr(str(self.state))
            ),
        )
        self.ffprobe = write_executable(self.stubs / "ffprobe", STUB_FFPROBE)

    def run(self, evidence_dir: Path, probe_evidence: str = "auto", extra=()):
        cmd = [
            sys.executable,
            "-I",
            str(SCRIPT),
            "--kubectl",
            str(self.kubectl),
            "--tenant",
            "nonagentic",
            "--actor-id",
            "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
            "--evidence-dir",
            str(evidence_dir),
            "--probe-evidence",
            probe_evidence,
            *extra,
        ]
        env = dict(os.environ)
        env["FFPROBE_BIN"] = str(self.ffprobe)
        return subprocess.run(
            cmd, cwd=ROOT, capture_output=True, text=True, env=env, timeout=120
        )


def snapshot_bundle(evidence_dir: Path) -> dict[str, bytes]:
    if not evidence_dir.exists():
        return {}
    return {
        str(path.relative_to(evidence_dir)): path.read_bytes()
        for path in sorted(evidence_dir.rglob("*"))
        if path.is_file()
    }


def leftover_artifacts(workdir: Path) -> list[str]:
    return [
        entry.name
        for entry in workdir.iterdir()
        if ".staging-" in entry.name or ".backup-" in entry.name
    ]


def verify(scenario: str):
    def wrap(function):
        function._verify = scenario
        return function

    return wrap


class LiveProofTests(unittest.TestCase):
    # @verify=DFHARDEN-3.1
    @verify("DFHARDEN-3.1")
    def test_dfharden_3_1_failed_run_leaves_bundle_and_success_swaps_atomically(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)
            evidence = work / "evidence"
            (evidence / "raw").mkdir(parents=True)
            (evidence / "raw" / "old.json").write_bytes(b'{"old": true}\n')
            (evidence / "live-proof.json").write_bytes(b'{"passed": true, "old": true}\n')
            before = snapshot_bundle(evidence)

            # A mid-run failure (produce.demo_film fails inside the stub) leaves the previous
            # bundle byte-identical: no partial raw files, no new live-proof.json, no mix.
            failing = Stubs(work / "failing-stubs", {"fail_action": "produce.demo_film"})
            result = failing.run(evidence)
            self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("FAIL", result.stderr)
            self.assertEqual(snapshot_bundle(evidence), before)
            self.assertEqual(leftover_artifacts(work), [], "staging/backup cleaned on failure")

            # A complete run swaps raw/ and live-proof.json together from the staging location.
            success = Stubs(work / "success-stubs", {})
            result = success.run(evidence)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("ok:", result.stdout)
            self.assertEqual(leftover_artifacts(work), [], "staging/backup cleaned on success")

            doc = json.loads((evidence / "live-proof.json").read_text(encoding="utf-8"))
            self.assertIs(doc["passed"], True)
            self.assertEqual(doc["probe_evidence_mode"], "auto")
            raw = evidence / "raw"
            self.assertFalse((raw / "old.json").exists(), "old raw files are replaced, not mixed")
            expected_raw = {
                "media_capabilities.json",
                "version.json",
                "produce_blueprints.json",
                "procedures_get.json",
                "processes_get.json",
                "fixture_documents.json",
                "produce_film_storyboard.json",
                "storyboard_document.json",
                "produce_vo_pack.json",
                "produce_film_timeline.json",
                "timeline_document.json",
                "produce_demo_film.json",
                "media_verify_recording.json",
                "verification_report.json",
                "decks_render.json",
                "deck_document.json",
                "produce_package.json",
                "package_manifest.json",
                "package_index.json",
                "package_delivery_manifest.json",
                "package_zip_entries.json",
            }
            self.assertEqual(expected_raw, {p.name for p in raw.iterdir()})
            # The staged live-proof.json and raw/ belong to the same run.
            verify_raw = json.loads((raw / "media_verify_recording.json").read_text("utf-8"))
            self.assertEqual(
                verify_raw["output"]["report_document_id"],
                doc["verification_report"]["document_id"],
            )
            report_raw = json.loads((raw / "verification_report.json").read_text("utf-8"))
            self.assertEqual(report_raw["verdict"], "pass")
            self.assertEqual(report_raw["probe_source"], "ffprobe")
            self.assertEqual(
                doc["verification_report"]["probe_source"], report_raw["probe_source"]
            )

    # @verify=DFHARDEN-3.2
    @verify("DFHARDEN-3.2")
    def test_dfharden_3_2_records_probe_mode_and_gates_passed_on_assertions(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)

            # auto: the deployed action probes the film itself -> probe_source ffprobe.
            auto_dir = work / "auto"
            auto = Stubs(work / "auto-stubs", {})
            result = auto.run(auto_dir, probe_evidence="auto")
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            doc = json.loads((auto_dir / "live-proof.json").read_text(encoding="utf-8"))
            self.assertIs(doc["passed"], True)
            self.assertEqual(doc["probe_evidence_mode"], "auto")
            self.assertEqual(doc["invocation"]["probe_evidence"], "auto")
            self.assertEqual(doc["invocation"]["arguments"]["probe_evidence"], "auto")
            self.assertIn("--probe-evidence", doc["invocation"]["cli_argv"])
            self.assertIn("auto", doc["invocation"]["cli_argv"])
            self.assertEqual(doc["verification_report"]["probe_source"], "ffprobe")
            self.assertEqual(
                doc["steps"]["media_verify_recording"]["output"]["probe_source"], "ffprobe"
            )

            # supplied: the locally recorded probe is passed in -> probe_source supplied.
            supplied_dir = work / "supplied"
            supplied = Stubs(work / "supplied-stubs", {})
            result = supplied.run(supplied_dir, probe_evidence="supplied")
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            doc = json.loads((supplied_dir / "live-proof.json").read_text(encoding="utf-8"))
            self.assertIs(doc["passed"], True)
            self.assertEqual(doc["probe_evidence_mode"], "supplied")
            self.assertEqual(doc["invocation"]["probe_evidence"], "supplied")
            self.assertEqual(doc["verification_report"]["probe_source"], "supplied")
            self.assertEqual(
                doc["steps"]["media_verify_recording"]["output"]["probe_source"], "supplied"
            )
            raw_input = json.loads(
                (supplied_dir / "raw" / "media_verify_recording.json").read_text("utf-8")
            )
            self.assertEqual(raw_input["output"]["verdict"], "pass")
            self.assertEqual(raw_input["output"]["findings"], [])

            # Every gate failure exits non-zero and leaves the previous bundle byte-identical.
            failures = [
                ("verdict", "auto", {"report": {"verdict": "fail"}}),
                (
                    "findings",
                    "auto",
                    {
                        "report": {
                            "findings": [
                                {"code": "malformed_shape", "field": "shape", "detail": "x"}
                            ]
                        }
                    },
                ),
                ("scan_findings", "auto", {"report": {"scan_findings": 1}}),
                ("shape", "auto", {"report": {"shape": {"width": 1280, "height": 720}}}),
                ("duration", "auto", {"report": {"duration_seconds": 5.0}}),
                ("expected_duration", "auto", {"report": {"expected_duration_seconds": 4.5}}),
                (
                    "checked_documents",
                    "auto",
                    {"report": {"checked_documents": ["film", "captions", "deck"]}},
                ),
                ("probe_source_mismatch_auto", "auto", {"report": {"probe_source": "supplied"}}),
                (
                    "probe_source_mismatch_supplied",
                    "supplied",
                    {"report": {"probe_source": "ffprobe"}},
                ),
                (
                    "marks",
                    "auto",
                    {"timeline_patch": {"S01": {"marks": [{"key": "wrong", "at_seconds": 9.0}]}}},
                ),
                ("captions", "auto", {"timeline_patch": {"S01": {"captions": "Wrong caption"}}}),
            ]
            for name, mode, config in failures:
                case_dir = work / f"case-{name}"
                (case_dir / "raw").mkdir(parents=True)
                (case_dir / "raw" / "old.json").write_bytes(b'{"old": true}\n')
                (case_dir / "live-proof.json").write_bytes(
                    b'{"passed": true, "previous": true}\n'
                )
                before = snapshot_bundle(case_dir)
                stubs = Stubs(work / f"stubs-{name}", config)
                result = stubs.run(case_dir, probe_evidence=mode)
                self.assertNotEqual(
                    result.returncode,
                    0,
                    f"{name}: expected non-zero exit: {result.stdout}{result.stderr}",
                )
                self.assertIn("acceptance assertion failed", result.stderr, name)
                self.assertEqual(snapshot_bundle(case_dir), before, f"{name}: bundle changed")
                self.assertEqual(
                    leftover_artifacts(work), [], f"{name}: staging/backup left behind"
                )

    # @verify=DFFULL-3.1
    @verify("DFFULL-3.1")
    def test_dffull_3_1_missing_or_tampered_storyboard_and_package_fail_closed(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)
            for name, config, expected in (
                (
                    "package-scan",
                    {"package_patch": {"scan_findings": 1}},
                    "package scan findings 1",
                ),
                (
                    "package-missing-zip",
                    {"package_patch": {"zip_document_id": None}},
                    "produce.package returned incomplete ids",
                ),
                (
                    "storyboard-scene",
                    {"storyboard_patch": {"scene_ids": ["S01"]}},
                    "storyboard scenes are ['S01']",
                ),
            ):
                case_dir = work / name
                (case_dir / "raw").mkdir(parents=True)
                (case_dir / "raw" / "old.json").write_bytes(b'{"old": true}\n')
                (case_dir / "live-proof.json").write_bytes(
                    b'{"passed": true, "previous": true}\n'
                )
                before = snapshot_bundle(case_dir)
                stubs = Stubs(work / f"stubs-{name}", config)
                result = stubs.run(case_dir)
                self.assertNotEqual(
                    result.returncode,
                    0,
                    f"{name}: expected non-zero exit: {result.stdout}{result.stderr}",
                )
                self.assertIn(expected, result.stderr, name)
                self.assertEqual(snapshot_bundle(case_dir), before, f"{name}: bundle changed")
                self.assertEqual(
                    leftover_artifacts(work), [], f"{name}: staging/backup left behind"
                )


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("scenario", nargs="?", help="DFHARDEN-3.1 or DFHARDEN-3.2")
    args = parser.parse_args(argv)
    classes = [LiveProofTests]
    suite = unittest.TestSuite()
    matched = 0
    for cls in classes:
        for name in sorted(dir(cls)):
            if not name.startswith("test_"):
                continue
            method = getattr(cls, name)
            tag = getattr(method, "_verify", None)
            if args.scenario is not None and tag != args.scenario:
                continue
            suite.addTest(cls(name))
            matched += 1
    if matched == 0:
        print(f"no tests for scenario {args.scenario!r}", file=sys.stderr)
        return 2
    runner = unittest.TextTestRunner(verbosity=2)
    result = runner.run(suite)
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
