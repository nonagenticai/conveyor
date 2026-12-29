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
#   conveyor#3373 — the public issue registry read path:
#   @verify=DATAISSUES.1  the public tenant resolves CONVEYOR_PUBLIC_REPOSITORY when two
#                 repositories are registered and refreshes from GitHub
#   @verify=DATAISSUES.2  an ambiguous binding is surfaced as a payload warning and the fallback
#                 is explicitly marked stale
#   @verify=DATAISSUES.3  the committed-file fallback serves the design-pack root over the image
#                 root when both carry issues.json (source=file, stale=true)
#   @verify=DATAISSUES.4  with no design-pack root the image root's issues.json is served unchanged
#   @verify=DATAISSUES.5  deployment-gated: the deployed /design/data/issues.json rows match the
#                 committed registry and age_seconds <= 120 (receipt posted on #998)
#
# The P1 and DATAISSUES.1-4 proofs run through the estate's sanctioned compile route
# (cargo-guard.py) against crates/api/tests/issues.rs. The P2 and DATAISSUES.5 halves are the
# private deployment lane: with CONVEYOR_LIVE_BASE set, the live checks run against the deployed
# origin; without it the script says plainly that the live check is deployment-gated.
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

# DATAISSUES.1 — the public tenant resolves its explicitly configured repository when two exist.
run DATAISSUES.1 public_tenant_resolves_configured_repository_with_two_bindings

# DATAISSUES.2 — an ambiguous public binding is surfaced, never silently swallowed.
run DATAISSUES.2 public_tenant_ambiguous_binding_is_surfaced

# DATAISSUES.3 — the committed-file fallback prefers the design-pack root over the image root.
run DATAISSUES.3 fallback_prefers_design_pack_root_over_image

# DATAISSUES.4 — with no design-pack root the image root's issues.json answers unchanged.
run DATAISSUES.4 fallback_uses_image_root_when_design_pack_root_unset

base="${CONVEYOR_LIVE_BASE:-}"
if [ -z "$base" ]; then
  echo "== @verify=design-pack-P2.1 live: deployment-gated — CONVEYOR_LIVE_BASE is unset; run after"
  echo "   the git-sync sidecar lands, e.g. CONVEYOR_LIVE_BASE=https://conveyor.nonagentic.ai"
  echo "== @verify=design-pack-P2.2 live: deployment-gated — kubectl -n conveyor rollout status deploy/conveyor"
  echo "   and the init container's seed log, before the API serves a design file"
  echo "== @verify=design-pack-P2.3 live: deployment-gated — a blocked sidecar must fall back to the"
  echo "   last synced pack or the image pack, never a 500"
  echo "== @verify=DATAISSUES.5 live: deployment-gated — read /design/data/issues.json after the deploy;"
  echo "   its rows must match the committed registry at the deployed revision and age_seconds <= 120"
  exit 0
fi

# P2.1 — the served reading equals the published ref's own control.json, so the page answers
# from the pack the build published, not the image's one-publish-behind copy.
python3 - "$base" <<'PY'
import json
import sys
import urllib.request

UA = {"User-Agent": "conveyor-design-pack-live/1"}
base = sys.argv[1].rstrip("/")
served = json.load(
    urllib.request.urlopen(urllib.request.Request(f"{base}/design/docs/control.json", headers=UA), timeout=30)
)
ref = json.load(
    urllib.request.urlopen(
        urllib.request.Request(
            "https://raw.githubusercontent.com/nonagenticai/conveyor/design-pack-live/docs/design/docs/control.json",
            headers=UA,
        ),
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

# DATAISSUES.5 — the deployed public pack serves the synced registry rows (never the stale image
# copy) and its reported age stays inside the 120 s freshness bound.
python3 - "$base" <<'PY'
import json
import sys
import urllib.request

UA = {"User-Agent": "conveyor-design-pack-live/1"}
base = sys.argv[1].rstrip("/")
served = json.load(
    urllib.request.urlopen(urllib.request.Request(f"{base}/design/data/issues.json", headers=UA), timeout=30)
)
ref = json.load(
    urllib.request.urlopen(
        urllib.request.Request(
            "https://raw.githubusercontent.com/nonagenticai/conveyor/design-pack-live/docs/design/data/issues.json",
            headers=UA,
        ),
        timeout=30,
    )
)
served_rows = served.get("issues", [])
ref_rows = ref.get("issues", []) if isinstance(ref, dict) else ref
served_numbers = sorted(row.get("number") for row in served_rows)
ref_numbers = sorted(row.get("number") for row in ref_rows)
receipt = {
    "rows": len(served_rows),
    "max_number": max(served_numbers) if served_numbers else None,
    "source": served.get("source"),
    "stale": served.get("stale"),
    "age_seconds": served.get("age_seconds"),
}
if served_numbers != ref_numbers:
    sys.exit(
        f"DATAISSUES.5: served rows ({receipt['rows']}, max {receipt['max_number']}) != "
        f"the design-pack-live rows ({len(ref_numbers)}, "
        f"max {max(ref_numbers) if ref_numbers else None}); receipt={receipt}"
    )
def canonical(rows):
    return sorted(json.dumps(row, sort_keys=True) for row in rows)

def normalize_labels(labels):
    if not isinstance(labels, list):
        return labels
    return sorted(
        (str(label.get("name", "")), str(label.get("color", "")))
        if isinstance(label, dict) else (str(label), "")
        for label in labels
    )

def common_projection(row):
    """The fields both the committed file and the GitHub read path emit, normalized."""
    if not isinstance(row, dict):
        return row
    state = row.get("state")
    projected = {
        "number": row.get("number"),
        "title": row.get("title"),
        "state": state.lower() if isinstance(state, str) else state,
        "url": row.get("url"),
        "updatedAt": row.get("updatedAt"),
        "labels": normalize_labels(row.get("labels")),
    }
    if row.get("readiness") is not None:
        projected["readiness"] = row.get("readiness")
    return projected

def projected_canonical(rows):
    return sorted(json.dumps(common_projection(row), sort_keys=True) for row in rows)

if projected_canonical(served_rows) != projected_canonical(ref_rows):
    sys.exit(
        "DATAISSUES.5: served rows differ from the design-pack-live rows on the common "
        f"projection fields (number, title, state, url, updatedAt, labels, readiness); receipt={receipt}"
    )
if served.get("source") not in ("file", "github"):
    sys.exit(f"DATAISSUES.5: source {served.get('source')!r} is not file or github; receipt={receipt}")
if served.get("source") == "file" and canonical(served_rows) != canonical(ref_rows):
    sys.exit(
        "DATAISSUES.5: the file-sourced rows differ from the design-pack-live file beyond the "
        f"common projection; receipt={receipt}"
    )
if not isinstance(served.get("stale"), bool):
    sys.exit(f"DATAISSUES.5: stale {served.get('stale')!r} is not a boolean; receipt={receipt}")
if served.get("source") == "github":
    required = {"number", "title", "state", "url", "updatedAt", "labels"}
    malformed = [
        row.get("number")
        for row in served_rows
        if not isinstance(row, dict) or not required.issubset(row.keys())
    ]
    if malformed:
        sys.exit(f"DATAISSUES.5: github-sourced rows lack required fields: {malformed[:5]}; receipt={receipt}")
    if served.get("stale") is not False:
        sys.exit(f"DATAISSUES.5: a fresh github snapshot must report stale=false; receipt={receipt}")
age = served.get("age_seconds")
if not isinstance(age, int) or age > 120:
    sys.exit(f"DATAISSUES.5: age_seconds {age!r} exceeds 120; receipt={receipt}")
print(f"DATAISSUES.5: receipt={receipt} matches the design-pack-live registry")
PY
