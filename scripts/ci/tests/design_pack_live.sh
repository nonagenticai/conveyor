#!/usr/bin/env bash
# design_pack_live.sh — the mock's /design tree is served from the published pack (#1636 P1).
#
# Binds the unit's scenarios to executed checks:
#
#   @verify=design-pack-P1.1  the live pack root wins: the served bytes are the live root's
#   @verify=design-pack-P1.2  the image fallback: a file the live pack lacks is served unchanged
#   @verify=design-pack-P1.3  with CONVEYOR_DESIGN_PACK_ROOT unset the image pack answers as before
#   @verify=design-pack-P1.4  a `..` request is refused; no file outside either root is read
#   @verify=design-pack-P2.1  deployment-gated: after the git-sync sidecar lands, the served
#                 control reading equals the design-pack-live ref's (the pod image unchanged)
#   @verify=design-pack-P2.2  deployment-gated: the init container seeds the pack before the API serves
#   @verify=design-pack-P2.3  deployment-gated: a sync failure leaves the last synced pack (or the
#                 image pack) answering, never a 500
#
# The P1 proofs run through the estate's sanctioned compile route (cargo-guard.py). The P2 half
# is the private deployment lane: with CONVEYOR_LIVE_BASE set, P2.1's reading check runs against
# the deployed origin; without it the script says plainly that the live check is deployment-gated.
#
# Run: bash scripts/ci/tests/design_pack_live.sh
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$repo"

guard="${CARGO_GUARD:-$HOME/.claude/scripts/cargo-guard.py}"
if [ ! -x "$guard" ]; then
  echo "design_pack_live: cargo-guard.py is required — a bare compiling cargo is refused" >&2
  exit 1
fi

run() {
  local id="$1" filter="$2"
  echo "== @verify=${id} cargo test -p conveyor-api ${filter}"
  "$guard" test -p conveyor-api "$filter"
}

# P1.1 — the live root wins over the image root's older copy.
run design-pack-P1.1 web::tests::design_pack_live_root_wins

# P1.2 — a file the live pack lacks is served from the image unchanged.
run design-pack-P1.2 web::tests::design_pack_image_fallback

# P1.3 — no configured live root means the image pack answers as before.
run design-pack-P1.3 web::tests::design_pack_unset_serves_image

# P1.4 — a `..` request is refused; neither root is escaped.
run design-pack-P1.4 web::tests::design_pack_refuses_traversal

base="${CONVEYOR_LIVE_BASE:-}"
if [ -z "$base" ]; then
  echo "== @verify=design-pack-P2.1 live: deployment-gated — CONVEYOR_LIVE_BASE is unset; run after"
  echo "   the git-sync sidecar lands, e.g. CONVEYOR_LIVE_BASE=https://conveyor.nonagentic.ai"
  echo "== @verify=design-pack-P2.2 live: deployment-gated — kubectl -n conveyor rollout status deploy/conveyor"
  echo "   and the init container's seed log, before the API serves a design file"
  echo "== @verify=design-pack-P2.3 live: deployment-gated — a blocked sidecar must fall back to the"
  echo "   last synced pack or the image pack, never a 500"
  exit 0
fi

# P2.1 — the served reading equals the published ref's own control.json, so the page answers
# from the pack the build published, not the image's one-publish-behind copy.
python3 - "$base" <<'PY'
import json
import sys
import urllib.request

base = sys.argv[1].rstrip("/")
served = json.load(urllib.request.urlopen(f"{base}/design/docs/control.json", timeout=30))
ref = json.load(
    urllib.request.urlopen(
        "https://raw.githubusercontent.com/nonagenticai/conveyor/design-pack-live/docs/design/docs/control.json",
        timeout=30,
    )
)
if served.get("measured_at") != ref.get("measured_at"):
    sys.exit(
        f"design-pack-P2.1: served measured_at {served.get('measured_at')!r} != "
        f"the design-pack-live ref {ref.get('measured_at')!r}"
    )
print(f"design-pack-P2.1: served measured_at {served.get('measured_at')} matches the ref")
PY
