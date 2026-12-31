#!/usr/bin/env bash
# programme_remediation_decisions.sh — 2026-12-25 remediation decision record harness (issue #3721).
#
#   bash scripts/ci/tests/programme_remediation_decisions.sh REMED.1
#   bash scripts/ci/tests/programme_remediation_decisions.sh REMED.2
#   bash scripts/ci/tests/programme_remediation_decisions.sh REMED.3
#   bash scripts/ci/tests/programme_remediation_decisions.sh all
#
# REMED.1 is the static record check: every decision R1–R9 names its owner and date, the nine
# done gates G1–G9 are enumerated, and the supersession of the 2026-12-22 D1 and D2 decisions is
# stated. It also carries the WP0 (ADR 0044) acceptance: ADR 0044 is Accepted with the 2026-12-28
# project = one PR model and its open owner decisions settled, and ADR 0043 is Superseded by
# ADR 0044 with the history kept.
#
# REMED.2 checks that the record's pending operator acts name the two blocked governed paths:
# that no governed action reopens a tranche, and the conformance-baseline acceptance requirement.
#
# REMED.3 is the negative direction: a fixture copy of the record with decision R5 removed, and
# one with gate G5 removed, must each fail the checker naming the missing item.
#
# @verify=REMED.1
# @verify=REMED.2
# @verify=REMED.3
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|REMED.1|REMED.2|REMED.3) ;;
  *) echo "usage: bash scripts/ci/tests/programme_remediation_decisions.sh [REMED.1|REMED.2|REMED.3]" >&2; exit 2 ;;
esac
wants() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

RECORD="${REMED_RECORD:-docs/plans/programme-remediation-2026-12-25.md}"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/programme-remediation.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

cat > "$TMP/remed.py" <<'PY'
import pathlib
import re
import sys

mode = sys.argv[1]
record = pathlib.Path(sys.argv[2])
text = record.read_text(encoding="utf-8")
gaps: list[str] = []

DECISIONS = ["R1", "R2", "R3", "R4", "R5", "R6", "R7", "R8", "R9"]
GATES = ["G1", "G2", "G3", "G4", "G5", "G6", "G7", "G8", "G9"]


def decision_section(rid: str) -> str | None:
    match = re.search(rf"^### {rid}\b.*$", text, re.MULTILINE)
    if not match:
        return None
    rest = text[match.end():]
    nxt = re.search(r"^### ", rest, re.MULTILINE)
    return rest[: nxt.start()] if nxt else rest


if mode == "REMED.1":
    for rid in DECISIONS:
        section = decision_section(rid)
        if section is None:
            gaps.append(f"missing decision {rid}")
            continue
        if "Owner: owner (2026-12-25)" not in section:
            gaps.append(f"{rid} does not name the owner and date (Owner: owner (2026-12-25))")
    for gate in GATES:
        if not re.search(rf"^\s*\d+\.\s+\*\*{gate} ", text, re.MULTILINE):
            gaps.append(f"missing done gate {gate}")
    if not ("supersede" in text and "D1" in text and "D2" in text and "2026-12-22" in text):
        gaps.append("the supersession of the 2026-12-22 D1 and D2 decisions is not stated")
elif mode == "REMED.2":
    if "## Pending operator acts" not in text:
        gaps.append("missing the Pending operator acts section")
    else:
        acts = text.split("## Pending operator acts", 1)[1]
        low = acts.lower()
        if "tranches.reopen" not in acts or "no governed action reopens a tranche" not in low:
            gaps.append("the pending acts do not name that no governed action reopens a tranche")
        if "conformance-baseline" not in low or "acceptance" not in low:
            gaps.append("the pending acts do not name the conformance-baseline acceptance requirement")
else:
    gaps.append(f"unknown mode {mode}")

if gaps:
    for gap in gaps:
        print(f"FAIL: {gap}")
    sys.exit(1)
print(f"ok: {mode}")
PY

if wants REMED.1; then
  python3 "$TMP/remed.py" REMED.1 "$RECORD" || exit 1
  # WP0 acceptance (ADR 0044, owner direction 2026-12-29): ADR 0044 Accepted with the
  # project = one PR model and its owner decisions settled; ADR 0043 Superseded by ADR 0044.
  python3 - docs/decisions/0044-hierarchical-branch-merge-ci.md \
    docs/decisions/0043-work-package-pr-lineage.md <<'PY' || exit 1
import pathlib
import sys

adr44 = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
adr43 = pathlib.Path(sys.argv[2]).read_text(encoding="utf-8")
gaps = []
if "**Status:** Accepted" not in adr44:
    gaps.append("ADR 0044 is not Accepted")
if "project = one PR" not in adr44 and "project is one PR" not in adr44:
    gaps.append("ADR 0044 does not record the project = one PR model")
if "## Open owner decisions" in adr44:
    gaps.append("ADR 0044 still carries an open owner decisions section")
if "## Adoption record (2026-12-29)" not in adr44:
    gaps.append("ADR 0044 does not record the 2026-12-29 adoption")
if "**Status:** Superseded" not in adr43 or "Superseded by ADR 0044" not in adr43:
    gaps.append("ADR 0043 is not marked Superseded by ADR 0044")
if gaps:
    for gap in gaps:
        print(f"FAIL: {gap}", file=sys.stderr)
    raise SystemExit(1)
PY
fi

if wants REMED.2; then
  python3 "$TMP/remed.py" REMED.2 "$RECORD" || exit 1
fi

if wants REMED.3; then
  # Fixture 1: decision R5 removed.
  python3 - "$RECORD" "$TMP/no-r5.md" <<'PY'
import pathlib, re, sys
text = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
out, skipping, kept = [], False, False
for line in text.splitlines(keepends=True):
    if re.match(r"^### R5\b", line):
        skipping = True
        kept = True
        continue
    if skipping and re.match(r"^### ", line):
        skipping = False
    if not skipping:
        out.append(line)
assert kept, "fixture edit did not find decision R5"
pathlib.Path(sys.argv[2]).write_text("".join(out), encoding="utf-8")
PY
  if out="$(python3 "$TMP/remed.py" REMED.1 "$TMP/no-r5.md" 2>&1)"; then
    echo "FAIL: REMED.3 a record without R5 passed" >&2
    exit 1
  fi
  printf '%s\n' "$out" | grep -q "R5" || { echo "FAIL: REMED.3 the failure does not name R5: $out" >&2; exit 1; }

  # Fixture 2: gate G5 removed.
  python3 - "$RECORD" "$TMP/no-g5.md" <<'PY'
import pathlib, re, sys
text = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
new, n = re.subn(r"(?m)^\s*\d+\.\s+\*\*G5\b.*\n", "", text, count=1)
assert n == 1, "fixture edit did not find gate G5"
pathlib.Path(sys.argv[2]).write_text(new, encoding="utf-8")
PY
  if out="$(python3 "$TMP/remed.py" REMED.1 "$TMP/no-g5.md" 2>&1)"; then
    echo "FAIL: REMED.3 a record without G5 passed" >&2
    exit 1
  fi
  printf '%s\n' "$out" | grep -q "G5" || { echo "FAIL: REMED.3 the failure does not name G5: $out" >&2; exit 1; }
  echo "ok: REMED.3"
fi

if [ "$only" = "all" ]; then
  echo "programme_remediation_decisions: OK — record, pending acts and negative fixtures"
fi
