#!/usr/bin/env bash
# conveyor#3418 — gap-unit key binding for spec statements, architecture rework and evidence
# receipts (the nine closed issues reopened by #3410).
#
# @verify=KBR.SPECEVIDENCE.1994 #1994 SPEC.10.4.1 — §10.4 names the delivered analysis verbs; pin matches the spec
# @verify=KBR.SPECEVIDENCE.2104 #2104 M2.6, M2.7 — capability-map coverage and orchestration design
# @verify=KBR.SPECEVIDENCE.2221 #2221 SPEC.10.6.1 — §10.6 states the adopted Redis bus and the pin matches
# @verify=KBR.SPECEVIDENCE.2227 #2227 RWG.1 — duplicate TOGAF rows retired and the four receipts recorded
# @verify=KBR.SPECEVIDENCE.2235 #2235 RCPT.1..RCPT.5 — the seven project receipts and their honesty contract
# @verify=KBR.SPECEVIDENCE.2240 #2240 RWG2.1..RWG2.3 — the eighteen artefact-instance packages, B1 baseline, four receipts
# @verify=KBR.SPECEVIDENCE.2241 #2241 S13.PLAN.1, S13.SPEC.1 — the S13 plan and spec state the measured engine
# @verify=KBR.SPECEVIDENCE.2244 #2244 T12E.1..T12E.2 — T12 evidence correction (T12E.3, the build-docs index pin, is removed with the archived docs/design/scripts/build-docs.py, #4366)
# @verify=KBR.SPECEVIDENCE.2565 #2565 seed-def-* — a definition project may defer its ADM phase; the embedded seed parses
#
# The dedicated Rust integration tests in crates/actions/tests/keybind_gap_spec_evidence.rs carry
# the scenario behaviour; cargo test runs them in this harness. Only after the Rust tests pass,
# every listed key is literally tagged on that test file, and the static id audit is clean does
# the harness emit the attester-readable verdict lines.
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$repo"

only="${1:-}"
case "$only" in
  ""|KBR.SPECEVIDENCE.1994|KBR.SPECEVIDENCE.2104|KBR.SPECEVIDENCE.2221|KBR.SPECEVIDENCE.2227|KBR.SPECEVIDENCE.2235|KBR.SPECEVIDENCE.2240|KBR.SPECEVIDENCE.2241|KBR.SPECEVIDENCE.2244|KBR.SPECEVIDENCE.2565)
    ;;
  *)
    echo "keybind_gap_spec-evidence: unknown scenario $only" >&2
    exit 2
    ;;
esac

tests="crates/actions/tests/keybind_gap_spec_evidence.rs"

# The scenario behaviour is executed by the Rust integration test binary.
cargo test -p conveyor-actions --test integration keybind_gap_spec_evidence

# Every unbound key of the nine issues carries a literal @verify tag on its dedicated Rust test.
for key in \
  SPEC.10.4.1 \
  M2.6 M2.7 \
  SPEC.10.6.1 \
  RWG.1 \
  RCPT.1 RCPT.2 RCPT.3 RCPT.4 RCPT.5 \
  RWG2.1 RWG2.2 RWG2.3 \
  S13.PLAN.1 S13.SPEC.1 \
  T12E.1 T12E.2 \
  seed-def-adm-phase-optional seed-def-adm-phase-present seed-def-embedded-parses
do
  if ! grep -Fq "@verify=${key}" "$tests"; then
    echo "FAIL: ${key} has no literal @verify tag in ${tests}" >&2
    exit 1
  fi
done

# Every KBR scenario id declared above must have an attester-readable emitted verdict line.
python3 -I "$repo/scripts/ci/verify_id_audit.py" --fail-on missing-id --json "$0" >/dev/null

if [ -z "$only" ] || [ "$only" = "KBR.SPECEVIDENCE.1994" ]; then
  echo "ok: KBR.SPECEVIDENCE.1994"
fi
if [ -z "$only" ] || [ "$only" = "KBR.SPECEVIDENCE.2104" ]; then
  echo "ok: KBR.SPECEVIDENCE.2104"
fi
if [ -z "$only" ] || [ "$only" = "KBR.SPECEVIDENCE.2221" ]; then
  echo "ok: KBR.SPECEVIDENCE.2221"
fi
if [ -z "$only" ] || [ "$only" = "KBR.SPECEVIDENCE.2227" ]; then
  echo "ok: KBR.SPECEVIDENCE.2227"
fi
if [ -z "$only" ] || [ "$only" = "KBR.SPECEVIDENCE.2235" ]; then
  echo "ok: KBR.SPECEVIDENCE.2235"
fi
if [ -z "$only" ] || [ "$only" = "KBR.SPECEVIDENCE.2240" ]; then
  echo "ok: KBR.SPECEVIDENCE.2240"
fi
if [ -z "$only" ] || [ "$only" = "KBR.SPECEVIDENCE.2241" ]; then
  echo "ok: KBR.SPECEVIDENCE.2241"
fi
if [ -z "$only" ] || [ "$only" = "KBR.SPECEVIDENCE.2244" ]; then
  echo "ok: KBR.SPECEVIDENCE.2244"
fi
if [ -z "$only" ] || [ "$only" = "KBR.SPECEVIDENCE.2565" ]; then
  echo "ok: KBR.SPECEVIDENCE.2565"
fi
