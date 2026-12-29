#!/usr/bin/env bash
# record_pages.sh — the standards artefact pages are served from the record, not the baked
# pack (#1567).
#
# Binds the unit's scenarios to executed checks:
#
#   @verify=record-pages-P1.1  a record publish stores its standards pages; the stored bytes hash equals the
#                 artefact's document.sha256
#   @verify=record-pages-P1.2  an unchanged version is not rewritten: a re-run of the worker's page write
#                 changes no page row and the stored hashes are unchanged
#   @verify=record-pages-P2.1  a record-only page (the three std-msp-benefit-* pages) answers before the
#                 static lookup, with bytes whose hash is the artefact's document.sha256
#   @verify=record-pages-P2.2  a page absent from the record keeps the static answer, byte for byte
#   @verify=record-pages-P2.3  a record publish changes the served page with no deploy (the mechanism is
#                 proven locally; the live curl runs after the deploy and needs a base URL)
#
# The route and store proofs run through the estate's sanctioned compile route
# (`cargo-guard.py`) and start a throwaway Postgres 18 when TEST_DATABASE_URL is unset. The
# P2.3 live half runs when CONVEYOR_LIVE_BASE names a deployed origin; without it the script
# says plainly that the live check is deployment-gated.
#
# Run: bash scripts/ci/tests/record_pages.sh
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$repo"

guard="${CARGO_GUARD:-$HOME/.claude/scripts/cargo-guard.py}"
if [ ! -x "$guard" ]; then
  echo "record_pages: cargo-guard.py is required — a bare compiling cargo is refused" >&2
  exit 1
fi

run() {
  local id="$1" package="$2" filter="$3"
  echo "== @verify=${id} cargo test -p ${package} ${filter}"
  "$guard" test -p "$package" "$filter"
}

# P1.1 — the store: pages are keyed (tenant, version, path) and the stored hash is the
# artefact's document.sha256.
run record-pages-P1.1 conveyor-store record_page::tests::stores_versioned_pages

# P1.2 — the worker: the page write re-run at an unchanged version rewrites no row.
run record-pages-P1.2 conveyor-server record_worker::tests::unchanged_version_is_idempotent

# P2.1 — the route: the record's page answers before the static lookup.
run record-pages-P2.1 conveyor-api design::tests::record_page_before_static

# P2.2 — the route: a record miss leaves the baked pack's answer unchanged.
run record-pages-P2.2 conveyor-api design::tests::static_fallback_unchanged

# P2.3 — the route: a record publish changes one page and the next GET serves it, no deploy.
run record-pages-P2.3 conveyor-api design::tests::record_publish_updates_page_without_deploy

base="${CONVEYOR_LIVE_BASE:-}"
if [ -z "$base" ]; then
  echo "== @verify=record-pages-P2.3 live: deployment-gated — CONVEYOR_LIVE_BASE is unset; run after the"
  echo "   record pages are deployed, e.g. CONVEYOR_LIVE_BASE=https://conveyor.nonagentic.ai"
  exit 0
fi

# P2.3 live — every std-msp-benefit-*-b-loop page the record carries is served with the
# record's own bytes (sha256 over the served body equals document.sha256).
python3 - "$base" <<'PY'
import hashlib
import json
import sys
import urllib.request

UA = {"User-Agent": "conveyor-record-pages-live/1"}
base = sys.argv[1].rstrip("/")
record = json.load(
    urllib.request.urlopen(urllib.request.Request(f"{base}/design/data/standards.json", headers=UA), timeout=30)
)
wanted = {
    str(artefact.get("id")): str((artefact.get("document") or {}).get("sha256"))
    for artefact in record.get("artefacts") or []
    if str(artefact.get("id", "")).startswith("std-msp-benefit-")
    and str(artefact.get("id", "")).endswith("-b-loop")
}
if len(wanted) != 3:
    sys.exit(
        f"P2.3: the record carries {len(wanted)} std-msp-benefit-*-b-loop artefacts, not 3"
    )
for artefact_id, expected in sorted(wanted.items()):
    body = urllib.request.urlopen(
        urllib.request.Request(f"{base}/design/docs/standards/{artefact_id}.html", headers=UA),
        timeout=30,
    ).read()
    actual = hashlib.sha256(body).hexdigest()
    if actual != expected:
        sys.exit(f"P2.3: {artefact_id} served {actual}; the record says {expected}")
    print(f"PASS P2.3 {artefact_id} sha256={actual}")
PY
