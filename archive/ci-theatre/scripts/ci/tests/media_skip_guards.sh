#!/usr/bin/env bash
# media_skip_guards.sh — per-scenario verification for conveyor#3437.
#
#   bash scripts/ci/tests/media_skip_guards.sh MEDSKIP-1.1
#   bash scripts/ci/tests/media_skip_guards.sh MEDSKIP-1.2
#
# Every gated media/browser test must fail loudly on a missing Chrome/ffmpeg/ffprobe
# (matching apps/media/tests/browser_record.rs::require_browser_tools) rather than
# returning early as a green pass. Each scenario checks the repaired files, then
# re-plants the baseline silent early return and proves the detector rejects it.
# Compiled Rust verdicts come from GitHub-hosted CI (preflight/checks-shard), never here.
# Scenario tags bound by the issue content contract (#3437):
# @verify=MEDSKIP-1.1
# @verify=MEDSKIP-1.2

set -uo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT" || exit 2

CASE="${1:-}"
if [ -z "$CASE" ]; then
  echo "usage: $0 MEDSKIP-1.1|MEDSKIP-1.2" >&2
  exit 2
fi

out="$(python3 -I - "$CASE" "$ROOT" <<'PY'
import re
import sys
from pathlib import Path

case = sys.argv[1]
root = Path(sys.argv[2]).resolve()

HARD_FAIL = "precondition failed: missing required tool"
SILENT_RETURN = re.compile(
    r"if\s+[^{;]*?(?:chrome|ffmpeg|ffprobe|is_none\(\)|available|chrome_available)[^{;]*\{[^{}]*?\breturn\s*;",
    re.I | re.S,
)
SKIPPING_PRINT = re.compile(r"eprintln!\([^)]*skipping", re.I)


def read(rel):
    return (root / rel).read_text(encoding="utf-8")


def guard_errors(name, text, tools=("Chrome", "ffmpeg", "ffprobe")):
    errs = []
    if HARD_FAIL not in text:
        errs.append(f"{name} does not hard-fail on a missing prerequisite")
    if SKIPPING_PRINT.search(text):
        errs.append(f"{name} still prints a silent skip message")
    if SILENT_RETURN.search(text):
        errs.append(f"{name} still returns early instead of failing on a missing tool")
    for tool in tools:
        if tool not in text:
            errs.append(f"{name} precondition does not name {tool}")
    return errs


def test_body(text, name):
    marker = re.search(rf"(?:async\s+)?fn\s+{re.escape(name)}\s*\(", text)
    if not marker:
        return None
    rest = text[marker.start():]
    nxt = re.search(r"\n(?:#\[|///|//!|(?:pub\s+)?(?:async\s+)?fn\s)", rest[len(marker.group(0)):])
    return rest[: len(marker.group(0)) + nxt.start()] if nxt else rest


GATED_GHERKIN = [
    "role_and_text_locators_click_labelled_controls",
    "a_video_run_encodes_frames_and_aggregates_marks",
    "a_totp_login_answers_the_challenge_and_lands",
    "shared_context_reuses_session_across_scenarios",
]


def check_1():
    errs = []
    gherkin = read("apps/media/tests/gherkin_refusals.rs")
    auth = read("crates/actions/tests/browser_auth.rs")
    errs.extend(guard_errors("apps/media/tests/gherkin_refusals.rs", gherkin))
    errs.extend(guard_errors("crates/actions/tests/browser_auth.rs", auth))
    if "fn require_browser_tools()" not in gherkin:
        errs.append("gherkin_refusals.rs has no require_browser_tools hard-fail helper")
    for name in GATED_GHERKIN:
        body = test_body(gherkin, name)
        if body is None:
            errs.append(f"gherkin_refusals.rs test {name} missing")
            continue
        if "require_browser_tools();" not in body:
            errs.append(f"gherkin_refusals.rs::{name} does not call require_browser_tools()")
        if SILENT_RETURN.search(body) or SKIPPING_PRINT.search(body):
            errs.append(f"gherkin_refusals.rs::{name} still silently skips on a missing tool")
    if "fn require_browser_tools()" not in auth:
        errs.append("browser_auth.rs has no require_browser_tools hard-fail helper")
    body = test_body(auth, "live_totp_login_lands_without_approvals")
    if body is None:
        errs.append("browser_auth.rs live_totp_login_lands_without_approvals missing")
    else:
        if "require_browser_tools();" not in body:
            errs.append(
                "browser_auth.rs::live_totp_login_lands_without_approvals does not call require_browser_tools()"
            )
        if SILENT_RETURN.search(body) or SKIPPING_PRINT.search(body):
            errs.append(
                "browser_auth.rs::live_totp_login_lands_without_approvals still silently skips"
            )
    if "reclaims the runner image's Chrome" in auth:
        errs.append("browser_auth.rs still claims CI reclaims Chrome")
    if "skipping the live TOTP browser run" in auth:
        errs.append("browser_auth.rs still prints the old skip message")
    # Mutation controls: plant the baseline silent early return back into each file;
    # the detector must reject it even though the hard-fail helper still exists.
    mutated = gherkin.replace(
        "async fn role_and_text_locators_click_labelled_controls() {\n    require_browser_tools();",
        "async fn role_and_text_locators_click_labelled_controls() {\n    if chrome().is_none() {\n        return;\n    }",
        1,
    )
    if mutated == gherkin:
        errs.append("mutation control: could not plant a silent return in gherkin_refusals.rs")
    else:
        if not guard_errors("mutation", mutated):
            errs.append(
                "mutation control: a planted silent return in gherkin_refusals.rs still passes"
            )
        if not SILENT_RETURN.search(mutated):
            errs.append(
                "mutation control: silent-return detector missed the planted gherkin return"
            )
    mutated_auth = auth.replace(
        "async fn live_totp_login_lands_without_approvals() {\n    require_browser_tools();",
        'async fn live_totp_login_lands_without_approvals() {\n    if !chrome_available() {\n        eprintln!("no Chromium/Chrome binary on this host; skipping the live TOTP browser run");\n        return;\n    }',
        1,
    )
    if mutated_auth == auth:
        errs.append("mutation control: could not plant a silent return in browser_auth.rs")
    else:
        if not guard_errors("mutation", mutated_auth):
            errs.append(
                "mutation control: a planted silent return in browser_auth.rs still passes"
            )
        if not SILENT_RETURN.search(mutated_auth):
            errs.append(
                "mutation control: silent-return detector missed the planted browser_auth return"
            )
    return errs


def check_2():
    errs = []
    film = read("crates/actions/tests/demo_film.rs")
    tools = ("ffmpeg", "ffprobe")
    errs.extend(guard_errors("crates/actions/tests/demo_film.rs", film, tools))
    if "fn require_ffmpeg_tools()" not in film:
        errs.append("demo_film.rs has no require_ffmpeg_tools hard-fail helper")
    body = test_body(film, "non_wav_narration_formats_are_measured_and_stretched")
    if body is None:
        errs.append("demo_film.rs non_wav_narration_formats_are_measured_and_stretched missing")
    else:
        if "require_ffmpeg_tools();" not in body:
            errs.append(
                "demo_film.rs non_wav_narration_formats_are_measured_and_stretched does not call require_ffmpeg_tools()"
            )
        if SILENT_RETURN.search(body) or SKIPPING_PRINT.search(body):
            errs.append(
                "demo_film.rs non_wav_narration_formats_are_measured_and_stretched still silently skips"
            )
    if "skipping the non-WAV narration case" in film:
        errs.append("demo_film.rs still prints the old skip message")
    # Mutation control: restore the baseline silent ffmpeg check and return.
    mutated = film.replace(
        "async fn non_wav_narration_formats_are_measured_and_stretched() {\n    use conveyor_media::common::process;\n    require_ffmpeg_tools();",
        'async fn non_wav_narration_formats_are_measured_and_stretched() {\n    use conveyor_media::common::process;\n    if !(process::available("ffmpeg") && process::available("ffprobe")) {\n        eprintln!("ffmpeg/ffprobe not installed; skipping the non-WAV narration case");\n        return;\n    }',
        1,
    )
    if mutated == film:
        errs.append("mutation control: could not plant a silent return in demo_film.rs")
    else:
        if not guard_errors("mutation", mutated, tools):
            errs.append("mutation control: a planted silent return in demo_film.rs still passes")
        if not SILENT_RETURN.search(mutated):
            errs.append(
                "mutation control: silent-return detector missed the planted demo_film return"
            )
    return errs


if case == "MEDSKIP-1.1":
    errs = check_1()
elif case == "MEDSKIP-1.2":
    errs = check_2()
else:
    print(f"unknown scenario {case}", file=sys.stderr)
    sys.exit(2)

if errs:
    for err in errs:
        print(f"FAIL {case}: {err}")
    sys.exit(1)
print(f"ok {case}: repaired guards pass and planted silent returns are rejected")
PY
)"; rc=$?

if [ "$rc" -ne 0 ]; then
  printf '%s\n' "$out"
  printf 'FAIL: %s\n' "$CASE"
  exit 1
fi

printf '%s\n' "$out"
printf 'PASS %s\n' "$CASE"
printf 'ok: %s\n' "$CASE"
exit 0
