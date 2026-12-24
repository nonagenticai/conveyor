#!/usr/bin/env bash
# Fixture matrix for scripts/ci/board.py, plus its command-line contract.
# No network, no git, no clock: the rule matrix lives in board.py --self-test.
#
# The #1776 P3 ids bind here:
#   @verify=wip-cap-refused   one lane under the cap admits the claim; at the cap it is refused and the cap is named
#   @verify=wip-cap-override  at the cap + --override-reason admits and prints the reason
#
# Usage: bash scripts/ci/tests/board.sh [QLBL.1|QLBL.2|QLBL.3|QBRD.1|QBRD.2|QBRD.3|QBRD.4|QBRD.5]
# With no argument the whole matrix runs. An id runs the matrix and reports that scenario's
# check; an unknown id exits 2.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

B="python3 scripts/ci/board.py"
tranche_fixture="scripts/ci/tests/fixtures/tranches.json"
fail=0

only="${1:-}"
case "$only" in
  ""|QLBL.1|QLBL.2|QLBL.3|QBRD.1|QBRD.2|QBRD.3|QBRD.4|QBRD.5|QG.1|LGFIX.3) ;;
  *) echo "board.sh: unknown scenario $only (want QLBL.1|QLBL.2|QLBL.3|QBRD.1|QBRD.2|QBRD.3|QBRD.4|QBRD.5|QG.1|LGFIX.3)" >&2; exit 2 ;;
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

# @verify=QG.1
case "$out" in
  *"queue guard — a new unit without a Package declaration is refused"*)
    ok "QG.1 queue-regeneration guard fixture ran" ;;
  *) bad "QG.1 queue-regeneration guard fixture did not run" ;;
esac

# QG.1 through the offline contract CLI: a new unit must name an open package or say why none
# fits, and a `none` that duplicates an open unit's referenced repository path is refused naming
# that unit. The prose-only case proves slashes in words and dates are not scope.
# The CLI form is `--contract-body <file> --open-issues <json> --json --tranche-table <path>`.
# `docs/design/data/msp.json` is gitignored design-pack output (`/docs/design/data/*`) and is not
# installed in the early-gate/CI checkout, so the committed fixture is the tranche table here;
# `--json` is still passed as the plan's CLI form requires.
# @verify=LGFIX.3 Package: none is refused only on declared overlapping code scope; shared references do not collide
if wants QG.1 || [ "$only" = "LGFIX.3" ]; then
  qg_tmp="$(mktemp -d)"
  cat >"$qg_tmp/template.md" <<'EOF'
## Goal
Make the queue-regeneration guard refuse a duplicate of an open unit's scope.

## Programme

| Field | Value |
|---|---|
| Tranche | 0 |
| Brief | docs/plans/03-DELIVERY.md |
| ADM phase/plateau | none (no architecture change) |
| Benefits | enabling — a regenerated queue is refused before it exists |
| Package | __PACKAGE__ |

## References

| Kind | Reference | Resolves at |
|---|---|---|
| Code | scripts/ci/board.py | main@fb79df18003abbf387153a0df999ce1303783c61 |

## Baseline
- Code: `main@fb79df18003abbf387153a0df999ce1303783c61`, measured 2026-12-22.

## User story
As a conveyor maintainer, I want the queue-regeneration guard proven through the offline CLI, so that a new unit cannot silently duplicate an open unit's scope.

## Parts and acceptance criteria

### P1 — the guard accepts a linked package and refuses a duplicate
@verify=QG.1
Scenario: a new unit must name an open package or justify none
  Given an open unit holding `scripts/ci/board.py`
  When the offline contract check reads a new unit that references the same path
  Then the missing Package declaration is refused and none must name the open unit
Verify: `bash scripts/ci/tests/board.sh QG.1`

## Dependencies

| Relation | Issue | Why | State |
|---|---|---|---|
| related | #3409 | this unit | open |

## Definition of ready

- [x] **Independent** — the fixture is offline and reads only its own temp files.
- [x] **Negotiable** — the fixture wording is settled at delivery.
- [x] **Valuable** — proves the queue guard through the CLI.
- [x] **Estimable** — one fixture block, baseline main@fb79df18003abbf387153a0df999ce1303783c61.
- [x] **Small** — one test section in board.sh.
- [x] **Testable** — QG.1 runs this fixture matrix.

## Definition of done

| Acceptance scenario | Evidence at completion | Verify: |
|---|---|---|
| QG.1 | local 2026-12-22: the fixture matrix exits 0 | `bash scripts/ci/tests/board.sh QG.1` |
EOF
  python3 - "$qg_tmp" <<'PY'
import json, pathlib, sys
tmp = pathlib.Path(sys.argv[1])
template = (tmp / "template.md").read_text()
shared_refs = (
    "| Contract | `docs/plans/03-DELIVERY.md` | main@abc |\n"
    "| Code | `scripts/ci/gate-affected.sh` | main@abc |\n"
    "| Workflow | `.github/workflows/ci-public.yml` | main@abc |\n"
    "| Skill | `.claude/skills/issue-create/SKILL.md` | main@abc |\n"
)
(tmp / "open.json").write_text(json.dumps([
    {"number": 3409, "body": "## References\n| Code | `scripts/ci/board.py` | main@abc |"},
    {"number": 3410, "body": "## References\n" + shared_refs},
]))
for name, package in {
    "linked": "#3409",
    "self": "#3409",
    "none-dup": "none — no other open unit covers this record field",
    "not-open": "#9999",
    "bare-none": "none",
}.items():
    (tmp / f"{name}.md").write_text(template.replace("__PACKAGE__", package))
(tmp / "missing.md").write_text(template.replace("| Package | __PACKAGE__ |\n", ""))
# A template-shaped standalone unit whose References carry only shared references (contract doc,
# gate runner, workflow, skill) and no declared code scope: none must be accepted even though
# open unit #3410 cites the same shared paths (#3564).
(tmp / "none-shared.md").write_text(
    template.replace(
        "| Code | scripts/ci/board.py | main@fb79df18003abbf387153a0df999ce1303783c61 |\n",
        shared_refs,
    ).replace("__PACKAGE__", "none — standalone fixture repair; no open package owns it")
)
PY
  qg_run() {
    qg_rc=0
    if [ -n "${2:-}" ]; then
      qg_out=$($B --contract-body "$qg_tmp/$1.md" --open-issues "$qg_tmp/open.json" \
        --tranche-table "$tranche_fixture" --issue-number "$2" --json 2>&1) || qg_rc=$?
    else
      qg_out=$($B --contract-body "$qg_tmp/$1.md" --open-issues "$qg_tmp/open.json" \
        --tranche-table "$tranche_fixture" --json 2>&1) || qg_rc=$?
    fi
  }
  qg_run missing
  if [ "$qg_rc" -eq 1 ] && [[ "$qg_out" == *"Package"* ]]; then
    ok "QG.1 missing Package is refused naming the Package gap"
  else
    bad "QG.1 missing Package exited $qg_rc: $qg_out"
  fi
  qg_run none-dup
  if [ "$qg_rc" -eq 1 ] && [[ "$qg_out" == *"#3409"* ]] && [[ "$qg_out" == *"duplicates open unit/work package scope"* ]]; then
    ok "QG.1 a none duplicating an open unit's path names the open unit"
  else
    bad "QG.1 duplicate-scope none exited $qg_rc: $qg_out"
  fi
  qg_run none-shared
  if [ "$qg_rc" -eq 0 ]; then
    ok "QG.1 shared contract, gate, workflow and skill references are not duplicate package scope"
  else
    bad "QG.1 shared-reference none exited $qg_rc: $qg_out"
  fi
  qg_run linked
  if [ "$qg_rc" -eq 0 ]; then
    ok "QG.1 Package: #<open> is accepted"
  else
    bad "QG.1 Package link to an open unit exited $qg_rc: $qg_out"
  fi
  qg_run self 3409
  if [ "$qg_rc" -eq 1 ] && [[ "$qg_out" == *"itself"* ]] && [[ "$qg_out" == *"#3409"* ]]; then
    ok "QG.1 a Package linking the issue to itself is refused"
  else
    bad "QG.1 self-reference package exited $qg_rc: $qg_out"
  fi
  qg_run not-open
  if [ "$qg_rc" -eq 1 ] && [[ "$qg_out" == *"not an open unit/work package"* ]]; then
    ok "QG.1 a package link to a non-open issue is refused"
  else
    bad "QG.1 non-open package link exited $qg_rc: $qg_out"
  fi
  qg_run bare-none
  if [ "$qg_rc" -eq 1 ] && [[ "$qg_out" == *"needs a reason"* ]]; then
    ok "QG.1 a bare Package: none is refused for the missing reason"
  else
    bad "QG.1 bare none exited $qg_rc: $qg_out"
  fi
  if { [ "$only" = "LGFIX.3" ] || [ -z "$only" ]; } && [ "$fail" -eq 0 ]; then
    ok "LGFIX.3 shared contract, gate, workflow and skill references are not scope while a declared code overlap is refused"
  fi
  rm -rf "$qg_tmp"
fi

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

# The closed legacy tranche shape and the dependency-aware Rule B are part of the self-test
# matrix: a silently skipped case is a red.
case "$out" in
  *"ok: contract — a closed legacy tranche authorised by reconciliation is accepted"*)
    ok "the reconciliation-authorised legacy tranche fixture ran" ;;
  *) bad "the legacy tranche fixture did not run" ;;
esac
case "$out" in
  *"ok: plan — Rule B keeps a block whose dependency blocker is open (no flip-flop)"*)
    ok "the dependency-blocker Rule B fixture ran" ;;
  *) bad "the dependency-blocker Rule B fixture did not run" ;;
esac
case "$out" in
  *"ok: plan — a duplicate branch report does not hide the Rule P and R gaps"*)
    ok "the P/R-before-continue fixture ran" ;;
  *) bad "the P/R-before-continue fixture did not run" ;;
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

# The board contract gaps of #3377: each QBRD scenario is exercised statically over the exact
# board shapes measured on 2026-12-22 (18 blocked issues without Blocker, duplicate branches
# for #2441/#3352, #626 Programme fields, the four idle lanes, and #3352/PR #3358 contract gap).

# @verify=QBRD.1
if wants QBRD.1; then
  case "$out" in
    *"ok: QBRD.1 the 18 blocked issues without Blocker are reported with the open blocked-by #3146"*)
      ok "QBRD.1 the 18 status:blocked issues without a Blocker line are reported [B] with the open blocked-by repair" ;;
    *) bad "QBRD.1 the 18-blocked-issue fixture did not run or failed" ;;
  esac
  case "$out" in
    *"ok: QBRD.1 repaired blocked issues with Blocker: #3146 emit no B report"*)
      ok "QBRD.1 a repaired Blocker: #3146 line clears the B report" ;;
    *) bad "QBRD.1 the repaired-blocked fixture did not run or failed" ;;
  esac
  if python3 - <<'PY'
import contextlib
import datetime as dt
import io
import sys
sys.path.insert(0, "scripts/ci")
import board
now = dt.datetime(2026, 12, 22, 8, 18, tzinfo=dt.timezone.utc)
body = ("## Dependencies\n\n| Relation | Issue | Why | State |\n|---|---|---|---|\n"
        "| blocked-by | #3146 | catalogue first | open |\n")
def issue(n, labels, body=""):
    return {"number": n, "title": f"issue {n}", "labels": labels,
            "created": now - dt.timedelta(days=1), "updated": now, "body": body}
issues = [issue(n, [board.UNIT, board.BLOCKED], body) for n in range(3299, 3317)]
states = {3146: "open"}
fixes, reports = board.plan(issues, [], [], lambda n: states.get(n, "missing"), now)
buf = io.StringIO()
with contextlib.redirect_stdout(buf):
    board.emit(fixes, reports, True, "owner/repo", board.lane_report([]))
text = buf.getvalue()
assert fixes == [], fixes
assert sum(1 for line in text.splitlines() if "- [B] " in line) == 18, text
assert "- [B] #3299 " in text, text
assert "#3146" in text, text
repaired = [issue(n, [board.UNIT, board.BLOCKED], "Blocker: #3146\n" + body)
            for n in range(3299, 3317)]
fixes, reports = board.plan(repaired, [], [], lambda n: states.get(n, "missing"), now)
buf = io.StringIO()
with contextlib.redirect_stdout(buf):
    board.emit(fixes, reports, True, "owner/repo", board.lane_report([]))
assert "[B]" not in buf.getvalue(), buf.getvalue()

# Rule B also reads the typed `blocked-by` row, not only the plain `Blocker:` line: a closed
# plain blocker plus an open/missing/unknown dependency blocker must not release (no flip-flop).
dep = ("## Dependencies\n\n| Relation | Issue | Why | State |\n|---|---|---|---|\n"
       "| blocked-by | #{n} | dep | open |\n")
def dep_states(n):
    return {120: "closed", 151: "open", 777: "unknown", 999: "missing"}.get(n, "missing")

old_created = dt.datetime(2026, 11, 1, tzinfo=dt.timezone.utc)
def b_issue(body):
    row = issue(3299, [board.UNIT, board.BLOCKED], body)
    row["created"] = old_created
    return row

for dep_n, want_report, needle in ((151, False, None), (999, True, "#999 missing"),
                                   (777, True, "#777 unknown")):
    row = b_issue("Blocker: #120\n" + dep.format(n=dep_n))
    fixes, reports = board.plan([row], [], [], dep_states, now)
    assert fixes == [], (dep_n, fixes)
    if want_report:
        assert [(r["rule"], r["number"]) for r in reports] == [("B", 3299)], (dep_n, reports)
        assert needle in reports[0]["why"], (dep_n, reports)
    else:
        assert reports == [], (dep_n, reports)
closed_dep = b_issue("Blocker: #120\n" + dep.format(n=120))
fixes, reports = board.plan([closed_dep], [], [], dep_states, now)
assert [f["number"] for f in fixes] == [3299] and fixes[0].get("release"), fixes
PY
  then
    ok "QBRD.1 the dry-run report prints a [B] line for each unrepaired blocked issue and none after repair"
  else
    bad "QBRD.1 the dry-run report did not print the [B] lines"
  fi
fi

# @verify=QBRD.2
if wants QBRD.2; then
  case "$out" in
    *"ok: QBRD.2 duplicate live branches #2441/#3352 are reported D naming both branches"*)
      ok "QBRD.2 duplicate live branches for #2441 and #3352 are reported [D] with both refs" ;;
    *) bad "QBRD.2 the duplicate-branch fixture did not run or failed" ;;
  esac
  case "$out" in
    *"ok: QBRD.2 one live branch per issue reports no D"*)
      ok "QBRD.2 resolving each issue to one live branch clears the [D] report" ;;
    *) bad "QBRD.2 the resolved-branch fixture did not run or failed" ;;
  esac
  if python3 - <<'PY'
import contextlib
import datetime as dt
import io
import sys
sys.path.insert(0, "scripts/ci")
import board
now = dt.datetime(2026, 12, 22, 8, 18, tzinfo=dt.timezone.utc)
def issue(n, labels):
    return {"number": n, "title": f"issue {n}", "labels": labels,
            "created": now - dt.timedelta(days=60), "updated": now, "body": ""}
branches = ["issue/2441-batch-ten", "issue/2441-tenant-provisioning",
            "issue/3352-bash32-clean", "issue/3352-bash32-test-fixes"]
issues = [issue(2441, [board.UNIT, board.CLAIMED]), issue(3352, [])]
fixes, reports = board.plan(issues, [], branches, lambda n: "open", now)
buf = io.StringIO()
with contextlib.redirect_stdout(buf):
    board.emit(fixes, reports, True, "owner/repo",
               board.lane_report(board.active_lanes(branches, [])))
text = buf.getvalue()
assert fixes == [], fixes
assert "- [D] #2441 " in text and "- [D] #3352 " in text, text
assert "issue/2441-batch-ten" in text and "issue/3352-bash32-test-fixes" in text, text
one_each = ["issue/2441-batch-ten", "issue/3352-bash32-clean"]
fixes, reports = board.plan(issues, [], one_each, lambda n: "open", now)
buf = io.StringIO()
with contextlib.redirect_stdout(buf):
    board.emit(fixes, reports, True, "owner/repo",
               board.lane_report(board.active_lanes(one_each, [])))
assert "[D]" not in buf.getvalue(), buf.getvalue()

# Rules P and R are reported before the fix branches: a duplicate-branch report and a
# ready+evidence/status fix must not hide them behind a continue.
late = dt.datetime(2026, 12, 22, 7, 0, tzinfo=dt.timezone.utc)
def late_issue(n, labels):
    return {"number": n, "title": f"issue {n}", "labels": labels,
            "created": late, "updated": late, "body": "### Goal\nshort\n"}
dup = late_issue(9440, [board.UNIT, board.READY])
fixes, reports = board.plan(
    [dup], [{"number": 9441, "head": "issue/9440-b", "closes": [9440]}],
    ["issue/9440-a", "issue/9440-b"], lambda n: "open", now)
rules = [(r["rule"], r["number"]) for r in reports]
assert fixes == [], fixes
assert ("D", 9440) in rules and ("P", 9440) in rules and ("R", 9440) in rules, rules
fixable = late_issue(9442, [board.UNIT, board.READY])
fixes, reports = board.plan(
    [fixable], [{"number": 9443, "head": "issue/9442-x", "closes": [9442]}],
    ["issue/9442-x"], lambda n: "open", now)
rules = [(r["rule"], r["number"]) for r in reports]
assert [f["number"] for f in fixes] == [9442], fixes
assert ("P", 9442) in rules and ("R", 9442) in rules, rules
PY
  then
    ok "QBRD.2 the dry-run report prints [D] lines for #2441/#3352 and none with one live branch each"
  else
    bad "QBRD.2 the dry-run report did not print the [D] lines"
  fi
fi

# @verify=QBRD.3
if wants QBRD.3; then
  case "$out" in
    *"ok: QBRD.3 issue #626 without Programme fields is reported P"*)
      ok "QBRD.3 #626 lacking the Programme fields is reported [P]" ;;
    *) bad "QBRD.3 the #626 Programme fixture did not run or failed" ;;
  esac
  case "$out" in
    *"ok: QBRD.3 issue #626 with the four Programme fields reports no P"*)
      ok "QBRD.3 a complete Programme section clears the [P] report for #626" ;;
    *) bad "QBRD.3 the repaired #626 fixture did not run or failed" ;;
  esac
  if python3 - <<'PY'
import contextlib
import datetime as dt
import io
import json
import sys
sys.path.insert(0, "scripts/ci")
import board
tranche_table = json.load(open("scripts/ci/tests/fixtures/tranches.json", encoding="utf-8"))
tranche = {"tranche_table": tranche_table, "tranche_source": "scripts/ci/tests/fixtures/tranches.json"}
created = dt.datetime(2026, 11, 23, 19, 58, 13, tzinfo=dt.timezone.utc)
now = dt.datetime(2026, 12, 22, 8, 18, tzinfo=dt.timezone.utc)
def issue(body):
    return {"number": 626, "title": "issue 626",
            "labels": [board.UNIT, "status:not-ready"], "created": created,
            "updated": created, "body": body}
fixes, reports = board.plan(
    [issue("## Goal\nA request naming an unknown model is refused.\n")],
    [], [], lambda n: "open", now)
buf = io.StringIO()
with contextlib.redirect_stdout(buf):
    board.emit(fixes, reports, True, "owner/repo", board.lane_report([]))
assert fixes == [] and "- [P] #626 " in buf.getvalue(), buf.getvalue()
complete = ("## Programme\n\n| Field | Value |\n|---|---|\n"
            "| Tranche | 13 |\n| Brief | docs/plans/slices/S13-n8n-engine.md |\n"
            "| ADM phase/plateau | none (router bug fix) |\n"
            "| Benefits | enabling — honest router contract |\n")
fixes, reports = board.plan([issue(complete)], [], [], lambda n: "open", now, tranche=tranche)
buf = io.StringIO()
with contextlib.redirect_stdout(buf):
    board.emit(fixes, reports, True, "owner/repo", board.lane_report([]))
assert "[P]" not in buf.getvalue(), buf.getvalue()
# Rule P resolves the Tranche through plan(): a missing tranche 20 is reported P by number/state,
# and a valid closed tranche 0 passes.
missing = complete.replace("| Tranche | 13 |", "| Tranche | 20 |")
fixes, reports = board.plan([issue(missing)], [], [], lambda n: "open", now, tranche=tranche)
assert fixes == [] and [(r["rule"], r["number"]) for r in reports] == [("P", 626)], reports
assert "Tranche 20" in reports[0]["why"] and "missing" in reports[0]["why"], reports
valid = complete.replace("| Tranche | 13 |", "| Tranche | 0 |")
fixes, reports = board.plan([issue(valid)], [], [], lambda n: "open", now, tranche=tranche)
assert fixes == [] and reports == [], reports
PY
  then
    ok "QBRD.3 the dry-run report prints a [P] line for #626 and none once Programme is complete"
  else
    bad "QBRD.3 the dry-run report did not print the [P] line"
  fi
fi

# @verify=QBRD.4
if wants QBRD.4; then
  case "$out" in
    *"ok: QBRD.4 idle lanes #1923/#2441/#2679/#3122 carry their ladder state"*)
      ok "QBRD.4 the four stale lanes #1923/#2441/#2679/#3122 are named idle with 48 h adoptable / 24 h reaper-candidate state" ;;
    *) bad "QBRD.4 the idle-lane fixture did not run or failed" ;;
  esac
  if python3 - <<'PY'
import contextlib
import datetime as dt
import io
import sys
sys.path.insert(0, "scripts/ci")
import board
now = dt.datetime(2026, 12, 22, 8, 18, tzinfo=dt.timezone.utc)
def issue(n, hours):
    return {"number": n, "title": f"issue {n}", "labels": [board.UNIT, board.CLAIMED],
            "created": now - dt.timedelta(hours=hours),
            "updated": now - dt.timedelta(hours=hours), "body": ""}
issues = [issue(1923, 116), issue(2441, 119), issue(2679, 39), issue(3122, 34)]
lanes = [1923, 2441, 2679, 3122]
buf = io.StringIO()
with contextlib.redirect_stdout(buf):
    board.emit([], [], True, "owner/repo", board.lane_report(lanes),
               board.lane_idles(lanes, issues, [], now))
text = buf.getvalue()
assert "## Queue — 4 active lane(s)" in text, text
for line in (
    "- idle #1923 — 116 h idle (48 h: adoptable)",
    "- idle #2441 — 119 h idle (48 h: adoptable)",
    "- idle #2679 — 39 h idle (24 h: reaper candidate)",
    "- idle #3122 — 34 h idle (24 h: reaper candidate)",
):
    assert line in text, (line, text)
PY
  then
    ok "QBRD.4 the dry-run queue names each of the four idle lanes with its ladder state"
  else
    bad "QBRD.4 the dry-run queue did not name the four idle lanes"
  fi
fi

# @verify=QBRD.5
if wants QBRD.5; then
  case "$out" in
    *"ok: QBRD.5 legacy #3352 body fails the issue-content contract naming the missing sections"*)
      ok "QBRD.5 the measured #3352 body fails the issue-content contract naming its missing sections" ;;
    *) bad "QBRD.5 the legacy #3352 contract fixture did not run or failed" ;;
  esac
  case "$out" in
    *"ok: QBRD.5 repaired #3352 body passes the issue-content contract"*)
      ok "QBRD.5 a repaired contract-shaped #3352 body passes the contract" ;;
    *) bad "QBRD.5 the repaired #3352 contract fixture did not run or failed" ;;
  esac
  case "$out" in
    *"ok: QBRD.5 open PR #3358 closing #3352 is reported R for the contract gap"*)
      ok "QBRD.5 PR #3358 closing #3352 is reported [R] while the issue body has contract gaps" ;;
    *) bad "QBRD.5 the PR #3358 contract-gap fixture did not run or failed" ;;
  esac
  case "$out" in
    *"ok: QBRD.5 repaired #3352 with one branch passes with no R or P report"*)
      ok "QBRD.5 repaired #3352 with one branch clears the [R] report" ;;
    *) bad "QBRD.5 the repaired #3352/PR #3358 fixture did not run or failed" ;;
  esac
  case "$out" in
    *"ok: plan — Rule R resolves the tranche through pr_contract_issue_gaps"*)
      ok "QBRD.5 Rule R resolves the tranche through pr_contract_issue_gaps" ;;
    *) bad "QBRD.5 Rule R tranche fixture did not run or failed" ;;
  esac
  case "$out" in
    *"ok: plan — Rule R passes the issue-state callable for the produced gate"*)
      ok "QBRD.5 Rule R passes the issue-state callable for the produced gate" ;;
    *) bad "QBRD.5 Rule R produced-gate fixture did not run or failed" ;;
  esac
  tmp5=$(mktemp -d) || exit 2
  trap 'rm -rf "$tmp5"' EXIT
  cat >"$tmp5/legacy3352.md" <<'EOF'
## BDD User Story

**As a** conveyor maintainer
**I want** the three test harnesses to parse under bash 3.2.57
**So that** they run on macOS system bash and in CI without bash 4+

## Acceptance Criteria

### Scenario: t12_acceptance_closure.sh parses under bash 3.2
**Given** the file `scripts/ci/tests/t12_acceptance_closure.sh`
**When** I run `/bin/bash -n scripts/ci/tests/t12_acceptance_closure.sh`
**Then** the command exits with status 0

## INVEST Definition of Ready

- **Independent**: standalone fix

## Definition of Done

| Scenario | Command | Result |
|---|---|---|
| BASH32-T12-PARSE | `/bin/bash -n scripts/ci/tests/t12_acceptance_closure.sh` | Pending |
EOF
  cat >"$tmp5/repaired3352.md" <<'EOF'
## Goal
Make the three test harnesses parse under bash 3.2.57.

## Programme

| Field | Value |
|---|---|
| Tranche | 0 |
| Brief | docs/plans/03-DELIVERY.md |
| ADM phase/plateau | none (no architecture change) |
| Benefits | enabling — the harnesses parse under bash 3.2 |

## References

| Kind | Reference | Resolves at |
|---|---|---|
| Issue | #3352 | main@fb79df18003abbf387153a0df999ce1303783c61 |

## Baseline
- Code: `main@fb79df18003abbf387153a0df999ce1303783c61`, measured 2026-12-22.

## User story
As a conveyor maintainer, I want the three test harnesses to parse under bash 3.2.57, so that they run on macOS system bash and in CI without bash 4+.

## Parts and acceptance criteria

### P1 — t12_acceptance_closure.sh parses under bash 3.2
@verify=BASH32-T12-PARSE
Scenario: t12_acceptance_closure.sh parses under bash 3.2
  Given the file `scripts/ci/tests/t12_acceptance_closure.sh`
  When `/bin/bash -n scripts/ci/tests/t12_acceptance_closure.sh` runs
  Then it exits 0 with no parse errors
Verify: `bash scripts/ci/tests/board.sh BASH32-T12-PARSE`

### P2 — t0_record_manifests.sh parses under bash 3.2
@verify=BASH32-T0-PARSE
Scenario: t0_record_manifests.sh parses under bash 3.2
  Given the file `scripts/ci/tests/t0_record_manifests.sh`
  When `/bin/bash -n scripts/ci/tests/t0_record_manifests.sh` runs
  Then it exits 0 with no parse errors
Verify: `bash scripts/ci/tests/board.sh BASH32-T0-PARSE`

### P3 — t20_record_reconcile.sh parses under bash 3.2
@verify=BASH32-T20-PARSE
Scenario: t20_record_reconcile.sh parses under bash 3.2
  Given the file `scripts/ci/tests/t20_record_reconcile.sh`
  When `/bin/bash -n scripts/ci/tests/t20_record_reconcile.sh` runs
  Then it exits 0 with no parse errors
Verify: `bash scripts/ci/tests/board.sh BASH32-T20-PARSE`

### P4 — the fixed harnesses still execute
@verify=BASH32-RUNTIME
Scenario: the fixed harnesses still execute
  Given the three fixed test harnesses
  When each test script runs on the test data
  Then each exits 0 and produces the expected results
Verify: `bash scripts/ci/tests/board.sh BASH32-RUNTIME`

## Dependencies

| Relation | Issue | Why | State |
|---|---|---|---|
| related | #3352 | this unit | open |

## Definition of ready

- [x] **Independent** — three test harness files; no blocked-by on another unit.
- [x] **Negotiable** — the heredoc-to-variable pattern is fixed; edit placement is settled at delivery.
- [x] **Valuable** — removes the bash 3.2 parse failure measured on macOS system bash.
- [x] **Estimable** — three scripts listed with baseline main@fb79df18003abbf387153a0df999ce1303783c61.
- [x] **Small** — three test harnesses, one branch and one PR for #3352.
- [x] **Testable** — BASH32-T12-PARSE runs `/bin/bash -n` in the fixture matrix.

## Definition of done

| Acceptance scenario | Evidence at completion | Verify: |
|---|---|---|
| BASH32-T12-PARSE | to fill | `bash scripts/ci/tests/board.sh BASH32-T12-PARSE` |
| BASH32-T0-PARSE | to fill | `bash scripts/ci/tests/board.sh BASH32-T0-PARSE` |
| BASH32-T20-PARSE | to fill | `bash scripts/ci/tests/board.sh BASH32-T20-PARSE` |
| BASH32-RUNTIME | to fill | `bash scripts/ci/tests/board.sh BASH32-RUNTIME` |
EOF
  rc=0
  out5=$($B --contract-body "$tmp5/legacy3352.md" --tranche-table "$tranche_fixture" 2>&1) || rc=$?
  if [ "$rc" -eq 1 ] && [[ "$out5" == *"Goal"* ]] && [[ "$out5" == *"Programme"* ]]; then
    ok "QBRD.5 --contract-body refuses the #3352 legacy body and names Goal and Programme"
  else
    bad "QBRD.5 --contract-body on the #3352 legacy body exited $rc: $out5"
  fi
  rc5=0
  out5=$($B --contract-body "$tmp5/repaired3352.md" 2>&1) || rc5=$?
  if [ "$rc5" -eq 1 ] && [[ "$out5" == *"Tranche 0"* ]] && [[ "$out5" == *"--tranche-table"* ]] \
    && [[ "$out5" == *"unreadable"* ]]; then
    ok "QBRD.5 --contract-body without --tranche-table fails closed naming the missing tranche source"
  else
    bad "QBRD.5 --contract-body without a tranche table exited $rc5: $out5"
  fi
  if out5=$($B --contract-body "$tmp5/repaired3352.md" --tranche-table "$tranche_fixture" 2>&1); then
    ok "QBRD.5 --contract-body accepts the repaired #3352 contract body with a tranche table"
  else
    bad "QBRD.5 --contract-body refused the repaired #3352 body with a tranche table: $out5"
  fi
fi

# 1c. `--snapshot` alone enables the governance reports, so it must load ALL issues and PRs
#     (open and closed), never only the open board: a closed unit with unfilled DoD evidence or
#     still `status:claimed` must still be reported (finding 8).
if python3 - <<'PY'
import contextlib
import datetime as dt
import io
import json
import os
import sys
import tempfile
sys.path.insert(0, "scripts/ci")
import board

os.environ.pop("GITHUB_STEP_SUMMARY", None)
now = dt.datetime(2026, 12, 22, 9, 0, tzinfo=dt.timezone.utc)
body = (
    "## Programme\n\n| Field | Value |\n|---|---|\n"
    "| Tranche | 15 |\n| Brief | docs/plans/03-DELIVERY.md |\n"
    "| ADM phase/plateau | none |\n| Benefits | enabling |\n\n"
    "## Definition of done\n\n| Scenario | Evidence | Verify |\n|---|---|---|\n"
    "| `CD.1` | to fill | `bash scripts/ci/tests/x.sh CD.1` |\n"
)
closed = {
    "number": 9501, "title": "closed claimed unit with to-fill DoD",
    "labels": [board.UNIT, "status:claimed"], "created": now,
    "updated": now, "body": body, "state": "CLOSED", "milestone": None, "parent": None,
}
calls = {"all_issues": 0, "all_prs": 0}

def load_all_issues(repo):
    calls["all_issues"] += 1
    return [closed]

def load_all_prs(repo):
    calls["all_prs"] += 1
    return []

def forbidden(*args, **kwargs):
    raise AssertionError("--snapshot loaded only the open board")

board.load_all_issues = load_all_issues
board.load_all_prs = load_all_prs
board.load_issues = forbidden
board.load_prs = forbidden
board.load_branches = lambda: []
board.blocker_states = lambda repo: (lambda number: "missing")
with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as handle:
    json.dump({"generated_at": "2026-12-22T00:00:00Z", "tranches": [],
               "tranche_reviews": [], "tranche_reconciliation": []}, handle)
    snapshot_path = handle.name
saved_argv = sys.argv
sys.argv = ["board.py", "--repo", "owner/repo", "--snapshot", snapshot_path, "--dry-run"]
buf = io.StringIO()
try:
    with contextlib.redirect_stdout(buf):
        rc = board.main()
finally:
    sys.argv = saved_argv
    os.unlink(snapshot_path)
text = buf.getvalue()
assert rc == 0, (rc, text)
assert calls == {"all_issues": 1, "all_prs": 1}, calls
assert "- [G1] #9501 " in text and "- [G2] #9501 " in text, text
assert "- [G3] #9501 " in text, text
PY
then
  ok "1c. --snapshot alone loads all issues and PRs and reports closed-row G1-G3"
else
  bad "1c. --snapshot alone did not load closed issues/PRs"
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
