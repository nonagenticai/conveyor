#!/usr/bin/env bash
# keybind_gap_media.sh — gap unit #3411 (KBR.MEDIA.*): bind the unbound closed-unit @verify keys
# for media recording, mux and image prep (#2958 #2959 #2960 #2744).
#
# @verify=KBR.MEDIA.2958
# @verify=KBR.MEDIA.2959
# @verify=KBR.MEDIA.2960
# @verify=KBR.MEDIA.2744
# @verify=IMG-PREP.3.1
#
# Usage: bash scripts/ci/tests/keybind_gap_media.sh [KBR.MEDIA.<issue>|MED.*|IMG-PREP.3.1|media|2958|2959|2960|2744]
#        (no argument checks every part)
#
# Offline and deterministic: no network, no gh, no database, no cargo compile, no Playwright.
# The scenario behaviour tests are the dedicated new Rust tests that carry the literal tags:
#   apps/media/tests/keybind_gap_media_record.rs  -> MED.REC.1, MED.REC.2, MED.REC.5, MED.REC.6, MED.REC.7
#   apps/media/tests/keybind_gap_media_mux.rs     -> MED.MUX.1, MED.MUX.2, MED.MUX.3
#   crates/actions/tests/keybind_gap_walkthrough.rs -> MED.REC.3, MED.REC.4
# This harness asserts those dedicated tests exist with their tags and asserts the actual source
# contract each scenario names (the constants, range refusals, frame injection/stripping and mux
# branches in the Rust source). It also EXECUTES real offline repo tools:
#   - scripts/check-registry-invariants.py --check and --self-test
#   - node docs/design/scripts/check-coverage.cjs and --self-test
#   - scripts/ci/walk-grounding-check.py --actions --served served-spec.lock.json
#   - scripts/verify-claims.py --check, scripts/verify-claims.py --writes --bindings ...
#   - scripts/claims/generate-write-bindings.py --check, action-residuals.py --check/--self-test
#   - scripts/build-coverage.py --check, scripts/ci/check-claims-feed.py
#   - scripts/ci/served-spec-lock.sh --self-test
#   - real ffmpeg/ffprobe on temporary fixtures: keybind_gap_3411/media_ffmpeg_contract.py
#     (quiet and loud loudnorm masters for MED.MUX.1/2, subtitle-only copy+mux for MED.MUX.3)
#   - node executing the production frame script embedded in record.rs:
#     keybind_gap_3411/record_frame_script_check.mjs (MED.REC.6)
# The Rust tests themselves are compiled/executed by cargo-guard/CI, never by this offline
# harness; the Rust-only duration/refusal branches remain static source+test contract assertions
# beside the executed gates above.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

# A dedicated Rust test module runs only when its crate's tests/all.rs registers it; a text
# check alone never proves the module compiles (validator finding).
if ! python3 -I - "$ROOT" <<'PY'
import sys
from pathlib import Path
root = Path(sys.argv[1])
for rel in ("apps/media/tests/keybind_gap_media_record.rs", "apps/media/tests/keybind_gap_media_mux.rs", "crates/actions/tests/keybind_gap_walkthrough.rs"):
    p = root / rel
    all_rs = p.parent / "all.rs"
    text = all_rs.read_text(encoding="utf-8") if all_rs.is_file() else ""
    if f'#[path = "{p.name}"]' not in text or f"mod {p.stem};" not in text:
        raise SystemExit(f"{rel} is not registered in {all_rs}")
PY
then
  echo "FAIL: a dedicated keybind_gap Rust test module is not registered in its crate tests/all.rs" >&2
  exit 1
fi

only="${1:-}"
case "$only" in
  ""|media|2958|2959|2960|2744|\
KBR.MEDIA.2958|KBR.MEDIA.2959|KBR.MEDIA.2960|KBR.MEDIA.2744|\
MED.REC.1|MED.REC.2|MED.REC.3|MED.REC.4|\
MED.MUX.1|MED.MUX.2|MED.MUX.3|\
MED.REC.5|MED.REC.6|MED.REC.7|IMG-PREP.3.1) ;;
  *) echo "keybind_gap_media: unknown scenario/unit id: $only" >&2; exit 2 ;;
esac

fails=0
ok() {
  printf 'ok: %s %s\n' "$1" "$2"
}

# Fail verdict (a line the attester can read).
bad() {
  printf 'FAIL: %s %s\n' "$1" "$2"
  fails=$((fails + 1))
}

WORK="$(mktemp -d "${TMPDIR:-/tmp}/keybind-gap-media.XXXXXX")"
trap 'if [ -n "${WORK:-}" ]; then rm -rf "$WORK"; fi' EXIT

# Run a real repository tool once per harness run; cache its exit status and output so the
# shared gates are not repeated for every key. Failure output is shown on stderr.
cached() {
  local name="$1"
  shift
  local rcfile="$WORK/$name.rc" logfile="$WORK/$name.log"
  if [ ! -f "$rcfile" ]; then
    local rc=0
    "$@" >"$logfile" 2>&1 || rc=$?
    printf '%s\n' "$rc" > "$rcfile"
  fi
  local rc
  rc="$(cat "$rcfile")"
  if [ "$rc" -ne 0 ]; then
    printf 'keybind_gap_media: %s failed (exit %s)\n' "$name" "$rc" >&2
    cat "$logfile" >&2
  fi
  return "$rc"
}

# Real repo checks over the action registry mirrors and claim/coverage records.
registry_invariants() {
  cached reg-check python3 -I scripts/check-registry-invariants.py --check &&
  cached reg-self python3 -I scripts/check-registry-invariants.py --self-test
}

design_checks() {
  registry_invariants &&
  cached coverage-check node docs/design/scripts/check-coverage.cjs &&
  cached coverage-self node docs/design/scripts/check-coverage.cjs --self-test &&
  cached walk-grounding python3 -I scripts/ci/walk-grounding-check.py --actions \
    --served served-spec.lock.json &&
  cached claims-check python3 -I scripts/verify-claims.py --check &&
  cached residuals-check python3 -I scripts/claims/action-residuals.py --check &&
  cached residuals-self python3 -I scripts/claims/action-residuals.py --self-test &&
  cached build-coverage python3 scripts/build-coverage.py --check &&
  cached claims-feed python3 -I scripts/ci/check-claims-feed.py &&
  cached served-lock-self bash scripts/ci/served-spec-lock.sh --self-test
}

write_binding_checks() {
  cached binding-map python3 -I scripts/claims/generate-write-bindings.py --check &&
  cached binding-writes python3 -I scripts/verify-claims.py --writes \
    --bindings scripts/claims/write-bindings.json
}

# Static source + dedicated-test checks for the media keys (offline, read-only).
check_media_static() {
  python3 -I - "$ROOT" "$1" <<'PY'
import json
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])
key = sys.argv[2]


def fail(message):
    print(f"{key}: {message}", file=sys.stderr)
    sys.exit(1)


def need(condition, message):
    if not condition:
        fail(message)


def read(rel):
    path = root / rel
    if not path.is_file():
        fail(f"missing {rel}")
    return path.read_text(encoding="utf-8")


def has_tag(text, tag):
    return re.search(
        r"@verify\s*[=:]\s*" + re.escape(tag) + r"(?![A-Za-z0-9._:/-])", text
    ) is not None


RECORD_RS = "apps/media/src/browser/record.rs"
MUX_RS = "apps/media/src/ffmpeg/mux.rs"
WALK_RS = "crates/actions/src/produce/walkthrough.rs"
RECORD_TEST = "apps/media/tests/keybind_gap_media_record.rs"
MUX_TEST = "apps/media/tests/keybind_gap_media_mux.rs"
WALK_TEST = "crates/actions/tests/keybind_gap_walkthrough.rs"

ACTION_FOR = {
    "MED.REC.1": "media.record_browser",
    "MED.REC.2": "media.record_browser",
    "MED.REC.3": "produce.walkthrough",
    "MED.REC.4": "produce.walkthrough",
    "MED.REC.5": "media.record_browser",
    "MED.REC.6": "media.record_browser",
    "MED.REC.7": "media.record_browser",
    "MED.MUX.1": "media.mux_video",
    "MED.MUX.2": "media.mux_video",
    "MED.MUX.3": "media.mux_video",
    "IMG-PREP.3.1": "media.prepare_image",
}

action = ACTION_FOR.get(key)
if action is None:
    fail(f"unknown key {key}")

# The committed action mirrors, design-pack data and its written proof binding for the action
# this scenario belongs to. The executed companion checks (registry/coverage/claims/write
# bindings) validate these same records with the real repo tools.
actions = json.loads(read("docs/design/data/actions.json")).get("actions")
need(isinstance(actions, list), "docs/design/data/actions.json carries an actions list")
need(action in actions, f"docs/design/data/actions.json names {action}")
lock = json.loads(read("served-spec.lock.json"))
operations = lock.get("operations") or {}
need(
    f"POST /api/actions/{action}/invocations" in operations,
    f"served-spec.lock.json names the {action} invocation operation",
)
coverage = read("docs/design/data/coverage.json")
need(
    f'"action:{action}"' in coverage,
    f"the design-pack data (coverage.json) carries action:{action}",
)
bindings = json.loads(read("scripts/claims/write-bindings.json"))
binding = (bindings.get("bindings") or {}).get(action)
need(
    isinstance(binding, dict) and isinstance(binding.get("target"), str) and binding.get("target"),
    f"write-bindings.json binds {action} to an executing test target",
)

if key == "MED.REC.1":
    source = read(RECORD_RS)
    need("const DURATION_MIN_MS: u64 = 100;" in source, "record.rs DURATION_MIN_MS is 100")
    need("const DURATION_MAX_MS: u64 = 600_000;" in source, "record.rs DURATION_MAX_MS is 600_000")
    need(
        "!(DURATION_MIN_MS..=DURATION_MAX_MS).contains(&millis)" in source,
        "record.rs validates the range against DURATION_MIN_MS..=DURATION_MAX_MS",
    )
    test = read(RECORD_TEST)
    need(has_tag(test, "MED.REC.1"), f"{RECORD_TEST} carries the literal @verify tag for MED.REC.1")
    need(
        "fn record_duration_ceiling_accepts_ten_minutes" in test,
        "the dedicated test record_duration_ceiling_accepts_ten_minutes exists",
    )
    need("600_000" in test and "record(" in test, "the dedicated test submits 600000 ms to record()")

elif key == "MED.REC.2":
    source = read(RECORD_RS)
    need("const DURATION_MAX_MS: u64 = 600_000;" in source, "record.rs DURATION_MAX_MS is 600_000")
    need(
        '"duration must be between {DURATION_MIN_MS} and {DURATION_MAX_MS} milliseconds"'
        in source,
        "record.rs ranges the refusal on the new bounds",
    )
    test = read(RECORD_TEST)
    need(has_tag(test, "MED.REC.2"), f"{RECORD_TEST} carries the literal @verify tag for MED.REC.2")
    need(
        "fn record_duration_ceiling_refuses_past_ten_minutes" in test,
        "the dedicated test record_duration_ceiling_refuses_past_ten_minutes exists",
    )
    need("600_001" in test and "100 and 600000" in test, "the dedicated test proves 600001 ms refusal")

elif key == "MED.REC.3":
    source = read(WALK_RS)
    need("const MIN_DURATION_MS: u64 = 100;" in source, "walkthrough.rs MIN_DURATION_MS is 100")
    need("const MAX_DURATION_MS: u64 = 600_000;" in source, "walkthrough.rs MAX_DURATION_MS is 600_000")
    need(
        "!(MIN_DURATION_MS..=MAX_DURATION_MS).contains(&duration_ms)" in source,
        "walkthrough.rs validates record.duration_ms against the ten-minute range",
    )
    test = read(WALK_TEST)
    need(has_tag(test, "MED.REC.3"), f"{WALK_TEST} carries the literal @verify tag for MED.REC.3")
    need(
        "fn walkthrough_accepts_180_seconds" in test,
        "the dedicated test walkthrough_accepts_180_seconds exists",
    )
    need("180_000" in test and 'produce.walkthrough' in test, "the dedicated test submits 180000 ms")

elif key == "MED.REC.4":
    source = read(WALK_RS)
    need("const MAX_DURATION_MS: u64 = 600_000;" in source, "walkthrough.rs MAX_DURATION_MS is 600_000")
    need(
        'format!("must be in [{MIN_DURATION_MS}, {MAX_DURATION_MS}] milliseconds")' in source,
        "walkthrough.rs names the new range in the refusal",
    )
    test = read(WALK_TEST)
    need(has_tag(test, "MED.REC.4"), f"{WALK_TEST} carries the literal @verify tag for MED.REC.4")
    need(
        "fn walkthrough_refuses_past_600_seconds" in test,
        "the dedicated test walkthrough_refuses_past_600_seconds exists",
    )
    need("600_001" in test and '"record.duration_ms"' in test, "the dedicated test proposes 600001 ms by field")

elif key == "MED.REC.5":
    source = read(RECORD_RS)
    need("let mut css = plan.hide_css.clone().unwrap_or_default();" in source,
         "inject_record_script raises the configured hide_css")
    need('format!("{selector}{{display:none!important}}")' in source,
         "inject_record_script hides each hide_selectors entry")
    need('format!("<style>{css}</style>{script}")' in source,
         "the injected style block carries the hide CSS into the frame document")
    test = read(RECORD_TEST)
    need(has_tag(test, "MED.REC.5"), f"{RECORD_TEST} carries the literal @verify tag for MED.REC.5")
    need(
        "fn virtual_frames_apply_hide_css_and_selectors" in test,
        "the dedicated test virtual_frames_apply_hide_css_and_selectors exists",
    )
    need(".env-bar{display:none}" in test and ".banner{display:none!important}" in test,
         "the dedicated test asserts the injected hide CSS in the written frame document")

elif key == "MED.REC.6":
    source = read(RECORD_RS)
    need("fn strip_csp_meta(html: &str) -> String" in source,
         "record.rs removes the CSP meta tag with strip_csp_meta")
    need('if plan.bypass_csp {' in source and "strip_csp_meta(html)" in source,
         "the virtual-time frame path strips the CSP meta tag when bypass_csp is set")
    need('tag.contains("http-equiv") && tag.contains("content-security-policy")' in source,
         "strip_csp_meta targets the Content-Security-Policy http-equiv meta tag")
    test = read(RECORD_TEST)
    need(has_tag(test, "MED.REC.6"), f"{RECORD_TEST} carries the literal @verify tag for MED.REC.6")
    need(
        "fn virtual_frames_strip_csp_when_bypassing" in test,
        "the dedicated test virtual_frames_strip_csp_when_bypassing exists",
    )
    need('"bypass_csp": true' in test and "content-security-policy" in test,
         "the dedicated test asserts the CSP meta tag is absent with bypass_csp")

elif key == "MED.REC.7":
    source = read(RECORD_RS)
    need('pub const HIDE_CSS: &str = "hide_css_not_supported";' in source,
         "record.rs defines the hide_css_not_supported refusal code")
    need(
        "if (options.hide_css.is_some() || !options.hide_selectors.is_empty())" in source
        and "&& !has_live_steps" in source
        and "&& !injectable_page" in source,
        "record.rs refuses hide_css on a remote url without a page source or scripted steps",
    )
    need("code::HIDE_CSS," in source, "the refusal uses code::HIDE_CSS")
    test = read(RECORD_TEST)
    need(has_tag(test, "MED.REC.7"), f"{RECORD_TEST} carries the literal @verify tag for MED.REC.7")
    need(
        "fn remote_url_banner_controls_stay_refused" in test,
        "the dedicated test remote_url_banner_controls_stay_refused exists",
    )
    need("hide_css_not_supported" in test and '"allow_network": true' in test,
         "the dedicated test expects hide_css_not_supported on a remote url")

elif key == "MED.MUX.1":
    source = read(MUX_RS)
    need("const MASTER_LUFS: f64 = -14.0;" in source, "mux.rs masters to -14 LUFS")
    need("const MASTER_TRUE_PEAK: f64 = -1.0;" in source, "mux.rs targets -1 dBTP true peak")
    need("narration_master = measure_loudness(audio).await?;" in source,
         "mux() measures the supplied narration before mastering it")
    need("Some(master_filter(master_lufs, true_peak_db, measured))" in source,
         "mux() applies the measured loudnorm master filter")
    test = read(MUX_TEST)
    need(has_tag(test, "MED.MUX.1"), f"{MUX_TEST} carries the literal @verify tag for MED.MUX.1")
    need(
        "fn mux_lifts_quiet_narration_to_minus_fourteen_lufs" in test,
        "the dedicated test mux_lifts_quiet_narration_to_minus_fourteen_lufs exists",
    )
    need("frequency=1000" in test and "-12dB" in test and "-14.0" in test,
         "the dedicated quiet-narration test uses a 1 kHz tone well below -14 LUFS")

elif key == "MED.MUX.2":
    source = read(MUX_RS)
    need("const MASTER_LUFS: f64 = -14.0;" in source, "mux.rs masters to -14 LUFS")
    need("const MASTER_TRUE_PEAK: f64 = -1.0;" in source, "mux.rs targets -1 dBTP true peak")
    need("narration_master = measure_loudness(audio).await?;" in source,
         "mux() measures the supplied narration before mastering it")
    test = read(MUX_TEST)
    need(has_tag(test, "MED.MUX.2"), f"{MUX_TEST} carries the literal @verify tag for MED.MUX.2")
    need(
        "fn mux_attenuates_loud_narration_to_minus_fourteen_lufs" in test,
        "the dedicated test mux_attenuates_loud_narration_to_minus_fourteen_lufs exists",
    )
    need("frequency=1000" in test and "15dB" in test and "-14.0" in test,
         "the dedicated loud-narration test uses a 1 kHz tone well above -14 LUFS")

elif key == "MED.MUX.3":
    source = read(MUX_RS)
    need(
        'args.push("0:a?".to_owned());' in source
        and 'args.push("-c:a".to_owned());\n        args.push("copy".to_owned());' in source,
        "the no-narration path copies the video's own audio stream",
    )
    need('args.push("mov_text".to_owned());' in source,
         "the subtitle path adds a mov_text stream")
    need('args.push(format!("language={language}"));' in source,
         "the subtitle language tag is carried on the subtitle stream")
    test = read(MUX_TEST)
    need(has_tag(test, "MED.MUX.3"), f"{MUX_TEST} carries the literal @verify tag for MED.MUX.3")
    need(
        "fn subtitle_only_mux_keeps_audio_untouched_and_adds_mov_text" in test,
        "the dedicated test subtitle_only_mux_keeps_audio_untouched_and_adds_mov_text exists",
    )
    need("audio_adts_sha256" in test and "mov_text" in test and '"nld"' in test,
         "the dedicated test compares the copied audio payload and asserts the mov_text language")

elif key == "IMG-PREP.3.1":
    source = read("crates/actions/src/media_image.rs")
    need('name = "media.prepare_image"' in source,
         "media.prepare_image is registered in crates/actions/src/media_image.rs")
    need("kind = \"internal\"" in source, "media.prepare_image is an internal action")
    need("effect = \"write\"" in source, "media.prepare_image is a write action")
    need("#[serde(deny_unknown_fields)]" in source, "media.prepare_image has a closed input schema")

    registry = read("crates/actions/tests/registry.rs")
    need('"media.prepare_image",' in registry, "registry.rs EXPECTED names media.prepare_image")
    parity = read("crates/actions/tests/parity_http_mcp.rs")
    need('plain("media.prepare_image"' in parity, "parity_http_mcp.rs has a media.prepare_image sample")

    actions_path = root / "docs/design/data/actions.json"
    actions = json.loads(actions_path.read_text(encoding="utf-8")).get("actions")
    need(isinstance(actions, list), "docs/design/data/actions.json carries an actions list")
    need("media.prepare_image" in actions, "docs/design/data/actions.json names media.prepare_image")

    lock = json.loads(read("served-spec.lock.json"))
    operations = lock.get("operations") or {}
    need("POST /api/actions/media.prepare_image/invocations" in operations,
         "served-spec.lock.json names the media.prepare_image invocation operation")

    manifest = json.loads(read("docs/design/data/manifest.json"))
    paths = {entry.get("path") for entry in (manifest.get("files") or [])}
    need("actions.json" in paths, "the design-pack index (docs/design/data/manifest.json) lists actions.json")

    coverage = read("docs/design/data/coverage.json")
    need('"action:media.prepare_image"' in coverage,
         "the design-pack data (coverage.json) carries the action:media.prepare_image entry")

else:
    fail(f"unknown key {key}")

PY
}

# Check one media key: the executed repo/contract checks for its class plus the static source
# and dedicated-tagged-test assertion.
check_media() {
  local key="$1"
  case "$key" in
    MED.REC.1|MED.REC.2|MED.REC.3|MED.REC.4|MED.REC.5|MED.REC.6|MED.REC.7|\
    MED.MUX.1|MED.MUX.2|MED.MUX.3|IMG-PREP.3.1) ;;
    *)
      printf 'keybind_gap_media: unknown key %s\n' "$key" >&2
      return 1
      ;;
  esac
  design_checks || return 1
  write_binding_checks || return 1
  case "$key" in
    MED.MUX.1)
      cached mux-quiet python3 -I scripts/ci/tests/keybind_gap_3411/media_ffmpeg_contract.py quiet \
        || return 1
      ;;
    MED.MUX.2)
      cached mux-loud python3 -I scripts/ci/tests/keybind_gap_3411/media_ffmpeg_contract.py loud \
        || return 1
      ;;
    MED.MUX.3)
      cached mux-subtitle \
        python3 -I scripts/ci/tests/keybind_gap_3411/media_ffmpeg_contract.py subtitle \
        || return 1
      ;;
    MED.REC.6)
      cached record-frame-script \
        node scripts/ci/tests/keybind_gap_3411/record_frame_script_check.mjs \
        || return 1
      ;;
  esac
  check_media_static "$key"
}

check_img_prep_31() {
  if ! registry_invariants; then
    echo "IMG-PREP.3.1: scripts/check-registry-invariants.py --check/--self-test failed" >&2
    return 1
  fi
  check_media IMG-PREP.3.1
}

# ── #2958 — recording ceiling 600 s (MED.REC.1..4) ──────────────────────────────────────────
case "$only" in
  ""|media|2958|KBR.MEDIA.2958|MED.REC.1|MED.REC.2|MED.REC.3|MED.REC.4) part_2958=1 ;;
  *) part_2958=0 ;;
esac
if [ "$part_2958" -eq 1 ]; then
  fails_before=$fails
  case "$only" in
    ""|media|2958|KBR.MEDIA.2958|MED.REC.1)
      if check_media MED.REC.1; then
        ok "MED.REC.1" "record.rs accepts a 600000 ms clip; dedicated tagged test present; executed registry/coverage/claims/write-binding gates pass"
      else
        bad "MED.REC.1" "record.rs ten-minute acceptance or dedicated test missing"
      fi
      ;;
  esac
  case "$only" in
    ""|media|2958|KBR.MEDIA.2958|MED.REC.2)
      if check_media MED.REC.2; then
        ok "MED.REC.2" "record.rs refuses 600001 ms naming 100 and 600000; dedicated tagged test present; executed registry/coverage/claims/write-binding gates pass"
      else
        bad "MED.REC.2" "record.rs ten-minute refusal or dedicated test missing"
      fi
      ;;
  esac
  case "$only" in
    ""|media|2958|KBR.MEDIA.2958|MED.REC.3)
      if check_media MED.REC.3; then
        ok "MED.REC.3" "walkthrough.rs accepts a 180000 ms clip; dedicated tagged test present; executed registry/coverage/claims/write-binding gates pass"
      else
        bad "MED.REC.3" "walkthrough.rs 180 s acceptance or dedicated test missing"
      fi
      ;;
  esac
  case "$only" in
    ""|media|2958|KBR.MEDIA.2958|MED.REC.4)
      if check_media MED.REC.4; then
        ok "MED.REC.4" "walkthrough.rs refuses 600001 ms naming the 100..600000 range; dedicated tagged test present; executed registry/coverage/claims/write-binding gates pass"
      else
        bad "MED.REC.4" "walkthrough.rs ten-minute refusal or dedicated test missing"
      fi
      ;;
  esac
  case "$only" in
    ""|media|2958|KBR.MEDIA.2958)
      if [ "$fails" -eq "$fails_before" ]; then
        ok "KBR.MEDIA.2958" "all four #2958 scenario keys are bound to tagged dedicated tests and the 600 s source contract; executed repo gates pass"
      else
        bad "KBR.MEDIA.2958" "one or more #2958 scenario keys are not bound"
      fi
      ;;
  esac
fi

# ── #2959 — muxed narration master (MED.MUX.1..3) ───────────────────────────────────────────
case "$only" in
  ""|media|2959|KBR.MEDIA.2959|MED.MUX.1|MED.MUX.2|MED.MUX.3) part_2959=1 ;;
  *) part_2959=0 ;;
esac
if [ "$part_2959" -eq 1 ]; then
  fails_before=$fails
  case "$only" in
    ""|media|2959|KBR.MEDIA.2959|MED.MUX.1)
      if check_media MED.MUX.1; then
        ok "MED.MUX.1" "mux.rs masters quiet narration to -14 LUFS/-1 dBTP; executed ffmpeg two-pass master fixture passes; dedicated tagged test present"
      else
        bad "MED.MUX.1" "quiet-narration master or dedicated test missing"
      fi
      ;;
  esac
  case "$only" in
    ""|media|2959|KBR.MEDIA.2959|MED.MUX.2)
      if check_media MED.MUX.2; then
        ok "MED.MUX.2" "mux.rs attenuates loud narration to -14 LUFS/-1 dBTP; executed ffmpeg two-pass master fixture passes; dedicated tagged test present"
      else
        bad "MED.MUX.2" "loud-narration master or dedicated test missing"
      fi
      ;;
  esac
  case "$only" in
    ""|media|2959|KBR.MEDIA.2959|MED.MUX.3)
      if check_media MED.MUX.3; then
        ok "MED.MUX.3" "mux.rs copies the video audio and adds mov_text with language; executed ffmpeg subtitle-only fixture passes (ADTS sha256 + ffprobe); dedicated tagged test present"
      else
        bad "MED.MUX.3" "subtitle-only audio copy or dedicated test missing"
      fi
      ;;
  esac
  case "$only" in
    ""|media|2959|KBR.MEDIA.2959)
      if [ "$fails" -eq "$fails_before" ]; then
        ok "KBR.MEDIA.2959" "all three #2959 scenario keys are bound to tagged dedicated tests, the mux master contract and executed ffmpeg fixtures"
      else
        bad "KBR.MEDIA.2959" "one or more #2959 scenario keys are not bound"
      fi
      ;;
  esac
fi

# ── #2960 — virtual frames honour bypass_csp / hide_css (MED.REC.5..7) ──────────────────────
case "$only" in
  ""|media|2960|KBR.MEDIA.2960|MED.REC.5|MED.REC.6|MED.REC.7) part_2960=1 ;;
  *) part_2960=0 ;;
esac
if [ "$part_2960" -eq 1 ]; then
  fails_before=$fails
  case "$only" in
    ""|media|2960|KBR.MEDIA.2960|MED.REC.5)
      if check_media MED.REC.5; then
        ok "MED.REC.5" "record.rs injects hide_css/hide_selectors into each frame document; dedicated tagged test present"
      else
        bad "MED.REC.5" "frame hide CSS injection or dedicated test missing"
      fi
      ;;
  esac
  case "$only" in
    ""|media|2960|KBR.MEDIA.2960|MED.REC.6)
      if check_media MED.REC.6; then
        ok "MED.REC.6" "record.rs strips the CSP meta tag when bypass_csp is set; embedded frame script executed under node; dedicated tagged test present"
      else
        bad "MED.REC.6" "CSP meta strip or dedicated test missing"
      fi
      ;;
  esac
  case "$only" in
    ""|media|2960|KBR.MEDIA.2960|MED.REC.7)
      if check_media MED.REC.7; then
        ok "MED.REC.7" "record.rs keeps remote url hide_css refused as hide_css_not_supported; dedicated tagged test present"
      else
        bad "MED.REC.7" "remote hide_css refusal or dedicated test missing"
      fi
      ;;
  esac
  case "$only" in
    ""|media|2960|KBR.MEDIA.2960)
      if [ "$fails" -eq "$fails_before" ]; then
        ok "KBR.MEDIA.2960" "all three #2960 scenario keys are bound to tagged dedicated tests and the frame-injection contract; executed repo gates pass"
      else
        bad "KBR.MEDIA.2960" "one or more #2960 scenario keys are not bound"
      fi
      ;;
  esac
fi

# ── #2744 — media.prepare_image registry mirrors (IMG-PREP.3.1) ─────────────────────────────
case "$only" in
  ""|media|2744|KBR.MEDIA.2744|IMG-PREP.3.1) part_2744=1 ;;
  *) part_2744=0 ;;
esac
if [ "$part_2744" -eq 1 ]; then
  fails_before=$fails
  case "$only" in
    ""|media|2744|KBR.MEDIA.2744|IMG-PREP.3.1)
      if check_img_prep_31; then
        ok "IMG-PREP.3.1" "media.prepare_image is on every registry mirror; check-registry-invariants.py --check/--self-test, check-coverage, walk-grounding, claims and write-binding checks executed"
      else
        bad "IMG-PREP.3.1" "registry invariant check or a media.prepare_image mirror failed"
      fi
      ;;
  esac
  case "$only" in
    ""|media|2744|KBR.MEDIA.2744)
      if [ "$fails" -eq "$fails_before" ]; then
        ok "KBR.MEDIA.2744" "the #2744 scenario key is bound and the executed registry/coverage/claims/write-binding checks pass"
      else
        bad "KBR.MEDIA.2744" "the #2744 scenario key is not bound"
      fi
      ;;
  esac
fi

if [ "$fails" -eq 0 ]; then
  exit 0
fi
exit 1
