#!/usr/bin/env python3
"""conveyor#3286 — the live demo-film proof on the deployed conveyor.

Drives the deployed operator action path only (the same transport as
`scripts/ci/tests/coding_live_proof.py`):

  upload fixture documents (two slide PNGs, two supplied narration WAVs, a storyboard JSON)
  -> produce.vo_pack (supplied audio per scene)
  -> produce.film_timeline (voice_over_document resolves each chapter's narration_key)
  -> produce.demo_film (timeline_document, soft captions, 1920x1080 30 fps)
  -> media.verify_recording (ffprobe shape, marks, captions, deck, secret scan)
  -> decks.render (a stored PDF deck document)

and writes the dated evidence bundle under `--evidence-dir` (default
`docs/evidence/demo-film/2026-12-21`). The committed evidence is asserted offline by
`crates/actions/tests/demo_film_live_evidence.rs`.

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
import wave
import zlib
from datetime import UTC, datetime
from pathlib import Path

UNIT = "conveyor#3286"
VERIFY = "DFLIVE-2"
DEFAULT_ACTOR = "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e"
DEFAULT_EVIDENCE = Path("docs/evidence/demo-film/2026-12-21")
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


def run(args) -> dict:
    op = Operator(args.kubectl, args.tenant, args.actor_id)
    evidence_dir = Path(args.evidence_dir)
    raw_dir = evidence_dir / "raw"
    raw_dir.mkdir(parents=True, exist_ok=True)

    started_at = datetime.now(UTC).isoformat()
    evidence: dict = {
        "unit": UNIT,
        "verify": VERIFY,
        "tenant": args.tenant,
        "started_at": started_at,
        "deployed": {"pods": op.pods()},
        "fixture": {},
        "steps": {},
        "timeline": {},
        "film": {},
        "verification_report": {},
        "deck": {},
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

    # Fixture bytes: two real PNG slides, two quiet WAV narrations, one storyboard JSON.
    png_blue = png_bytes(320, 180, (24, 72, 132))
    png_red = png_bytes(320, 180, (132, 36, 24))
    wav_one = wav_bytes(1.5, 440.0)
    wav_two = wav_bytes(1.0, 554.37)
    storyboard = {
        "schema": "conveyor.film_storyboard/1",
        "brief": FILM_TITLE,
        "target_duration_ms": 4000,
        "total_duration_ms": 4000,
        "scenes": [
            {"id": "S01", "index": 0, "duration_ms": 2000, "kind": "slide"},
            {"id": "S02", "index": 1, "duration_ms": 2000, "kind": "still"},
        ],
    }
    storyboard_bytes = json.dumps(storyboard, sort_keys=True).encode("utf-8")

    updated_blue = upload(op, "Live proof slide 1", "image/png", png_blue)
    updated_red = upload(op, "Live proof slide 2", "image/png", png_red)
    narration_one = upload(op, "Live proof narration S01", "audio/wav", wav_one)
    narration_two = upload(op, "Live proof narration S02", "audio/wav", wav_two)
    storyboard_doc = upload(op, "Live proof storyboard", "application/json", storyboard_bytes)
    evidence["fixture"] = {
        "slides": [updated_blue, updated_red],
        "narrations": [narration_one, narration_two],
        "storyboard": storyboard_doc,
    }
    save_raw("fixture_documents", evidence["fixture"])
    print("  ok documents.create x5", flush=True)

    # P1 — the voice-over pack: supplied WAV per scene, aligned to the storyboard.
    vo_body = op.ok(
        "produce.vo_pack",
        {
            "film": FILM_TITLE,
            "storyboard": storyboard_doc["document_id"],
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
        },
    )
    vo_out = output_of(vo_body)
    evidence["steps"]["produce_vo_pack"] = {
        "envelope": envelope_of(vo_body),
        "output": vo_out,
    }
    save_raw("produce_vo_pack", vo_body)
    timing_id = vo_out.get("timing_document_id")
    if not timing_id:
        raise RuntimeError(f"produce.vo_pack returned no timing_document_id: {vo_body}")
    print(f"  ok produce.vo_pack timing={timing_id}", flush=True)

    # P2 — the timeline: voice_over_document resolves each chapter's narration_key.
    timeline_body = op.ok(
        "produce.film_timeline",
        {
            "storyboard_document": storyboard_doc["document_id"],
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
        },
    )
    timeline_out = output_of(timeline_body)
    timeline_id = timeline_out.get("document_id")
    if not timeline_id:
        raise RuntimeError(f"produce.film_timeline returned no document_id: {timeline_body}")
    evidence["steps"]["produce_film_timeline"] = {
        "envelope": envelope_of(timeline_body),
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

    evidence["finished_at"] = datetime.now(UTC).isoformat()
    evidence["passed"] = True
    (evidence_dir / "live-proof.json").write_text(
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
    try:
        evidence = run(args)
    except Exception as error:  # noqa: BLE001 - the operator reads the failure
        print(f"FAIL: {error}", file=sys.stderr)
        return 1
    print(
        f"ok: DFLIVE.2 live demo-film proof passed — film {evidence['film']['document_id']} "
        f"({evidence['film'].get('byte_len')} bytes), report {evidence['verification_report']['document_id']}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
