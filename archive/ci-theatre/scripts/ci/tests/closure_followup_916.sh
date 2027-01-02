#!/usr/bin/env bash
# closure_followup_916.sh — the #916 walk job, deployed suite and shell-byte evidence (#3364).
#
#   bash scripts/ci/tests/closure_followup_916.sh CF-916.1
#
# @verify=CF-916.1 — docs/evidence/closure-followup-916.md records the green walk job runs with
# their run ids and heads, the deployed perf spec result (shell bytes, frames and soak from
# docs/evidence/walk-perf.md), and the 250 KB shell-byte budget. The scenario is BLOCKED while
# the evidence file states that the green deployed suite run and the before/after shell-byte
# comparison are missing: the harness refuses to pass an incomplete record.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

want="${1:-all}"
case "$want" in
  all|CF-916.1) ;;
  *)
    echo "usage: bash scripts/ci/tests/closure_followup_916.sh [CF-916.1]" >&2
    exit 2
    ;;
esac

doc="docs/evidence/closure-followup-916.md"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

check_doc() { # path — exit 0 iff the recovered facts and the explicit missing-fact record exist
  python3 -I - "$1" <<'PY'
import sys
from pathlib import Path

doc = Path(sys.argv[1])
if not doc.is_file() or doc.stat().st_size == 0:
    raise SystemExit(f"FAIL: {doc} is missing or empty")
text = doc.read_text(encoding="utf-8")

required = [
    ("880f001ee0873b1d624ccab74e831025466fcea2", "the PR #924 head sha"),
    ("9e2ebbeac3d5a1612d298b67f7d7b4f07058e36e", "the #916 merge commit"),
    ("46126094746", "the green PR walk run id"),
    ("46130749449", "the green main walk run id"),
    ("success", "the green walk job conclusion"),
    ("36.2 KB", "the recorded gzipped shell byte measurement"),
    ("250", "the 250 KB shell-byte budget"),
    ("16.7", "the frame p95 measurement"),
    ("1.059", "the warm-baseline soak ratio"),
    ("3,786,641", "the warm-baseline first heap reading"),
    ("4,011,855", "the warm-baseline last heap reading"),
    ("702", "the warm-baseline visit count"),
    ("ffd4d0cf9", "the soak measurement head"),
    ("43/46", "the recorded deployed suite result"),
    ("/operations", "the /operations deployed failure"),
    ("/platform", "the /platform deployed failure"),
    ("#981", "the issue owning the deployed failures"),
    ("Missing", "the explicit missing-fact section"),
    ("BLOCKED", "the blocked scenario status"),
    ("before", "the missing before-change shell-byte measurement"),
]
problems = [f"{label} is missing ({token!r})" for token, label in required if token not in text]
if problems:
    raise SystemExit("FAIL: " + "; ".join(problems))
PY
}

if [ ! -s "$doc" ]; then
  bad "CF-916.1 $doc is missing or empty"
else
  if check_doc "$doc"; then
    ok "CF-916.1 the evidence records the walk job runs, deployed perf results, 250 KB budget and missing facts"
  else
    bad "CF-916.1 the evidence is missing a required recovered fact or explicit missing-fact record"
  fi
fi

# The committed source evidence and test the record cites must still carry the facts.
for pair in \
  "docs/evidence/walk-perf.md:36.2 KB" \
  "docs/evidence/walk-perf.md:1.059" \
  "docs/evidence/walk-perf.md:250 KB" \
  "apps/walk/e2e/deployed/perf.spec.ts:SHELL_BUDGET_BYTES = 250 * 1024" \
  "apps/walk/e2e/deployed/perf.spec.ts:perf.shell" \
  "apps/walk/src/shell/shell.js:renderGeneration" \
  "apps/walk/playwright.config.ts:--enable-precise-memory-info"
do
  file="${pair%%:*}"
  needle="${pair#*:}"
  if [ ! -s "$file" ]; then
    bad "CF-916.1 cited source file $file is missing"
  elif ! grep -qF -- "$needle" "$file"; then
    bad "CF-916.1 cited source $file no longer carries '$needle'"
  fi
done

# Negative control: removing a recovered fact must fail the document check.
if [ -s "$doc" ]; then
  tmp="$(mktemp)"
  trap 'rm -f "$tmp"' EXIT
  sed -e 's/46126094746/(missing)/g' "$doc" >"$tmp"
  if check_doc "$tmp" >/dev/null 2>&1; then
    bad "CF-916.1 the check accepted a record with the walk run id removed"
  else
    ok "CF-916.1 a record missing the walk run id is refused"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi

if [ -s "$doc" ] && grep -qE '@verify=CF-916\.1.*BLOCKED|BLOCKED.*CF-916\.1|CF-916\.1.*BLOCKED' "$doc"; then
  echo "BLOCKED: CF-916.1 the record marks the scenario blocked: no green deployed suite run and no before/after shell-byte measurement are recorded" >&2
  exit 1
fi
echo "CF-916.1 PASS"
