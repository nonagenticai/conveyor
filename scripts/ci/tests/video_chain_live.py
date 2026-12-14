#!/usr/bin/env python3
# @verify=VID.P10.1 — the live record -> edit -> publish chain: a rich browser recording and two
# rendered slides flow through the studio bin, a generated voice-over, a three-scene timeline
# with an overlay, phrase captions, the final render, and the export is then PROVED as a film
# (duration, streams, picture content, loudness, caption phrasing, size) with ffprobe/ffmpeg.
#
# Deployment-gated. Needs:
#   CONVEYOR_BASE_URL     the deployed base URL, e.g. https://conveyor.nonagentic.ai
#   CONVEYOR_TOKEN        an approver user token with studio:write (never printed)
#   CONVEYOR_BOARD_ID     a board the tenant has
#   CONVEYOR_LIST_ID      a live (non-archive) lane on that board
# Optional: CONVEYOR_TENANT (default `nonagentic`), CONVEYOR_RENDER_OUT (where to save the export).
#
# Without the four required variables it exits 77 (NOT-RUN) naming the first missing one — never a
# pass. With them it runs the whole chain and exits 0 only when the export document exists and
# passes every measured film check. Pure Python 3 stdlib plus ffprobe/ffmpeg subprocesses.
import base64
import hashlib
import json
import math
import os
import re
import struct
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
import uuid
import zlib

TICKS = 90_000
SCENE_TICKS = 3 * TICKS          # each of the three video scenes is 3 s
FILM_TICKS = 9 * TICKS           # the whole film is 9 s
FILM_SECONDS = 9.0
MIN_BYTES = 200_000
MAX_BYTES = 256 * 1024 * 1024    # the #2445 export cap (256 MiB)
MAX_CUE_WORDS = 5
MAX_CUE_CHARS = 42

REQUIRED = ("CONVEYOR_BASE_URL", "CONVEYOR_TOKEN", "CONVEYOR_BOARD_ID", "CONVEYOR_LIST_ID")
missing = next((name for name in REQUIRED if not os.environ.get(name)), None)
if missing:
    print(
        f"video_chain_live: NOT-RUN — {missing} is not set; VID.P10.1 needs the deployed base URL, "
        "an approver token and a board/lane id",
        file=sys.stderr,
    )
    sys.exit(77)

BASE = os.environ["CONVEYOR_BASE_URL"].rstrip("/")
TOKEN = os.environ["CONVEYOR_TOKEN"]
TENANT = os.environ.get("CONVEYOR_TENANT", "nonagentic")
BOARD = os.environ["CONVEYOR_BOARD_ID"]
LANE = os.environ["CONVEYOR_LIST_ID"]
UA = {"User-Agent": "conveyor-video-chain-live/2"}


def fail(metric, detail):
    print(f"video_chain_live: FAIL — {metric}: {detail}", file=sys.stderr, flush=True)
    raise SystemExit(1)


# ── HTTP helpers ───────────────────────────────────────────────────────────────────────────


def _request_json(action, inp):
    req = urllib.request.Request(
        f"{BASE}/api/actions/{action}/invocations",
        data=json.dumps({"input": inp}).encode(),
        headers={
            "Authorization": f"Bearer {TOKEN}",
            "X-Active-Tenant": TENANT,
            "content-type": "application/json",
            **UA,
        },
        method="POST",
    )
    try:
        return json.load(urllib.request.urlopen(req, timeout=600)).get("output", {})
    except urllib.error.HTTPError as error:
        raise RuntimeError(f"{action}: HTTP {error.code} {error.read().decode()[:400]}")


def call(action, inp):
    try:
        return _request_json(action, inp)
    except RuntimeError as error:
        raise SystemExit(str(error))


def get_bytes(path):
    req = urllib.request.Request(
        f"{BASE}{path}",
        headers={"Authorization": f"Bearer {TOKEN}", "X-Active-Tenant": TENANT, **UA},
    )
    return urllib.request.urlopen(req, timeout=300).read()


def poll_job(job_id, limit=120, interval=5):
    for _ in range(limit):
        try:
            job = _request_json("jobs.get", {"id": job_id})
        except RuntimeError as error:
            raise SystemExit(str(error))
        state = job.get("status")
        if state in ("succeeded", "failed", "cancelled"):
            return job
        time.sleep(interval)
    raise SystemExit(f"jobs.get {job_id}: still {job.get('status')} after {limit} polls")


def _wait_job_raw(job_id, limit=120, interval=5):
    job = None
    for _ in range(limit):
        job = _request_json("jobs.get", {"id": job_id})
        state = job.get("status")
        if state in ("succeeded", "failed", "cancelled"):
            return job
        time.sleep(interval)
    raise RuntimeError(f"jobs.get {job_id}: still {job.get('status') if job else '?'} after {limit} polls")


# ── stdlib PNG fallback for the slides (solid colour + big 5x7 bitmap text) ───────────────

_GLYPHS = {
    " ": [".....", ".....", ".....", ".....", ".....", ".....", "....."],
    "D": ["11110", "10001", "10001", "10001", "10001", "10001", "11110"],
    "E": ["11111", "10000", "10000", "11110", "10000", "10000", "11111"],
    "G": ["01110", "10001", "10000", "10111", "10001", "10001", "01110"],
    "H": ["10001", "10001", "10001", "11111", "10001", "10001", "10001"],
    "I": ["11111", "00100", "00100", "00100", "00100", "00100", "11111"],
    "N": ["10001", "11001", "10101", "10101", "10011", "10001", "10001"],
    "O": ["01110", "10001", "10001", "10001", "10001", "10001", "01110"],
    "P": ["11110", "10001", "10001", "11110", "10000", "10000", "10000"],
    "T": ["11111", "00100", "00100", "00100", "00100", "00100", "00100"],
}


def _png_slide(width, height, background_rgb, text):
    """A valid RGB PNG: a solid colour with the text centred in large white bitmap glyphs."""
    red, green, blue = background_rgb
    row_background = b"\x00" + bytes((red, green, blue)) * width
    rows = [bytearray(row_background) for _ in range(height)]
    text = text.upper()
    columns = max(1, len(text) * 6 - 1)
    scale = max(4, min((width * 4 // 5) // columns, (height * 3 // 5) // 7))
    x0 = (width - columns * scale) // 2
    y0 = (height - 7 * scale) // 2
    white = bytes((255, 255, 255)) * scale
    for position, character in enumerate(text):
        glyph = _GLYPHS.get(character, _GLYPHS[" "])
        for gy, bits in enumerate(glyph):
            for gx, bit in enumerate(bits):
                if bit != "1":
                    continue
                px = x0 + (position * 6 + gx) * scale
                py = y0 + gy * scale
                if px < 0 or py < 0 or px + scale > width or py + scale > height:
                    continue
                start = 1 + px * 3
                end = start + scale * 3
                for yy in range(py, py + scale):
                    rows[yy][start:end] = white

    def chunk(tag, data):
        return (
            struct.pack(">I", len(data))
            + tag
            + data
            + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
        )

    raw = b"".join(bytes(row) for row in rows)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw, 6))
        + chunk(b"IEND", b"")
    )


# ── the recorded page, the two slides and the narration ──────────────────────────────────

PAGE_HTML = """<!doctype html>
<html><head><meta charset="utf-8"><style>
html,body{margin:0;height:100%;overflow:hidden}
body{background:#101a44;color:#f7f9ff;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;
     display:flex;align-items:center;justify-content:center;position:relative}
.bg{position:absolute;inset:-40%;
    background:radial-gradient(circle at 30% 30%,#ff4d6d 0%,transparent 38%),
               radial-gradient(circle at 70% 70%,#ffd166 0%,transparent 36%),
               radial-gradient(circle at 75% 20%,#4cc9f0 0%,transparent 34%);
    animation:spin 2.6s ease-in-out infinite alternate;filter:saturate(1.25)}
@keyframes spin{0%{transform:rotate(-14deg) scale(1)}100%{transform:rotate(16deg) scale(1.18)}}
.card{position:relative;background:rgba(15,23,64,.82);border:3px solid #4cc9f0;border-radius:28px;
      padding:48px 64px;box-shadow:0 24px 80px rgba(0,0,0,.55);
      animation:bob 1.7s ease-in-out infinite alternate}
@keyframes bob{0%{transform:translateY(-18px)}100%{transform:translateY(22px)}}
h1{font-size:88px;margin:0 0 18px;letter-spacing:2px}
.row{display:flex;gap:28px}
.chip{background:#ff4d6d;color:#fff;font-size:34px;font-weight:700;padding:16px 28px;border-radius:999px}
.chip.b{background:#ffd166;color:#201500}
.chip.c{background:#4cc9f0;color:#052033}
</style></head><body>
<div class="bg"></div>
<div class="card">
  <h1>Browser recording</h1>
  <div class="row"><span class="chip">animated</span><span class="chip b">colourful</span><span class="chip c">live</span></div>
</div>
</body></html>"""

OPENING_RGB = (11, 61, 145)      # #0b3d91 deep blue
END_RGB = (196, 106, 0)          # #c46a00 amber
OPENING_TEXT = "OPENING"
END_TEXT = "THE END"
OPENING_HTML = """<!doctype html>
<html><head><meta charset="utf-8"><style>
html,body{margin:0;width:100%;height:100%;overflow:hidden}
body{width:1280px;height:720px;background:#0b3d91;color:#fff;
     font-family:system-ui,-apple-system,'Segoe UI',sans-serif;
     display:flex;flex-direction:column;align-items:center;justify-content:center}
h1{font-size:130px;line-height:1;margin:0 0 28px;font-weight:800;letter-spacing:6px;text-align:center}
p{font-size:44px;margin:0;opacity:.92}
</style></head><body><h1>OPENING</h1><p>conveyor live video chain</p></body></html>"""
END_HTML = """<!doctype html>
<html><head><meta charset="utf-8"><style>
html,body{margin:0;width:100%;height:100%;overflow:hidden}
body{width:1280px;height:720px;background:#c46a00;color:#fff;
     font-family:system-ui,-apple-system,'Segoe UI',sans-serif;
     display:flex;flex-direction:column;align-items:center;justify-content:center}
h1{font-size:150px;line-height:1;margin:0 0 28px;font-weight:800;letter-spacing:6px;text-align:center}
p{font-size:44px;margin:0;opacity:.95}
</style></head><body><h1>THE END</h1><p>one film, proved live</p></body></html>"""

NARRATIONS = [
    (
        "Welcome to the conveyor live proof. This film opens on a coloured title card, "
        "plays a recorded browser page, and closes with a bright end card. "
        "Every phrase is spoken and captioned.",
        {"voice": "af_heart", "speed": 1.0},
    ),
    (
        "Welcome to the conveyor live proof. This film opens on a coloured title card, "
        "plays a recorded browser page, and closes with a bright end card. "
        "Every phrase is spoken and captioned, so the whole story is narrated from start to finish "
        "and every line on screen is a readable phrase rather than a single word.",
        {"voice": "af_heart", "speed": 0.9},
    ),
]


# ── film helpers ─────────────────────────────────────────────────────────────────────────


def _slide_png(name, html, rgb, label):
    try:
        out = _request_json(
            "media.render_html",
            {
                "html": html,
                "format": "png",
                "width": 1280,
                "height": 720,
                "name": name,
                "wait_ms": 200,
            },
        )
        job = _wait_job_raw(out["job_id"], limit=120)
        if job.get("status") != "succeeded":
            raise RuntimeError(f"job {job.get('status')}: {job.get('last_error')}")
        wanted = f"{name}.png"
        artefacts = job.get("artefacts") or []
        artefact = next((item for item in artefacts if item.get("name") == wanted), None)
        if artefact is None:
            raise RuntimeError(f"no {wanted} artefact on job {out['job_id']}")
        png = get_bytes(f"/api/jobs/{out['job_id']}/artefacts/{artefact['name']}")
        if len(png) < 100 or not png.startswith(b"\x89PNG\r\n\x1a\n"):
            raise RuntimeError("artefact is not a PNG")
        print(f"slides: {name} via media.render_html ({len(png)} bytes)", flush=True)
        return png
    except Exception as error:
        print(
            f"slides: media.render_html unavailable for {name} ({error}); using the stdlib PNG fallback",
            flush=True,
        )
        return _png_slide(1280, 720, rgb, label)


def _create_document(title, content_type, data):
    return call(
        "documents.create",
        {
            "title": title,
            "content_type": content_type,
            "content_base64": base64.b64encode(data).decode(),
        },
    )


def _import_media(card_id, doc_id, title):
    imported = call(
        "studio.media_import",
        {
            "card_id": card_id,
            "source": {"document_id": doc_id},
            "title": title,
            "role": "media",
        },
    )
    bin_id = imported["document_id"]
    doc = call("documents.get", {"id": bin_id})
    media_hash = doc.get("content_hash")
    if not media_hash:
        fail("media_import", f"imported document {bin_id} carries no content_hash")
    return bin_id, media_hash


def _ffprobe_seconds(path):
    probe = subprocess.run(
        ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "json", path],
        capture_output=True,
        text=True,
        timeout=120,
    )
    if probe.returncode != 0:
        raise RuntimeError((probe.stderr or "").strip()[:300] or "ffprobe failed")
    return float(json.loads(probe.stdout or "{}").get("format", {}).get("duration", "nan"))


def _speech_duration(speech):
    doc = call("documents.get", {"id": speech["document_id"]})
    try:
        duration_ms = int((doc.get("meta") or {}).get("studio", {}).get("duration_ms") or 0)
    except (TypeError, ValueError):
        duration_ms = 0
    if duration_ms > 0:
        return doc, duration_ms
    # No declared duration on the document: measure the stored audio with ffprobe.
    raw = get_bytes(f"/api/documents/{speech['document_id']}/content")
    fd, path = tempfile.mkstemp(prefix="conveyor-speech-", suffix=".audio")
    try:
        with os.fdopen(fd, "wb") as handle:
            handle.write(raw)
        measured = _ffprobe_seconds(path)
        if not math.isfinite(measured):
            measured = 0.0
        return doc, int(measured * 1000)
    finally:
        try:
            os.unlink(path)
        except OSError:
            pass


# ── caption cues: word timing -> phrase-level cues clipped to the film ───────────────────


def _cue_style(raw_style):
    defaults = {
        "font": "Inter",
        "size_pt": 48.0,
        "color": "#FFFFFF",
        "background": "#00000099",
        "position": "bottom",
        "max_chars_per_line": MAX_CUE_CHARS,
    }
    if not isinstance(raw_style, dict):
        return defaults
    return {key: raw_style.get(key, value) for key, value in defaults.items()}


def _clip_words(raw_words, start, end):
    words = []
    for word in raw_words or []:
        text = str(word.get("text") or "").strip()
        if not text:
            continue
        try:
            ws = int(word.get("start_ticks", start))
            we = int(word.get("end_ticks", ws))
        except (TypeError, ValueError):
            continue
        ws = max(start, min(ws, end))
        we = max(start, min(we, end))
        if we <= ws:
            continue
        if words and ws < words[-1]["end_ticks"]:
            ws = words[-1]["end_ticks"]
            if we <= ws:
                continue
        words.append({"text": text, "start_ticks": ws, "end_ticks": we})
    return words


def _fallback_words(text, start, end):
    tokens = text.split()
    words = []
    if not tokens or end <= start:
        return words
    span = end - start
    for index, token in enumerate(tokens):
        ws = start + span * index // len(tokens)
        we = start + span * (index + 1) // len(tokens)
        if we <= ws:
            we = min(end, ws + 1)
        if we <= ws:
            continue
        if words and ws < words[-1]["end_ticks"]:
            ws = words[-1]["end_ticks"]
            if we <= ws:
                continue
        words.append({"text": token, "start_ticks": ws, "end_ticks": we})
    return words


def phrase_cues(raw_cues, film_ticks):
    """Turn raw transcription segments into sorted, non-overlapping phrase cues (>=2 words)."""
    groups = []
    for raw in raw_cues or []:
        style = _cue_style(raw.get("style"))
        try:
            start = max(0, int(raw.get("start_ticks", 0)))
            end = min(film_ticks, int(raw.get("end_ticks", 0)))
        except (TypeError, ValueError):
            continue
        if end <= start or start >= film_ticks:
            continue
        text = str(raw.get("text") or "").strip()
        words = _clip_words(raw.get("words") or [], start, end)
        if not words:
            words = _fallback_words(text, start, end)
        if not words:
            continue
        chunks = []
        current = []
        for word in words:
            candidate = current + [word]
            joined = " ".join(item["text"] for item in candidate)
            if current and (len(candidate) > MAX_CUE_WORDS or len(joined) > MAX_CUE_CHARS):
                chunks.append(current)
                current = [word]
            else:
                current = candidate
        if current:
            chunks.append(current)
        if len(chunks) >= 2 and len(chunks[-1]) == 1 and len(chunks[-2]) >= 2:
            chunks[-1].insert(0, chunks[-2].pop())
        for chunk in chunks:
            groups.append([style, chunk])

    # Merge any single-word group into a neighbour so no cue is a single word.
    changed = True
    while changed and len(groups) > 1:
        changed = False
        for position, (_, words) in enumerate(groups):
            if len(words) == 1:
                if position > 0:
                    groups[position - 1][1].extend(words)
                else:
                    groups[1][1][0:0] = words
                groups.pop(position)
                changed = True
                break

    cues = []
    for style, words in groups:
        words = sorted(words, key=lambda item: (item["start_ticks"], item["end_ticks"]))
        clean = []
        for word in words:
            if clean and word["start_ticks"] < clean[-1]["end_ticks"]:
                word = dict(word)
                word["start_ticks"] = clean[-1]["end_ticks"]
                if word["end_ticks"] <= word["start_ticks"]:
                    continue
            clean.append(word)
        if not clean:
            continue
        cue_start = clean[0]["start_ticks"]
        if cues and cue_start < cues[-1]["end_ticks"]:
            cue_start = cues[-1]["end_ticks"]
            clipped = []
            for word in clean:
                word = dict(word)
                word["start_ticks"] = max(word["start_ticks"], cue_start)
                if word["end_ticks"] <= word["start_ticks"]:
                    continue
                clipped.append(word)
            clean = clipped
            if not clean:
                continue
            cue_start = clean[0]["start_ticks"]
        cue_end = clean[-1]["end_ticks"]
        if cue_end > film_ticks:
            clean = [word for word in clean if word["start_ticks"] < film_ticks]
            for word in clean:
                word["end_ticks"] = min(word["end_ticks"], film_ticks)
            clean = [word for word in clean if word["end_ticks"] > word["start_ticks"]]
            if not clean:
                continue
            cue_end = clean[-1]["end_ticks"]
        if cue_end <= cue_start:
            continue
        cues.append(
            {
                "id": f"cue_{uuid.uuid4().hex[:12]}",
                "start_ticks": int(cue_start),
                "end_ticks": int(cue_end),
                "text": " ".join(word["text"] for word in clean),
                "words": [
                    {
                        "text": word["text"],
                        "start_ticks": int(word["start_ticks"]),
                        "end_ticks": int(word["end_ticks"]),
                    }
                    for word in clean
                ],
                "style": style,
            }
        )
    return cues


# ── 1. record a rich, visibly non-white browser page ─────────────────────────────────────

print("record: media.record_browser", flush=True)
recording = call(
    "media.record_browser",
    {
        "html": PAGE_HTML,
        "duration_ms": 3000,
        "width": 1280,
        "height": 720,
        "part_id": "proof",
    },
)
job = poll_job(recording["job_id"])
if job.get("status") != "succeeded":
    fail("record_browser", f"{job.get('status')} {job.get('last_error')}")
artefacts = job.get("artefacts") or []
artefact = next((item for item in artefacts if item.get("name") == "proof.mp4"), None)
if artefact is None and artefacts:
    artefact = artefacts[0]
if artefact is None:
    fail("record_browser", "the recording job stored no artefact")
rec_name = artefact["name"]
try:
    mp4 = get_bytes(f"/api/jobs/{recording['job_id']}/artefacts/{rec_name}")
except Exception as error:
    fail("record_browser", f"download {rec_name}: {error}")
if len(mp4) < 1000:
    fail("record_browser", f"recording artefact {rec_name} is only {len(mp4)} bytes")
video_sha = hashlib.sha256(mp4).hexdigest()
print(f"record: {rec_name} {len(mp4)} bytes sha256 {video_sha}", flush=True)

video_doc = _create_document("video chain recording", "video/mp4", mp4)

# ── 2. project + slides (opening, end card) + imports ────────────────────────────────────

project = call(
    "studio.project_create",
    {
        "board_id": BOARD,
        "list_id": LANE,
        "name": "Video chain live proof",
        "description": "Two slides, a recorded page, an overlay, a voice-over, phrase captions and a proved render.",
    },
)
card_id = project["card_id"]
timeline_id = project["timeline_document_id"]
print(f"edit: project {card_id} timeline {timeline_id}", flush=True)

rec_doc_id, rec_hash = _import_media(card_id, video_doc["id"], "recording")

opening_png = _slide_png("opening", OPENING_HTML, OPENING_RGB, OPENING_TEXT)
opening_doc = _create_document("opening slide", "image/png", opening_png)
opening_id, opening_hash = _import_media(card_id, opening_doc["id"], "opening slide")

end_png = _slide_png("endcard", END_HTML, END_RGB, END_TEXT)
end_doc = _create_document("end card", "image/png", end_png)
end_id, end_hash = _import_media(card_id, end_doc["id"], "end card")

# ── 3. voice-over: narration at least as long as the 9 s film ────────────────────────────

speech = None
speech_doc = None
speech_ms = 0
for index, (text, params) in enumerate(NARRATIONS):
    speech = call(
        "studio.media_generate",
        {
            "card_id": card_id,
            "kind": "speech",
            "text": text,
            "params": params,
        },
    )
    speech_doc, speech_ms = _speech_duration(speech)
    print(f"voice: attempt {index + 1}: {speech['document_id']} {speech_ms} ms", flush=True)
    if speech_ms >= int(FILM_SECONDS * 1000):
        break
if speech_ms < int(FILM_SECONDS * 1000):
    fail(
        "speech_duration",
        f"narration covered {speech_ms} ms after {len(NARRATIONS)} attempts; the film needs >= 9000 ms",
    )
speech_hash = speech_doc.get("content_hash")
if not speech_hash:
    fail("speech_duration", f"narration document {speech['document_id']} carries no content_hash")

# ── 4. timeline: three video scenes, an overlay clip, and the narration ──────────────────

timeline = call("studio.timeline_get", {"document_id": timeline_id})
tracks = timeline.get("body", {}).get("tracks") or timeline.get("tracks") or []
by_kind = {}
for position, track in enumerate(tracks):
    by_kind.setdefault(track.get("kind"), (position, track))
missing_tracks = [kind for kind in ("video", "overlay", "audio", "caption") if kind not in by_kind]
if missing_tracks:
    fail("timeline_tracks", f"the timeline is missing track kind(s) {missing_tracks}")

now = int(time.time())


def clip(cid, media_id, media_hash, start_ticks, source_out_ticks, fit="cover", transform=None, opacity=None):
    value = {
        "id": cid,
        "media_document_id": media_id,
        "media_hash": media_hash,
        "source_in_ticks": 0,
        "source_out_ticks": source_out_ticks,
        "start_ticks": start_ticks,
        "speed": {"num": 1, "den": 1},
        "fit": fit,
    }
    if transform is not None:
        value["transform"] = transform
    if opacity is not None:
        value["opacity"] = opacity
    return value


video_clips = [
    clip(f"clip_open_{now}", opening_id, opening_hash, 0, SCENE_TICKS),
    clip(f"clip_rec_{now}", rec_doc_id, rec_hash, SCENE_TICKS, SCENE_TICKS),
    clip(f"clip_end_{now}", end_id, end_hash, 2 * SCENE_TICKS, SCENE_TICKS),
]
overlay_clip = clip(
    f"clip_overlay_{now}",
    opening_id,
    opening_hash,
    SCENE_TICKS,
    SCENE_TICKS,
    fit="cover",
    transform={"x": 0.25, "y": -0.25, "scale": 0.4, "rotation_deg": 0.0},
    opacity=0.8,
)
audio_clip = clip(
    f"clip_voice_{now}",
    speech["document_id"],
    speech_hash,
    0,
    FILM_TICKS,
)
applied = call(
    "studio.timeline_apply",
    {
        "document_id": timeline_id,
        "expected_version": timeline.get("version", 1),
        "label": "the live chain: three scenes, an overlay and narration",
        "patch": [
            {
                "op": "add",
                "path": f"/tracks/{by_kind['video'][0]}/clips",
                "value": video_clips,
            },
            {
                "op": "add",
                "path": f"/tracks/{by_kind['overlay'][0]}/clips",
                "value": [overlay_clip],
            },
            {
                "op": "add",
                "path": f"/tracks/{by_kind['audio'][0]}/clips",
                "value": [audio_clip],
            },
        ],
    },
)

# ── 5. captions: transcribe with word timing, phrase cues clipped to the film ────────────

transcript = call(
    "studio.caption_transcribe",
    {"media_document_id": speech["document_id"], "language": "en", "word_timing": True},
)
raw_cues = transcript.get("cues") or []
cues = phrase_cues(raw_cues, FILM_TICKS)
caption_track_id = by_kind["caption"][1]["id"]
captioned = call(
    "studio.caption_update",
    {
        "document_id": timeline_id,
        "expected_version": applied["version"],
        "track_id": caption_track_id,
        "cues": cues,
    },
)
print(
    f"edit: timeline v{captioned['version']} with {len(cues)} phrase caption cue(s) "
    f"from {len(raw_cues)} transcribed segment(s)",
    flush=True,
)

# ── 6. render: start, bounded status poll, finalize ──────────────────────────────────────

render = call(
    "studio.render_start",
    {"document_id": timeline_id, "expected_version": captioned["version"]},
)
state = "queued"
status = {}
for _ in range(240):
    status = call("studio.render_status", {"job_id": render["job_id"]})
    state = status.get("state", "unknown")
    if state in ("succeeded", "failed"):
        break
    time.sleep(5)
if state != "succeeded":
    fail("render_status", f"job {render['job_id']}: {state} {status.get('error')}")
final = call("studio.render_finalize", {"job_id": render["job_id"]})
export_id = final.get("output_document_id")
if not export_id:
    fail("render_finalize", "no output_document_id")
print(
    f"publish: render {render['job_id']} succeeded; export {export_id} "
    f"manifest {final.get('manifest_document_id')}",
    flush=True,
)

# ── 7. download the export and prove it is a real film ───────────────────────────────────

try:
    export = get_bytes(f"/api/documents/{export_id}/content")
except Exception as error:
    fail("export_download", f"document {export_id}: {error}")
export_path = os.environ.get("CONVEYOR_RENDER_OUT")
if export_path:
    parent = os.path.dirname(os.path.abspath(export_path))
    os.makedirs(parent, exist_ok=True)
    with open(export_path, "wb") as handle:
        handle.write(export)
else:
    fd, export_path = tempfile.mkstemp(prefix="conveyor-video-chain-", suffix=".mp4")
    with os.fdopen(fd, "wb") as handle:
        handle.write(export)
export_sha = hashlib.sha256(export).hexdigest()
print(f"proof: file {export_path}", flush=True)
print(f"proof: bytes {len(export)} sha256 {export_sha}", flush=True)


def run_media_tool(args, timeout=600):
    try:
        return subprocess.run(args, capture_output=True, text=True, timeout=timeout)
    except FileNotFoundError:
        fail(args[0], f"{args[0]} is not installed")
    except subprocess.TimeoutExpired:
        fail(args[0], f"{args[0]} timed out after {timeout} s")


failures = []


def check(metric, passed, detail):
    if not passed:
        failures.append(f"{metric}: {detail}")


stream_probe = run_media_tool(
    ["ffprobe", "-v", "error", "-show_entries", "stream=codec_type", "-of", "json", export_path]
)
if stream_probe.returncode != 0:
    fail("ffprobe", (stream_probe.stderr or "").strip()[:300] or "ffprobe streams failed")
try:
    stream_list = json.loads(stream_probe.stdout or "{}").get("streams", [])
except json.JSONDecodeError:
    stream_list = []
stream_types = [stream.get("codec_type") for stream in stream_list]
video_streams = stream_types.count("video")
audio_streams = stream_types.count("audio")

duration_probe = run_media_tool(
    ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "json", export_path]
)
if duration_probe.returncode != 0:
    fail("ffprobe", (duration_probe.stderr or "").strip()[:300] or "ffprobe duration failed")
try:
    duration = float(json.loads(duration_probe.stdout or "{}").get("format", {}).get("duration", "nan"))
except (json.JSONDecodeError, TypeError, ValueError):
    duration = float("nan")
print(f"proof: duration {duration:.3f} s; streams video={video_streams} audio={audio_streams}", flush=True)
check("duration", math.isfinite(duration) and duration >= FILM_SECONDS, f"{duration} s < {FILM_SECONDS} s")
check(
    "streams",
    video_streams == 1 and audio_streams == 1,
    f"expected one video and one audio stream, found video={video_streams} audio={audio_streams} ({stream_types})",
)

stats_probe = run_media_tool(
    [
        "ffmpeg",
        "-hide_banner",
        "-nostats",
        "-i",
        export_path,
        "-vf",
        "fps=1,signalstats,metadata=print:key=lavfi.signalstats.YAVG:file=-",
        "-an",
        "-f",
        "null",
        "-",
    ]
)
if stats_probe.returncode != 0:
    fail("signalstats", (stats_probe.stderr or "").strip()[-300:] or "ffmpeg signalstats failed")
yavg = [
    float(value)
    for value in re.findall(
        r"YAVG=([0-9]+(?:\.[0-9]+)?)",
        (stats_probe.stdout or "") + "\n" + (stats_probe.stderr or ""),
    )
]
print(f"proof: sampled YAVG {yavg}", flush=True)
if not yavg:
    check("sampled_frames", False, "no 1 fps signalstats samples were produced")
else:
    bright = sum(1 for value in yavg if value > 225.0)
    bright_ratio = bright / len(yavg)
    rounded = [round(value, 1) for value in yavg]
    distinct_means = len(set(rounded))
    changes = sum(1 for left, right in zip(rounded, rounded[1:]) if left != right)
    print(
        f"proof: yavg bright={bright}/{len(yavg)} ({bright_ratio:.0%}) "
        f"distinct_means={distinct_means} changes={changes}",
        flush=True,
    )
    check(
        "blank_frames",
        bright_ratio <= 0.80,
        f"{bright_ratio:.0%} of sampled frames have YAVG > 225 (cap 80%)",
    )
    check("scene_means", distinct_means >= 3, f"{distinct_means} distinct scene mean(s); need >= 3")
    check("scene_changes", changes >= 2, f"{changes} change(s) between consecutive samples; need >= 2")

loudness_probe = run_media_tool(
    [
        "ffmpeg",
        "-hide_banner",
        "-nostats",
        "-i",
        export_path,
        "-vn",
        "-af",
        "ebur128=peak=true",
        "-f",
        "null",
        "-",
    ]
)
if loudness_probe.returncode != 0:
    fail("loudness", (loudness_probe.stderr or "").strip()[-300:] or "ffmpeg ebur128 failed")
loudness_text = (loudness_probe.stderr or "") + "\n" + (loudness_probe.stdout or "")
integrated_matches = re.findall(r"\bI:\s+(-?[0-9]+(?:\.[0-9]+)?)\s+LUFS", loudness_text)
peak_matches = re.findall(r"Peak:\s+(-?[0-9]+(?:\.[0-9]+)?)\s+dBFS", loudness_text)
lufs = float(integrated_matches[-1]) if integrated_matches else float("nan")
true_peak = float(peak_matches[-1]) if peak_matches else float("nan")
print(f"proof: loudness {lufs} LUFS; true_peak {true_peak} dBTP", flush=True)
check(
    "loudness",
    math.isfinite(lufs) and abs(lufs - (-14.0)) <= 0.5,
    f"{lufs} LUFS outside -14.0 +/- 0.5",
)
check(
    "true_peak",
    math.isfinite(true_peak) and true_peak <= -1.0,
    f"{true_peak} dBTP exceeds the -1.0 dBTP ceiling",
)

single_word_cues = [cue.get("text", "") for cue in cues if len(str(cue.get("text", "")).split()) < 2]
print(
    f"proof: captions {len(cues)} cue(s); single_word={len(single_word_cues)}",
    flush=True,
)
check("caption_cues", len(cues) >= 3, f"{len(cues)} cue(s); need >= 3")
check(
    "caption_phrase_level",
    not single_word_cues,
    f"{len(single_word_cues)} single-word cue(s): {single_word_cues[:3]}",
)

print(f"proof: size bounds {MIN_BYTES}..{MAX_BYTES} bytes", flush=True)
check(
    "size",
    MIN_BYTES <= len(export) <= MAX_BYTES,
    f"{len(export)} bytes outside [{MIN_BYTES}, {MAX_BYTES}]",
)

if failures:
    for failure in failures:
        print(f"video_chain_live: FAIL — {failure}", file=sys.stderr, flush=True)
    raise SystemExit(1)
print("video_chain_live: PASS", flush=True)
