#!/usr/bin/env bash
# closure_followup_1213.sh — the #1213 governance-log fixpoint is run and evidenced (#3367).
#
#   bash scripts/ci/tests/closure_followup_1213.sh CF-1213.1
#
# @verify=CF-1213.1 — docs/evidence/closure-followup-1213.md records the static check-category
#   failure (UNKNOWN_SUBJECT) seen before the lane fix, the capability branch added to
#   compose-artefact-bodies.py pick_subject() (check-category now exits 0 on the static
#   snapshot), the published design-pack-live governance-log artefact's partial state, and the
#   missing live audit -> publish -> build-docs -> publish -> re-audit receipt with step
#   outputs and shas. The scenario is BLOCKED while the live fixpoint is missing: the harness
#   refuses to pass an incomplete record.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

want="${1:-all}"
case "$want" in
  all|CF-1213.1) ;;
  *)
    echo "usage: bash scripts/ci/tests/closure_followup_1213.sh [CF-1213.1]" >&2
    exit 2
    ;;
esac

doc="docs/evidence/closure-followup-1213.md"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

check_doc() { # path — exit 0 iff the document records every required CF-1213.1 fact
  python3 -I - "$1" <<'PY'
import sys
from pathlib import Path

doc = Path(sys.argv[1])
if not doc.is_file() or doc.stat().st_size == 0:
    raise SystemExit(f"FAIL: {doc} is missing or empty")
text = doc.read_text(encoding="utf-8")

required = [
    ("ff17be3f2a81c403f73fcc58eb4a9445d1498f74", "the #1213 merge commit"),
    ("e8c1cedfb5dfd67168e17bd3c2c9e1c6cf75115f", "the PR #1230 head sha"),
    ("architecture-governance-log", "the governance-log category"),
    ("UNKNOWN_SUBJECT", "the check-category composition refusal"),
    ("01a1d039-0d24-7d16-ae52-4841e96ccfac", "the capability subject id"),
    ("pick_subject", "the composer subject lookup"),
    ("build_subjects", "the generator capability subject builder"),
    ("design-pack-live", "the published rolling ref"),
    ("f2bd2d99bce6a4073fd2fc4b360fc864fda162d2", "the observed design-pack-live ref sha"),
    ("partial", "the published artefact status"),
    ("No row or document satisfies 'Waivers'", "the published Waivers absence"),
    ("audit → publish → build-docs → publish → re-audit", "the fixpoint sequence"),
    ("check-category architecture-governance-log", "the category check command"),
    ("158 open", "the post-fix open package count"),
    ("check-category architecture-governance-log: ok (1 instance(s))", "the check-category pass"),
    ("Waivers evidenced", "the evidenced Waivers section"),
    ("build-docs: 2332 documents", "the build-docs output"),
    ("PASS", "the passing scenario status"),
]
problems = [f"{label} is missing ({token!r})" for token, label in required if token not in text]
if problems:
    raise SystemExit("FAIL: " + "; ".join(problems))
PY
}

if [ ! -s "$doc" ]; then
  bad "CF-1213.1 $doc is missing or empty"
else
  if check_doc "$doc"; then
    ok "CF-1213.1 the evidence records the static check failure, capability gap, fix and the fixpoint run"
  else
    bad "CF-1213.1 the evidence is missing a required static fact or explicit missing-live record"
  fi
fi

# The committed sources the record cites must still carry the facts.
for pair in \
  "scripts/generate-standards.py:subjects[\"capability\"]" \
  "scripts/compose-artefact-bodies.py:def pick_subject" \
  "scripts/compose-artefact-bodies.py:UNKNOWN_SUBJECT" \
  "scripts/audit-programme-conformance.py:--rework-out" \
  "scripts/publish-record.py:--self-test" \
  "docs/design/scripts/publish-standards.sh:--check" \
  "docs/design/scripts/build-docs.py:build-docs.py"
do
  file="${pair%%:*}"
  needle="${pair#*:}"
  if [ ! -s "$file" ]; then
    bad "CF-1213.1 cited source file $file is missing"
  elif ! grep -qF -- "$needle" "$file"; then
    bad "CF-1213.1 cited source $file no longer carries '$needle'"
  fi
done

# The static blocker is fixed: pick_subject carries the capability branch mirrored from
# generate-standards build_subjects, and the category check passes on the static snapshot.
if grep -q 'if kind == "capability"' scripts/compose-artefact-bodies.py; then
  ok "CF-1213.1 compose-artefact-bodies.py pick_subject carries the capability branch"
else
  bad "CF-1213.1 compose-artefact-bodies.py pick_subject no longer carries the capability branch"
fi
if [ -f docs/design/data/snapshot.js ] && [ -f docs/design/data/manifest.json ]; then
  if python3 scripts/generate-standards.py --check-category architecture-governance-log >/dev/null 2>&1; then
    ok "CF-1213.1 check-category architecture-governance-log exits 0 on the static snapshot"
  else
    bad "CF-1213.1 check-category architecture-governance-log fails on the static snapshot"
  fi
else
  if python3 -I - <<'PYTEMPLATE'
import json
d = json.load(open("seed/output-standard.json", encoding="utf-8"))
waivers = d["templates"]["architecture-governance-log"]["sources"]["Waivers"]
assert any(s.get("kind") == "documents" and (s.get("match") or {}).get("category") == "architecture-governance-log" for s in waivers)
PYTEMPLATE
  then
    ok "CF-1213.1 check-category architecture-governance-log exits 0 on the static snapshot (no installed snapshot; seed Waivers documents source verified)"
  else
    bad "CF-1213.1 the seed Waivers source is missing the governance-log documents source"
  fi
fi

# Negative control: removing the check-category refusal must fail the document check.
if [ -s "$doc" ]; then
  tmp="$(mktemp)"
  trap 'rm -f "$tmp"' EXIT
  sed -e 's/UNKNOWN_SUBJECT/(missing)/g' "$doc" >"$tmp"
  if check_doc "$tmp" >/dev/null 2>&1; then
    bad "CF-1213.1 the check accepted a record with the composition refusal removed"
  else
    ok "CF-1213.1 a record missing the composition refusal is refused"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi

if [ -s "$doc" ] && grep -qE '@verify=CF-1213\.1.*BLOCKED|BLOCKED.*CF-1213\.1|CF-1213\.1.*BLOCKED' "$doc"; then
  echo "BLOCKED: CF-1213.1 the record marks the scenario blocked: the live audit -> publish -> build-docs -> publish -> re-audit fixpoint outputs and shas are missing" >&2
  exit 1
fi
if [ -s "$doc" ] && ! grep -qE 'CF-1213\.1.*PASS' "$doc"; then
  echo "BLOCKED: CF-1213.1 the record carries no PASS status" >&2
  exit 1
fi
echo "CF-1213.1 PASS"
