#!/usr/bin/env bash
# @verify=redo-190 — both media rows and their tools/smoke at the package head (#1656 P2).
# #1656 P2 (re-delivery of #190): the two media executor images publish by digest.
#
# One declaration in scripts/ci/service-images-affected.py feeds both the publish
# matrix and the affected mapping; the image installs the tool its binary shells
# out to via the Dockerfile's TOOLS build arg; an executor is smoked on its own
# `--list`. Static assertions only: the publish job runs on a push to main and is
# skipped on a PR, so this is the committed proof at any head.
#
# The failure this guards is measured (push run of 2026-11-16): both media images
# built, then failed smoke on `--version` — an executor has no version flag — and
# the generic runtime carried neither Chromium nor ffmpeg (conveyor#190, #191/#192).
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

selector="scripts/ci/service-images-affected.py"
dockerfile="docker/Dockerfile.service"
workflow=".github/workflows/ci-public.yml"

failures=0

ok() { printf 'ok   %s\n' "$1"; }
bad() { printf 'FAIL %s: %s\n' "$1" "$2" >&2; failures=$((failures + 1)); }

same() { # NAME EXPECTED ACTUAL
  if [ "$2" = "$3" ]; then
    ok "$1"
  else
    bad "$1" "expected [$2], got [$3]"
  fi
}

contains() { # NAME FILE NEEDLE
  if grep -Fq -- "$3" "$2"; then
    ok "$1"
  else
    bad "$1" "$2 does not contain: $3"
  fi
}

absent() { # NAME FILE NEEDLE
  if grep -Fq -- "$3" "$2"; then
    bad "$1" "$2 still contains a second copy: $3"
  else
    ok "$1"
  fi
}

# --- the matrix: exactly two media rows, each with its tools and smoke --------

if ! rows="$(python3 -I "$selector" --all)"; then
  printf 'FAIL matrix-selector: %s --all exited non-zero\n' "$selector" >&2
  exit 1
fi

media_tsv="$(
  printf '%s' "$rows" | python3 -I -c '
import json, sys

rows = json.load(sys.stdin)["include"]
media = [row for row in rows if str(row.get("image", "")).startswith("conveyor-media")]
for row in media:
    keys = ("bin", "package", "image", "tools", "smoke")
    print("\t".join(str(row.get(key, "")) for key in keys))
'
)"

expected_browser="$(printf 'conveyor-media-browser\tconveyor-media\tconveyor-media-browser\tchromium\t--list')"
expected_ffmpeg="$(printf 'conveyor-media-ffmpeg\tconveyor-media\tconveyor-media-ffmpeg\tffmpeg\t--list')"
browser_row="$(printf '%s\n' "$media_tsv" | awk -F '\t' '$1 == "conveyor-media-browser"')"
ffmpeg_row="$(printf '%s\n' "$media_tsv" | awk -F '\t' '$1 == "conveyor-media-ffmpeg"')"
media_count="$(printf '%s\n' "$media_tsv" | awk 'NF { count += 1 } END { print count + 0 }')"

same matrix-media-browser-row "$expected_browser" "$browser_row"
same matrix-media-ffmpeg-row "$expected_ffmpeg" "$ffmpeg_row"
same matrix-media-row-count 2 "$media_count"

# --- the affected mapping is derived from the same declaration ----------------

if ! affected="$(
  printf 'apps/media/src/browser/produce.rs\n' | python3 -I "$selector" | python3 -I -c '
import json, sys

print(" ".join(row["bin"] for row in json.load(sys.stdin)["include"]))
'
)"; then
  bad affected-apps-media "the selector pipeline failed"
  affected=""
fi
same affected-apps-media "conveyor-media-browser conveyor-media-ffmpeg" "$affected"

# --- the affected mapping's own fixtures --------------------------------------

if self_out="$(python3 -I "$selector" --self-test 2>&1)"; then
  if printf '%s\n' "$self_out" | grep -Fq 'ok svc-per-app: 2 row(s)'; then
    ok affected-self-test
  else
    bad affected-self-test "self-test exited 0 but did not report the apps/media case"
  fi
else
  bad affected-self-test "self-test exited non-zero: $(printf '%s' "$self_out" | tr '\n' ' ')"
fi

# --- the Dockerfile installs the tool the binary shells out to ----------------

contains dockerfile-tools-arg-default "$dockerfile" 'ARG TOOLS='
runtime_args="$(grep -c '^ARG TOOLS$' "$dockerfile" || true)"
same dockerfile-tools-arg-runtime 1 "$runtime_args"
# #2348 BIMG.1: the browser executor shells out to ffmpeg (apps/media/src/browser/produce.rs), so
# the TOOLS=chromium install list must carry it; the deployed image without it failed every
# recording. This static half fails if the install list loses ffmpeg or if the publish smoke stops
# running `ffmpeg -version` on the built image; the run itself is the publish job on main, where
# the image exists (a PR never builds a service image).
# @verify=BIMG.1
contains dockerfile-tools-chromium "$dockerfile" \
  'chromium) apt-get install -y --no-install-recommends chromium fonts-liberation ffmpeg ;;'
contains dockerfile-tools-ffmpeg "$dockerfile" \
  'ffmpeg) apt-get install -y --no-install-recommends ffmpeg tesseract-ocr tesseract-ocr-eng ;;'
if grep -Fq -- '*) echo "unknown TOOLS=' "$dockerfile" \
  && grep -Fq -- 'exit 1 ;;' "$dockerfile"; then
  ok dockerfile-tools-refuses-unknown
else
  bad dockerfile-tools-refuses-unknown "the TOOLS case has no wildcard branch that fails the build"
fi

# --- the workflow hands the row's fields to the build and the smoke -----------

contains workflow-tools-env "$workflow" "TOOLS: \${{ matrix.tools || '' }}"
contains workflow-tools-build-arg "$workflow" '--build-arg TOOLS="$TOOLS"'
contains workflow-smoke-env "$workflow" "SMOKE: \${{ matrix.smoke || '' }}"
contains workflow-smoke-command "$workflow" 'docker run --rm "$IMG" "$SMOKE"'
# #2348 BIMG.1: the publish smoke runs `ffmpeg -version` on the built browser image and requires a
# parseable version; this pins that live check so it cannot be dropped silently.
contains workflow-browser-ffmpeg-smoke "$workflow" '--entrypoint ffmpeg "$IMG" -version'
contains workflow-matrix-single-source "$workflow" \
  'matrix: ${{ fromJSON(needs.classify.outputs.service_matrix) }}'
absent workflow-no-second-row-copy "$workflow" 'conveyor-media-'
contains workflow-tag-shape "$workflow" 'sha="sha-${GITHUB_SHA::7}"'
contains workflow-main-only "$workflow" "github.ref == 'refs/heads/main'"

if [ "$failures" -ne 0 ]; then
  printf '%d assertion(s) failed\n' "$failures" >&2
  exit 1
fi
printf 'all media-image assertions passed\n'
