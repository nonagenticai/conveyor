#!/usr/bin/env bash
# closure_followup_972.sh — the #972 fresh arm's five cases are ok at the 1200 s bound (#3366).
#
#   bash scripts/ci/tests/closure_followup_972.sh CF-972.1
#
# @verify=CF-972.1 — docs/evidence/closure-followup-972.md records the #972 merge and the 1200 s
#   code bound, the latest recorded 12-case direct arm (01a2323c-df47-788d-a9c0-8ff08a99c22d,
#   n_graded = 3, four of the five cases no_attempt), and states that the live timeout_secs = 1200
#   configuration and a fresh 12-case direct arm with 11149, 11490, 13112, 13158 and 13401 at
#   produce_status ok are missing. The scenario is BLOCKED while the live receipt is missing: the
#   harness refuses to pass an incomplete record.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

want="${1:-all}"
case "$want" in
  all|CF-972.1) ;;
  *)
    echo "usage: bash scripts/ci/tests/closure_followup_972.sh [CF-972.1]" >&2
    exit 2
    ;;
esac

doc="docs/evidence/closure-followup-972.md"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

check_doc() { # path — exit 0 iff the document records the recovered facts and the missing-live record
  python3 -I - "$1" <<'PY'
import sys
from pathlib import Path

doc = Path(sys.argv[1])
if not doc.is_file() or doc.stat().st_size == 0:
    raise SystemExit(f"FAIL: {doc} is missing or empty")
text = doc.read_text(encoding="utf-8")

required = [
    ("b7371bf982e8c1a845211d33e141c604828fd2ed", "the PR #995 head sha"),
    ("58d744f0ab018123f3254533989e70fd8354eb23", "the #972 merge commit"),
    ("2026-11-29T12:10:11Z", "the #972 merge time"),
    ("MAX_TIMEOUT_SECS", "the domain timeout ceiling symbol"),
    ("1200", "the 1200 s bound"),
    ("01a2323c-df47-788d-a9c0-8ff08a99c22d", "the latest recorded arm run id"),
    ("2026-12-01", "the latest recorded arm date"),
    ("n_graded = 3", "the latest arm graded count"),
    ("11149", "case 11149"),
    ("11490", "case 11490"),
    ("13112", "case 13112"),
    ("13158", "case 13158"),
    ("13401", "case 13401"),
    ("no_attempt", "the no_attempt produce status"),
    ("produce_status ok", "the required five-case produce status"),
    ("inference answered 524", "the excluded 524 note"),
    ("agent.timeout", "the excluded agent timeout note"),
    ("timeout_secs", "the live capability-agent timeout field"),
    ("fresh 12-case direct arm", "the missing fresh arm"),
    ("Missing", "the explicit missing-live-evidence section"),
    ("BLOCKED", "the blocked scenario status"),
]
problems = [f"{label} is missing ({token!r})" for token, label in required if token not in text]
if problems:
    raise SystemExit("FAIL: " + "; ".join(problems))
PY
}

if [ ! -s "$doc" ]; then
  bad "CF-972.1 $doc is missing or empty"
else
  if check_doc "$doc"; then
    ok "CF-972.1 the evidence records the 1200 s code bound, the latest recorded arm and the missing live receipt"
  else
    bad "CF-972.1 the evidence is missing a required recovered fact or explicit missing-live record"
  fi
fi

# The committed sources the record cites must still carry the facts.
for pair in \
  "crates/domain/src/capability.rs:pub const MAX_TIMEOUT_SECS: i32 = 1200;" \
  "crates/actions/src/capability/agents.rs:input.timeout_secs.unwrap_or(300)" \
  "crates/actions/src/capability/agents.rs:MAX_TIMEOUT_SECS" \
  "docs/evidence/2026-11-28-p31-yield.md:01a2323c-df47-788d-a9c0-8ff08a99c22d" \
  "docs/evidence/2026-11-28-p31-yield.md:django__django-13158" \
  "docs/evidence/2026-11-28-p31-yield.md:n_graded = 3"
do
  file="${pair%%:*}"
  needle="${pair#*:}"
  if [ ! -s "$file" ]; then
    bad "CF-972.1 cited source file $file is missing"
  elif ! grep -qF -- "$needle" "$file"; then
    bad "CF-972.1 cited source $file no longer carries '$needle'"
  fi
done

# Negative control: removing the latest recorded arm id must fail the document check.
if [ -s "$doc" ]; then
  tmp="$(mktemp)"
  trap 'rm -f "$tmp"' EXIT
  sed -e 's/01a2323c-df47-788d-a9c0-8ff08a99c22d/(missing)/g' "$doc" >"$tmp"
  if check_doc "$tmp" >/dev/null 2>&1; then
    bad "CF-972.1 the check accepted a record with the recorded arm id removed"
  else
    ok "CF-972.1 a record missing the recorded arm id is refused"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi

if [ -s "$doc" ] && grep -qE '@verify=CF-972\.1.*BLOCKED|BLOCKED.*CF-972\.1|CF-972\.1.*BLOCKED' "$doc"; then
  echo "BLOCKED: CF-972.1 the record marks the scenario blocked: the live timeout_secs = 1200 configuration and a fresh 12-case direct arm with the five cases at produce_status ok are missing" >&2
  exit 1
fi
echo "CF-972.1 PASS"
