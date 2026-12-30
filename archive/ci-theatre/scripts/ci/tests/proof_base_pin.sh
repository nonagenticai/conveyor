#!/usr/bin/env bash
# proof_base_pin.sh — the proof toolchain's Ubuntu base image is digest-pinned in one place and
# recorded in the Pins table (conveyor#3000).
#
# @verify=PROOF-BASE.1 — proof/Dockerfile's FROM line names
#   mirror.gcr.io/library/ubuntu:24.04@sha256:b70dd3c4c01054b2d52f59986b17a9b070612a0a8eee1bc8a8dde885bd120e18.
# @verify=PROOF-BASE.2 — proof/scripts/build.sh's pre-pull carries the identical digest-qualified
#   Ubuntu reference as proof/Dockerfile.
# @verify=PROOF-BASE.3 — proof/README.md's Pins table has an Ubuntu row recording the same index
#   digest and the measured date 2026-12-17.
#
# Run: bash scripts/ci/tests/proof_base_pin.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT"

DIGEST="sha256:b70dd3c4c01054b2d52f59986b17a9b070612a0a8eee1bc8a8dde885bd120e18"
EXPECTED_REF="mirror.gcr.io/library/ubuntu:24.04@${DIGEST}"
MEASURED_DATE="2026-12-17"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# Every Ubuntu reference in a file (digest-qualified or bare mutable tag).
ubuntu_refs() {
  grep -oE 'mirror\.gcr\.io/library/ubuntu:[0-9]+\.[0-9]+(@sha256:[0-9a-f]+)?' "$1" | sort -u || true
}

# PROOF-BASE.1 — proof/Dockerfile FROM is the digest-pinned base image.
if [ ! -f proof/Dockerfile ]; then
  bad "PROOF-BASE.1 proof/Dockerfile is missing"
else
  from_line="$(grep -E '^FROM[[:space:]].*ubuntu' proof/Dockerfile || true)"
  refs="$(ubuntu_refs proof/Dockerfile)"
  if [ "$from_line" = "FROM ${EXPECTED_REF}" ] && [ "$refs" = "$EXPECTED_REF" ]; then
    ok "PROOF-BASE.1 proof/Dockerfile FROM pins ${EXPECTED_REF}"
  else
    bad "PROOF-BASE.1 proof/Dockerfile FROM is '${from_line:-<none>}' refs '${refs:-<none>}'; expected 'FROM ${EXPECTED_REF}'"
  fi
fi

# PROOF-BASE.2 — build.sh pre-pulls the same digest-qualified reference as the Dockerfile.
if [ ! -f proof/scripts/build.sh ]; then
  bad "PROOF-BASE.2 proof/scripts/build.sh is missing"
else
  build_refs="$(ubuntu_refs proof/scripts/build.sh)"
  docker_refs="$(ubuntu_refs proof/Dockerfile 2>/dev/null || true)"
  prepull="$(grep -E 'docker-pull-retry\.sh[[:space:]].*ubuntu' proof/scripts/build.sh || true)"
  if [ "$build_refs" = "$EXPECTED_REF" ] && [ "$docker_refs" = "$EXPECTED_REF" ] \
     && printf '%s\n' "$prepull" | grep -Fq -- "$EXPECTED_REF"; then
    ok "PROOF-BASE.2 proof/scripts/build.sh pre-pull and proof/Dockerfile share ${EXPECTED_REF}"
  else
    bad "PROOF-BASE.2 proof/scripts/build.sh pre-pull '${prepull:-<none>}' refs '${build_refs:-<none>}' vs proof/Dockerfile refs '${docker_refs:-<none>}'; expected ${EXPECTED_REF}"
  fi
fi

# PROOF-BASE.3 — proof/README.md Pins table records the Ubuntu digest and measured date.
if [ ! -f proof/README.md ]; then
  bad "PROOF-BASE.3 proof/README.md is missing"
else
  pins="$(awk '/^## Pins[[:space:]]*$/{in_pins=1; next} in_pins && /^## /{exit} in_pins{print}' proof/README.md)"
  row="$(printf '%s\n' "$pins" | grep -E '^\|[[:space:]]*Ubuntu[[:space:]]*\|' || true)"
  if [ -n "$row" ] \
     && printf '%s\n' "$row" | grep -Fq -- "$DIGEST" \
     && printf '%s\n' "$row" | grep -Fq -- "$MEASURED_DATE" \
     && printf '%s\n' "$row" | grep -Eqi 'ubuntu:24\.04'; then
    ok "PROOF-BASE.3 proof/README.md Pins records Ubuntu 24.04 ${DIGEST} measured ${MEASURED_DATE}"
  else
    bad "PROOF-BASE.3 proof/README.md Pins has no Ubuntu row recording ${DIGEST} and ${MEASURED_DATE} (row: ${row:-<none>})"
  fi
fi

exit "$fail"
