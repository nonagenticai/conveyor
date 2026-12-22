#!/usr/bin/env python3
"""Dedicated offline check for conveyor#2345 VOICES.1..VOICES.3 — `speech.voices`.

# @verify=VOICES.1
# @verify=VOICES.2
# @verify=VOICES.3

Closed issue #2345 asked for a `speech.voices` read returning the canonical catalogue with one
default (VOICES.1), a documented language and gender on every row (VOICES.2), and a refusal of
any input member the action did not declare (VOICES.3).  The Kokoro 54-voice, prefix-derived
catalogue was superseded by #2775's Qwen3-TTS nine-speaker catalogue; this dedicated test
exercises the current action contract (one default, explicit language/gender facts, closed empty
input) from the shipped Rust source, as the harness has no Rust compile.
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]


def main() -> int:
    errors: list[str] = []
    pure = ROOT / "crates/produce/src/speech.rs"
    action = ROOT / "crates/actions/src/produce/speech_voices.rs"
    for path in (pure, action):
        if not path.is_file():
            print(f"FAIL: VOICES: missing {path.relative_to(ROOT)}", file=sys.stderr)
            return 1
    pure_text = pure.read_text(encoding="utf-8")
    action_text = action.read_text(encoding="utf-8")

    # VOICES.1 — the catalogue is returned with exactly one default.
    default_match = re.search(r'pub const DEFAULT_VOICE:\s*&str\s*=\s*"([^"]+)"\s*;', pure_text)
    if not default_match:
        errors.append("speech.rs declares no DEFAULT_VOICE")
        default = ""
    else:
        default = default_match.group(1)
    ids_match = re.search(
        r"pub const VOICE_IDS:\s*\[&str;\s*(\d+)\]\s*=\s*\[(.*?)\]\s*;", pure_text, re.S
    )
    if not ids_match:
        errors.append("speech.rs declares no VOICE_IDS constant")
        ids: list[str] = []
    else:
        declared_len = int(ids_match.group(1))
        ids = re.findall(r'"([^"]+)"', ids_match.group(2))
        if declared_len != len(ids):
            errors.append(f"VOICE_IDS declares length {declared_len} but lists {len(ids)} ids")
    if not ids:
        errors.append("the voice catalogue is empty")
    if ids != sorted(ids):
        errors.append(f"the voice catalogue is not sorted by id: {ids}")
    if len(ids) != len(set(ids)):
        errors.append(f"the voice catalogue repeats an id: {ids}")
    if default and ids.count(default) != 1:
        errors.append(f"the default voice {default!r} is not one row in {ids}")

    speakers_match = re.search(
        r"const SPEAKERS:\s*\[\(&str,\s*&str,\s*&str,\s*&str,\s*&str\);\s*(\d+)\]\s*=\s*\[(.*?)\]\s*;",
        pure_text,
        re.S,
    )
    if not speakers_match:
        errors.append("speech.rs declares no SPEAKERS table")
        speakers: list[tuple[str, ...]] = []
    else:
        declared = int(speakers_match.group(1))
        speakers = [
            tuple(m)
            for m in re.findall(
                r'\("([^"]*)",\s*"([^"]*)",\s*"([^"]*)",\s*"([^"]*)",\s*"([^"]*)"\)',
                speakers_match.group(2),
            )
        ]
        if declared != len(speakers):
            errors.append(f"SPEAKERS declares {declared} rows but lists {len(speakers)}")
    if [row[0] for row in speakers] != ids:
        errors.append(f"SPEAKERS ids {[r[0] for r in speakers]} do not match VOICE_IDS {ids}")
    defaults = [row[0] for row in speakers if row[0] == default]
    if defaults != [default]:
        errors.append(
            f"exactly one voice must be marked default ({default!r}); found {defaults}"
        )
    if "default: id == DEFAULT_VOICE" not in pure_text:
        errors.append("voice() does not derive the default flag from DEFAULT_VOICE")

    # VOICES.2 — every row carries its language and gender explicitly (no prefix derivation).
    for row in speakers:
        vid, name, language, language_code, gender = row
        if not name.strip():
            errors.append(f"{vid}: empty display name")
        if not language.strip():
            errors.append(f"{vid}: empty language")
        if not re.fullmatch(r"[a-z]{2}-[A-Z]{2}", language_code):
            errors.append(f"{vid}: language_code {language_code!r} is not BCP-47 shaped")
        if gender not in ("F", "M"):
            errors.append(f"{vid}: gender {gender!r} is not F or M")

    # VOICES.3 — the action is a closed empty input, so an unknown member is refused not run.
    for needle, label in (
        ('name = "speech.voices"', "the speech.voices action registration"),
        ('kind = "internal"', "the internal action kind"),
        ('effect = "read"', "the read effect"),
        ("#[serde(deny_unknown_fields)]", "the closed input serde attribute"),
        ("pub struct VoicesIn {}", "the empty input struct"),
        ("pub voices: Vec<VoiceOut>", "the voices output field"),
        ("pub default: String", "the default output field"),
        ("pub languages: Vec<String>", "the languages output field"),
        ("#2775", "the successor issue reference"),
    ):
        if needle not in action_text:
            errors.append(f"speech_voices.rs lacks {label}: {needle!r}")

    if errors:
        for error in errors:
            print(f"FAIL: VOICES: {error}", file=sys.stderr)
        return 1
    print(
        "keybind_gap_2345_speech_voices: VOICES.1 VOICES.2 VOICES.3 ok — speech.voices serves "
        f"the {len(ids)}-row catalogue with one default ({default}), explicit language/gender and "
        "a closed empty input"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
