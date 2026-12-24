#!/usr/bin/env bash
# conveyor#2935 — MEDIA-STUDIO chunk acceptance harness.
#
# One scenario per RUP-MEDIA id that has an offline binding:
#   RUP-MEDIA.1 the committed demo-film blueprint, seeded procedure, toolkit grants and runner mapping
#   RUP-MEDIA.2 the verify-recording contract and its refusal fixtures are present
#   RUP-MEDIA.7 the folded studio suites remain present on the chunk branch
# The Rust tests named by the issue (music_library.rs, webdesign.rs) run in the CI test shards;
# this harness binds the committed artifacts those tests depend on without compiling.
#
# Usage: bash scripts/ci/tests/studio_rollup.sh [RUP-MEDIA.1|RUP-MEDIA.2|RUP-MEDIA.7]
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

only="${1:-}"
case "$only" in
  ""|RUP-MEDIA.1|RUP-MEDIA.2|RUP-MEDIA.7) ;;
  *) echo "studio_rollup: unknown scenario $only" >&2; exit 2 ;;
esac

fail=0
runs() { [ -z "$only" ] || [ "$only" = "$1" ]; }
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
need_file() { if [ -s "$1" ]; then ok "$2"; else bad "$2 (missing $1)"; fi; }
need_grep() { if grep -Eq -- "$2" "$1" 2>/dev/null; then ok "$3"; else bad "$3 (missing /$2/ in $1)"; fi; }

if runs RUP-MEDIA.1; then
  if python3 -I - <<'PY'
import json
import pathlib
import sys

blueprint = json.loads(pathlib.Path("crates/produce/blueprints/demo_video.json").read_text())
actions = {phase.get("action") for phase in blueprint.get("phases", []) if isinstance(phase, dict)}
required = {"produce.demo_film", "produce.film_storyboard", "produce.film_timeline", "media.record_browser"}
missing = sorted(required - actions)
if missing:
    print("demo_video blueprint is missing phases:", ", ".join(missing))
    sys.exit(1)

procedures = json.loads(pathlib.Path("seed/content-produce-procedures.json").read_text())
stages = procedures.get("stages", [])
if not any(isinstance(s, dict) and s.get("stage") == "demo_film" and s.get("action") == "produce.demo_film" for s in stages):
    print("seed procedure lacks the demo_film stage bound to produce.demo_film")
    sys.exit(1)

toolkit = json.loads(pathlib.Path("seed/toolkits/media_production.json").read_text())
tools = {t.get("action") if isinstance(t, dict) else t for t in toolkit.get("tools", [])}
for name in ("media.record_browser", "produce.demo_film"):
    if name not in tools:
        print("media_production toolkit lacks", name)
        sys.exit(1)
PY
  then ok "RUP-MEDIA.1 the committed demo-film blueprint, procedure and toolkit carry the film chain"
  else bad "RUP-MEDIA.1 the committed demo-film chain is incomplete"; fi
  need_grep apps/server/src/runner_dispatch.rs 'runner_job_kinds|runner_image' "RUP-MEDIA.1 the runner dispatch maps job kinds to images"
fi

if runs RUP-MEDIA.2; then
  need_file crates/actions/src/media_verify_recording.rs "RUP-MEDIA.2 verify-recording action is committed"
  need_file crates/produce/src/verify_recording.rs "RUP-MEDIA.2 verify-recording contract is committed"
  need_file crates/actions/tests/verify_recording.rs "RUP-MEDIA.2 verify-recording refusal suite is committed"
  need_grep crates/actions/tests/verify_recording.rs '#\[.*test|#\[tokio::test' "RUP-MEDIA.2 the verify-recording suite carries tests"
  need_grep crates/produce/src/verify_recording.rs 'refus|finding|clean' "RUP-MEDIA.2 the verify-recording contract models findings and a clean film"
fi

if runs RUP-MEDIA.7; then
  for f in \
    crates/actions/tests/demo_film_ffmpeg.rs \
    crates/actions/tests/verify_recording.rs \
    crates/actions/tests/music_library.rs \
    crates/actions/tests/webdesign.rs \
    crates/produce/tests/family_video_demo_video.rs; do
    need_file "$f" "RUP-MEDIA.7 folded studio suite present: $f"
  done
  need_grep crates/actions/tests/music_library.rs 'fn music_upload_requires_attestation' "RUP-MEDIA.7 music attestation binding test is present"
  need_grep crates/actions/tests/music_library.rs 'fn music_manifest_and_audition' "RUP-MEDIA.7 music manifest/audition binding test is present"
  need_grep crates/actions/tests/webdesign.rs 'fn web_design_family_end_to_end' "RUP-MEDIA.7 design-family binding test is present"
  need_grep crates/actions/tests/webdesign.rs 'fn redesign_variations_reach_declared_phases' "RUP-MEDIA.7 design variations binding test is present"
fi

[ "$fail" -eq 0 ] || exit 1
echo "studio_rollup: OK"
