#!/usr/bin/env python3
"""Dedicated ffmpeg/ffprobe fixture for gap unit #3411 (media.mux_video).

Executes the real ffmpeg and ffprobe tools on temporary fixtures for the three mux scenarios
(MED.MUX.1/2/3), offline and deterministic. The loudness target constants and the two-pass
`master_filter` chain mirror apps/media/src/ffmpeg/mux.rs and
apps/media/src/ffmpeg/compile.rs; the constants are read from the committed source so the
fixture targets follow the source contract. This does not execute the Rust `mux()` function
itself (the harness never compiles Rust); the harness separately asserts the Rust source
contract and the tagged dedicated Rust test.

Usage: python3 -I scripts/ci/tests/keybind_gap_3411/media_ffmpeg_contract.py quiet|loud|subtitle
Exit 0 on the contract; 1 on a failed contract; 2 on usage.
"""

from __future__ import annotations

import hashlib
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[4]


def fail(message: str) -> None:
    print(message, file=sys.stderr)
    raise SystemExit(1)


def read(rel: str) -> str:
    path = ROOT / rel
    if not path.is_file():
        fail(f"media_ffmpeg_contract: missing {rel}")
    return path.read_text(encoding="utf-8")


def parse_float(pattern: str, text: str, what: str) -> float:
    match = re.search(pattern, text)
    if not match:
        fail(f"media_ffmpeg_contract: cannot parse {what}")
    return float(match.group(1))


def run(args: list[str]) -> subprocess.CompletedProcess:
    finished = subprocess.run(args, capture_output=True)
    if finished.returncode != 0:
        tail = (finished.stderr or b"").decode("utf-8", "replace")[-600:]
        fail(f"media_ffmpeg_contract: {' '.join(args[:4])} failed ({finished.returncode}): {tail}")
    return finished


def run_ffmpeg(args: list[str]) -> subprocess.CompletedProcess:
    return run(["ffmpeg", *args])


def measured_loudness(path: pathlib.Path) -> tuple[float, float, dict]:
    finished = run_ffmpeg(
        [
            "-hide_banner",
            "-nostats",
            "-loglevel",
            "info",
            "-i",
            str(path),
            "-af",
            "loudnorm=print_format=json",
            "-f",
            "null",
            "-",
        ]
    )
    stderr = finished.stderr.decode("utf-8", "replace")
    start = stderr.rfind("{")
    end = stderr.find("}", start) + 1 if start >= 0 else -1
    if start < 0 or end <= start:
        fail(f"media_ffmpeg_contract: loudnorm printed no JSON for {path.name}")
    try:
        report = json.loads(stderr[start:end])
    except ValueError as error:
        fail(f"media_ffmpeg_contract: loudnorm JSON for {path.name} does not parse: {error}")
    return float(report["input_i"]), float(report["input_tp"]), report


def colour_clip(directory: pathlib.Path, name: str) -> pathlib.Path:
    target = directory / name
    run_ffmpeg(
        [
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "color=c=green:s=320x180:d=1:r=30",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            str(target),
        ]
    )
    return target


def tone_wav(directory: pathlib.Path, name: str, volume: str) -> pathlib.Path:
    target = directory / name
    run_ffmpeg(
        [
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=1000:duration=1:sample_rate=48000",
            "-af",
            f"volume={volume}",
            str(target),
        ]
    )
    return target


def master_filter(report: dict, target: float, true_peak: float, lra: float) -> str:
    return (
        f"loudnorm=I={target}:TP={true_peak}:LRA={lra}"
        f":measured_I={report['input_i']}:measured_TP={report['input_tp']}"
        f":measured_LRA={report['input_lra']}:measured_thresh={report['input_thresh']}"
        f":offset={report['target_offset']}:linear=true:print_format=summary"
    )


def check_master(mode: str) -> None:
    mux_source = read("apps/media/src/ffmpeg/mux.rs")
    compile_source = read("apps/media/src/ffmpeg/compile.rs")
    target = parse_float(r"const MASTER_LUFS:\s*f64\s*=\s*([^;]+);", mux_source, "MASTER_LUFS")
    true_peak = parse_float(
        r"const MASTER_TRUE_PEAK:\s*f64\s*=\s*([^;]+);", mux_source, "MASTER_TRUE_PEAK"
    )
    lra = parse_float(
        r"pub\(crate\) const DEFAULT_LRA:\s*f64\s*=\s*([^;]+);",
        compile_source,
        "DEFAULT_LRA",
    )
    volume = "-12dB" if mode == "quiet" else "15dB"
    with tempfile.TemporaryDirectory(prefix=f"keybind-gap-mux-{mode}-") as tmp:
        inputs = pathlib.Path(tmp)
        film = colour_clip(inputs, "film.mp4")
        voice = tone_wav(inputs, "voice.wav", volume)
        before_i, _before_peak, report = measured_loudness(voice)
        if mode == "quiet":
            if not before_i < -20.0:
                fail(f"media_ffmpeg_contract: quiet fixture measures {before_i} LUFS, expected < -20")
        elif not before_i > -10.0:
            fail(f"media_ffmpeg_contract: loud fixture measures {before_i} LUFS, expected > -10")

        output = inputs / f"{mode}-mastered.mp4"
        run_ffmpeg(
            [
                "-y",
                "-hide_banner",
                "-loglevel",
                "error",
                "-i",
                str(film),
                "-i",
                str(voice),
                "-map",
                "0:v:0",
                "-map",
                "1:a:0",
                "-c:v",
                "copy",
                "-af",
                master_filter(report, target, true_peak, lra),
                "-c:a",
                "aac",
                "-b:a",
                "128k",
                "-ar",
                "48000",
                "-ac",
                "2",
                "-shortest",
                "-movflags",
                "+faststart",
                "-f",
                "mp4",
                str(output),
            ]
        )
        integrated, peak, _ = measured_loudness(output)
        if abs(integrated - target) > 0.5:
            fail(
                f"media_ffmpeg_contract: {mode} master is {integrated} LUFS, "
                f"not {target} +/- 0.5"
            )
        if peak > true_peak:
            fail(
                f"media_ffmpeg_contract: {mode} master true peak {peak} dBTP exceeds {true_peak}"
            )
        print(
            f"media_ffmpeg_contract: {mode} narration mastered to {integrated:.2f} LUFS "
            f"/ {peak:.2f} dBTP"
        )


def audio_adts_sha256(path: pathlib.Path) -> str:
    finished = run_ffmpeg(
        [
            "-hide_banner",
            "-loglevel",
            "error",
            "-i",
            str(path),
            "-map",
            "0:a:0",
            "-c",
            "copy",
            "-f",
            "adts",
            "-",
        ]
    )
    return hashlib.sha256(finished.stdout).hexdigest()


def check_subtitle() -> None:
    with tempfile.TemporaryDirectory(prefix="keybind-gap-mux-subtitle-") as tmp:
        inputs = pathlib.Path(tmp)
        source = inputs / "film-audio.mp4"
        run_ffmpeg(
            [
                "-y",
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "color=c=green:s=320x180:d=1:r=30",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=1:sample_rate=48000",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                "-c:a",
                "aac",
                "-b:a",
                "128k",
                "-ar",
                "48000",
                "-ac",
                "2",
                "-shortest",
                str(source),
            ]
        )
        captions = inputs / "captions.srt"
        captions.write_text("1\n00:00:00,000 --> 00:00:00,900\nHello captions\n", encoding="utf-8")
        output = inputs / "subbed.mp4"
        run_ffmpeg(
            [
                "-y",
                "-hide_banner",
                "-loglevel",
                "error",
                "-i",
                str(source),
                "-i",
                str(captions),
                "-map",
                "0:v:0",
                "-map",
                "0:a?",
                "-c:v",
                "copy",
                "-c:a",
                "copy",
                "-map",
                "1:s:0",
                "-c:s",
                "mov_text",
                "-metadata:s:s:0",
                "language=nld",
                "-movflags",
                "+faststart",
                "-f",
                "mp4",
                str(output),
            ]
        )
        before = audio_adts_sha256(source)
        after = audio_adts_sha256(output)
        if before != after:
            fail("media_ffmpeg_contract: the copied audio payload changed in a subtitle-only mux")
        probed = run(
            [
                "ffprobe",
                "-v",
                "error",
                "-show_entries",
                "stream=codec_name,codec_type:stream_tags=language",
                "-of",
                "json",
                str(output),
            ]
        )
        streams = json.loads(probed.stdout.decode("utf-8"))["streams"]

        def has(codec_type: str, codec_name: str) -> bool:
            return any(
                stream.get("codec_type") == codec_type
                and stream.get("codec_name") == codec_name
                for stream in streams
            )

        if not has("video", "h264"):
            fail(f"media_ffmpeg_contract: the picture is not h264: {streams}")
        if not has("audio", "aac"):
            fail(f"media_ffmpeg_contract: the audio is not aac: {streams}")
        subtitle = next(
            (stream for stream in streams if stream.get("codec_type") == "subtitle"), None
        )
        if subtitle is None:
            fail(f"media_ffmpeg_contract: no subtitle stream present: {streams}")
        if subtitle.get("codec_name") != "mov_text":
            fail(f"media_ffmpeg_contract: subtitle codec is not mov_text: {subtitle}")
        if (subtitle.get("tags") or {}).get("language") != "nld":
            fail(f"media_ffmpeg_contract: subtitle language is not nld: {subtitle}")
        print(
            "media_ffmpeg_contract: subtitle-only mux preserved audio ADTS sha256 "
            f"{before[:16]} and added mov_text language=nld"
        )


def main() -> int:
    if len(sys.argv) != 2 or sys.argv[1] not in ("quiet", "loud", "subtitle"):
        print(
            "usage: media_ffmpeg_contract.py quiet|loud|subtitle",
            file=sys.stderr,
        )
        return 2
    mode = sys.argv[1]
    for tool in ("ffmpeg", "ffprobe"):
        if shutil.which(tool) is None:
            fail(f"media_ffmpeg_contract: precondition failed: {tool} is not installed")
    if mode in ("quiet", "loud"):
        check_master(mode)
    else:
        check_subtitle()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
