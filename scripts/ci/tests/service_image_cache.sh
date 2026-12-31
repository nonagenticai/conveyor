#!/usr/bin/env bash
# Fixture matrix for the service-image publish cache unit (conveyor#4421).
#
# @verify=svcimgcache.1 the Dockerfile compiles dependencies in a cached layer before the real sources are copied
# @verify=svcimgcache.2 the publish matrix builds with a one-tag-per-row registry cache whose export is non-fatal
#
# Static assertions only: `publish-service-images` runs on a push to main (a PR never builds a
# service image), so this is the committed proof at any head. The live check is the first main
# push after merge: the eight rows go green and the :buildcache tags exist.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

runs() {
  [ -z "$only" ] && return 0
  [ "$1" = "$only" ] && return 0
  case "$1" in
    "$only"[a-z]) return 0 ;;
  esac
  return 1
}

dockerfile="docker/Dockerfile.service"
workflow=".github/workflows/ci-public.yml"

# ---------------------------------------------------------------- svcimgcache.1
if runs svcimgcache.1; then
  before=$fail
  # The parser directive must be the first line: `COPY --parents` needs the lab parser.
  first="$(head -1 "$dockerfile")"
  case "$first" in
    "# syntax=mirror.gcr.io/docker/dockerfile:"*) ok "syntax-directive-first" ;;
    *) bad "syntax-directive-first: line 1 is [$first]" ;;
  esac

  grep -Fq -- 'COPY --parents crates/*/Cargo.toml crates/walk-world/traversal/Cargo.toml apps/*/Cargo.toml ./' "$dockerfile" \
    && ok "manifests-copied" || bad "manifests-copied: the member manifests are not copied before the build"

  ph_build="$(grep -n 'cargo build --release --locked -p "${PACKAGE}" --bin "${BIN}"$' "$dockerfile" | head -1 | cut -d: -f1)"
  real_copy="$(grep -n '^COPY \. \.$' "$dockerfile" | head -1 | cut -d: -f1)"
  touch_step="$(grep -n "xargs -0 -r touch" "$dockerfile" | head -1 | cut -d: -f1)"
  real_build="$(grep -n 'test -s "target/release/${BIN}"' "$dockerfile" | head -1 | cut -d: -f1)"
  if [ -n "$ph_build" ] && [ -n "$real_copy" ] && [ -n "$touch_step" ] && [ -n "$real_build" ] \
      && [ "$ph_build" -lt "$real_copy" ] && [ "$real_copy" -lt "$touch_step" ] && [ "$touch_step" -lt "$real_build" ]; then
    ok "layer-order"
  else
    bad "layer-order: placeholder build=$ph_build, COPY . .=$real_copy, touch=$touch_step, real build=$real_build"
  fi

  # A cache mount is excluded from the layer: a mounted target dir would discard the compiled
  # dependencies, and the registry cache would restore an empty layer.
  if grep -v '^#' "$dockerfile" | grep -q 'type=cache,target=/src/target'; then
    bad "target-in-layer: /src/target is a cache mount, so the dependency layer is empty"
  else
    ok "target-in-layer"
  fi

  grep -Fq -- "awk '/^\\[\\[bin\\]\\]/{f=1;next}" "$dockerfile" \
    && ok "declared-bin-placeholders" || bad "declared-bin-placeholders: declared [[bin]] paths get no placeholder"
  grep -Fq -- '> "$dir/src/bin/${BIN}.rs"' "$dockerfile" \
    && ok "auto-bin-placeholder" || bad "auto-bin-placeholder: an auto-discovered src/bin/${BIN}.rs gets no placeholder"
  if [ "$fail" -eq "$before" ]; then echo "ok: svcimgcache.1 Dockerfile.service dependency layer precedes the real sources"; else echo "FAIL: svcimgcache.1 Dockerfile.service assertions failed" >&2; fi
fi

# ---------------------------------------------------------------- svcimgcache.2
if runs svcimgcache.2; then
  before=$fail
  block="$(awk '/^  publish-service-images:/{f=1;next} f&&/^  [A-Za-z0-9_-]+:$/{exit} f' "$workflow")"
  if [ -z "$block" ]; then
    bad "publish-block: could not extract publish-service-images from $workflow"
  else
    cargo_ok=1
    for needle in \
      'docker buildx build --file docker/Dockerfile.service' \
      '--cache-from "type=registry,ref=$CACHE_REF"' \
      '--cache-to "type=registry,ref=$CACHE_REF,mode=max,ignore-error=true"' \
      '--load' \
      '--build-arg TOOLS="$TOOLS"'; do
      if ! grep -Fq -- "$needle" <<<"$block"; then
        bad "publish-buildx: missing [$needle]"
        cargo_ok=0
      fi
    done
    [ "$cargo_ok" = 1 ] && ok "publish-buildx-cache-flags"

    if grep -Fq 'CACHE_REF: ghcr.io/${{ github.repository_owner }}/${{ matrix.image }}:buildcache' <<<"$block"; then
      ok "cache-ref-per-image-row"
    else
      bad "cache-ref-per-image-row: CACHE_REF is not one tag per matrix image"
    fi
    if grep -Fq 'group: publish-${{ github.ref }}-${{ github.sha }}-${{ matrix.image }}' <<<"$block" \
        && grep -Fq 'cancel-in-progress: false' <<<"$block"; then
      ok "per-row-concurrency-kept"
    else
      bad "per-row-concurrency-kept: the per-row concurrency group was changed"
    fi

    login_line="$(grep -n -- '- name: log in to ghcr.io for the cache export' <<<"$block" | head -1 | cut -d: -f1)"
    buildx_line="$(grep -n -- '- name: set up buildx' <<<"$block" | head -1 | cut -d: -f1)"
    build_line="$(grep -n -- '- name: build$' <<<"$block" | head -1 | cut -d: -f1)"
    if [ -n "$login_line" ] && [ -n "$buildx_line" ] && [ -n "$build_line" ] \
        && [ "$buildx_line" -lt "$build_line" ] && [ "$login_line" -lt "$build_line" ]; then
      ok "login-and-buildx-before-build"
    else
      bad "login-and-buildx-before-build: buildx=$buildx_line login=$login_line build=$build_line"
    fi
  fi
  if [ "$fail" -eq "$before" ]; then echo "ok: svcimgcache.2 publish-service-images uses a per-image registry cache"; else echo "FAIL: svcimgcache.2 publish-service-images assertions failed" >&2; fi
fi

if [ "$fail" -ne 0 ]; then
  echo "service_image_cache: FAILED" >&2
  exit 1
fi
echo "service_image_cache: all assertions passed"
