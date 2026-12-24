#!/usr/bin/env bash
# Conformance fixture for the issue-driven delivery protocol (conveyor#1 re-audit, 2026-12-24).
#
# Proves the protocol #1 asked for is on the current tree and enforced:
#   @verify=PROTO.1 the protocol files exist and CLAUDE.md carries the read order + contract authority
#   @verify=PROTO.2 the unit template carries every contract section the checker reads
#   @verify=PROTO.3 the pickup contract gate refuses the raw template and admits a conforming body
#   @verify=PROTO.4 the three delivery skills cite only repository files that exist and name the gates
#
# Offline: no network, no gh, no clock.
# Usage: bash scripts/ci/tests/delivery_protocol.sh [PROTO.1|PROTO.2|PROTO.3|PROTO.4]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|PROTO.1|PROTO.2|PROTO.3|PROTO.4) ;;
  *) echo "delivery_protocol.sh: unknown scenario $only (want PROTO.1|PROTO.2|PROTO.3|PROTO.4)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }

B="python3 scripts/ci/board.py"
tranche_fixture="scripts/ci/tests/fixtures/tranches.json"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# --------------------------------------------------------------------------- PROTO.1
if wants PROTO.1; then
  missing=0
  for f in \
    CLAUDE.md \
    docs/plans/03-DELIVERY.md \
    .github/ISSUE_TEMPLATE/unit.md \
    .github/pull_request_template.md \
    .claude/skills/issue-create/SKILL.md \
    .claude/skills/issue-pickup/SKILL.md \
    .claude/skills/issue-deliver/SKILL.md; do
    [ -f "$f" ] || { bad "PROTO.1 protocol file missing: $f"; missing=1; }
  done
  [ "$missing" -eq 0 ] && ok "PROTO.1 protocol files exist"

  if grep -q 'Read, in order: .*docs/SPEC.md' CLAUDE.md \
    && grep -q 'docs/plans/00-INDEX.md' CLAUDE.md \
    && grep -q 'docs/plans/03-DELIVERY.md' CLAUDE.md; then
    ok "PROTO.1 CLAUDE.md carries the read order"
  else
    bad "PROTO.1 CLAUDE.md no longer carries the SPEC -> 00-INDEX -> 03-DELIVERY read order"
  fi

  if grep -q 'Work is claimed by a GitHub issue' CLAUDE.md \
    && grep -q '^## Issue content contract' docs/plans/03-DELIVERY.md; then
    ok "PROTO.1 claim rule and issue content contract are the authority"
  else
    bad "PROTO.1 claim rule or the issue content contract section is missing"
  fi
fi

# --------------------------------------------------------------------------- PROTO.2
if wants PROTO.2; then
  rc=0
  out=$(python3 - <<'PY' 2>&1
import re
import sys
sys.path.insert(0, "scripts/ci")
import issue_contract

text = open(".github/ISSUE_TEMPLATE/unit.md", encoding="utf-8").read()
headings = set()
for line in text.splitlines():
    m = re.match(r"^(#{2,3})\s+(.*?)\s*#*\s*$", line)
    if m:
        headings.add(m.group(2))
problems = []
missing = [s for s in issue_contract.CONTRACT_SECTIONS if s not in headings]
if missing:
    problems.append("missing contract sections: " + ", ".join(missing))
if "## Definition of done" in text:
    dod = text.split("## Definition of done", 1)[1].split("\n## ", 1)[0]
    if not re.search(r"\|\s*Scenario\s*\|.*\|\s*Verify:\s*\|", dod):
        problems.append("Definition of done table has no Verify: column")
else:
    problems.append("no Definition of done section")
if "As a <role>" not in text and "As a " not in text:
    problems.append("no User story shape")
if "@verify=" not in text:
    problems.append("no @verify example")
if "`**Independent**`" in text:
    pass
for crit in issue_contract.INVEST_CRITERIA:
    if crit not in text:
        problems.append(f"INVEST criterion missing from template: {crit}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
PY
  ) || rc=$?
  if [ "$rc" -eq 0 ]; then
    ok "PROTO.2 the unit template carries every contract section, INVEST row and the DoD Verify column"
  else
    bad "PROTO.2 unit template drifted: $out"
  fi
fi

# --------------------------------------------------------------------------- PROTO.3
if wants PROTO.3; then
  # The raw template is an unready body: its placeholders are not evidence.
  rc=0
  out=$($B --contract-body .github/ISSUE_TEMPLATE/unit.md --tranche-table "$tranche_fixture" 2>&1) || rc=$?
  if [ "$rc" -eq 1 ] && [[ "$out" == *"not ready"* ]]; then
    ok "PROTO.3 the pickup contract gate refuses the raw template and names the gaps"
  else
    bad "PROTO.3 raw template verdict rc=$rc: $out"
  fi

  body="$tmp/conforming.md"
  cat >"$body" <<'EOF'
## Goal
One outcome that is true after the protocol lands.

## Plan / audit source
`docs/plans/03-DELIVERY.md` § "Issue content contract".

## Programme

| Field | Value |
|---|---|
| Tranche | 1 |
| Brief | project-brief-p0 |
| ADM phase/plateau | none (no architecture change) |
| Benefits | enabling — no direct benefit |

## References
| Kind | Reference | Resolves at |
|---|---|---|
| Spec | `docs/SPEC.md` §5.8 | main@abc1234 |

## Baseline
- Code: `main@abc1234`, measured 2026-12-24

## User story
As a delivery session, I want the unit contract enforced, so that a unit is ready before it is claimed.

## Parts and acceptance criteria

### P1 — the part
- **P1.1** Given a state, when an act, then an outcome.
  @verify=P1.1
  Scenario: the part does its job
    Given a state
    When an act
    Then an outcome
  Verify: `bash scripts/ci/tests/delivery_protocol.sh PROTO.3`

## Dependencies
| Relation | Issue | Why | State |
|---|---|---|---|
| blocks | #782 | the site reads the register | open |

## Definition of ready
- [x] **Independent** — no `blocked-by`; one new file
- [x] **Negotiable** — the checker's shape is fixed by #934
- [x] **Valuable** — removes the named gap
- [x] **Estimable** — one file; baseline main@a037cd90
- [x] **Small** — one file and one PR
- [x] **Testable** — P1.1 runs the harness

## Definition of done

| Acceptance scenario | Evidence at completion | Verify: |
|---|---|---|
| P1.1 | to fill | `bash scripts/ci/tests/delivery_protocol.sh PROTO.3` |
EOF
  rc=0
  out=$($B --contract-body "$body" --tranche-table "$tranche_fixture" 2>&1) || rc=$?
  if [ "$rc" -eq 0 ]; then
    ok "PROTO.3 the pickup contract gate admits a conforming body"
  else
    bad "PROTO.3 conforming body refused rc=$rc: $out"
  fi
fi

# --------------------------------------------------------------------------- PROTO.4
if wants PROTO.4; then
  rc=0
  out=$(python3 - <<'PY' 2>&1
import pathlib
import re
import sys

skills = (
    ".claude/skills/issue-create/SKILL.md",
    ".claude/skills/issue-pickup/SKILL.md",
    ".claude/skills/issue-deliver/SKILL.md",
)
missing = []
for f in skills:
    text = pathlib.Path(f).read_text(encoding="utf-8")
    for ref in sorted(set(re.findall(r"(?:scripts/ci|scripts|\.claude)/[A-Za-z0-9_./-]+\.(?:py|sh)", text))):
        if not pathlib.Path(ref).exists():
            missing.append(f"{f} cites {ref} which does not exist")
pickup = pathlib.Path(skills[1]).read_text(encoding="utf-8")
deliver = pathlib.Path(skills[2]).read_text(encoding="utf-8")
if "board.py" not in pickup:
    missing.append("issue-pickup does not name the board.py gate")
if "board.py --contract" not in pickup and "--claim-check" not in pickup:
    missing.append("issue-pickup does not state a board.py refusal gate")
if "pr_contract.py" not in deliver:
    missing.append("issue-deliver does not name pr_contract.py")
if "scenario_attest.py" not in deliver and "issue-verify" not in deliver:
    missing.append("issue-deliver does not name the DoD proof (scenario_attest.py / issue-verify)")
if missing:
    print("; ".join(missing))
    sys.exit(1)
PY
  ) || rc=$?
  if [ "$rc" -eq 0 ]; then
    ok "PROTO.4 the delivery skills cite only existing repository files and name the gates"
  else
    bad "PROTO.4 delivery skill drift: $out"
  fi
fi

if [ "$fail" -ne 0 ]; then
  echo "FAIL: delivery protocol conformance"
  exit 1
fi
echo "ok: delivery protocol conformance"
