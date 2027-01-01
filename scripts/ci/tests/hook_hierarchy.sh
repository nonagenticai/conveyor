#!/usr/bin/env bash
# Offline harness for the ADR 0044 hierarchical branch/merge repo hooks (issue #4194).
#
# Pure and offline: drives the four PreToolUse hooks through their `decide()` functions with
# temp fixtures and documented env pins (no network, no GitHub, no live programme record).
#
# @verify=HBM.1 a work package gets no PR of its own, on any base
# @verify=HBM.2 project and tranche roll-up PRs carry their Rolls-up marker and target their parent
# @verify=HBM.3 a task branch is refused and the legacy issue branch still targets main
# @verify=HBM.4 squash is allowed on a roll-up base and denied on main
# @verify=HBM.5 draft creation and delete-branch stay denied on every base
# @verify=HBM.6 a roll-up branch is admitted by the record or an existing branch and refused otherwise
# @verify=HBM.7 roll-up branches are excluded from the WIP lane count
# @verify=HBM.8 the docs and skills state the hierarchy, the roll-up markers and the new refusals
set -uo pipefail
root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "hook_hierarchy.sh: not inside a git work tree" >&2
  exit 2
}
cd "$root" || exit 2

only="${1:-all}"
case "$only" in
  all|HBM.1|HBM.2|HBM.3|HBM.4|HBM.5|HBM.6|HBM.7|HBM.8) ;;
  *) echo "hook_hierarchy.sh: unknown scenario $only (want HBM.1..HBM.8 or all)" >&2; exit 2 ;;
esac

python3 -I - "$root" "$only" <<'PY'
from __future__ import annotations

import importlib.util
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = os.path.abspath(sys.argv[1])
ONLY = sys.argv[2]
HOOKS = os.path.join(ROOT, ".claude", "hooks")


def load(name: str, filename: str):
    path = os.path.join(HOOKS, filename)
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec and spec.loader, f"cannot load {path}"
    mod = importlib.util.module_from_spec(spec)
    # Register before exec: Python 3.14 dataclasses look the module up in sys.modules.
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


pr_guard = load("hbm_pr", "block-unissued-pr.py")
flags_guard = load("hbm_flags", "block-pr-flags.py")
lane_guard = load("hbm_lane", "block-over-cap-lane.py")
unready_guard = load("hbm_unready", "block-unready-claim.py")

# The four delivery-contract headings `scripts/ci/pr_contract.py` reads.
COMPLETE_BODY = (
    "Closes #39\n\n"
    "## User story\n"
    "As a delivery session, I want the gate to refuse, so that the queue stays green.\n\n"
    "## Acceptance criteria\n"
    "```gherkin\nFeature: a judged body\n```\n\n"
    "## Definition of ready\n"
    "- [x] **Independent** - one file\n\n"
    "## Definition of done\n"
    "| Scenario | Evidence |\n|---|---|\n"
)

# The programme record fixture: tranche 0 has no dependency (active), tranche 2 depends on the
# planned tranches 0 and 1 (so its order gaps are open); project T0 is in tranche 0 (ready) and
# project UNKNOWN is not in the record.
RECORD = {
    "tranches": [
        {"number": 0, "name": "Tranche 0", "state": "planned", "depends_on_tranches": []},
        {"number": 1, "name": "Tranche 1", "state": "planned", "depends_on_tranches": [0]},
        {"number": 2, "name": "Tranche 2", "state": "planned", "depends_on_tranches": [0, 1]},
    ],
    "projects": [
        {"id": "p0", "key": "ZZT0", "status": "active", "tranche": 0},
        {"id": "p2", "key": "T2", "status": "active", "tranche": 2},
    ],
    "wbs_nodes": [],
    "wbs_dependencies": [],
    "dependencies": {"edges": []},
}

failures = 0
results: list[tuple[str, bool, str]] = []


def check(scenario: str, label: str, ok: bool, detail: str = "") -> bool:
    results.append((scenario, ok, f"{label}: {detail}" if detail else label))
    return ok


def decide_allow(mod, command: str, cwd: str = ROOT) -> tuple[bool, str]:
    return mod.decide(command, cwd)


def env_scope(**values):
    saved = {key: os.environ.get(key) for key in values}

    class _Scope:
        def __enter__(self):
            for key, value in values.items():
                if value is None:
                    os.environ.pop(key, None)
                else:
                    os.environ[key] = value
            return self

        def __exit__(self, *exc):
            for key, value in saved.items():
                if value is None:
                    os.environ.pop(key, None)
                else:
                    os.environ[key] = value

    return _Scope()


def scenario_hbm1() -> bool:
    ok = True
    # The work-package anchor fixture (ADR 0043): issue #39 is a `work-package` anchor for
    # project T1 whose wp8 matches the wp/T1-11111111-smoke branch, so the wp/ head's anchor
    # check passes without calling `gh`.
    anchor_pin = json.dumps(
        {
            "39": {
                "labels": ["work-package", "T1", "wp:11111111-0000-0000-0000-000000000000"],
                "state": "OPEN",
            }
        }
    )
    with env_scope(CONVEYOR_PR_GATE=None, CONVEYOR_PR_ISSUES_JSON=anchor_pin):
        for label, base in (("its project", "--base project/T1"), ("main", "--base main"), ("the default base", ""), ("another project", "--base project/T2")):
            allowed, why = decide_allow(
                pr_guard, f"gh pr create --head wp/T1-11111111-smoke {base} --body '{COMPLETE_BODY}'"
            )
            ok &= check("HBM.1", f"wp PR to {label} refused", (not allowed) and "package_pr_retired" in why and "project/T1" in why, why[:80])
    # A project has one PR (ADR 0044). A transitional issue/<anchor> lane of T1
    # is refused when T1 already has its open PR.
    with env_scope(
        CONVEYOR_PR_GATE=None,
        CONVEYOR_PR_ISSUES_JSON=anchor_pin,
        CONVEYOR_PR_OPEN_PRS_JSON=json.dumps([{"number": 71, "head_ref": "project/T1"}]),
    ):
        allowed, why = decide_allow(
            pr_guard, f"gh pr create --head issue/39-x --base main --body '{COMPLETE_BODY}'"
        )
        ok &= check("HBM.1", "second project PR via anchor refused", (not allowed) and "duplicate_work_package_pr" in why, why[:80])
    return all([urgent_repairs(), listed_work(), ok])


def listed_work() -> bool:
    """Work on the one-time list (`route_once.json`) is not its project's one PR (@verify=PRROUTE.8)."""
    ok = True
    rows = json.loads(Path("scripts/ci/route_once.json").read_text())["entries"]
    listed, other = [row["issues"][0] for row in rows if row["ruling"] and len(row["issues"]) == 1 and not row.get("claims")][:2]
    labels = {"labels": ["unit", "ALPHA"], "state": "OPEN", "body": ""}

    def said(label, want, number, row, body=None):
        nonlocal ok
        with env_scope(CONVEYOR_PR_GATE=None, CONVEYOR_PR_ISSUES_JSON=json.dumps({str(n): labels for n in (listed, other, 39, 40)}),
                       CONVEYOR_PR_OPEN_PRS_JSON=json.dumps([{"number": 71, "base_ref": "main", **row}])):
            allowed, why = decide_allow(pr_guard, f"gh pr create --head issue/{number}-x --base main --body '{body or COMPLETE_BODY.replace('#39', f'#{number}')}'")
        ok &= check("HBM.1", label, allowed if want else not allowed and "duplicate_work_package_pr" in why, why[:160])

    # After the end of the list this case reads as an ordinary PR, so it is asked only while the list runs.
    import datetime as clock
    data = json.loads(Path("scripts/ci/route_once.json").read_text())
    runs = clock.datetime.now(clock.timezone.utc) < clock.datetime.fromisoformat(data["until"])
    project = {"head_ref": "project/ALPHA", "base_ref": "tranche/2-x"}
    said("listed work beside the project PR", runs, listed, project)
    said("listed work beside other listed work", runs, listed, {"head_ref": f"issue/{other}-y", "body": f"Closes #{other}"})
    said("a second PR for the same listed work is refused", False, listed, {"head_ref": f"issue/{listed}-y", "body": f"Closes #{listed}"})
    said("listed work that closes more is refused", False, listed, project, body=COMPLETE_BODY.replace("#39", f"#{listed}") + "\nCloses #40")
    said("an ordinary PR beside the project PR is refused", False, 39, project)
    return ok


def urgent_repairs() -> bool:
    """An urgent repair to main waits for no project PR (pr_route.py); CI judges the reviewer's comment."""
    ok = True
    why_line = "Urgent-fix: the login page answers 500 for every tenant"
    link = "https://github.com/nonagenticai/conveyor/issues/39#issuecomment-900"
    full = COMPLETE_BODY + f"\n{why_line}\nMade-by: conveyor-contributor, session 9f8e7d6c\nUrgent-review: {'a' * 40} {link}\n\n## Undo\nRevert the merge commit; no data changes.\n"

    def said(label, word, body=full, issue=why_line, head="issue/39-x", base="main", row=None, other_issue=None):
        nonlocal ok
        issues = {"39": {"labels": ["unit", "ALPHA"], "state": "OPEN", "body": issue},
                  "40": {"labels": ["unit", "ALPHA"], "state": "OPEN", "body": other_issue or ""}}
        with tempfile.TemporaryDirectory() as folder:
            log = Path(folder) / "urgent.log"
            with env_scope(CONVEYOR_PR_GATE=None, CONVEYOR_PR_ISSUES_JSON=json.dumps(issues), URGENT_FIX_AUDIT_LOG=str(log),
                           CONVEYOR_PR_OPEN_PRS_JSON=json.dumps([row or {"number": 71, "head_ref": "project/ALPHA", "base_ref": "tranche/2-x"}])):
                allowed, why = decide_allow(pr_guard, f"gh pr create --head {head} --base {base} --body '{body}'")
            logged = log.read_text() if log.exists() else ""
        good = allowed and "#39" in logged and "not yet checked" in logged and "never checked: whether the reviewer is independent" in logged if word is None else not allowed and word in why and not logged
        ok &= check("HBM.1", label, good, f"{why[:120]} | {logged}")

    dup = "duplicate_work_package_pr"
    said("a repair beside the project PR is allowed and logged", None)
    said("without the line it is refused", dup, body=full.replace(why_line, ""))
    said("with the line only in the PR it is refused", dup, issue="")
    said("with another reason in the issue it is refused", dup, issue=why_line + " again")
    said("without the undo it is refused", "## Undo", body=full.replace("## Undo", "## Notes"))
    said("without its maker it is refused", "Made-by", body=full.replace("Made-by:", "Made by"))
    said("with a short commit id it is refused", "Urgent-review", body=full.replace("a" * 40, "a" * 10))
    said("a project PR never qualifies", dup, head="project/ALPHA", base="tranche/2-x", body="Rolls-up: project ALPHA\n" + full)
    repair = {"number": 72, "head_ref": "issue/40-y", "base_ref": "main", "body": full.replace("#39", "#40")}
    said("a repair beside a repair of another issue is allowed", None, row=repair, other_issue=why_line)
    said("two PRs for one issue are refused", dup, row={**repair, "head_ref": "issue/39-y", "body": full})
    with env_scope(CONVEYOR_PR_GATE=None, CONVEYOR_PR_ISSUES_JSON=json.dumps({"40": {"labels": ["unit", "ALPHA"], "state": "OPEN", "body": why_line}}),
                   CONVEYOR_PR_OPEN_PRS_JSON=json.dumps([repair])):
        allowed, why = decide_allow(pr_guard, "gh pr create --head project/ALPHA --base tranche/2-tranche-2 --body 'Rolls-up: project ALPHA'")
    ok &= check("HBM.2", "the project PR beside a repair is allowed", allowed, why)
    return ok


def scenario_hbm2() -> bool:
    ok = True
    # Offline: pin the open-PR list empty so the one-project-one-PR lookup never calls `gh`.
    with env_scope(CONVEYOR_PR_GATE=None, CONVEYOR_PR_OPEN_PRS_JSON="[]"):
        allowed, why = decide_allow(
            pr_guard,
            "gh pr create --head project/T1 --base tranche/2-tranche-2 --body 'Rolls-up: project T1'",
        )
        ok &= check("HBM.2", "project->tranche allow", allowed, why)
        allowed, why = decide_allow(
            pr_guard,
            "gh pr create --head project/T1 --base tranche/2-tranche-2 --body 'Closes #1'",
        )
        ok &= check("HBM.2", "project roll-up missing marker refused", (not allowed) and "rollup_marker_missing" in why, why[:80])
        allowed, why = decide_allow(
            pr_guard,
            "gh pr create --head project/T1 --base tranche/2-tranche-2 --body 'Rolls-up: project T2'",
        )
        ok &= check("HBM.2", "project roll-up mismatched marker refused", (not allowed) and "rollup_marker_missing" in why, why[:80])
        allowed, why = decide_allow(
            pr_guard,
            "gh pr create --head project/T1 --base main --body 'Rolls-up: project T1'",
        )
        ok &= check("HBM.2", "project->main refused wrong_base", (not allowed) and "wrong_base" in why, why[:80])
        allowed, why = decide_allow(
            pr_guard,
            "gh pr create --head tranche/2-tranche-2 --base main --body 'Rolls-up: tranche 2'",
        )
        ok &= check("HBM.2", "tranche->main allow", allowed, why)
        allowed, why = decide_allow(
            pr_guard,
            "gh pr create --head tranche/2-tranche-2 --base main --body 'Rolls-up: tranche 3'",
        )
        ok &= check("HBM.2", "tranche roll-up mismatched marker refused", (not allowed) and "rollup_marker_missing" in why, why[:80])
        allowed, why = decide_allow(
            pr_guard,
            "gh pr create --head tranche/2-tranche-2 --base main --body 'nothing'",
        )
        ok &= check("HBM.2", "tranche roll-up missing marker refused", (not allowed) and "rollup_marker_missing" in why, why[:80])
        allowed, why = decide_allow(
            pr_guard,
            "gh pr create --head tranche/2-tranche-2 --base project/T1 --body 'Rolls-up: tranche 2'",
        )
        ok &= check("HBM.2", "tranche->project refused wrong_base", (not allowed) and "wrong_base" in why, why[:80])
    # A project has one PR (ADR 0044). A sibling wp PR or a second project/<KEY>
    # PR of the same project is refused; another project's open PR does not collide.
    with env_scope(
        CONVEYOR_PR_GATE=None,
        CONVEYOR_PR_OPEN_PRS_JSON=json.dumps([{"number": 72, "head_ref": "wp/T1-22222222-other"}]),
    ):
        allowed, why = decide_allow(
            pr_guard,
            "gh pr create --head project/T1 --base tranche/2-tranche-2 --body 'Rolls-up: project T1'",
        )
        ok &= check("HBM.2", "project PR when sibling wp PR open refused", (not allowed) and "duplicate_work_package_pr" in why, why[:80])
    with env_scope(
        CONVEYOR_PR_GATE=None,
        CONVEYOR_PR_OPEN_PRS_JSON=json.dumps([{"number": 73, "head_ref": "project/T1"}]),
    ):
        allowed, why = decide_allow(
            pr_guard,
            "gh pr create --head project/T1 --base tranche/2-tranche-2 --body 'Rolls-up: project T1'",
        )
        ok &= check("HBM.2", "second project/<KEY> PR refused", (not allowed) and "duplicate_work_package_pr" in why, why[:80])
    with env_scope(
        CONVEYOR_PR_GATE=None,
        CONVEYOR_PR_OPEN_PRS_JSON=json.dumps([{"number": 74, "head_ref": "project/T0"}]),
    ):
        allowed, why = decide_allow(
            pr_guard,
            "gh pr create --head project/T1 --base tranche/2-tranche-2 --body 'Rolls-up: project T1'",
        )
        ok &= check("HBM.2", "project PR with another project open allowed", allowed, why)
    return ok


def scenario_hbm3() -> bool:
    ok = True
    # Issue #39 is a legacy unit issue (not a `task` issue), so the legacy issue/<n>-* head is
    # judged on the hierarchy target alone and the lookup never calls `gh`.
    legacy_pin = json.dumps({"39": {"labels": ["unit"], "state": "OPEN"}})
    with env_scope(CONVEYOR_PR_GATE=None, CONVEYOR_PR_ISSUES_JSON=legacy_pin):
        allowed, why = decide_allow(
            pr_guard,
            f"gh pr create --head task/do-a-thing --base project/T1 --body '{COMPLETE_BODY}'",
        )
        ok &= check("HBM.3", "task branch refused", (not allowed) and "task_branch_forbidden" in why, why[:80])
        allowed, why = decide_allow(
            pr_guard,
            f"gh pr create --head tasks/another --base main --body '{COMPLETE_BODY}'",
        )
        ok &= check("HBM.3", "tasks/ branch refused", (not allowed) and "task_branch_forbidden" in why, why[:80])
        allowed, why = decide_allow(
            pr_guard, f"gh pr create --head issue/39-x --base main --body '{COMPLETE_BODY}'"
        )
        ok &= check("HBM.3", "legacy issue->main allow", allowed, why)
        allowed, why = decide_allow(
            pr_guard, f"gh pr create --head issue/39-x --base project/T1 --body '{COMPLETE_BODY}'"
        )
        ok &= check("HBM.3", "legacy issue->project refused wrong_base", (not allowed) and "wrong_base" in why, why[:80])
        allowed, why = decide_allow(
            pr_guard, "gh pr create --head lane/x --base main --body 'Closes #1'"
        )
        ok &= check("HBM.3", "unknown shape refused", not allowed, why[:80])
    return ok


def scenario_hbm4() -> bool:
    ok = True
    real_queue = flags_guard._QUEUE_GUARD
    # The queue arming guard shells out to queue_latency.py (which calls gh); stub it to refuse
    # so the test also proves a non-main-base squash skips the main-only queue guard.
    flags_guard._QUEUE_GUARD = lambda command, cwd, repo_root: (False, "queue guard refused (stub)")
    try:
        with env_scope(CONVEYOR_PR_BASE_JSON=json.dumps({"123": "project/T1", "124": "tranche/2-tranche-2", "125": "main"})):
            allowed, why = decide_allow(flags_guard, "gh pr merge 123 --squash")
            ok &= check("HBM.4", "squash on project base allowed", allowed, why)
            allowed, why = decide_allow(flags_guard, "gh pr merge 124 -s")
            ok &= check("HBM.4", "squash on tranche base allowed", allowed, why)
            allowed, why = decide_allow(flags_guard, "gh pr merge 125 --squash")
            ok &= check("HBM.4", "squash on main base refused", (not allowed) and "main" in why, why[:80])
            # The lower-level merge skipped the (stubbed, refusing) main queue guard.
            allowed, why = decide_allow(flags_guard, "gh pr merge 123 --squash --auto")
            ok &= check("HBM.4", "roll-up squash skips queue guard", allowed, why)
        # An unresolved base keeps the main rule.
        with env_scope(CONVEYOR_PR_BASE_JSON="{}"):
            allowed, why = decide_allow(flags_guard, "gh pr merge 123 --squash")
            ok &= check("HBM.4", "unresolved base keeps main rule", not allowed, why[:80])
    finally:
        flags_guard._QUEUE_GUARD = real_queue
    return ok


def scenario_hbm5() -> bool:
    ok = True
    real_queue = flags_guard._QUEUE_GUARD
    flags_guard._QUEUE_GUARD = lambda command, cwd, repo_root: (True, "stub")
    try:
        with env_scope(CONVEYOR_PR_BASE_JSON=json.dumps({"123": "project/T1", "125": "main"})):
            allowed, why = decide_allow(flags_guard, "gh pr create --head issue/39-x --draft --body 'x'")
            ok &= check("HBM.5", "draft create refused", (not allowed) and "--draft" in why, why[:80])
            allowed, why = decide_allow(flags_guard, "gh pr create -d")
            ok &= check("HBM.5", "draft short refused", not allowed, why[:80])
            allowed, why = decide_allow(flags_guard, "gh pr merge 123 --squash --delete-branch")
            ok &= check("HBM.5", "delete-branch on project base refused", (not allowed) and "--delete-branch" in why, why[:80])
            allowed, why = decide_allow(flags_guard, "gh pr merge 125 --delete-branch")
            ok &= check("HBM.5", "delete-branch on main base refused", (not allowed) and "--delete-branch" in why, why[:80])
    finally:
        flags_guard._QUEUE_GUARD = real_queue
    return ok


def scenario_hbm6() -> bool:
    ok = True
    with env_scope(
        ROLLUP_RECORD_JSON=json.dumps(RECORD),
        ROLLUP_RECORD_PATH=None,
        DOR_VERDICT_JSON=None,
        DOR_OVERRIDE_LOG=os.path.join(ROOT, ".git", "hbm-dor-overrides.log"),
    ):
        allowed, why = decide_allow(unready_guard, "git switch -c project/ZZT0")
        ok &= check("HBM.6", "project T0 admitted by record", allowed and "admits" in why, why)
        allowed, why = decide_allow(unready_guard, "git switch -c tranche/0-zzfixture")
        ok &= check("HBM.6", "tranche 0 admitted by record", allowed and "admits" in why, why)
        allowed, why = decide_allow(unready_guard, "git switch -c tranche/2-zzfixture")
        ok &= check("HBM.6", "tranche 2 refused by dependency gap", (not allowed) and "tranche_dependency_open" in why, why[:120])
        allowed, why = decide_allow(unready_guard, "git switch -c project/UNKNOWN")
        ok &= check("HBM.6", "unknown project refused", (not allowed) and "unknown_project" in why, why[:120])
        # A branch that already exists is admitted even when the record does not admit it.
        lane = "project/HBMTEST4194"
        subprocess.run(["git", "-C", ROOT, "branch", lane], capture_output=True, text=True, check=False)
        try:
            with env_scope(ROLLUP_RECORD_JSON=json.dumps({
                "tranches": [], "projects": [], "wbs_nodes": [],
                "wbs_dependencies": [], "dependencies": {"edges": []},
            })):
                allowed, why = decide_allow(unready_guard, f"git switch -c {lane}")
            ok &= check("HBM.6", "existing branch admitted", allowed and "already exists" in why, why)
        finally:
            subprocess.run(["git", "-C", ROOT, "branch", "-D", lane], capture_output=True, text=True, check=False)
    return ok


def scenario_hbm7() -> bool:
    ok = True
    cap = lane_guard.LANE_CAP
    with env_scope(WIP_LANE_COUNT=str(cap), WIP_OVERRIDE_LOG=os.path.join(ROOT, ".git", "hbm-wip-overrides.log")):
        allowed, why = decide_allow(lane_guard, "git switch -c project/T1")
        ok &= check("HBM.7", "project branch allowed at cap", allowed, why)
        allowed, why = decide_allow(lane_guard, "git switch -c tranche/0-zzfixture")
        ok &= check("HBM.7", "tranche branch allowed at cap", allowed, why)
        allowed, why = decide_allow(lane_guard, "git switch -c issue/1927-x")
        ok &= check("HBM.7", "issue lane still refused at cap", (not allowed) and "cap" in why, why[:80])
    # The lane count itself excludes project/tranche refs (board.lane_issue matches issue/<n>).
    spec = importlib.util.spec_from_file_location(
        "hbm_board", os.path.join(ROOT, "scripts", "ci", "board.py")
    )
    board = importlib.util.module_from_spec(spec)
    sys.modules["hbm_board"] = board
    spec.loader.exec_module(board)
    excluded = (
        board.lane_issue("project/T1") is None
        and board.lane_issue("tranche/0-zzfixture") is None
        and board.active_lanes(["project/T1", "tranche/0-zzfixture"], []) == []
    )
    ok &= check("HBM.7", "lane count excludes roll-up refs", excluded, "")
    return ok


def scenario_hbm8() -> bool:
    ok = True
    proc = subprocess.run(
        [sys.executable, os.path.join(ROOT, "scripts", "check-skills.py"), "--check"],
        cwd=ROOT, capture_output=True, text=True, check=False,
    )
    ok &= check("HBM.8", "check-skills passes", proc.returncode == 0, (proc.stdout + proc.stderr).strip()[:160])

    def text(path: str) -> str:
        with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
            return fh.read()

    delivery = text("docs/plans/03-DELIVERY.md")
    ok &= check(
        "HBM.8", "03-DELIVERY states hierarchy",
        "tranche/<n>-<slug>" in delivery
        and "Rolls-up: project" in delivery
        and "Rolls-up: tranche" in delivery
        and "`main` is the single integration branch" not in delivery,
        "",
    )
    flow = text(".claude/skills/conveyor-ci-flow/SKILL.md")
    ok &= check(
        "HBM.8", "conveyor-ci-flow states hierarchy",
        "ADR 0044" in flow
        and "project/<KEY>" in flow
        and "Rolls-up: project" in flow
        and "`main` is the single integration branch" not in flow,
        "",
    )
    claude = text("CLAUDE.md")
    ok &= check(
        "HBM.8", "CLAUDE.md states hierarchy",
        "tranche/<n>-<slug>" in claude
        and "Rolls-up: tranche" in claude
        and "wrong_base" in claude,
        "",
    )
    refusals = text(".claude/skills/conveyor-refusals/SKILL.md")
    ok &= check(
        "HBM.8", "conveyor-refusals catalogues the new refusals",
        all(token in refusals for token in ("wrong_base", "rollup_marker_missing", "task_branch_forbidden")),
        "",
    )
    return ok


SCENARIOS = {
    "HBM.1": scenario_hbm1,
    "HBM.2": scenario_hbm2,
    "HBM.3": scenario_hbm3,
    "HBM.4": scenario_hbm4,
    "HBM.5": scenario_hbm5,
    "HBM.6": scenario_hbm6,
    "HBM.7": scenario_hbm7,
    "HBM.8": scenario_hbm8,
}

for name, fn in SCENARIOS.items():
    if ONLY != "all" and ONLY != name:
        continue
    before = len(results)
    try:
        passed = fn()
    except Exception as exc:  # noqa: BLE001 — report a harness crash as a failure
        passed = False
        check(name, "harness crashed", False, f"{exc.__class__.__name__}: {exc}")
    checks = results[before:]
    if passed and all(ok for _, ok, _ in checks):
        print(f"ok: {name} {len(checks)} check(s) passed")
    else:
        failures += 1
        for scen, ok, detail in checks:
            if not ok:
                print(f"FAIL: {scen} {detail}")

sys.exit(1 if failures else 0)
PY
