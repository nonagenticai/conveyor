#!/usr/bin/env bash
# Fixture matrix for scripts/ci/board.py, plus its command-line contract.
# No network, no git, no clock: the rule matrix lives in board.py --self-test.
#
# The #1776 P3 ids bind here:
#   @verify=wip-cap-refused   one lane under the cap admits the claim; at the cap it is refused and the cap is named
#   @verify=wip-cap-override  at the cap + --override-reason admits and prints the reason
#
# Usage: bash scripts/ci/tests/board.sh [QLBL.1|QLBL.2|QLBL.3]
# With no argument the whole matrix runs. An id runs the matrix and reports that scenario's
# check; an unknown id exits 2.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

B="python3 scripts/ci/board.py"
fail=0

only="${1:-}"
case "$only" in
  ""|QLBL.1|QLBL.2|QLBL.3) ;;
  *) echo "board.sh: unknown scenario $only (want QLBL.1|QLBL.2|QLBL.3)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# 1. The rule matrix. A wrong verdict here is the whole point of the file.
if out=$($B --self-test 2>&1); then
  ok "self-test exits 0"
else
  bad "self-test exited non-zero"
  printf '%s\n' "$out"
fi

case "$out" in
  *" 0 failing"*) ok "self-test reports 0 failing" ;;
  *) bad "self-test reported failures" ;;
esac

case "$out" in
  *FAIL:*) bad "self-test printed a FAIL line" ;;
  *) ok "self-test printed no FAIL line" ;;
esac

# 1b. The new contract fixtures actually ran: a matrix that silently skips a case is not a gate.
case "$out" in
  *"contract — a generic INVEST restatement"*) ok "the INVEST restatement fixture ran" ;;
  *) bad "the INVEST restatement fixture did not run" ;;
esac

case "$out" in
  *"contract — a missing user story"*) ok "the missing-story fixture ran" ;;
  *) bad "the missing-story fixture did not run" ;;
esac

case "$out" in
  *"contract — a scenario with no @verify tag"*) ok "the missing-@verify fixture ran" ;;
  *) bad "the missing-@verify fixture did not run" ;;
esac

case "$out" in
  *"contract — a DoD without the scenario's row"*) ok "the missing-DoD-row fixture ran" ;;
  *) bad "the missing-DoD-row fixture did not run" ;;
esac

# The programme placeholder fixtures (#3285) actually ran: the strict rule, the honest none and
# the forward-only exemption are this unit's acceptance, so a silently skipped case is a red.
# @verify=PROGVAL.1
case "$out" in
  *"contract — an annotated placeholder dash is not a filled value"*) ok "PROGVAL.1 the annotated-placeholder fixture ran" ;;
  *) bad "PROGVAL.1 the annotated-placeholder fixture did not run" ;;
esac

# @verify=PROGVAL.2
case "$out" in
  *"contract — an honest none declaration passes the strict rule"*) ok "PROGVAL.2 the honest-none fixture ran" ;;
  *) bad "PROGVAL.2 the honest-none fixture did not run" ;;
esac

# @verify=PROGVAL.3
case "$out" in
  *"contract — a unit created before the rule date keeps the annotated value"*) ok "PROGVAL.3 the forward-only placeholder fixture ran" ;;
  *) bad "PROGVAL.3 the forward-only placeholder fixture did not run" ;;
esac

# @verify=PROGVAL.4
case "$out" in
  *"contract — a to-fill programme row is not a filled value"*) ok "PROGVAL.4 the to-fill strict fixture ran" ;;
  *) bad "PROGVAL.4 the to-fill strict fixture did not run" ;;
esac

# @verify=PROGVAL.5
case "$out" in
  *"contract — a unit created before the rule date keeps a to-fill row"*) ok "PROGVAL.5 the to-fill forward-only fixture ran" ;;
  *) bad "PROGVAL.5 the to-fill forward-only fixture did not run" ;;
esac

# @verify=CLAIM.1
if [[ "$out" == *"claim block — every value cell is cleared"* && "$out" == *"release fix clears the claim block before removing blocked and adding ready"* ]]; then
  ok "a released issue leaves no claim block"
else
  bad "a released issue did not clear its claim block"
fi

# @verify=CLAIM.2
if [[ "$out" == *"ready + Dependencies blocked-by open -> blocked fix"* && "$out" == *"ready+open blocker moves to blocked and names #151"* ]]; then
  ok "a ready issue with an open blocked-by is blocked and names it"
else
  bad "a ready issue with an open blocked-by was not blocked and named"
fi

# @verify=CLAIM.3
if python3 - <<'PY'
import contextlib
import io
import json
import sys
sys.path.insert(0, "scripts/ci")
import board

# The body must be contract-complete: since #2472 `--dor` reads the one readiness verdict, so an
# otherwise-unready body exits 1 whatever the blocker's state and would mask CLAIM.3.
body = """## Goal
The pickup gate refuses a claim while a named blocker is open.

## Programme

| Field | Value |
|---|---|
| Tranche | 0 |
| Brief | docs/plans/P0-programme-definition.md |
| ADM phase/plateau | none |
| Benefits | enabling |

## References

| Kind | Reference | Resolves at |
|---|---|---|
| Contract | `docs/plans/03-DELIVERY.md` | main@abc1234 |

## Baseline
- Code: `main@abc1234`, measured 2026-11-20.

## Parts and acceptance criteria

### P1 — one part

Verify: `bash scripts/ci/tests/board.sh`

## Dependencies

| Relation | Target | Source | State |
|---|---|---|---|
| related | #1 | this unit | open |

## Definition of ready

- [ ] **Independent** — no `blocked-by`; one file.
- [ ] **Negotiable** — the outcome is fixed; the shape is settled at delivery.
- [ ] **Valuable** — the pickup gate refuses a blocked claim.
- [ ] **Estimable** — one fixture, one file.
- [ ] **Small** — one issue, one PR.
- [ ] **Testable** — this fixture proves the refusal.

## Definition of done

| Scenario | Evidence | Verify |
|---|---|---|
| CLAIM.3 | `bash scripts/ci/tests/board.sh` exit 0 at abc1234 | `bash scripts/ci/tests/board.sh` |

Blocker: #151
"""
issue = {"number": 1743, "labels": [{"name": "unit"}, {"name": "status:ready"}], "createdAt": "2026-11-20T00:00:00Z", "body": body}
board.gh = lambda *a: json.dumps(issue)
board.blocker_states = lambda repo: (lambda n: "open")
with contextlib.redirect_stdout(io.StringIO()):
    assert board.check_dor("owner/repo", 1743) == 1
board.blocker_states = lambda repo: (lambda n: "closed")
with contextlib.redirect_stdout(io.StringIO()):
    assert board.check_dor("owner/repo", 1743) == 0
PY
then
  ok "the contract/pickup check reports an open blocker and exits non-zero"
else
  bad "the contract/pickup check did not report an open blocker"
fi

# @verify=CLAIM.4
case "$out" in
  *"two live branches for one issue -> report D"*) ok "two live branches for one issue are reported" ;;
  *) bad "two live branches for one issue were not reported" ;;
esac

# The status-label gap rule (#3376, rule L): an open unit with no status:* label and an open
# non-unit carrying a status:* label are both reported; a clean board reports neither.
# @verify=QLBL.1
if wants QLBL.1; then
  case "$out" in
    *"ok: status label — an unlabelled unit is reported and a ready unit is not"*) ok "QLBL.1 an unlabelled unit is reported and a ready unit is not" ;;
    *) bad "QLBL.1 the unlabelled-unit fixture did not run or failed" ;;
  esac
  case "$out" in
    *"ok: status label — the unlabelled-unit report names #998 and the missing label"*) ok "QLBL.1 the report names the issue and the missing status label" ;;
    *) bad "QLBL.1 the unlabelled-unit report did not name the issue and the missing label" ;;
  esac
fi

# @verify=QLBL.2
if wants QLBL.2; then
  case "$out" in
    *"ok: status label — a status label on a non-unit issue is reported"*) ok "QLBL.2 a status-labelled non-unit issue is reported" ;;
    *) bad "QLBL.2 the status-labelled non-unit fixture did not run or failed" ;;
  esac
  case "$out" in
    *"ok: status label — the non-unit report names the stray status label"*) ok "QLBL.2 the report names the stray status label" ;;
    *) bad "QLBL.2 the non-unit report did not name the stray status label" ;;
  esac
fi

# @verify=QLBL.3
if wants QLBL.3; then
  case "$out" in
    *"ok: status label — a clean board reports no status-label gap"*) ok "QLBL.3 a clean board reports no status-label gap" ;;
    *) bad "QLBL.3 the clean-board fixture did not run or failed" ;;
  esac
  case "$out" in
    *"ok: status label — a clean board emits no rule-L report"*) ok "QLBL.3 a clean board emits no rule-L report" ;;
    *) bad "QLBL.3 the clean-board fixture emitted a rule-L report" ;;
  esac
fi

# 5b. The dry-run/report output path carries the rule-L report as a printed line, so the gap is
#     seen in `board.py --dry-run` and the board.yml job summary, not only in the Python matrix.
if wants QLBL.1 || wants QLBL.2; then
  if python3 - <<'PY'
import contextlib
import datetime as dt
import io
import os
import sys
sys.path.insert(0, "scripts/ci")
import board

os.environ.pop("GITHUB_STEP_SUMMARY", None)
now = dt.datetime(2026, 11, 15, 19, 0, tzinfo=dt.timezone.utc)

def issue(number, labels, unit=True):
    names = ([board.UNIT] if unit else []) + list(labels)
    return {"number": number, "title": f"issue {number}", "labels": names,
            "created": now - dt.timedelta(days=30),
            "updated": now, "body": ""}

fixes, reports = board.plan(
    [issue(998, []), issue(6, [board.READY]), issue(3255, [board.CLAIMED], unit=False)],
    [], [], lambda number: "missing", now,
)
buf = io.StringIO()
with contextlib.redirect_stdout(buf):
    board.emit(fixes, reports, True, "owner/repo", board.lane_report([]))
text = buf.getvalue()
assert fixes == [], fixes
assert "- [L] #998 " in text, text
assert "- [L] #3255 " in text, text
assert "#6 " not in text, text
assert "status:claimed" in text, text
PY
  then
    ok "the dry-run report prints rule-L lines for #998 and #3255 and not #6"
  else
    bad "the dry-run report did not print the rule-L lines"
  fi
fi

# 2. Determinism: two runs, byte-identical. The fixtures carry a fixed clock, so a difference
#    means a rule has started depending on wall time.
if a=$($B --self-test 2>&1) && b=$($B --self-test 2>&1) && [ "$a" = "$b" ]; then
  ok "self-test is deterministic"
else
  bad "self-test is not deterministic"
fi

# 3. --repo is required outside --self-test; without it the tool must refuse, not guess a repo.
rc=0
$B >/dev/null 2>&1 || rc=$?
if [ "$rc" -eq 2 ]; then
  ok "no arguments exits 2"
else
  bad "no arguments exited $rc (want 2)"
fi

# 4. --help must not require a repo.
if $B --help >/dev/null 2>&1; then
  ok "--help exits 0"
else
  bad "--help exited non-zero"
fi

# 5. The pure parser lives in issue_contract.py; board.py must delegate, never keep a second
#    copy, or the proof collector and the claim gate would read a body differently.
if python3 - <<'PY'
import sys
sys.path.insert(0, "scripts/ci")
import board
import issue_contract

assert board.contract_gaps.__module__ == "issue_contract"
assert board.section_lines is issue_contract.section_lines
assert board.story_gaps is issue_contract.story_gaps
assert board.scenario_gaps is issue_contract.scenario_gaps
assert board.dod_gaps is issue_contract.dod_gaps
PY
then
  ok "board delegates the contract parser to issue_contract"
else
  bad "board does not delegate the contract parser"
fi

# 6. The story gate is forward-only: #930 predates the rule's merge, an old issue is exempt, and
#    a unit created on STORY_SINCE outside the exempt set is covered.
if python3 - <<'PY'
import datetime as dt
import sys
sys.path.insert(0, "scripts/ci")
import board

assert board.story_required(dt.date(2026, 11, 28), 930) is False
assert board.story_required(dt.date(2026, 11, 20), 934) is False
assert board.story_required(dt.date(2026, 11, 28), 934) is True
PY
then
  ok "the story gate is forward-only and exempts #930"
else
  bad "the story gate exemption is wrong"
fi

# 9. #1440-P2.1/#1440-P2.2: the workflow fires on the events that create the drift, not only on a
#    main push. This is the static trigger contract; the live `create` run after the merge is the
#    P2.2 gate.
wf=".github/workflows/board.yml"
for event in create issues pull_request; do
  if grep -qE "^  ${event}:" "$wf"; then
    ok "board.yml triggers on ${event}"
  else
    bad "board.yml has no ${event} trigger"
  fi
done
if grep -q "github.event.ref_type == 'branch'" "$wf"; then
  ok "the create trigger filters to branches"
else
  bad "the create trigger does not filter to branches"
fi
if grep -q 'gh-readonly-queue/' "$wf"; then
  ok "the create trigger excludes the merge queue"
else
  bad "the create trigger does not exclude the merge queue"
fi
if grep -q 'ref: ${{ github.event.repository.default_branch }}' "$wf"; then
  ok "the pull_request event runs the merged board code"
else
  bad "the pull_request event does not pin the default branch"
fi

# 10. #1535: the repair must complete under the merge queue's create-event burst. A serialized
#     group keeps the running push/issues run and coalesces only the pending slot; cancelling let
#     the newest throwaway-branch create kill the in-flight repair (measured 2026-12-04
#     14:38-14:50Z: 37 create runs, 2 issues runs and 1 push run, zero board jobs completed).
#     @verify=board-run-P1.1
#     @verify=board-run-P1.2
if grep -qE '^  group: board$' "$wf" && grep -qE '^  cancel-in-progress: false$' "$wf"; then
  ok "the board concurrency serializes instead of cancelling its own run"
else
  bad "the board concurrency still cancels the in-flight repair"
fi

exit "$fail"
