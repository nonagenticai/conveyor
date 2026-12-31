#!/usr/bin/env bash
# #1235 — the public render route, probed against the served record.
#
#   bash scripts/ci/tests/render_route.sh          # P1.1: three model-backed artefacts
#   bash scripts/ci/tests/render_route.sh --all    # P3.1: every model-backed artefact
#
# This is a LIVE probe, not a PR gate: the route changes ship with the deploy, so it runs after
# the rollout (the issue's deployment prerequisite). The in-process proof is
# `crates/api/tests/design_live.rs`; this script proves the deployed site.
#
# It reads the served architecture record, takes every artefact that carries a model render
# (`meta.render_sha256` and a `document_id`), and asserts each render is served:
#   200 · image/svg+xml · a CSP containing `sandbox` · a non-empty body.
# It also asserts the route refuses a non-image byte-backed document with 415 when the served
# outputs index names one.
set -euo pipefail

base="${CONVEYOR_BASE:-https://conveyor.nonagentic.ai}"
all=0
[ "${1:-}" = "--all" ] && all=1

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

curl -fsS --max-time 30 "$base/design/data/architecture.json" -o "$work/arch.json"
curl -fsS --max-time 30 "$base/design/docs/outputs.js" -o "$work/outputs.js" || true

python3 - "$work" "$all" <<'PY'
import json
import pathlib
import sys

work = pathlib.Path(sys.argv[1])
everything = sys.argv[2] == "1"
arch = json.loads((work / "arch.json").read_text())
renders = [
    (row.get("id", ""), row.get("document_id"), row.get("title") or "render")
    for row in arch.get("artifacts") or []
    if (row.get("meta") or {}).get("render_sha256") and row.get("document_id")
]
if not renders:
    sys.exit("render_route: the served record names no model-backed render")
chosen = renders if everything else renders[:3]
(work / "renders.tsv").write_text("".join(f"{doc}\t{title}\n" for _, doc, title in chosen))
print(f"render_route: {len(renders)} model-backed renders; probing {len(chosen)}")
PY

fail=0
checked=0
while IFS=$'\t' read -r doc title; do
  headers="$work/headers"
  code=$(curl -sS --max-time 30 -D "$headers" -o "$work/body" -w '%{http_code}' \
    "$base/design/docs/attachment-$doc")
  type=$(tr -d '\r' < "$headers" | awk 'tolower($1)=="content-type:"{print $2; exit}')
  csp=$(tr -d '\r' < "$headers" | awk 'tolower($1)=="content-security-policy:"{sub(/^[^:]*: /,""); print; exit}')
  size=$(wc -c < "$work/body" | tr -d ' ')
  checked=$((checked + 1))
  if [ "$code" != "200" ] || [ "$type" != "image/svg+xml" ] || [ "$size" -lt 1 ]; then
    echo "FAIL: $doc ($title): $code $type ${size}B"
    fail=1
    continue
  fi
  case "$csp" in
    *sandbox*) ;;
    *) echo "FAIL: $doc ($title): no sandbox CSP ($csp)"; fail=1 ;;
  esac
done < "$work/renders.tsv"

# The route serves images only: a published non-image byte-backed document is refused.
text_doc=$(python3 - "$work/outputs.js" <<'PY' 2>/dev/null || true
import json
import pathlib
import re
import sys

raw = pathlib.Path(sys.argv[1]).read_text()
match = re.search(r"window\.CONVEYOR_OUTPUTS\s*=\s*(\{.*\})\s*;?\s*$", raw, re.S)
if not match:
    sys.exit(0)
data = json.loads(match.group(1))
for row in data.get("outputs") or []:
    for item in row.get("attachments") or []:
        if not str(item.get("content_type") or "").startswith("image/"):
            print(item.get("id", ""))
            sys.exit(0)
PY
)
if [ -n "$text_doc" ]; then
  code=$(curl -sS --max-time 30 -o /dev/null -w '%{http_code}' "$base/design/docs/attachment-$text_doc")
  if [ "$code" != "415" ]; then
    echo "FAIL: non-image attachment $text_doc answered $code, expected 415"
    fail=1
  fi
fi

if [ "$fail" -ne 0 ]; then
  echo "render_route: FAILED"
  exit 1
fi
echo "render_route: PASS ($checked render(s) served inline as image/svg+xml under a sandbox CSP)"
