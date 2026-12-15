#!/usr/bin/env bash
# Fixture matrix for the record-hygiene unit (conveyor#2653).
#
# @verify=REC.1 the deferred duplicate ADRs are gone and the record gates still pass
# @verify=REC.2 the shortcut register states the published truth
set -uo pipefail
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

# ---------------------------------------------------------------- REC.1
if runs REC.1; then
  if [ -e docs/decisions/deferred ]; then
    bad "REC.1 docs/decisions/deferred still exists"
  elif git grep -n 'decisions/deferred' -- . ':!scripts/ci/tests/record_hygiene.sh' >/tmp/rec-refs 2>&1; then
    bad "REC.1 a decisions/deferred reference remains: $(head -3 /tmp/rec-refs)"
  elif grep -q 'DECISION_0031_DEFERRED\|docs/decisions/deferred/' scripts/ci/record-freshness.py; then
    bad "REC.1 record-freshness.py still carries the deferred exemption"
  elif [ ! -s docs/decisions/0031-package-a-bcm-and-homepage-gate.md ]; then
    bad "REC.1 the live ADR 0031 is missing"
  else
    if bash scripts/ci/tests/adr_landing.sh >/tmp/rec-adr 2>&1 &&
       python3 -I scripts/ci/record-freshness.py --check-references >/tmp/rec-refs-check 2>&1 &&
       python3 -I scripts/ci/record-freshness.py --check-hygiene >/tmp/rec-hyg 2>&1; then
      ok "REC.1 the deferred duplicate ADRs are gone and the record gates still pass"
    else
      bad "REC.1 a record gate failed: $(tail -2 /tmp/rec-adr /tmp/rec-refs-check /tmp/rec-hyg 2>/dev/null | tr '\n' ' ')"
    fi
  fi
fi

# ---------------------------------------------------------------- REC.2
if runs REC.2; then
  old="the 66 documents are published by the post-deploy run; the register records the gap until then"
  new="the 73/73 documents were published by the 2026-12-09 post-deploy run; no publish gap remains (#1982)"
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  mkdir -p "$tmp/snapshot"
  python3 -I - "$tmp/snapshot" <<'PY'
import json
import sys
from pathlib import Path

d = Path(sys.argv[1])
(d / "programme.json").write_text(json.dumps({"projects": [
    {"id": "p1", "key": "P0", "name": "fixture", "status": "closed", "programme_id": "p1"}
]}), encoding="utf-8")
(d / "msp.json").write_text(json.dumps({
    "tranches": [{"id": "t1", "number": 1, "state": "complete"}],
    "tranche_reviews": [], "tranche_reconciliation": [], "benefit_links": [],
    "benefit_realisation": [], "register_items": [], "wbs_nodes": [],
}), encoding="utf-8")
(d / "architecture.json").write_text(json.dumps(
    {"contracts": [], "compliance_reviews": [], "waivers": [], "artifacts": []}), encoding="utf-8")
(d / "artefacts.json").write_text(json.dumps({"governed_assets": [], "documents": []}), encoding="utf-8")
PY
  if grep -qF "$old" scripts/build-choice-analysis.py docs/evidence/choice-analysis/shortcut-register.json docs/evidence/choice-analysis/shortcut-register.md; then
    bad "REC.2 the stale deploy-gated wording is still present"
  elif ! grep -qF "$new" scripts/build-choice-analysis.py; then
    bad "REC.2 build-choice-analysis.py does not carry the measured wording"
  elif ! grep -qF "$new" docs/evidence/choice-analysis/shortcut-register.json ||
       ! grep -qF "$new" docs/evidence/choice-analysis/shortcut-register.md; then
    bad "REC.2 the committed shortcut register was not regenerated with the measured wording"
  elif ! python3 -I scripts/build-choice-analysis.py --self-test >/tmp/rec-bca 2>&1; then
    bad "REC.2 the choice-analysis self-test failed: $(tail -2 /tmp/rec-bca)"
  else
    out=$(python3 -I scripts/build-choice-analysis.py --check --snapshot "$tmp/snapshot" \
      --issues docs/evidence/choice-analysis/issues.json 2>&1) || true
    if printf '%s\n' "$out" | grep -qF "$new" &&
       printf '%s\n' "$out" | grep -q 'determination:deploy_gated_categories' &&
       ! printf '%s\n' "$out" | grep -qF "$old"; then
      ok "REC.2 the shortcut register states the published truth"
    else
      bad "REC.2 the rebuild does not state the measured truth"
    fi
  fi
fi

if [ "$fail" -ne 0 ]; then
  echo "record_hygiene: FAILED" >&2
  exit 1
fi
[ -n "$only" ] || echo "record_hygiene: all fixtures passed"
exit 0
