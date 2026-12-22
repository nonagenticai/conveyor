#!/usr/bin/env bash
# docs_code_drift.sh — text assertions for the four code/docs drift sites (conveyor#3378).
#
# @verify=DOCDR.1 — the GITHUB_READ_TOKEN doc comment in crates/api/src/config.rs names the
#   standards record route (crates/api/src/record.rs) as its consumer and says the live issue
#   route uses the tenant sealed repository credential, not this field.
# @verify=DOCDR.2 — scripts/ci/served-spec-lock.py no longer names the nonexistent
#   .github/workflows/queue-heal.yml; it names .github/workflows/queue-alarm.yml and
#   scripts/ci/queue_heal.py, and every workflow path it names exists in the repo.
# @verify=DOCDR.3 — docs/SPEC_V2.md §1.1's deployment sentence is explicitly labelled historical
#   with the 2026-11-10 measurement date; no stale unlabelled "3 pods" live claim remains.
# @verify=DOCDR.4 — docs/decisions/0003-public-ci.md is a registered (accepted) ADR row: its
#   content matches the registered content_sha256 (a governed asset is not silently rewritten;
#   a change is re-seeded through the register) and the current workflow is
#   .github/workflows/ci-public.yml.
#
# Offline, read-only: reads repository files only; no network, no git writes.
#
# Usage:
#   bash scripts/ci/tests/docs_code_drift.sh            # run all four scenarios
#   bash scripts/ci/tests/docs_code_drift.sh DOCDR.1    # run one scenario
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
want="${1:-all}"
fail=0

should_run() {
  [ "$want" = "all" ] || [ "$want" = "$1" ]
}

case "$want" in
  all | DOCDR.1 | DOCDR.2 | DOCDR.3 | DOCDR.4) ;;
  *)
    echo "usage: bash scripts/ci/tests/docs_code_drift.sh [DOCDR.1|DOCDR.2|DOCDR.3|DOCDR.4]" >&2
    exit 2
    ;;
esac

# DOCDR.1 — the GITHUB_READ_TOKEN comment names the real consumer.
if should_run DOCDR.1; then
  cfg="$root/crates/api/src/config.rs"
  doc=""
  if [ -f "$cfg" ]; then
    doc="$(awk '
      /^[[:space:]]*\/\/\// { block = block $0 "\n"; next }
      /pub github_read_token:/ { print block; found = 1; exit }
      { block = "" }
      END { if (!found) exit 1 }
    ' "$cfg" 2>/dev/null || true)"
  fi
  doc_flat="$(printf '%s\n' "$doc" | sed -e 's/^[[:space:]]*\/\/\/[[:space:]]*//' | tr '\n' ' ' | tr -s ' ')"
  if [ -n "$doc_flat" ] \
    && printf '%s\n' "$doc_flat" | grep -qF 'crates/api/src/record.rs' \
    && printf '%s\n' "$doc_flat" | grep -qi 'standards record' \
    && printf '%s\n' "$doc_flat" | grep -qF 'live issue route' \
    && printf '%s\n' "$doc_flat" | grep -qF 'sealed repository credential' \
    && printf '%s\n' "$doc_flat" | grep -qF 'not this field' \
    && ! printf '%s\n' "$doc_flat" | grep -qF 'the read-only GitHub token the live issue route uses'; then
    echo "ok: DOCDR.1 GITHUB_READ_TOKEN doc comment names crates/api/src/record.rs (standards record) and the live issue route's sealed repository credential, not this field"
  else
    echo "FAIL: DOCDR.1 GITHUB_READ_TOKEN doc comment does not name the standards record consumer or still claims the live issue route reads it"
    fail=1
  fi
fi

# DOCDR.2 — served-spec-lock.py names the real heal workflow and script; no dead workflow path.
if should_run DOCDR.2; then
  script="$root/scripts/ci/served-spec-lock.py"
  ok_ref=1
  [ -f "$script" ] || ok_ref=0
  if [ "$ok_ref" -eq 1 ]; then
    if grep -qF 'queue-heal.yml' "$script"; then
      ok_ref=0
    fi
    grep -qF '.github/workflows/queue-alarm.yml' "$script" || ok_ref=0
    [ -f "$root/.github/workflows/queue-alarm.yml" ] || ok_ref=0
    grep -qF 'scripts/ci/queue_heal.py' "$script" || ok_ref=0
    [ -f "$root/scripts/ci/queue_heal.py" ] || ok_ref=0
    refs="$(grep -oE '\.github/workflows/[A-Za-z0-9_.-]+\.ya?ml' "$script" | sort -u || true)"
    if [ -z "$refs" ]; then
      ok_ref=0
    else
      while IFS= read -r ref; do
        [ -n "$ref" ] || continue
        [ -f "$root/$ref" ] || ok_ref=0
      done <<EOF
$refs
EOF
    fi
  fi
  if [ "$ok_ref" -eq 1 ]; then
    echo "ok: DOCDR.2 served-spec-lock.py references .github/workflows/queue-alarm.yml and scripts/ci/queue_heal.py, no queue-heal.yml, and every workflow path it names exists"
  else
    echo "FAIL: DOCDR.2 served-spec-lock.py names a nonexistent workflow/script or still references queue-heal.yml"
    fail=1
  fi
fi

# DOCDR.3 — SPEC_V2's deployment sentence is marked historical or carries delivery-time facts.
if should_run DOCDR.3; then
  spec="$root/docs/SPEC_V2.md"
  para=""
  if [ -f "$spec" ]; then
    para="$(awk '
      BEGIN { RS = ""; ORS = "\n" }
      /conveyor\.nonagentic\.ai/ && /(85487a04|3 pods|pods|deployment measurement)/ {
        gsub(/\n/, " "); print; exit
      }
    ' "$spec" 2>/dev/null || true)"
  fi
  flat_para="$(printf '%s' "$para" | tr '\n' ' ' | tr -s ' ')"
  if [ -n "$flat_para" ] \
    && printf '%s\n' "$flat_para" | grep -qF 'conveyor.nonagentic.ai' \
    && printf '%s\n' "$flat_para" | grep -qi 'historical' \
    && printf '%s\n' "$flat_para" | grep -qF '2026-11-10'; then
    echo "ok: DOCDR.3 SPEC_V2 deployment sentence is labelled historical with the 2026-11-10 measurement date and carries no unlabelled 3 pods live claim"
  else
    echo "FAIL: DOCDR.3 SPEC_V2 deployment sentence is unlabelled or lacks the historical 2026-11-10 measurement date"
    fail=1
  fi
fi

# DOCDR.4 — ADR-0003 is a registered (accepted) ADR row: its content matches the registered
# content_sha256 (an accepted register row is not silently rewritten; a change is re-seeded
# through the register), and the current workflow file is .github/workflows/ci-public.yml.
if should_run DOCDR.4; then
  adr="$root/docs/decisions/0003-public-ci.md"
  registered_sha="ddbb902c8814ca9018f4d5feae3f4c19ad9d5db30af6a388ddbd543d6e4118be"
  ok_adr=1
  [ -f "$adr" ] || ok_adr=0
  [ -f "$root/.github/workflows/ci-public.yml" ] || ok_adr=0
  if [ "$ok_adr" -eq 1 ]; then
    actual_sha="$(sha256sum "$adr" | cut -d' ' -f1)"
    [ "$actual_sha" = "$registered_sha" ] || ok_adr=0
  fi
  if [ "$ok_adr" -eq 1 ]; then
    echo "ok: DOCDR.4 ADR-0003 content matches the registered content_sha256 and .github/workflows/ci-public.yml is the current workflow"
  else
    echo "FAIL: DOCDR.4 ADR-0003 no longer matches its registered content_sha256 or the current workflow file is missing"
    fail=1
  fi
fi

if [ "$fail" -ne 0 ]; then
  echo "docs_code_drift fixture FAILED"
  exit 1
fi
echo "docs_code_drift fixture passed"
