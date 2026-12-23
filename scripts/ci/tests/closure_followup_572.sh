#!/usr/bin/env bash
# closure_followup_572.sh — the #572 typed-evidence console acceptance is green in the web
# workflow and recorded (#3363).
#
#   bash scripts/ci/tests/closure_followup_572.sh CF-572.1
#
# @verify=CF-572.1 — docs/evidence/closure-followup-572.md records the green `web` workflow run id
#   50999130615 at head fcc615abf6591f9a8b242b48d4b94cf2a16abc4d, the named Playwright spec
#   apps/web/e2e/operations.spec.ts and the test `a destructive gate records the evidence the
#   operator attached` passing (608 passed, 1 skipped), and the `bash scripts/ci/gate.sh` exit 0
#   (`gate: OK`) result at #572's PR head 154e7fbb409cfcaf34ce3bed5420d57d231de1ad, stating the
#   split heads explicitly (gate.sh at the PR head; the green web run at the later follow-up head
#   fcc615abf6, permitted by the INVEST Negotiable clause: outcome fixed, implementation settled
#   at delivery).
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

want="${1:-all}"
case "$want" in
  all|CF-572.1) ;;
  *)
    echo "usage: bash scripts/ci/tests/closure_followup_572.sh [CF-572.1]" >&2
    exit 2
    ;;
esac

doc="docs/evidence/closure-followup-572.md"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

check_doc() { # path — exit 0 iff the document records every required CF-572.1 fact
  python3 -I - "$1" <<'PY'
import sys
from pathlib import Path

doc = Path(sys.argv[1])
if not doc.is_file() or doc.stat().st_size == 0:
    raise SystemExit(f"FAIL: {doc} is missing or empty")
text = doc.read_text(encoding="utf-8")

required = [
    ("50999130615", "the green web workflow run id"),
    ("fcc615abf6591f9a8b242b48d4b94cf2a16abc4d", "the green web run head sha"),
    ("154e7fbb409cfcaf34ce3bed5420d57d231de1ad", "the #572 PR #720 head sha"),
    ("14061e61581dcb75e7846451fd890075823d1d6c", "the #572 merge commit"),
    ("web-gate", "the web workflow job"),
    ("success", "the successful run conclusion"),
    ("the whole Playwright suite", "the Playwright suite step"),
    ("e2e/operations.spec.ts:89:1", "the named Playwright spec and line"),
    ("a destructive gate records the evidence the operator attached", "the named Playwright test"),
    ("608 passed", "the Playwright suite pass count"),
    ("the web suite passed", "the suite success line"),
    ("bash scripts/ci/gate.sh", "the gate.sh command"),
    ("exit 0", "gate.sh exit 0 result"),
    ("gate: OK", "gate.sh output"),
    ("CF-572.1", "the scenario id"),
]
problems = [f"{label} is missing ({token!r})" for token, label in required if token not in text]
if "BLOCKED" in text:
    problems.append("the record marks CF-572.1 blocked")
if problems:
    raise SystemExit("FAIL: " + "; ".join(problems))
PY
}

if [ ! -s "$doc" ]; then
  bad "CF-572.1 $doc is missing or empty"
else
  if check_doc "$doc"; then
    ok "CF-572.1 the evidence records the green web run, head sha, named spec/test and gate.sh exit 0"
  else
    bad "CF-572.1 the evidence is missing a required web-run or gate fact"
  fi
fi

# The committed sources and test the record cites must still carry the facts.
for pair in \
  "apps/web/e2e/operations.spec.ts:test(\"a destructive gate records the evidence the operator attached\"" \
  ".github/workflows/web.yml:the whole Playwright suite" \
  "scripts/ci/gate.sh:gate: OK"
do
  file="${pair%%:*}"
  needle="${pair#*:}"
  if [ ! -s "$file" ]; then
    bad "CF-572.1 cited source file $file is missing"
  elif ! grep -qF -- "$needle" "$file"; then
    bad "CF-572.1 cited source $file no longer carries '$needle'"
  fi
done

# Negative control: removing the green run id must fail the document check.
if [ -s "$doc" ]; then
  tmp="$(mktemp)"
  trap 'rm -f "$tmp"' EXIT
  sed -e 's/50999130615/(missing)/g' "$doc" >"$tmp"
  if check_doc "$tmp" >/dev/null 2>&1; then
    bad "CF-572.1 the check accepted a record with the web run id removed"
  else
    ok "CF-572.1 a record missing the web run id is refused"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
echo "CF-572.1 PASS"
