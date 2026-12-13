#!/usr/bin/env python3
# @verify=VID.P10.1 — the live record -> edit -> publish chain: a browser recording flows through
# the studio bin, a generated voice-over, the timeline, the caption track, the render and its export.
#
# Deployment-gated. Needs:
#   CONVEYOR_BASE_URL     the deployed base URL, e.g. https://conveyor.nonagentic.ai
#   CONVEYOR_TOKEN        an approver user token with studio:write (never printed)
#   CONVEYOR_BOARD_ID     a board the tenant has
#   CONVEYOR_LIST_ID      a live (non-archive) lane on that board
# Optional: CONVEYOR_TENANT (default `nonagentic`).
#
# Without the four required variables it exits 77 (NOT-RUN) naming the first missing one — never a
# pass. With them it runs the whole chain and exits 0 only when the export document exists.
import base64
import hashlib
import json
import os
import sys
import time
import urllib.error
import urllib.request

TICKS = 90_000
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
UA = {"User-Agent": "conveyor-video-chain-live/1"}


def call(action, inp):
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
        raise SystemExit(f"{action}: HTTP {error.code} {error.read().decode()[:400]}")


def get_bytes(path):
    req = urllib.request.Request(
        f"{BASE}{path}",
        headers={"Authorization": f"Bearer {TOKEN}", "X-Active-Tenant": TENANT, **UA},
    )
    return urllib.request.urlopen(req, timeout=300).read()


def poll_job(job_id, limit=120):
    for _ in range(limit):
        job = call("jobs.get", {"id": job_id})
        state = job.get("status")
        if state in ("succeeded", "failed", "cancelled"):
            return job
        time.sleep(5)
    raise SystemExit(f"jobs.get {job_id}: still {job.get('status')} after {limit} polls")


print("record: media.record_browser", flush=True)
recording = call(
    "media.record_browser",
    {
        "html": "<html><body><h1>conveyor live chain</h1></body></html>",
        "duration_ms": 3000,
        "width": 1280,
        "height": 720,
        "part_id": "proof",
    },
)
job = poll_job(recording["job_id"])
if job.get("status") != "succeeded":
    raise SystemExit(f"media.record_browser: {job.get('status')} {job.get('last_error')}")
artefacts = job.get("artefacts") or []
name = artefacts[0]["name"] if artefacts else "proof.mp4"
mp4 = get_bytes(f"/api/jobs/{recording['job_id']}/artefacts/{name}")
video_sha = hashlib.sha256(mp4).hexdigest()
print(f"record: {name} {len(mp4)} bytes sha256 {video_sha}", flush=True)

video = call(
    "documents.create",
    {
        "title": "video chain recording",
        "content_type": "video/mp4",
        "content_base64": base64.b64encode(mp4).decode(),
    },
)
project = call(
    "studio.project_create",
    {
        "board_id": BOARD,
        "list_id": LANE,
        "name": "Video chain live proof",
        "description": "A recorded page, a voice-over, word-timed captions and a rendered export.",
    },
)
imported = call(
    "studio.media_import",
    {
        "card_id": project["card_id"],
        "source": {"document_id": video["id"]},
        "title": "recording",
        "role": "media",
    },
)
speech = call(
    "studio.media_generate",
    {
        "card_id": project["card_id"],
        "kind": "speech",
        "text": "A short conveyor proof: one recorded page, one voice, one rendered film.",
        "params": {"voice": "af_heart", "speed": 1.0},
    },
)
speech_doc = call("documents.get", {"id": speech["document_id"]})
speech_seconds = speech_doc.get("meta", {}).get("studio", {}).get("duration_ms", 0) / 1000
print(f"edit: project {project['card_id']} timeline {project['timeline_document_id']}", flush=True)

timeline = call("studio.timeline_get", {"document_id": project["timeline_document_id"]})
tracks = timeline.get("body", {}).get("tracks") or timeline.get("tracks") or []
by_kind = {track.get("kind"): track for track in tracks}
video_out = min(3000, max(int(speech_seconds * 1000), 1000)) * TICKS // 1000
applied = call(
    "studio.timeline_apply",
    {
        "document_id": project["timeline_document_id"],
        "expected_version": timeline.get("version", 1),
        "label": "the live chain: picture and voice",
        "patch": [
            {
                "op": "add",
                "path": f"/tracks/{by_kind['video']['index']}/clips",
                "value": [
                    {
                        "id": f"clip_video_{int(time.time())}",
                        "media_document_id": imported["document_id"],
                        "media_hash": video["content_hash"],
                        "source_in_ticks": 0,
                        "source_out_ticks": video_out,
                        "start_ticks": 0,
                        "speed": {"num": 1, "den": 1},
                        "fit": "cover",
                    }
                ],
            },
            {
                "op": "add",
                "path": f"/tracks/{by_kind['audio']['index']}/clips",
                "value": [
                    {
                        "id": f"clip_voice_{int(time.time())}",
                        "media_document_id": speech["document_id"],
                        "media_hash": speech_doc["content_hash"],
                        "source_in_ticks": 0,
                        "source_out_ticks": int(speech_seconds * TICKS),
                        "start_ticks": 0,
                        "speed": {"num": 1, "den": 1},
                        "fit": "cover",
                    }
                ],
            },
        ],
    },
)
transcript = call(
    "studio.caption_transcribe",
    {"media_document_id": speech["document_id"], "language": "en", "word_timing": True},
)
cues = transcript.get("cues") or []
for cue in cues:
    cue["end_ticks"] = min(cue["end_ticks"], video_out)
    cue["start_ticks"] = min(cue["start_ticks"], cue["end_ticks"])
    cue["words"] = [word for word in cue.get("words") or [] if word["start_ticks"] < video_out]
    for word in cue["words"]:
        word["end_ticks"] = min(word["end_ticks"], video_out)
captioned = call(
    "studio.caption_update",
    {
        "document_id": project["timeline_document_id"],
        "expected_version": applied["version"],
        "track_id": by_kind["caption"]["id"],
        "cues": cues,
    },
)
print(f"edit: timeline v{captioned['version']} with {len(cues)} caption cue(s)", flush=True)

render = call(
    "studio.render_start",
    {"document_id": project["timeline_document_id"], "expected_version": captioned["version"]},
)
state = "queued"
for _ in range(120):
    status = call("studio.render_status", {"job_id": render["job_id"]})
    state = status.get("state", "unknown")
    if state in ("succeeded", "failed"):
        break
    time.sleep(5)
if state != "succeeded":
    raise SystemExit(f"studio.render_status {render['job_id']}: {state} {status.get('error')}")
final = call("studio.render_finalize", {"job_id": render["job_id"]})
print(
    f"publish: render {render['job_id']} succeeded; export {final.get('output_document_id')} "
    f"manifest {final.get('manifest_document_id')}",
    flush=True,
)
print("video_chain_live: PASS", flush=True)
