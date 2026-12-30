#!/usr/bin/env bash
# closure_followup_921.sh — the #921 deploy-completion evidence is recorded (#3365).
#
#   bash scripts/ci/tests/closure_followup_921.sh CF-921.1
#
# @verify=CF-921.1 — docs/evidence/closure-followup-921.md records the merge sha, the migration
# 0098 fix, the explicit statement that the original merge-sha pod record is no longer
# available, the oldest available live observation (2026-11-28, e6c36e664, descendant of
# 4775b3312) with its basis, the latest live observation (2026-12-22: migrate init Completed/0,
# pods ready), the deployed image/git sha, and migration 0098 recorded applied successful.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

want="${1:-all}"
case "$want" in
  all|CF-921.1) ;;
  *)
    echo "usage: bash scripts/ci/tests/closure_followup_921.sh [CF-921.1]" >&2
    exit 2
    ;;
esac

doc="docs/evidence/closure-followup-921.md"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

check_doc() { # path — exit 0 iff the document records every required CF-921.1 fact
  python3 -I - "$1" <<'PY'
import sys
from pathlib import Path

doc = Path(sys.argv[1])
if not doc.is_file() or doc.stat().st_size == 0:
    raise SystemExit(f"FAIL: {doc} is missing or empty")
text = doc.read_text(encoding="utf-8")

required = [
    ("4775b3312d05990e17539daa5b5595839663a5e5", "the #921 merge sha"),
    ("dee7d2954335ece864d5f485932ea6738d99012d", "the PR #922 head sha"),
    ("e6c36e664ad071a144491b8537be162efd4cd8e0", "the oldest available deployed git sha"),
    ("2026-11-28", "the oldest observation date"),
    ("31f94da4", "the oldest observation image digest prefix"),
    ("4f9f9ca9", "the latest observation image digest prefix"),
    ("2026-12-22", "the latest observation date"),
    ("110", "the live schema max migration"),
    ("107", "the live applied migration count"),
    ("convalidated", "the legacy constraint state"),
    ("2/2", "the conveyor pod readiness"),
    ("1/1", "the worker pod readiness"),
    ("Completed/0", "the migrate init container exit 0 observation"),
    ("migrate", "the migrate init container"),
    ("no longer available", "the explicit missing historical record"),
    ("oldest available", "the oldest available live observation"),
    ("basis", "the basis of the observation"),
    ("migration 98 applied", "the migration 98 applied statement"),
    ("0098", "the fixed migration 0098"),
    ("NOT VALID", "the 0083 legacy constraint form"),
]
problems = [f"{label} is missing ({token!r})" for token, label in required if token not in text]
if problems:
    raise SystemExit("FAIL: " + "; ".join(problems))
PY
}

if [ ! -s "$doc" ]; then
  bad "CF-921.1 $doc is missing or empty"
else
  if check_doc "$doc"; then
    ok "CF-921.1 the evidence records the merge sha, oldest observation and basis, migrate init and migration 0098"
  else
    bad "CF-921.1 the evidence is missing a required deploy-completion fact"
  fi
fi

# The committed sources the record cites must carry the facts it relies on.
for pair in \
  "docs/evidence/2026-11-28-p31-yield.md:e6c36e664ad071a144491b8537be162efd4cd8e0" \
  "docs/evidence/2026-11-28-p31-yield.md:4775b3312" \
  "docs/evidence/2026-11-28-p31-yield.md:migration 98 applied" \
  "docs/evidence/2026-11-28-p31-yield.md:convalidated = f" \
  "docs/evidence/2026-11-28-p31-yield.md:conveyor\` 2/2, \`conveyor-worker\` 1/1" \
  "migrations/0098_register_links_shape.sql:DROP CONSTRAINT project_register_item_change_impact" \
  "migrations/0098_register_links_shape.sql:NOT VALID" \
  "migrations/0083_change_impact_keys.sql:NOT VALID" \
  "crates/store/tests/register_links.rs:project_register_links_shape" \
  "crates/store/src/migrate.rs:migrate!"
do
  file="${pair%%:*}"
  needle="${pair#*:}"
  if [ ! -s "$file" ]; then
    bad "CF-921.1 cited source file $file is missing"
  elif ! grep -qF -- "$needle" "$file"; then
    bad "CF-921.1 cited source $file no longer carries '$needle'"
  fi
done

# Negative control: removing the merge sha must fail the document check.
if [ -s "$doc" ]; then
  tmp="$(mktemp)"
  trap 'rm -f "$tmp"' EXIT
  sed -e 's/4775b3312d05990e17539daa5b5595839663a5e5/(missing)/g' "$doc" >"$tmp"
  if check_doc "$tmp" >/dev/null 2>&1; then
    bad "CF-921.1 the check accepted a record with the merge sha removed"
  else
    ok "CF-921.1 a record missing the merge sha is refused"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
echo "CF-921.1 PASS"
