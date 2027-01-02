#!/usr/bin/env bash
# closure_followup_1594.sh — the #1594 design-pack publish and published study URL evidence (#3370).
#
#   bash scripts/ci/tests/closure_followup_1594.sh CF-1594.1
#
# @verify=CF-1594.1 — docs/evidence/closure-followup-1594.md records the successful
# design-pack-publish run id, commit sha and result for the merge carrying #1594's study page,
# the recorded HTTP 200 study URL check and the page's measured figures; the committed study
# page, snapshots, workflow and freshness script carry the cited facts. When online (not
# OFFLINE=1 and curl is available), the harness also re-checks the documented URL with a bounded
# read-only `curl -fsS` (HTTP 200 and the study page content) and never claims a live pass when
# that check was skipped.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

want="${1:-all}"
case "$want" in
  all|CF-1594.1) ;;
  *)
    echo "usage: bash scripts/ci/tests/closure_followup_1594.sh [CF-1594.1]" >&2
    exit 2
    ;;
esac

doc="docs/evidence/closure-followup-1594.md"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

check_doc() { # path — exit 0 iff the document records every required CF-1594.1 fact
  python3 -I - "$1" <<'PY'
import sys
from pathlib import Path

doc = Path(sys.argv[1])
if not doc.is_file() or doc.stat().st_size == 0:
    raise SystemExit(f"FAIL: {doc} is missing or empty")
text = doc.read_text(encoding="utf-8")

required = [
    ("47553248345", "the publish run id"),
    ("1cb15b34e13c4f19707d026512d796e0baf88c5a", "the merge commit sha"),
    ("3d0b148188369c5738640db00247df1a817338fc", "the PR head sha"),
    ("design-pack-publish", "the publish workflow name"),
    ("success", "the publish run result"),
    ("https://conveyor.nonagentic.ai/design/docs/design/Program_Architecture_and_Benefits_Realization.html", "the published study URL"),
    ("HTTP 200", "the recorded URL check result"),
    ("measured 2026-12-21", "the page's measured date"),
    ("study-snapshot-2026-12-21", "the snapshot behind the page's figures"),
    ("study-snapshot-2026-12-05", "the snapshot carried by the merge"),
    ("81", "the projects figure"),
    ("2,208", "the documents figure"),
    ("311", "the governed assets figure"),
    ("18", "the tranches figure"),
    ("319", "the contracts figure"),
    ("174", "the compliance reviews figure"),
    ("11 figure differences", "the recorded freshness drift"),
    ("#3350", "the drift owner"),
    ("Managing Successful Programmes (MSP)", "the MSP expansion delivered by #1594"),
]
problems = [f"{label} is missing ({token!r})" for token, label in required if token not in text]
if problems:
    raise SystemExit("FAIL: " + "; ".join(problems))
PY
}

if [ ! -s "$doc" ]; then
  bad "CF-1594.1 $doc is missing or empty"
else
  if check_doc "$doc"; then
    ok "CF-1594.1 the evidence records the publish run, merge sha, HTTP 200 URL check and measured figures"
  else
    bad "CF-1594.1 the evidence is missing a required publish or URL-check fact"
  fi
fi

# Optional read-only live check of the documented study URL. Skipped only under OFFLINE=1 or
# when curl is unavailable; when skipped the output says so and never claims a live pass.
if [ -s "$doc" ]; then
  url="$(grep -oE 'https://conveyor[.]nonagentic[.]ai/design/docs/design/Program_Architecture_and_Benefits_Realization[.]html' "$doc" 2>/dev/null | head -n1 || true)"
  if [ -z "$url" ]; then
    bad "CF-1594.1 the evidence does not name the documented study URL"
  elif [ "${OFFLINE:-0}" = "1" ]; then
    echo "skip: CF-1594.1 live URL check skipped (OFFLINE=1); the recorded HTTP 200 observation is the only URL evidence in this run"
  elif ! command -v curl >/dev/null 2>&1; then
    echo "skip: CF-1594.1 live URL check skipped (curl unavailable); the recorded HTTP 200 observation is the only URL evidence in this run"
  else
    body="$(mktemp)"
    if http_code="$(curl -fsS --max-time 20 -o "$body" -w '%{http_code}' "$url" 2>/dev/null)"; then
      if [ "$http_code" != "200" ]; then
        bad "CF-1594.1 live URL check returned HTTP $http_code for $url (expected 200)"
      elif ! grep -qF -- "Managing Successful Programmes (MSP)" "$body" || ! grep -qF -- "measured 2026-12-21" "$body"; then
        bad "CF-1594.1 live URL check fetched $url (HTTP $http_code) but the page does not carry the study content"
      else
        ok "CF-1594.1 live URL check: $url returned HTTP 200 and serves the study page (curl -fsS, bounded 20s)"
      fi
    else
      bad "CF-1594.1 live URL check failed: curl -fsS could not fetch $url"
    fi
    rm -f "$body"
  fi
fi

# Committed sources the record cites must carry the facts.
for pair in \
  "docs/design/Program_Architecture_and_Benefits_Realization.md:Managing Successful Programmes (MSP)" \
  "docs/design/Program_Architecture_and_Benefits_Realization.md:measured 2026-12-21" \
  "docs/design/Program_Architecture_and_Benefits_Realization.md:81 projects" \
  "docs/design/Program_Architecture_and_Benefits_Realization.md:2,208" \
  "docs/design/Program_Architecture_and_Benefits_Realization.md:311 governed assets" \
  ".github/workflows/design-pack-publish.yml:design-pack-publish" \
  ".github/workflows/design-pack-publish.yml:docs/design/**" \
  "scripts/ci/check-study-freshness.py:check-study-freshness.py"
do
  file="${pair%%:*}"
  needle="${pair#*:}"
  if [ ! -s "$file" ]; then
    bad "CF-1594.1 cited source file $file is missing"
  elif ! grep -qF -- "$needle" "$file"; then
    bad "CF-1594.1 cited source $file no longer carries '$needle'"
  fi
done

# The committed snapshot figures the page cites must equal the record.
if python3 -I - <<'PY'
import json
from pathlib import Path

path = Path("docs/evidence/study-snapshot-2026-12-21/figures.json")
if not path.is_file():
    raise SystemExit("FAIL: study-snapshot-2026-12-21/figures.json is missing")
data = json.loads(path.read_text(encoding="utf-8"))
figures = data.get("figures", {})
expected = {
    "projects.total": (figures.get("projects", {}).get("total"), 81),
    "tranches.total": (figures.get("tranches", {}).get("total"), 18),
    "artefacts.documents": (figures.get("artefacts", {}).get("documents"), 2208),
    "artefacts.governed_assets": (figures.get("artefacts", {}).get("governed_assets"), 311),
    "contracts.total": (figures.get("contracts", {}).get("total"), 319),
    "contracts.compliance_reviews": (figures.get("contracts", {}).get("compliance_reviews"), 174),
}
for key, (actual, want) in expected.items():
    if actual != want:
        raise SystemExit(f"FAIL: {key} is {actual!r}, expected {want!r}")
first = Path("docs/evidence/study-snapshot-2026-12-05/figures.json")
if not first.is_file():
    raise SystemExit("FAIL: study-snapshot-2026-12-05/figures.json is missing")
PY
then
  ok "CF-1594.1 the committed snapshot-2026-12-21 figures match the recorded values"
else
  bad "CF-1594.1 the committed snapshot figures do not match the recorded values"
fi

# Negative control: removing the publish run id must fail the document check.
if [ -s "$doc" ]; then
  tmp="$(mktemp)"
  trap 'rm -f "$tmp"' EXIT
  sed -e 's/47553248345/(missing)/g' "$doc" >"$tmp"
  if check_doc "$tmp" >/dev/null 2>&1; then
    bad "CF-1594.1 the check accepted a record with the publish run id removed"
  else
    ok "CF-1594.1 a record missing the publish run id is refused"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
echo "CF-1594.1 PASS"
