#!/usr/bin/env python3
"""conveyor#3483 — the complete live demo-film package proof on the deployed conveyor.

Drives the deployed operator action path only (the same transport as
`scripts/ci/tests/coding_live_proof.py`):

  preflight /version, produce.blueprints, procedures.get/processes.get for the seeded assembly
  -> upload fixture documents (two slide PNGs, two supplied narration WAVs, selector corpus/support files)
  -> produce.film_storyboard (the stored storyboard document feeds the chain)
  -> produce.vo_pack (supplied audio per scene)
  -> produce.film_timeline (voice_over_document resolves each chapter's narration_key)
  -> produce.demo_film (timeline_document, soft captions, 1920x1080 30 fps)
  -> media.verify_recording (ffprobe shape, marks, captions, deck, secret scan)
  -> decks.render (a stored PDF deck document)
  -> produce.package (manifest, index, delivery manifest and ZIP export)

and writes the dated evidence bundle under `--evidence-dir`. The committed evidence is asserted
offline by `crates/actions/tests/demo_film_package_live_evidence.rs`; the earlier film/deck bundle
remains asserted by `crates/actions/tests/demo_film_live_evidence.rs`.

The bundle is staged in a sibling staging directory and swapped in atomically only after the
full run and the acceptance assertions pass (DFHARDEN-3.1). The evidence records the selected
`--probe-evidence` mode and invocation arguments, and `passed` is set true only after the
verifier report's verdict, findings, shape, duration, marks, captions, checked documents and
probe-source consistency with the mode are asserted (DFHARDEN-3.2). Any failure leaves the
previous bundle byte-identical and exits non-zero.

Environment:
  CONVEYOR_KUBECTL   kubectl command (default `kubectl`; prefix with ssh/sudo for the control plane)
  TENANT             tenant slug (default `nonagentic`)
  ACTOR_ID           member uuid to act as (default the georgiedekker member)
  FFPROBE_BIN        ffprobe binary for the independent local probe (default PATH/Homebrew)
"""

from __future__ import annotations

import argparse
import base64
import io
import json
import os
import shlex
import shutil
import struct
import subprocess
import sys
import tempfile
import uuid
import wave
import zipfile
import zlib
from datetime import UTC, datetime
from pathlib import Path

UNIT = "conveyor#3483"
VERIFY = "DFFULL-1"
DEFAULT_ACTOR = "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e"
DEFAULT_EVIDENCE = Path("docs/evidence/demo-film/2026-12-23-package")
FILM_TITLE = "Demo film live proof"
DECK = {"title": FILM_TITLE, "slides": [{"layout": "title", "title": FILM_TITLE}]}
SCENES = [
    {"key": "S01", "kind": "slide", "seconds": 2.0, "text": "Demo film live proof opening scene."},
    {"key": "S02", "kind": "still", "seconds": 2.0, "text": "Demo film live proof closing scene."},
]
MARKS = {
    "S01": [{"key": "intro", "at_seconds": 1.0}],
    "S02": [{"key": "outro", "at_seconds": 0.5}],
}
CAPTIONS = {"S01": "Opening caption", "S02": "Closing caption"}
EXPECTED_MARKS = [
    {"key": "intro", "at_seconds": 1.0},
    {"key": "outro", "at_seconds": 2.5},
]
EXPECTED_DURATION = 4.0

REQUIRED_ACTIONS = [
    "produce.film_storyboard",
    "produce.vo_pack",
    "produce.film_timeline",
    "produce.demo_film",
    "media.verify_recording",
    "decks.render",
    "produce.package",
    "produce.blueprints",
    "procedures.get",
    "processes.get",
    "process_runs.start",
    "documents.create",
    "documents.download",
]
REQUIRED_BLUEPRINT_PHASES = {
    "film_storyboard": "produce.film_storyboard",
    "vo_pack": "produce.vo_pack",
    "film_timeline": "produce.film_timeline",
    "demo_film": "produce.demo_film",
    "verify_recording": "media.verify_recording",
    "package": "produce.package",
}
ASSEMBLY_PROCEDURE_KEY = "merqi.demo_package.assemble"
ASSEMBLY_PROCESS_KEY = "merqi.demo_package.assemble.process"
SELECTOR_CORPUS = {
    "selectors": [
        {"id": "SEL-1", "status": "proven"},
        {"id": "SEL-2", "status": "proven"},
        {"id": "SEL-3", "status": "proven"},
        {"id": "SEL-4", "status": "pending"},
    ]
}
SUPPORT_DOCUMENTS = {
    "environment": "# Environment\n\nPublic demo URL https://demo.example.com/watch\n",
    "readiness": "# Readiness\n\nThree of four selectors are proven and one is pending.\n",
    "scenes": "# Scenes\n\nTwo recorded demo scenes, opening and closing.\n",
    "shared": "# Conveyor notes\n\nRole names: operator, reviewer. Demo identities: Alice Demo.\n",
}
EXPECTED_PACKAGE_FILES = {
    "environment/environment.md",
    "technical/readiness.md",
    "scenes/scenes.md",
    "conveyor/README.md",
    "film/storyboard.json",
    "film/timeline.json",
    "film/marks.json",
    "film/captions.srt",
    "film/demo-film.mp4",
    "film/verification.json",
    "deck/deck.pdf",
}


def png_bytes(width: int, height: int, rgb: tuple[int, int, int]) -> bytes:
    """A real solid-colour PNG (no external imaging library)."""

    def chunk(kind: bytes, data: bytes) -> bytes:
        return (
            struct.pack(">I", len(data))
            + kind
            + data
            + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)
        )

    row = b"\x00" + bytes(rgb) * width
    raw = row * height
    header = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def wav_bytes(seconds: float, frequency: float = 440.0, rate: int = 48000) -> bytes:
    """A real 16-bit mono 48 kHz PCM WAV with a quiet sine tone."""
    import math

    frames = int(seconds * rate)
    buf = io.BytesIO()
    with wave.open(buf, "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(rate)
        samples = bytearray()
        for i in range(frames):
            value = int(3000 * math.sin(2 * math.pi * frequency * i / rate))
            samples += struct.pack("<h", value)
        w.writeframes(bytes(samples))
    return buf.getvalue()


class Operator:
    """The deployed conveyor operator action path (admin CLI in the serve pod)."""

    def __init__(self, kubectl: str, tenant: str, actor: str | None):
        self.kubectl = shlex.split(kubectl)
        self.tenant = tenant
        self.actor = actor

    def invoke(self, action: str, payload: dict, timeout: int = 600):
        cmd = [
            *self.kubectl,
            "-n",
            "conveyor",
            "exec",
            "-i",
            "deploy/conveyor",
            "-c",
            "conveyor",
            "--",
            "conveyor",
            "admin",
            "action",
            "invoke",
            "--tenant",
            self.tenant,
            "--name",
            action,
            "--input",
            "/dev/stdin",
        ]
        if self.actor:
            cmd += ["--actor-id", self.actor]
        proc = subprocess.run(
            cmd,
            input=json.dumps({"input": payload}),
            text=True,
            capture_output=True,
            timeout=timeout,
        )
        stdout = proc.stdout.strip()
        result_text = "\n".join(
            line for line in stdout.splitlines() if not line.startswith('{"timestamp"')
        ).strip()
        parsed = None
        if result_text:
            try:
                parsed = json.loads(result_text)
            except json.JSONDecodeError:
                parsed = None
        stderr = (proc.stderr or "").strip()
        return proc.returncode == 0, parsed, stderr, stdout

    def ok(self, action: str, payload: dict, timeout: int = 600) -> dict:
        ok, body, stderr, stdout = self.invoke(action, payload, timeout)
        if not ok or body is None:
            raise RuntimeError(
                f"{action} failed (rc!=0 or non-JSON): stderr={stderr[:800]} stdout={stdout[:800]}"
            )
        return body

    def pods(self) -> list[dict]:
        cmd = [*self.kubectl, "-n", "conveyor", "get", "pods", "-l", "app=conveyor", "-o", "json"]
        proc = subprocess.run(cmd, text=True, capture_output=True, timeout=60)
        if proc.returncode != 0:
            return []
        try:
            doc = json.loads(proc.stdout)
        except json.JSONDecodeError:
            return []
        rows = []
        for item in doc.get("items") or []:
            containers = (item.get("spec") or {}).get("containers") or []
            rows.append(
                {
                    "name": (item.get("metadata") or {}).get("name"),
                    "created_at": (item.get("metadata") or {}).get("creationTimestamp"),
                    "image": containers[0].get("image") if containers else None,
                }
            )
        return rows

    def version(self, timeout: int = 60) -> dict:
        """Read the deployed `/version` document from inside the serve pod."""
        cmd = [
            *self.kubectl,
            "-n",
            "conveyor",
            "exec",
            "deploy/conveyor",
            "-c",
            "conveyor",
            "--",
            "curl",
            "-sS",
            "http://127.0.0.1:8930/version",
        ]
        proc = subprocess.run(cmd, text=True, capture_output=True, timeout=timeout)
        if proc.returncode != 0:
            raise RuntimeError(
                f"GET /version failed (rc={proc.returncode}): "
                f"stderr={proc.stderr[:500]} stdout={proc.stdout[:500]}"
            )
        try:
            return json.loads(proc.stdout)
        except json.JSONDecodeError as error:
            raise RuntimeError(f"GET /version was not JSON: {error}: {proc.stdout[:500]}")


def output_of(body: dict) -> dict:
    if isinstance(body, dict) and isinstance(body.get("output"), dict):
        return body["output"]
    return body if isinstance(body, dict) else {}


def envelope_of(body: dict) -> dict:
    if not isinstance(body, dict):
        return {}
    return {
        key: body.get(key)
        for key in ("request_id", "duration_ms", "output")
        if key in body
    }


def upload(op: Operator, title: str, content_type: str, data: bytes) -> dict:
    body = op.ok(
        "documents.create",
        {
            "title": title,
            "content_type": content_type,
            "content_base64": base64.b64encode(data).decode("ascii"),
        },
    )
    out = output_of(body)
    doc_id = out.get("id")
    if not doc_id:
        raise RuntimeError(f"documents.create {title} returned no id: {body}")
    return {
        "document_id": doc_id,
        "data_bytes": len(data),
        "content_hash": out.get("content_hash"),
        "byte_len": out.get("byte_len") or out.get("size_bytes"),
        "response": envelope_of(body),
    }


def download(op: Operator, document_id: str) -> dict:
    body = op.ok("documents.download", {"id": document_id})
    out = output_of(body)
    raw = base64.b64decode(out.get("content_base64") or "")
    return {
        "document_id": document_id,
        "content_hash": out.get("content_hash"),
        "byte_len": out.get("byte_len"),
        "bytes": raw,
        "response": envelope_of(body),
    }


def ffprobe_binary() -> str:
    for candidate in (
        os.environ.get("FFPROBE_BIN"),
        shutil.which("ffprobe"),
        "/opt/homebrew/bin/ffprobe",
        "/opt/homebrew/opt/ffmpeg-full/bin/ffprobe",
        "/usr/bin/ffprobe",
        "/usr/local/bin/ffprobe",
    ):
        if candidate and Path(candidate).is_file():
            return candidate
    raise RuntimeError("ffprobe not found; set FFPROBE_BIN")


def rate_value(text: str | None) -> float | None:
    if not text:
        return None
    if "/" in text:
        num, den = text.split("/", 1)
        try:
            d = float(den)
            return float(num) / d if d else None
        except ValueError:
            return None
    try:
        return float(text)
    except ValueError:
        return None


def probe_film(data: bytes) -> tuple[dict, dict]:
    with tempfile.NamedTemporaryFile(suffix=".mp4", delete=False) as handle:
        handle.write(data)
        path = Path(handle.name)
    try:
        proc = subprocess.run(
            [
                ffprobe_binary(),
                "-v",
                "error",
                "-show_format",
                "-show_streams",
                "-of",
                "json",
                str(path),
            ],
            text=True,
            capture_output=True,
            timeout=60,
        )
        if proc.returncode != 0:
            raise RuntimeError(f"ffprobe failed: {proc.stderr[:500]}")
        probe = json.loads(proc.stdout)
    finally:
        path.unlink(missing_ok=True)
    streams = probe.get("streams") or []
    video = next((s for s in streams if s.get("codec_type") == "video"), {})
    audio = next((s for s in streams if s.get("codec_type") == "audio"), {})
    subtitle = next(
        (
            s
            for s in streams
            if s.get("codec_type") == "subtitle" and s.get("codec_name") == "mov_text"
        ),
        {},
    )
    fps = rate_value(video.get("avg_frame_rate")) or rate_value(video.get("r_frame_rate"))
    summary = {
        "video_codec": video.get("codec_name"),
        "video_profile": video.get("profile"),
        "pix_fmt": video.get("pix_fmt"),
        "width": video.get("width"),
        "height": video.get("height"),
        "display_aspect_ratio": video.get("display_aspect_ratio"),
        "fps": fps,
        "audio_codec": audio.get("codec_name"),
        "audio_sample_rate": int(audio["sample_rate"]) if audio.get("sample_rate") else None,
        "audio_channels": audio.get("channels"),
        "subtitle_codec": subtitle.get("codec_name"),
        "duration_seconds": float((probe.get("format") or {}).get("duration"))
        if (probe.get("format") or {}).get("duration")
        else None,
    }
    return summary, probe


EXPECTED_CHECKED_DOCUMENTS = {"film", "captions", "deck", "marks"}
FRAME_SECONDS = 1.0 / 30.0
ACCEPTANCE_SHAPE = {
    "width": 1920,
    "height": 1080,
    "display_aspect_ratio": "16:9",
    "aspect": "16:9",
    "video_codec": "h264",
    "video_profile": "High",
    "pix_fmt": "yuv420p",
    "audio_codec": "aac",
    "audio_sample_rate": 48000,
    "audio_channels": 2,
    "subtitle_codec": "mov_text",
}
EXPECTED_TIMELINE_CHAPTERS = {
    "S01": {"kind": "slide", "seconds": 2.0, "marks": MARKS["S01"], "captions": CAPTIONS["S01"]},
    "S02": {"kind": "still", "seconds": 2.0, "marks": MARKS["S02"], "captions": CAPTIONS["S02"]},
}


def require(condition: bool, message: str) -> None:
    if not condition:
        raise RuntimeError(f"acceptance assertion failed: {message}")


def expected_probe_source(probe_mode: str) -> str:
    if probe_mode == "supplied":
        return "supplied"
    if probe_mode == "auto":
        return "ffprobe"
    raise RuntimeError(f"unknown --probe-evidence mode {probe_mode!r}")


def assert_acceptance(evidence: dict, probe_mode: str) -> None:
    """Gate `passed = true` (DFHARDEN-3.2): verdict, findings, shape, duration, marks,
    captions, checked documents and probe-source consistency with the selected mode."""
    source = expected_probe_source(probe_mode)
    require(
        evidence.get("probe_evidence_mode") == probe_mode,
        f"evidence probe mode {evidence.get('probe_evidence_mode')!r} != {probe_mode!r}",
    )
    report = evidence.get("verification_report") or {}
    verify_out = (evidence.get("steps") or {}).get("media_verify_recording", {}).get(
        "output"
    ) or {}
    require(report.get("verdict") == "pass", f"report verdict is {report.get('verdict')!r}")
    require(verify_out.get("verdict") == "pass", f"action verdict is {verify_out.get('verdict')!r}")
    require(
        report.get("findings") == [],
        f"report findings are not empty: {report.get('findings')!r}",
    )
    require(
        verify_out.get("findings") == [],
        f"action findings are not empty: {verify_out.get('findings')!r}",
    )
    require(
        report.get("scan_findings") == 0,
        f"report scan findings: {report.get('scan_findings')!r}",
    )
    require(
        verify_out.get("scan_findings") == 0,
        f"action scan findings: {verify_out.get('scan_findings')!r}",
    )
    require(
        report.get("probe_source") == source,
        f"report probe_source {report.get('probe_source')!r} != {source!r} for mode {probe_mode!r}",
    )
    require(
        verify_out.get("probe_source") == source,
        f"action probe_source {verify_out.get('probe_source')!r} != {source!r} "
        f"for mode {probe_mode!r}",
    )

    shape = report.get("shape") or {}
    for key, expected in ACCEPTANCE_SHAPE.items():
        require(
            shape.get(key) == expected,
            f"report shape {key} is {shape.get(key)!r}, expected {expected!r}",
        )
    fps = shape.get("fps")
    require(
        isinstance(fps, int | float) and abs(float(fps) - 30.0) < 0.01,
        f"report shape fps is {fps!r}, expected 30",
    )
    expected_duration = report.get("expected_duration_seconds")
    require(
        isinstance(expected_duration, int | float)
        and abs(float(expected_duration) - EXPECTED_DURATION) < 1e-6,
        f"report expected duration is {expected_duration!r}, expected {EXPECTED_DURATION}",
    )
    duration = report.get("duration_seconds")
    require(
        isinstance(duration, int | float)
        and abs(float(duration) - EXPECTED_DURATION) <= FRAME_SECONDS + 1e-6,
        f"report duration {duration!r} is not within one frame of {EXPECTED_DURATION}",
    )

    local_probe = (evidence.get("film") or {}).get("local_ffprobe") or {}
    # The local independent probe records `display_aspect_ratio` (not the derived `aspect`).
    for key, expected in ACCEPTANCE_SHAPE.items():
        if key == "aspect":
            continue
        require(
            local_probe.get(key) == expected,
            f"local probe {key} is {local_probe.get(key)!r}, expected {expected!r}",
        )
    local_fps = local_probe.get("fps")
    require(
        isinstance(local_fps, int | float) and abs(float(local_fps) - 30.0) < 0.01,
        f"local probe fps is {local_fps!r}, expected 30",
    )
    local_duration = local_probe.get("duration_seconds")
    require(
        isinstance(local_duration, int | float)
        and abs(float(local_duration) - EXPECTED_DURATION) <= FRAME_SECONDS + 1e-6,
        f"local probe duration {local_duration!r} is not within one frame of {EXPECTED_DURATION}",
    )

    checked = report.get("checked_documents")
    require(
        isinstance(checked, list)
        and len(checked) == len(EXPECTED_CHECKED_DOCUMENTS)
        and set(checked) == EXPECTED_CHECKED_DOCUMENTS,
        f"report checked_documents {checked!r} != {sorted(EXPECTED_CHECKED_DOCUMENTS)}",
    )
    action_checked = verify_out.get("checked_documents")
    require(
        isinstance(action_checked, list)
        and len(action_checked) == len(EXPECTED_CHECKED_DOCUMENTS)
        and set(action_checked) == EXPECTED_CHECKED_DOCUMENTS,
        f"action checked_documents {action_checked!r} != {sorted(EXPECTED_CHECKED_DOCUMENTS)}",
    )

    chapters = {
        chapter.get("key"): chapter
        for chapter in (evidence.get("timeline") or {}).get("chapters") or []
        if isinstance(chapter, dict)
    }
    for key, expected in EXPECTED_TIMELINE_CHAPTERS.items():
        chapter = chapters.get(key)
        require(chapter is not None, f"timeline chapter {key} is missing")
        require(
            chapter.get("kind") == expected["kind"],
            f"chapter {key} kind {chapter.get('kind')!r}",
        )
        require(
            chapter.get("seconds") == expected["seconds"],
            f"chapter {key} seconds {chapter.get('seconds')!r}",
        )
        marks = chapter.get("marks")
        require(
            isinstance(marks, list)
            and any(
                isinstance(mark, dict)
                and mark.get("key") == expected["marks"][0]["key"]
                and mark.get("at_seconds") == expected["marks"][0]["at_seconds"]
                for mark in marks
            ),
            f"chapter {key} marks {marks!r} do not carry {expected['marks']!r}",
        )
        require(
            chapter.get("captions") == expected["captions"],
            f"chapter {key} captions {chapter.get('captions')!r}",
        )
    film = evidence.get("film") or {}
    for field in (
        "document_id",
        "content_hash",
        "marks_document_id",
        "captions_srt_document_id",
        "deck_pptx_document_id",
    ):
        require(bool(film.get(field)), f"film evidence is missing {field}")

    # DFFULL-1.1/1.2: the deployed surface and seeded assembly rows were recorded.
    deployed = evidence.get("deployed") or {}
    version = deployed.get("version") or {}
    require(bool(version.get("git_sha")), "deployed version is missing git_sha")
    actions = version.get("actions") or {}
    require(
        isinstance(actions, dict) and actions,
        f"deployed version action set is not recorded: {actions!r}",
    )
    for action in REQUIRED_ACTIONS:
        require(action in actions, f"deployed /version is missing action {action}")
        entry = actions.get(action) or {}
        require(entry.get("name") == action, f"deployed action {action} entry is malformed")
        require(
            entry.get("version") is not None and bool(entry.get("kind")),
            f"deployed action {action} lacks version/kind",
        )
    blueprint = deployed.get("blueprint") or {}
    require(blueprint.get("key") == "demo_video", f"blueprint key {blueprint.get('key')!r}")
    phases = {
        phase.get("id"): phase.get("action")
        for phase in blueprint.get("phases") or []
        if isinstance(phase, dict)
    }
    for phase, action in REQUIRED_BLUEPRINT_PHASES.items():
        require(
            phases.get(phase) == action,
            f"demo_video phase {phase} is {phases.get(phase)!r}, expected {action!r}",
        )
    procedure = deployed.get("procedure") or {}
    require(
        procedure.get("key") == ASSEMBLY_PROCEDURE_KEY
        and procedure.get("status") == "published"
        and bool(procedure.get("id")),
        f"seeded assembly procedure is not published: {procedure!r}",
    )
    process = deployed.get("process") or {}
    require(
        process.get("key") == ASSEMBLY_PROCESS_KEY
        and process.get("status") == "published"
        and bool(process.get("id"))
        and (process.get("step_count") or 0) >= 1,
        f"seeded assembly process is not published: {process!r}",
    )

    # DFFULL-2.1: the stored storyboard action document was threaded into the chain.
    storyboard = evidence.get("storyboard") or {}
    require(
        storyboard.get("schema") == "film.storyboard/1",
        f"storyboard schema is {storyboard.get('schema')!r}",
    )
    require(
        storyboard.get("scene_count") == 2
        and storyboard.get("scene_ids") == ["S01", "S02"],
        f"storyboard scenes are {storyboard.get('scene_ids')!r}",
    )
    require(
        bool(storyboard.get("document_id"))
        and len(str(storyboard.get("content_hash") or "")) == 64
        and (storyboard.get("byte_len") or 0) > 0,
        f"storyboard document evidence is incomplete: {storyboard!r}",
    )
    steps = evidence.get("steps") or {}
    require(
        (steps.get("produce_film_storyboard") or {}).get("output", {}).get("document_id")
        == storyboard.get("document_id"),
        "the storyboard action did not store the evidence storyboard document",
    )
    for step_name in ("produce_vo_pack", "produce_film_timeline"):
        step_input = (steps.get(step_name) or {}).get("input") or {}
        require(
            step_input.get("storyboard") == storyboard.get("document_id")
            or step_input.get("storyboard_document") == storyboard.get("document_id"),
            f"{step_name} did not thread the storyboard document: {step_input!r}",
        )

    # DFFULL-2.2: the package action stored the manifest, index, ZIP and delivery manifest.
    package = evidence.get("package") or {}
    for field in (
        "manifest_document_id",
        "manifest_content_hash",
        "index_document_id",
        "index_content_hash",
        "zip_document_id",
        "zip_content_hash",
        "delivery_manifest_document_id",
        "delivery_source_hash",
    ):
        require(bool(package.get(field)), f"package evidence is missing {field}")
    require(
        package.get("manifest_schema") == "conveyor.package/1",
        f"package manifest schema {package.get('manifest_schema')!r}",
    )
    require(
        package.get("delivery_schema") == "conveyor.delivery/1",
        f"package delivery schema {package.get('delivery_schema')!r}",
    )
    require(
        package.get("scan_findings") == 0,
        f"package scan findings {package.get('scan_findings')!r}",
    )
    require(
        (package.get("zip_size_bytes") or 0) > 0,
        f"package ZIP size {package.get('zip_size_bytes')!r}",
    )
    require(
        set(package.get("zip_entries") or []) == EXPECTED_PACKAGE_FILES,
        f"package ZIP entries {package.get('zip_entries')!r} != {sorted(EXPECTED_PACKAGE_FILES)}",
    )


def swap_evidence(staging: Path, evidence_dir: Path) -> None:
    """Replace `evidence_dir` (raw/ and live-proof.json together) from the staged sibling."""
    backup = evidence_dir.parent / (
        f".{evidence_dir.name}.backup-{os.getpid()}-{uuid.uuid4().hex}"
    )
    had_existing = evidence_dir.exists()
    if had_existing:
        evidence_dir.rename(backup)
    try:
        staging.rename(evidence_dir)
    except BaseException:
        if had_existing and not evidence_dir.exists() and backup.exists():
            backup.rename(evidence_dir)
        raise
    if had_existing:
        if backup.is_dir():
            shutil.rmtree(backup, ignore_errors=True)
        else:
            backup.unlink(missing_ok=True)


def run(args) -> dict:
    evidence_dir = Path(args.evidence_dir)
    evidence_dir.parent.mkdir(parents=True, exist_ok=True)
    staging = evidence_dir.parent / (
        f".{evidence_dir.name}.staging-{os.getpid()}-{uuid.uuid4().hex}"
    )
    raw_dir = staging / "raw"
    raw_dir.mkdir(parents=True, exist_ok=False)
    try:
        evidence = _run_staged(args, staging, raw_dir)
        swap_evidence(staging, evidence_dir)
        return evidence
    except BaseException:
        shutil.rmtree(staging, ignore_errors=True)
        raise


def _run_staged(args, staging: Path, raw_dir: Path) -> dict:
    op = Operator(args.kubectl, args.tenant, args.actor_id)

    started_at = datetime.now(UTC).isoformat()
    probe_mode = args.probe_evidence
    evidence: dict = {
        "unit": UNIT,
        "verify": VERIFY,
        "tenant": args.tenant,
        "started_at": started_at,
        "probe_evidence_mode": probe_mode,
        "invocation": {
            "probe_evidence": probe_mode,
            "arguments": {
                "kubectl": args.kubectl,
                "tenant": args.tenant,
                "actor_id": args.actor_id,
                "evidence_dir": str(args.evidence_dir),
                "probe_evidence": probe_mode,
            },
            "cli_argv": list(getattr(args, "cli_argv", [])),
        },
        "deployed": {"pods": op.pods()},
        "fixture": {},
        "steps": {},
        "storyboard": {},
        "timeline": {},
        "film": {},
        "verification_report": {},
        "deck": {},
        "package": {},
    }

    def save_raw(name: str, body) -> None:
        (raw_dir / f"{name}.json").write_text(
            json.dumps(body, indent=2, sort_keys=True) + "\n", encoding="utf-8"
        )

    # Preflight: the engine answers and advertises the demo-film capability.
    capabilities = op.ok("media.capabilities", {})
    evidence["steps"]["media_capabilities"] = {
        "envelope": envelope_of(capabilities),
        "output": output_of(capabilities),
    }
    save_raw("media_capabilities", capabilities)
    print("  ok media.capabilities", flush=True)

    # Preflight: deployed build/actions, the demo_video blueprint and the seeded assembly rows.
    version_doc = op.version()
    version_actions = {
        entry.get("name"): entry
        for entry in version_doc.get("actions") or []
        if isinstance(entry, dict) and entry.get("name") in REQUIRED_ACTIONS
    }
    evidence["deployed"]["version"] = {
        "git_sha": version_doc.get("git_sha"),
        "build_time": version_doc.get("build_time"),
        "action_count": len(version_doc.get("actions") or []),
        "actions": version_actions,
    }
    save_raw(
        "version",
        {
            "git_sha": version_doc.get("git_sha"),
            "build_time": version_doc.get("build_time"),
            "action_count": len(version_doc.get("actions") or []),
            "actions": [version_actions[name] for name in REQUIRED_ACTIONS if name in version_actions],
        },
    )
    missing_actions = [name for name in REQUIRED_ACTIONS if name not in version_actions]
    if missing_actions:
        raise RuntimeError(f"deployed /version is missing actions: {missing_actions}")
    print(
        f"  ok /version git_sha={version_doc.get('git_sha')} "
        f"actions={len(version_doc.get('actions') or [])}",
        flush=True,
    )

    blueprints_body = op.ok("produce.blueprints", {})
    blueprints_out = output_of(blueprints_body)
    blueprint = next(
        (
            row
            for row in blueprints_out.get("blueprints") or []
            if isinstance(row, dict) and row.get("key") == "demo_video"
        ),
        None,
    )
    if blueprint is None:
        raise RuntimeError(f"produce.blueprints returned no demo_video: {blueprints_body}")
    evidence["deployed"]["blueprint"] = {
        "key": blueprint.get("key"),
        "phase_count": len(blueprint.get("phases") or []),
        "phases": [
            {"id": phase.get("id"), "action": phase.get("action")}
            for phase in blueprint.get("phases") or []
            if isinstance(phase, dict)
        ],
    }
    save_raw("produce_blueprints", blueprints_body)
    print(f"  ok produce.blueprints demo_video phases={len(blueprint.get('phases') or [])}", flush=True)

    procedure_body = op.ok("procedures.get", {"key": ASSEMBLY_PROCEDURE_KEY})
    procedure_out = output_of(procedure_body)
    evidence["deployed"]["procedure"] = {
        "key": procedure_out.get("key"),
        "id": procedure_out.get("id"),
        "status": procedure_out.get("status"),
    }
    save_raw("procedures_get", procedure_body)
    process_body = op.ok("processes.get", {"key": ASSEMBLY_PROCESS_KEY})
    process_out = output_of(process_body)
    evidence["deployed"]["process"] = {
        "key": process_out.get("key"),
        "id": process_out.get("id"),
        "status": process_out.get("status"),
        "version": process_out.get("version"),
        "step_count": len(process_out.get("steps") or []),
    }
    save_raw("processes_get", process_body)
    print(
        f"  ok procedures.get/processes.get {procedure_out.get('status')}/"
        f"{process_out.get('status')}",
        flush=True,
    )

    # Fixture bytes: two real PNG slides and two quiet WAV narrations.
    png_blue = png_bytes(320, 180, (24, 72, 132))
    png_red = png_bytes(320, 180, (132, 36, 24))
    wav_one = wav_bytes(1.5, 440.0)
    wav_two = wav_bytes(1.0, 554.37)
    updated_blue = upload(op, "Live proof slide 1", "image/png", png_blue)
    updated_red = upload(op, "Live proof slide 2", "image/png", png_red)
    narration_one = upload(op, "Live proof narration S01", "audio/wav", wav_one)
    narration_two = upload(op, "Live proof narration S02", "audio/wav", wav_two)

    # P2.1 — produce.film_storyboard stores the storyboard document the chain consumes.
    storyboard_input = {
        "brief": FILM_TITLE,
        "target_duration_ms": 4000,
        "scenes": [
            {
                "id": "S01",
                "seconds": 2.0,
                "kind": "slide",
                "slide": "0",
                "on_screen_text": "Opening",
                "narration": SCENES[0]["text"],
            },
            {
                "id": "S02",
                "seconds": 2.0,
                "kind": "still",
                "source": "0",
                "on_screen_text": "Closing",
                "narration": SCENES[1]["text"],
            },
        ],
    }
    storyboard_body = op.ok("produce.film_storyboard", storyboard_input, timeout=300)
    storyboard_out = output_of(storyboard_body)
    storyboard_id = storyboard_out.get("document_id")
    if not storyboard_id:
        raise RuntimeError(f"produce.film_storyboard returned no document_id: {storyboard_body}")
    storyboard_download = download(op, storyboard_id)
    stored_storyboard = json.loads(storyboard_download["bytes"].decode("utf-8"))
    storyboard_scenes = stored_storyboard.get("scenes") or []
    evidence["steps"]["produce_film_storyboard"] = {
        "envelope": envelope_of(storyboard_body),
        "input": storyboard_input,
        "output": storyboard_out,
    }
    evidence["storyboard"] = {
        "document_id": storyboard_id,
        "content_hash": storyboard_download["content_hash"],
        "byte_len": storyboard_download["byte_len"],
        "schema": stored_storyboard.get("schema"),
        "scene_count": len(storyboard_scenes),
        "scene_ids": [scene.get("id") for scene in storyboard_scenes if isinstance(scene, dict)],
    }
    save_raw("produce_film_storyboard", storyboard_body)
    save_raw("storyboard_document", stored_storyboard)
    evidence["fixture"] = {
        "slides": [updated_blue, updated_red],
        "narrations": [narration_one, narration_two],
        "storyboard": {
            "document_id": storyboard_id,
            "data_bytes": storyboard_download["byte_len"],
            "content_hash": storyboard_download["content_hash"],
            "byte_len": storyboard_download["byte_len"],
        },
    }
    save_raw("fixture_documents", evidence["fixture"])
    print(
        f"  ok produce.film_storyboard document={storyboard_id} "
        f"scenes={evidence['storyboard']['scene_ids']}",
        flush=True,
    )

    # P1 — the voice-over pack: supplied WAV per scene, aligned to the storyboard.
    vo_input = {
        "film": FILM_TITLE,
        "storyboard": storyboard_id,
        "tolerance_seconds": 1.0,
        "scenes": [
            {
                "key": "S01",
                "text": SCENES[0]["text"],
                "seconds": SCENES[0]["seconds"],
                "audio_document": narration_one["document_id"],
            },
            {
                "key": "S02",
                "text": SCENES[1]["text"],
                "seconds": SCENES[1]["seconds"],
                "audio_document": narration_two["document_id"],
            },
        ],
    }
    vo_body = op.ok("produce.vo_pack", vo_input)
    vo_out = output_of(vo_body)
    evidence["steps"]["produce_vo_pack"] = {
        "envelope": envelope_of(vo_body),
        "input": vo_input,
        "output": vo_out,
    }
    save_raw("produce_vo_pack", vo_body)
    timing_id = vo_out.get("timing_document_id")
    if not timing_id:
        raise RuntimeError(f"produce.vo_pack returned no timing_document_id: {vo_body}")
    print(f"  ok produce.vo_pack timing={timing_id}", flush=True)

    # P2 — the timeline: voice_over_document resolves each chapter's narration_key.
    timeline_input = {
        "storyboard_document": storyboard_id,
        "voice_over_document": timing_id,
        "slides": ["0"],
        "stills": [{"key": "S02", "document": updated_red["document_id"]}],
        "chapters": [
            {
                "key": "S01",
                "kind": "slide",
                "slide": "0",
                "narration_key": "S01",
                "seconds": 2.0,
                "marks": MARKS["S01"],
                "captions": CAPTIONS["S01"],
            },
            {
                "key": "S02",
                "kind": "still",
                "image": "S02",
                "narration_key": "S02",
                "seconds": 2.0,
                "marks": MARKS["S02"],
                "captions": CAPTIONS["S02"],
            },
        ],
    }
    timeline_body = op.ok("produce.film_timeline", timeline_input)
    timeline_out = output_of(timeline_body)
    timeline_id = timeline_out.get("document_id")
    if not timeline_id:
        raise RuntimeError(f"produce.film_timeline returned no document_id: {timeline_body}")
    evidence["steps"]["produce_film_timeline"] = {
        "envelope": envelope_of(timeline_body),
        "input": timeline_input,
        "output": timeline_out,
    }
    save_raw("produce_film_timeline", timeline_body)

    stored_timeline = download(op, timeline_id)
    timeline_doc = json.loads(stored_timeline["bytes"].decode("utf-8"))
    evidence["timeline"] = {
        "document_id": timeline_id,
        "content_hash": stored_timeline["content_hash"],
        "byte_len": stored_timeline["byte_len"],
        "schema": timeline_doc.get("schema"),
        "chapters": [
            {
                "key": ch.get("key"),
                "kind": ch.get("kind"),
                "narration_document": ch.get("narration_document"),
                "marks": ch.get("marks"),
                "captions": ch.get("captions"),
                "seconds": ch.get("seconds"),
            }
            for ch in (timeline_doc.get("chapters") or [])
        ],
    }
    save_raw("timeline_document", timeline_doc)
    print(f"  ok produce.film_timeline document={timeline_id}", flush=True)

    # P3 — the film: timeline_document consumed, soft captions, 1920x1080 @ 30 fps.
    film_body = op.ok(
        "produce.demo_film",
        {
            "timeline_document": timeline_id,
            "deck": DECK,
            "output": {
                "width": 1920,
                "height": 1080,
                "fps": 30,
                "subtitle_language": "nld",
            },
        },
        timeout=1200,
    )
    film_out = output_of(film_body)
    film_id = film_out.get("film_document_id")
    if not film_id:
        raise RuntimeError(f"produce.demo_film returned no film_document_id: {film_body}")
    evidence["steps"]["produce_demo_film"] = {
        "envelope": envelope_of(film_body),
        "output": film_out,
    }
    save_raw("produce_demo_film", film_body)
    duration_s = film_out.get("duration_s")

    film_download = download(op, film_id)
    local_probe, raw_probe = probe_film(film_download["bytes"])
    evidence["film"] = {
        "document_id": film_id,
        "content_hash": film_download["content_hash"],
        "byte_len": film_download["byte_len"],
        "duration_s": duration_s,
        "expected_duration_s": EXPECTED_DURATION,
        "marks_document_id": film_out.get("marks_document_id"),
        "captions_srt_document_id": film_out.get("captions_srt_document_id"),
        "deck_pptx_document_id": film_out.get("deck_pptx_document_id"),
        "local_ffprobe": local_probe,
    }
    print(
        f"  ok produce.demo_film film={film_id} bytes={film_download['byte_len']} "
        f"duration={local_probe.get('duration_seconds')}",
        flush=True,
    )

    # P4 — the independent verifier probes the stored film and stores a passing report.
    verify_input = {
        "film_document": film_id,
        "captions_document": film_out.get("captions_srt_document_id"),
        "marks_document": film_out.get("marks_document_id"),
        "deck_document": film_out.get("deck_pptx_document_id"),
        "expected_marks": EXPECTED_MARKS,
        "expected_duration_seconds": duration_s or EXPECTED_DURATION,
    }
    if args.probe_evidence == "supplied":
        verify_input["probe_evidence"] = raw_probe
    verify_body = op.ok("media.verify_recording", verify_input)
    verify_out = output_of(verify_body)
    evidence["steps"]["media_verify_recording"] = {
        "envelope": envelope_of(verify_body),
        "output": verify_out,
    }
    save_raw("media_verify_recording", verify_body)
    report_id = verify_out.get("report_document_id")
    if not report_id:
        raise RuntimeError(f"media.verify_recording returned no report_document_id: {verify_body}")
    report_download = download(op, report_id)
    report_doc = json.loads(report_download["bytes"].decode("utf-8"))
    evidence["verification_report"] = {
        "document_id": report_id,
        "content_hash": report_download["content_hash"],
        "byte_len": report_download["byte_len"],
        "verdict": report_doc.get("verdict"),
        "findings": report_doc.get("findings"),
        "scan_findings": verify_out.get("scan_findings"),
        "probe_source": report_doc.get("probe_source"),
        "shape": report_doc.get("shape"),
        "duration_seconds": report_doc.get("duration_seconds"),
        "expected_duration_seconds": report_doc.get("expected_duration_seconds"),
        "checked_documents": report_doc.get("checked_documents"),
    }
    save_raw("verification_report", report_doc)
    print(
        f"  ok media.verify_recording verdict={verify_out.get('verdict')} "
        f"findings={len(verify_out.get('findings') or [])}",
        flush=True,
    )

    # P5 — the standalone deck render stored as a tenant document.
    deck_body = op.ok(
        "decks.render",
        {"deck": DECK, "format": "pdf", "as": "document"},
    )
    deck_out = output_of(deck_body)
    evidence["steps"]["decks_render"] = {
        "envelope": envelope_of(deck_body),
        "output": deck_out,
    }
    save_raw("decks_render", deck_body)
    deck_doc_id = deck_out.get("document_id")
    if not deck_doc_id:
        raise RuntimeError(f"decks.render returned no document_id: {deck_body}")
    deck_download = download(op, deck_doc_id)
    if deck_download["content_hash"] != deck_out.get("sha256"):
        raise RuntimeError(
            f"deck document hash {deck_download['content_hash']} != render sha256 "
            f"{deck_out.get('sha256')}"
        )
    evidence["deck"] = {
        "document_id": deck_doc_id,
        "content_hash": deck_download["content_hash"],
        "byte_len": deck_download["byte_len"],
        "format": deck_out.get("format"),
        "media_type": deck_out.get("media_type"),
        "pages": deck_out.get("pages"),
        "sha256": deck_out.get("sha256"),
    }
    save_raw("deck_document", {"id": deck_doc_id, "content_hash": deck_download["content_hash"]})
    print(f"  ok decks.render document={deck_doc_id}", flush=True)

    # P2.2 — produce.package: manifest, index, delivery manifest and deterministic ZIP.
    corpus_doc = upload(
        op,
        "Live proof selector corpus",
        "application/json",
        json.dumps(SELECTOR_CORPUS, sort_keys=True).encode("utf-8"),
    )
    env_doc = upload(
        op, "Live proof environment", "text/markdown", SUPPORT_DOCUMENTS["environment"].encode()
    )
    readiness_doc = upload(
        op, "Live proof readiness", "text/markdown", SUPPORT_DOCUMENTS["readiness"].encode()
    )
    scenes_doc = upload(
        op, "Live proof scenes", "text/markdown", SUPPORT_DOCUMENTS["scenes"].encode()
    )
    shared_doc = upload(
        op, "Live proof shared notes", "text/markdown", SUPPORT_DOCUMENTS["shared"].encode()
    )
    evidence["fixture"]["package_documents"] = {
        "selector_corpus": corpus_doc,
        "environment": env_doc,
        "readiness": readiness_doc,
        "scenes": scenes_doc,
        "shared": shared_doc,
    }
    deployed_sha = evidence["deployed"]["version"].get("git_sha") or ""
    package_input = {
        "name": "demo-film-live-proof",
        "version": "1.0.0",
        "date": "2026-12-23",
        "target_duration_seconds": 4,
        "live_url": "https://demo.example.com/watch",
        "deployed_sha": deployed_sha,
        "selector_totals": {"total": 4, "proven": 3, "pending": 1},
        "selector_corpus_document": corpus_doc["document_id"],
        "films": [
            {
                "key": "demo",
                "persona": "Production operator",
                "role": "operator",
                "title": FILM_TITLE,
                "duration_seconds": 4,
                "scenes": [
                    {"id": "S01", "title": "Opening", "status": "proven", "duration_seconds": 2},
                    {"id": "S02", "title": "Closing", "status": "proven", "duration_seconds": 2},
                ],
            }
        ],
        "file_map": [
            {"path": "environment/environment.md", "document_id": env_doc["document_id"]},
            {"path": "technical/readiness.md", "document_id": readiness_doc["document_id"]},
            {"path": "scenes/scenes.md", "document_id": scenes_doc["document_id"]},
            {"path": "film/storyboard.json", "document_id": storyboard_id},
            {"path": "film/timeline.json", "document_id": timeline_id},
            {"path": "film/marks.json", "document_id": film_out.get("marks_document_id")},
            {
                "path": "film/captions.srt",
                "document_id": film_out.get("captions_srt_document_id"),
            },
            {"path": "film/demo-film.mp4", "document_id": film_id},
            {"path": "film/verification.json", "document_id": report_id},
            {"path": "deck/deck.pdf", "document_id": deck_doc_id},
        ],
        "shared_files": [
            {"path": "conveyor/README.md", "document_id": shared_doc["document_id"]}
        ],
        "gaps": [
            {
                "key": "G-1",
                "summary": "One selector still pending",
                "severity": "low",
                "owner": "content",
                "status": "open",
            }
        ],
        "owner_actions": [
            {
                "key": "OA-1",
                "action": "Approve the narrative review",
                "owner": "owner",
                "due": "2026-12-24",
                "status": "open",
            }
        ],
        "consumer_order": [
            "environment/environment.md",
            "technical/readiness.md",
            "scenes/scenes.md",
        ],
        "readiness": {
            "status": "ready",
            "reasons": ["3 of 4 selectors proven; 1 pending", "film verified with zero findings"],
            "deployed_sha": deployed_sha,
        },
        "e2e": {
            "status": "passed",
            "checks": ["live demo film composed and verified", "package exported"],
            "notes": "Live proof bundle",
        },
        "next_version": {
            "title": "Next version",
            "items": ["Dutch narration"],
        },
    }
    package_body = op.ok("produce.package", package_input, timeout=600)
    package_out = output_of(package_body)
    evidence["steps"]["produce_package"] = {
        "envelope": envelope_of(package_body),
        "input": package_input,
        "output": package_out,
    }
    save_raw("produce_package", package_body)

    manifest_id = package_out.get("manifest_document_id")
    index_id = package_out.get("index_document_id")
    zip_id = package_out.get("zip_document_id")
    delivery_id = package_out.get("delivery_manifest_document_id")
    if not all([manifest_id, index_id, zip_id, delivery_id]):
        raise RuntimeError(f"produce.package returned incomplete ids: {package_body}")

    manifest_download = download(op, manifest_id)
    if manifest_download["content_hash"] != package_out.get("manifest_content_hash"):
        raise RuntimeError(
            f"manifest hash {manifest_download['content_hash']} != "
            f"{package_out.get('manifest_content_hash')}"
        )
    manifest_doc = json.loads(manifest_download["bytes"].decode("utf-8"))
    index_download = download(op, index_id)
    if index_download["content_hash"] != package_out.get("index_content_hash"):
        raise RuntimeError(
            f"index hash {index_download['content_hash']} != {package_out.get('index_content_hash')}"
        )
    delivery_download = download(op, delivery_id)
    delivery_doc = json.loads(delivery_download["bytes"].decode("utf-8"))
    if delivery_doc.get("source_hash") != package_out.get("delivery_source_hash"):
        raise RuntimeError(
            f"delivery source hash {delivery_doc.get('source_hash')} != "
            f"{package_out.get('delivery_source_hash')}"
        )
    zip_download = download(op, zip_id)
    if zip_download["content_hash"] != package_out.get("zip_content_hash"):
        raise RuntimeError(
            f"ZIP hash {zip_download['content_hash']} != {package_out.get('zip_content_hash')}"
        )
    if len(zip_download["bytes"]) != package_out.get("zip_size_bytes"):
        raise RuntimeError(
            f"ZIP size {len(zip_download['bytes'])} != {package_out.get('zip_size_bytes')}"
        )
    with zipfile.ZipFile(io.BytesIO(zip_download["bytes"])) as archive:
        zip_entries = sorted(archive.namelist())
    evidence["package"] = {
        "manifest_document_id": manifest_id,
        "manifest_content_hash": manifest_download["content_hash"],
        "index_document_id": index_id,
        "index_content_hash": index_download["content_hash"],
        "zip_document_id": zip_id,
        "zip_content_hash": zip_download["content_hash"],
        "zip_size_bytes": package_out.get("zip_size_bytes"),
        "delivery_manifest_document_id": delivery_id,
        "delivery_source_hash": package_out.get("delivery_source_hash"),
        "scan_findings": package_out.get("scan_findings"),
        "manifest_schema": manifest_doc.get("schema"),
        "delivery_schema": delivery_doc.get("schema"),
        "zip_entries": zip_entries,
    }
    save_raw("package_manifest", manifest_doc)
    save_raw("package_index", index_download["bytes"].decode("utf-8", errors="replace"))
    save_raw("package_delivery_manifest", delivery_doc)
    save_raw("package_zip_entries", {"entries": zip_entries})
    print(
        f"  ok produce.package manifest={manifest_id} delivery={delivery_id} "
        f"zip={zip_id} entries={len(zip_entries)} scan={package_out.get('scan_findings')}",
        flush=True,
    )

    evidence["finished_at"] = datetime.now(UTC).isoformat()
    # `passed` is set only after the acceptance assertions hold (DFHARDEN-3.2); the staged
    # bundle is swapped into the evidence directory only after the whole run succeeds.
    assert_acceptance(evidence, probe_mode)
    evidence["passed"] = True
    (staging / "live-proof.json").write_text(
        json.dumps(evidence, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    return evidence


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--kubectl", default=os.environ.get("CONVEYOR_KUBECTL", "kubectl")
    )
    parser.add_argument("--tenant", default=os.environ.get("TENANT", "nonagentic"))
    parser.add_argument(
        "--actor-id", default=os.environ.get("ACTOR_ID", DEFAULT_ACTOR)
    )
    parser.add_argument(
        "--evidence-dir", default=os.environ.get("EVIDENCE_DIR", str(DEFAULT_EVIDENCE))
    )
    parser.add_argument(
        "--probe-evidence",
        choices=("auto", "supplied"),
        default="auto",
        help="supplied passes the locally recorded ffprobe JSON as probe_evidence; auto lets "
        "the deployed action probe the stored film itself",
    )
    args = parser.parse_args(argv)
    args.cli_argv = [str(item) for item in argv]
    try:
        evidence = run(args)
    except Exception as error:  # the operator reads the failure
        print(f"FAIL: {error}", file=sys.stderr)
        return 1
    print(
        f"ok: DFFULL.1 live demo-film package proof passed — film {evidence['film']['document_id']} "
        f"({evidence['film'].get('byte_len')} bytes), "
        f"report {evidence['verification_report']['document_id']}, "
        f"package {evidence['package']['manifest_document_id']}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
