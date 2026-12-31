#!/usr/bin/env bash
# closure_followup_20.sh — the #20 timeout and measured timing evidence is durable (#3362).
#
#   bash scripts/ci/tests/closure_followup_20.sh CF-20.1
#
# @verify=CF-20.1 — docs/evidence/2026-11-11-ci-cost-nextest.md records the 25.4-minute
# baseline and the 22m27s post-change test step with their run ids, and records the first
# measured run's unchanged timeout values (test_timeout_minutes: 55, checks_timeout_minutes: 70)
# recovered from the closed #20 issue record, while the legacy ci.yml is absent from this tree.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

want="${1:-all}"
case "$want" in
  all|CF-20.1) ;;
  *)
    echo "usage: bash scripts/ci/tests/closure_followup_20.sh [CF-20.1]" >&2
    exit 2
    ;;
esac

doc="docs/evidence/2026-11-11-ci-cost-nextest.md"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

check_doc() { # path — exit 0 iff the document records every required CF-20.1 fact
  python3 -I - "$1" <<'PY'
import sys
from pathlib import Path

doc = Path(sys.argv[1])
if not doc.is_file() or doc.stat().st_size == 0:
    raise SystemExit(f"FAIL: {doc} is missing or empty")
text = doc.read_text(encoding="utf-8")

required = [
    ("test_timeout_minutes: 55", "the unchanged test timeout value"),
    ("checks_timeout_minutes: 70", "the unchanged checks timeout value"),
    ("#20", "the recovered source issue"),
    ("recovered", "explicitly recovered from a source"),
    ("25.4", "the 25.4-minute baseline"),
    ("42976528048", "the baseline run id"),
    ("31m5s", "the baseline job duration"),
    ("22m27s", "the post-change test step"),
    ("42998918171", "the green post-change run id"),
    ("babc0af", "the green post-change head"),
    ("e976cedd", "the PR #34 merge commit"),
    ("ci.yml", "the absent legacy workflow"),
    ("ci-public.yml", "the replacement public caller"),
]
problems = [f"{label} is missing ({token!r})" for token, label in required if token not in text]
if problems:
    raise SystemExit("FAIL: " + "; ".join(problems))
PY
}

if [ ! -s "$doc" ]; then
  bad "CF-20.1 $doc is missing or empty"
else
  if check_doc "$doc"; then
    ok "CF-20.1 the evidence records the 55/70 timeouts and the 25.4 min → 22m27s timings with run ids"
  else
    bad "CF-20.1 the evidence is missing a required timeout or timing fact"
  fi
fi

if [ -e ".github/workflows/ci.yml" ]; then
  bad "CF-20.1 the legacy .github/workflows/ci.yml is present; the scenario premise (absent) no longer holds"
fi
if [ ! -s ".github/workflows/ci-public.yml" ]; then
  bad "CF-20.1 the replacement .github/workflows/ci-public.yml is missing"
fi

# Negative control: a record missing the timeout values must be refused, so the check cannot
# pass vacuously on an incomplete evidence file.
tmp="$(mktemp)"
trap 'rm -f "$tmp"' EXIT
if [ -s "$doc" ]; then
  sed -e 's/test_timeout_minutes: 55/test_timeout_minutes: (missing)/' "$doc" >"$tmp"
  if check_doc "$tmp" >/dev/null 2>&1; then
    bad "CF-20.1 the check accepted a record with the timeout value removed"
  else
    ok "CF-20.1 a record missing the timeout value is refused"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
echo "CF-20.1 PASS"
