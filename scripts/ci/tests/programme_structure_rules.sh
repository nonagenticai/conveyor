#!/usr/bin/env bash
# programme_structure_rules.sh — offline fixture matrix for the G1-G12 programme structure
# rules (issue #3398, session 5) in scripts/ci/board.py and scripts/ci/board_repair.py.
#
# It proves the repair planner both directions on fixtures only (no network, no git, no
# live writes): mechanical findings emit exact `gh` commands, evidence/decision findings emit
# decisions and never fabricate, and a repaired board is clean and idempotent.
#
# @verify=GOVSTRUCT.1 closed unit with `to fill`/missing DoD evidence, closed claimed issue and
#                      closed unit without a linked PR are reported; the claimed label is a
#                      mechanical removal, evidence/linked-PR are decisions, repaired is clean
# @verify=GOVSTRUCT.2 open units missing milestone, T-label or rollup parent gain exact commands
# @verify=GOVSTRUCT.3 unit label/milestone contradicting its Programme Tranche row is aligned
# @verify=GOVSTRUCT.4 rollup over 90 children gets a split decision; #784 direct unit/closed
#                      rollup are moved/unlinked; rollup-less tranche gets a create command
# @verify=GOVSTRUCT.5 closed tranche with active projects and reconciliation count contradictions
#                      are report-only decisions with the snapshot-refresh command; clean snapshot
#                      produces no decision
#
# Usage: bash scripts/ci/tests/programme_structure_rules.sh [GOVSTRUCT.1|GOVSTRUCT.2|GOVSTRUCT.3|GOVSTRUCT.4|GOVSTRUCT.5]
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1
only="${1:-all}"
case "$only" in
  all|GOVSTRUCT.1|GOVSTRUCT.2|GOVSTRUCT.3|GOVSTRUCT.4|GOVSTRUCT.5) ;;
  *) echo "usage: bash scripts/ci/tests/programme_structure_rules.sh [GOVSTRUCT.1|GOVSTRUCT.2|GOVSTRUCT.3|GOVSTRUCT.4|GOVSTRUCT.5]" >&2; exit 2 ;;
esac
wants() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

TMP="$(mktemp -d "${TMPDIR:-/tmp}/programme-structure.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

cat > "$TMP/check.py" <<'PY'
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(sys.argv[1])
CASE = sys.argv[2]
TMP = pathlib.Path(sys.argv[3])
REPO = "nonagenticai/conveyor"
NOW = "2026-12-22T09:00:00Z"


def write(name, data):
    path = TMP / f"{CASE}-{name}.json"
    path.write_text(json.dumps(data), encoding="utf-8")
    return path


def run(fixture, tranche_table):
    cmd = [
        sys.executable, "-I", str(ROOT / "scripts/ci/board_repair.py"),
        "--fixture", str(write("fixture", fixture)),
        "--tranche-table", str(write("tranche", tranche_table)),
        "--json",
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode not in (0, 1):
        raise AssertionError(f"board_repair exited {proc.returncode}: {proc.stderr}")
    plan = json.loads(proc.stdout)
    assert proc.returncode == (1 if (plan["repairs"] or plan["decisions"]) else 0), proc.stdout
    return proc.returncode, plan


def repairs(plan, kind=None, issue=None):
    return [
        r for r in plan["repairs"]
        if (kind is None or r["kind"] == kind) and (issue is None or r.get("issue") == issue)
    ]


def decisions(plan, kind=None, issue=None, ref=None):
    return [
        d for d in plan["decisions"]
        if (kind is None or d["kind"] == kind)
        and (issue is None or d.get("issue") == issue)
        and (ref is None or d.get("ref") == ref)
    ]


TRANCHE = {
    "tranches": [
        {"number": 15, "state": "authorised", "authorised_at": "2026-12-15T10:53:46Z"},
        {"number": 16, "state": "planned"},
    ],
    "tranche_reviews": [{"tranche_number": 15, "decision": "continue"}],
    "tranche_reconciliation": [],
}

FILLED = (
    "## Programme\n\n| Field | Value |\n|---|---|\n"
    "| Tranche | 15 |\n| Brief | docs/plans/03-DELIVERY.md |\n"
    "| ADM phase/plateau | none (no architecture change) |\n| Benefits | enabling |\n\n"
    "## Definition of done\n\n| Scenario | Evidence | Verify |\n|---|---|---|\n"
    "| `GS.1` | `bash scripts/ci/tests/x.sh GS.1` passed exit 0 at abc1234 | "
    "`bash scripts/ci/tests/x.sh GS.1` |\n"
)
TO_FILL = (
    "## Programme\n\n| Field | Value |\n|---|---|\n"
    "| Tranche | 15 |\n| Brief | docs/plans/03-DELIVERY.md |\n"
    "| ADM phase/plateau | none (no architecture change) |\n| Benefits | enabling |\n\n"
    "## Definition of done\n\n| Scenario | Evidence | Verify |\n|---|---|---|\n"
    "| `GS.1` | to fill | `bash scripts/ci/tests/x.sh GS.1` |\n"
)


def issue(number, title, labels, body="", state="OPEN", **extra):
    row = {
        "number": number, "title": title, "labels": list(labels), "body": body,
        "state": state, "created_at": "2026-12-01T00:00:00Z",
        "updated_at": NOW,
    }
    row.update(extra)
    return row


def base_fixture(issues, prs=None, snapshot=None):
    fixture = {
        "repo": REPO,
        "now": NOW,
        "governance": True,
        "issues": issues,
        "prs": prs or [],
        "branches": [],
        "blocker_states": {},
    }
    if snapshot is not None:
        fixture["snapshot"] = snapshot
    return fixture


def check_govstruct1():
    issues = [
        issue(9501, "closed claimed unit with to-fill DoD", ["unit", "status:claimed"],
              TO_FILL, state="CLOSED"),
        issue(9502, "closed clean unit", ["unit", "T15"], FILLED, state="CLOSED",
              parent=2415, milestone="T15"),
        issue(2415, "T15 — tranche rollup", ["rollup", "T15"]),
    ]
    prs = [{"number": 9602, "head": "issue/9502-x", "closes": [9502], "state": "MERGED",
            "updated_at": NOW}]
    rc, plan = run(base_fixture(issues, prs), TRANCHE)
    assert rc == 1
    status = repairs(plan, "governance-status", 9501)
    assert len(status) == 1, status
    assert status[0]["action"] == "remove-stale-claim", status[0]
    assert status[0]["commands"][0] == (
        "gh issue edit 9501 --repo nonagenticai/conveyor --remove-label status:claimed"
    ), status[0]
    assert decisions(plan, "governance-dod", 9501), plan["decisions"]
    assert decisions(plan, "governance-closure", 9501), plan["decisions"]
    assert not repairs(plan, issue=9502), "the linked, evidenced closed unit must stay clean"
    assert not decisions(plan, issue=9502), plan["decisions"]
    # Decisions carry exact reopen commands and never invent DoD evidence.
    dod = decisions(plan, "governance-dod", 9501)[0]
    reopen = dod["options"][0]
    assert reopen["action"] == "reopen-closed-unit", reopen
    assert "gh issue reopen 9501 --repo nonagenticai/conveyor" in reopen["commands"], reopen
    assert "to fill" in dod["question"], dod

    repaired = [
        issue(9501, "reopened delivered unit", ["unit", "status:ready"], FILLED,
              state="CLOSED", milestone="T15", parent=2415),
        issue(9502, "closed clean unit", ["unit", "T15"], FILLED, state="CLOSED",
              milestone="T15", parent=2415),
        issue(2415, "T15 — tranche rollup", ["rollup", "T15"]),
        issue(2447, "T16 — tranche rollup", ["rollup", "T16"]),
    ]
    prs_after = [
        {"number": 9601, "head": "issue/9501-x", "closes": [9501], "state": "MERGED",
         "updated_at": NOW},
        {"number": 9602, "head": "issue/9502-x", "closes": [9502], "state": "MERGED",
         "updated_at": NOW},
    ]
    rc2, plan2 = run(base_fixture(repaired, prs_after), TRANCHE)
    assert rc2 == 0 and plan2["repairs"] == [] and plan2["decisions"] == [], plan2


def check_govstruct2():
    issues = [
        issue(9510, "bare open unit", ["unit"], FILLED),
        issue(2415, "T15 — tranche rollup", ["rollup", "T15"]),
    ]
    rc, plan = run(base_fixture(issues), TRANCHE)
    assert rc == 1
    milestone = repairs(plan, "governance-milestone", 9510)
    label = repairs(plan, "governance-label", 9510)
    parent = repairs(plan, "governance-parent", 9510)
    assert len(milestone) == 1 and "gh issue edit 9510 --repo nonagenticai/conveyor --milestone T15" in milestone[0]["commands"][0], milestone
    assert len(label) == 1 and "gh issue edit 9510 --repo nonagenticai/conveyor --add-label T15" in label[0]["commands"][0], label
    assert len(parent) == 1, parent
    assert "repos/nonagenticai/conveyor/issues/2415/sub_issues" in parent[0]["commands"][0], parent
    assert "-F sub_issue_id=$(gh api repos/nonagenticai/conveyor/issues/9510 --jq .id)" in parent[0]["commands"][0], parent

    fixed = [
        issue(9510, "completed open unit", ["unit", "T15", "status:ready"], FILLED,
              milestone="T15", parent=2415),
        issue(2415, "T15 — tranche rollup", ["rollup", "T15"]),
        issue(2447, "T16 — tranche rollup", ["rollup", "T16"]),
    ]
    rc2, plan2 = run(base_fixture(fixed), TRANCHE)
    assert rc2 == 0 and plan2["repairs"] == [] and plan2["decisions"] == [], plan2

    # T0 is a valid tranche, not a falsy absence (finding 5): the Programme `Tranche` row of
    # `0` derives tranche 0 and every command names T0 / the open T0 rollup.
    tranche_zero = {
        "tranches": [{"number": 0, "state": "authorised", "authorised_at": "2026-12-15T10:53:46Z"}],
        "tranche_reviews": [{"tranche_number": 0, "decision": "continue"}],
        "tranche_reconciliation": [],
    }
    zero_body = TO_FILL.replace(
        "| Tranche | 15 |", "| Tranche | `0` — T0 programme board tooling |"
    )
    zero_issues = [
        issue(9530, "T0 programme unit", ["unit"], zero_body),
        issue(1285, "T0 — tranche rollup", ["rollup", "T0"]),
    ]
    rc0, plan0 = run(base_fixture(zero_issues), tranche_zero)
    assert rc0 == 1
    m0 = repairs(plan0, "governance-milestone", 9530)
    l0 = repairs(plan0, "governance-label", 9530)
    p0 = repairs(plan0, "governance-parent", 9530)
    assert len(m0) == 1 and "--milestone T0" in m0[0]["commands"][0], m0
    assert len(l0) == 1 and "--add-label T0" in l0[0]["commands"][0], l0
    assert len(p0) == 1 and "issues/1285/sub_issues" in p0[0]["commands"][0], p0
    assert not decisions(plan0, "governance-rollup-less", ref="T0"), plan0["decisions"]
    fixed_zero = [
        issue(9530, "T0 done", ["unit", "T0", "status:ready"], zero_body,
              milestone="T0", parent=1285),
        issue(1285, "T0 — tranche rollup", ["rollup", "T0"]),
    ]
    rc0b, plan0b = run(base_fixture(fixed_zero), tranche_zero)
    assert rc0b == 0 and plan0b["repairs"] == [] and plan0b["decisions"] == [], plan0b

    # G6 requires the parent to be an OPEN rollup issue, not merely any parent.
    wrong_parent_issues = [
        issue(9515, "non-rollup parent", ["unit", "T15", "status:ready"], FILLED,
              milestone="T15", parent=9999),
        issue(9999, "ordinary issue", []),
        issue(2415, "T15 — tranche rollup", ["rollup", "T15"]),
        issue(2447, "T16 — tranche rollup", ["rollup", "T16"]),
    ]
    rcp, planp = run(base_fixture(wrong_parent_issues), TRANCHE)
    assert rcp == 1
    wp = repairs(planp, "governance-parent", 9515)
    assert len(wp) == 1 and "issues/2415/sub_issues" in wp[0]["commands"][0], wp


def check_govstruct3():
    issues = [
        issue(9511, "mislabelled T9 unit", ["unit", "T9"], FILLED,
              milestone="T9", parent=2415),
        issue(2415, "T15 — tranche rollup", ["rollup", "T15"]),
    ]
    rc, plan = run(base_fixture(issues), TRANCHE)
    assert rc == 1
    fix = repairs(plan, "governance-tranche-label", 9511)
    assert len(fix) == 1, fix
    cmd = fix[0]["commands"][0]
    assert "--remove-label T9" in cmd and "--add-label T15" in cmd and "--milestone T15" in cmd, cmd
    # T18/T20 are project keys (owner decision D4): a contradiction naming them is a decision
    # with the alignment command as an option, never a mechanical remap to T4/T10.
    project_key_unit = issue(9513, "T20 project-key unit", ["unit", "T20"], FILLED,
                             milestone="T10", parent=2415)
    trc, tplan = run(base_fixture([
        project_key_unit,
        issue(2415, "T15 — tranche rollup", ["rollup", "T15"]),
        issue(2447, "T16 — tranche rollup", ["rollup", "T16"]),
    ]), TRANCHE)
    assert trc == 1
    assert not repairs(tplan, "governance-tranche-label", 9513), tplan["repairs"]
    tdec = decisions(tplan, "governance-tranche-label", 9513)
    assert len(tdec) == 1 and "extension tranche" in tdec[0]["question"], tplan["decisions"]
    assert "--remove-label T20" in tdec[0]["options"][0]["commands"][0], tdec[0]

    # A milestone that names no tranche milestone ("Sprint 1") is reported and aligned, never
    # silently accepted (finding 7).
    sprint_unit = issue(9514, "Sprint milestone unit", ["unit", "T15"], FILLED,
                        milestone="Sprint 1", parent=2415)
    src, splan = run(base_fixture([
        sprint_unit,
        issue(2415, "T15 — tranche rollup", ["rollup", "T15"]),
        issue(2447, "T16 — tranche rollup", ["rollup", "T16"]),
    ]), TRANCHE)
    assert src == 1
    sfix = repairs(splan, "governance-tranche-label", 9514)
    assert len(sfix) == 1 and "--milestone T15" in sfix[0]["commands"][0], sfix
    assert "Sprint 1" in sfix[0]["why"], sfix
    assert repairs(splan, "governance-milestone", 9514), splan["repairs"]

    fixed = [
        issue(9511, "aligned unit", ["unit", "T15", "status:ready"], FILLED,
              milestone="T15", parent=2415),
        issue(2415, "T15 — tranche rollup", ["rollup", "T15"]),
        issue(2447, "T16 — tranche rollup", ["rollup", "T16"]),
    ]
    rc2, plan2 = run(base_fixture(fixed), TRANCHE)
    assert rc2 == 0 and plan2["repairs"] == [] and plan2["decisions"] == [], plan2


def check_govstruct4():
    issues = [
        issue(1290, "Programme backlog (rollup)", ["rollup"],
              children=list(range(10001, 10092))),
        issue(9520, "direct unit under 784", ["unit", "T15"], FILLED,
              milestone="T15", parent=784),
        issue(3384, "T0 — closed archive", ["rollup"], state="CLOSED", parent=784),
        issue(2415, "T15 — tranche rollup", ["rollup", "T15"]),
    ]
    rc, plan = run(base_fixture(issues), TRANCHE)
    assert rc == 1
    split = decisions(plan, "governance-rollup", 1290)
    assert len(split) == 1, plan["decisions"]
    cmds = split[0]["options"][0]["commands"]
    assert any("gh api -X POST" in c and "labels[]=rollup" in c for c in cmds), cmds
    assert any("sub_issues" in c and "10091" in c for c in cmds), cmds
    move = repairs(plan, "governance-hierarchy", 9520)
    assert len(move) == 1 and move[0]["action"] == "move-unit-to-rollup", move
    assert "issues/2415/sub_issues" in move[0]["commands"][0], move[0]
    assert "issues/784/sub_issue" in move[0]["commands"][1], move[0]
    unlink = repairs(plan, "governance-hierarchy", 3384)
    assert len(unlink) == 1 and unlink[0]["action"] == "unlink-closed-rollup", unlink
    assert "issues/784/sub_issue" in unlink[0]["commands"][0], unlink[0]
    rollup_less = decisions(plan, "governance-rollup-less", ref="T16")
    assert len(rollup_less) == 1, plan["decisions"]
    rcmd = rollup_less[0]["options"][0]["commands"]
    assert any("labels[]=T16" in c for c in rcmd), rcmd
    assert any("issues/784/sub_issues" in c for c in rcmd), rcmd

    fixed = [
        issue(1290, "Programme backlog (rollup)", ["rollup"],
              children=list(range(10001, 10091))),
        issue(9520, "moved unit", ["unit", "T15", "status:ready"], FILLED,
              milestone="T15", parent=2415),
        issue(3384, "T0 — closed archive", ["rollup"], state="CLOSED"),
        issue(2415, "T15 — tranche rollup", ["rollup", "T15"]),
        issue(2447, "T16 — tranche rollup", ["rollup", "T16"]),
    ]
    rc2, plan2 = run(base_fixture(fixed), TRANCHE)
    assert rc2 == 0 and plan2["repairs"] == [] and plan2["decisions"] == [], plan2

    # A closed tranche whose rollup is closed with it (T13 + #1287) is not rollup-less
    # (finding 6): G10 accepts a rollup in any state for a closed tranche.
    closed_table = {
        "tranches": [{"number": 13, "state": "closed"}],
        "tranche_reviews": [],
        "tranche_reconciliation": [],
    }
    closed_snapshot = {
        "generated_at": "2026-12-21T08:18:20Z",
        "tranches": [{"number": 13, "state": "closed"}],
        "tranche_reviews": [],
        "tranche_reconciliation": [
            {"number": 13, "declared_state": "closed",
             "projects": {"closed": 2, "active": 0, "draft": 0, "paused": 0,
                          "archived": 0, "total": 2}},
        ],
    }
    closed_issues = [
        issue(1287, "T13 — tranche rollup", ["rollup", "T13"], state="CLOSED"),
    ]
    rcc, planc = run(base_fixture(closed_issues, snapshot=closed_snapshot), closed_table)
    assert rcc == 0 and planc["repairs"] == [] and planc["decisions"] == [], planc


def check_govstruct5():
    snapshot = {
        "generated_at": "2026-12-21T08:18:20Z",
        "tranches": [
            {"number": 14, "state": "closed"},
            {"number": 15, "state": "authorised"},
        ],
        "tranche_reviews": [],
        "tranche_reconciliation": [
            {"number": 14, "declared_state": "closed",
             "projects": {"closed": 1, "active": 5, "draft": 0, "paused": 1,
                          "archived": 0, "total": 6}},
            {"number": 15, "declared_state": "authorised",
             "projects": {"closed": 0, "active": 0, "draft": 0, "paused": 0,
                          "archived": 0, "total": 0}},
        ],
    }
    issues = [
        issue(2400, "T14 rollup", ["rollup", "T14"]),
        issue(2415, "T15 rollup", ["rollup", "T15"]),
        issue(2447, "T16 rollup", ["rollup", "T16"]),
    ]
    rc, plan = run(base_fixture(issues, snapshot=snapshot), TRANCHE)
    assert rc == 1
    tranche = decisions(plan, "governance-tranche", ref="T14")
    assert len(tranche) == 1 and "5 active" in tranche[0]["question"], plan["decisions"]
    recon = decisions(plan, "governance-reconciliation", ref="T14")
    assert len(recon) == 1 and "sum to 7" in recon[0]["question"], plan["decisions"]
    refresh = recon[0]["options"][0]["commands"][0]
    assert refresh.startswith("gh workflow run design-pack-publish.yml --repo nonagenticai/conveyor"), refresh

    clean = {
        "generated_at": "2026-12-22T00:00:00Z",
        "tranches": [
            {"number": 14, "state": "authorised"},
            {"number": 15, "state": "authorised"},
        ],
        "tranche_reviews": [],
        "tranche_reconciliation": [
            {"number": 14, "declared_state": "authorised",
             "projects": {"closed": 1, "active": 5, "draft": 0, "paused": 1,
                          "archived": 0, "total": 7}},
            {"number": 15, "declared_state": "authorised",
             "projects": {"closed": 0, "active": 0, "draft": 0, "paused": 0,
                          "archived": 0, "total": 0}},
        ],
    }
    rc2, plan2 = run(base_fixture(issues, snapshot=clean), TRANCHE)
    assert rc2 == 0 and plan2["repairs"] == [] and plan2["decisions"] == [], plan2


CASES = {
    "GOVSTRUCT.1": check_govstruct1,
    "GOVSTRUCT.2": check_govstruct2,
    "GOVSTRUCT.3": check_govstruct3,
    "GOVSTRUCT.4": check_govstruct4,
    "GOVSTRUCT.5": check_govstruct5,
}
if CASE == "all":
    for name, fn in CASES.items():
        fn()
else:
    CASES[CASE]()
PY

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
fail=0

run_case() { # id description
  local id="$1" desc="$2" out
  if ! wants "$id"; then return 0; fi
  if out=$(python3 -I "$TMP/check.py" "$ROOT" "$id" "$TMP" 2>&1); then
    ok "$id $desc"
  else
    bad "$id $out"
  fi
}

# @verify=GOVSTRUCT.1
run_case GOVSTRUCT.1 "closed claimed unit / to-fill DoD / missing PR produce exact commands and decisions; repaired is clean"
# @verify=GOVSTRUCT.2
run_case GOVSTRUCT.2 "open unit missing milestone, T-label and rollup parent gains exact gh commands; repaired is clean"
# @verify=GOVSTRUCT.3
run_case GOVSTRUCT.3 "label/milestone contradicting Programme Tranche is aligned with exact gh edit; repaired is clean"
# @verify=GOVSTRUCT.4
run_case GOVSTRUCT.4 "rollup over 90, #784 direct unit/closed rollup and rollup-less tranche emit exact split/move/unlink/create commands; repaired is clean"
# @verify=GOVSTRUCT.5
run_case GOVSTRUCT.5 "closed tranche with active projects and reconciliation contradiction are report-only decisions with snapshot-refresh command; clean snapshot is clean"

exit "$fail"
