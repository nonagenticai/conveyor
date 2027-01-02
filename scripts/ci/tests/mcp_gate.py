"""The cases behind mcp_gate.sh; run it through that wrapper, which owns the sandbox."""

import copy
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path.cwd()
SB = Path(os.environ["SB"])
REPO = "nonagenticai/conveyor"
SHA = "a" * 40
PY = sys.executable
failed = False


def check(name, good, detail=""):
    global failed
    print(f"{'ok' if good else 'FAIL'}: {name}" + ("" if good else f"\n    {str(detail)[-1800:]}"))
    failed = failed or not good


def run(*argv, env=None, cwd=ROOT):
    done = subprocess.run([str(a) for a in argv], capture_output=True, text=True, env=env, cwd=cwd)
    return done.returncode, done.stdout + done.stderr


def dump(name, value):
    path = SB / name
    path.write_text(json.dumps(value))
    return path


# A PATH that carries git and the shell tools and whose `gh` fails loudly.
NO_GH = SB / "no-gh"
NO_GH.mkdir()
(NO_GH / "gh").write_text(f'#!/usr/bin/env bash\necho "$*" >> "{SB}/gh-called"\nexit 97\n')
(NO_GH / "gh").chmod(0o755)
no_gh_env = {**os.environ, "PATH": f"{NO_GH}:{os.environ['PATH']}"}


def gh_untouched():
    return not (SB / "gh-called").exists()


def scenario_1():
    base = {"draft": False, "body": "Closes #12", "head": {"ref": "issue/12-x", "sha": SHA}, "base": {"ref": "main"}}
    commits = [{"sha": SHA, "commit": {"message": "#12 add: x"}}]

    def admit(pr=None, rows=commits):
        return run(PY, "scripts/ci/pr_admission.py", "--pr", dump("pr.json", {**base, **(pr or {})}),
                   "--commits", dump("commits.json", rows), env=no_gh_env)

    code, out = admit()
    check("a ready PR that closes its unit is admitted", code == 0 and "::error" not in out, out)
    code, out = admit({"draft": True})
    check("a draft is refused", code == 1 and "draft_pr" in out, out)
    code, out = admit({"body": "a change"})
    check("a PR that names no unit issue is refused", code == 1 and "unit_reference_missing" in out, out)
    code, out = admit({"body": "a typo", "head": {"ref": "fix/typo", "sha": SHA}})
    check("a small fix from fix/<slug> needs no unit issue and says so (CONTRIBUTING.md)",
          code == 0 and "::notice" in out and "small fix" in out and "::error" not in out, out)
    check("CONTRIBUTING.md still documents that route",
          "Branch from `main` as `fix/<short-slug>`" in (ROOT / "CONTRIBUTING.md").read_text(), "route gone")
    code, out = admit({"draft": True, "body": "a typo", "head": {"ref": "fix/typo", "sha": SHA}})
    check("a draft from fix/<slug> is still refused", code == 1 and "draft_pr" in out, out)
    code, out = admit({"body": "a typo", "head": {"ref": "prefix/typo", "sha": SHA}})
    check("another head name is not a small fix", code == 1 and "unit_reference_missing" in out, out)
    for head in ("automation/issue-registry-1", "dependabot/cargo/x"):
        code, out = admit({"body": "refresh", "head": {"ref": head, "sha": SHA}})
        check(f"{head.split('/')[0]} heads are exempt", code == 0, out)
    for head, marker in (("project/PLATFORM", "Rolls-up: project PLATFORM"), ("tranche/0-x", "Rolls-up: tranche 0")):
        code, out = admit({"body": marker, "head": {"ref": head, "sha": SHA}})
        check(f"a {head.split('/')[0]} roll-up is exempt", code == 0, out)
    for head in ("batch-x", "issue/1-batch-y"):
        code, out = admit({"body": "several units", "head": {"ref": head, "sha": SHA}})
        check(f"{head} is not exempt: a batch names its units", code == 1 and "unit_reference_missing" in out, out)
    code, out = admit({"body": "Closes #12\nCloses #13", "head": {"ref": "issue/12-batch-y", "sha": SHA}})
    check("a batch that closes its units is admitted", code == 0 and "::error" not in out, out)
    code, out = admit(rows=[{"sha": SHA, "commit": {"message": "wip%0A\r::error::x"}}])
    check("an unfinished subject is a notice and cannot inject a workflow command",
          code == 0 and "unfinished commit subject" in out and "\n::error" not in out, out)
    code, out = admit({"head": None})
    check("unreadable input is not a pass", code == 2, out)
    admission_step()


def admission_step():
    """Run the workflow's own step with a `gh` stub: its exit code must be the admission verdict."""
    workflow = (ROOT / ".github/workflows/ci-public.yml").read_text()
    job = re.split(r"\n  [\w-]+:\n", workflow.split("\n  pr-contract:\n", 1)[1])[0]
    found = [step for step in re.split(r"\n(?=      - )", job) if "scripts/ci/pr_admission.py" in step]
    check("one step of the required pr-contract job runs the admission check", len(found) == 1, len(found))
    if len(found) != 1:
        return
    header, body = found[0].split("        run: |\n", 1)
    check("the step cannot fail softly, and runs unless the job was cancelled or is redundant",
          "continue-on-error" not in found[0] and re.findall(r"(?m)^        if: (.*)$", header)
          == ["${{ !cancelled() && steps.in_flight.outputs.redundant != 'true' }}"], header)
    # Only the block's own lines: comments of the next job follow at a smaller indent.
    lines = []
    for line in body.split("\n"):
        if line.strip() and not line.startswith(" " * 10):
            break
        lines.append(line[10:])
    script = "\n".join(lines)
    stub = SB / "step-gh"
    stub.mkdir()
    (stub / "gh").write_text(f"""#!/usr/bin/env bash
case "$*" in
  *commits*) cat "{SB}/step-commit.json" ;;
  *) cat "{SB}/step-pr.json" ;;
esac
""")
    (stub / "gh").chmod(0o755)
    dump("step-commit.json", {"sha": SHA, "commit": {"message": "#12 add: x"}})
    env = {**os.environ, "PATH": f"{stub}:{os.environ['PATH']}", "RUNNER_TEMP": str(SB),
           "REPO": REPO, "PR_NUMBER": "50"}

    def step(text, draft):
        dump("step-pr.json", {"draft": draft, "body": "Closes #12", "head": {"ref": "issue/12-x", "sha": SHA}, "base": {"ref": "main"}})
        return run("bash", "-c", text, env=env)

    code, out = step(script, False)
    check("the step passes a ready PR", code == 0 and "pr-admission: admitted" in out, out)
    code, out = step(script, True)
    check("the step fails on a draft", code == 1 and "draft_pr" in out, out)
    call = "python3 scripts/ci/pr_admission.py"
    mutant = script.replace(call, f"true || {call}")
    code, out = step(mutant, True)
    check("mutation control: a short-circuited call lets the draft through, so the case above can fail",
          mutant != script and code == 0, out)


STORY = "As a delivery session, I want the contract checked, so that the standard is evidenced."
SCENARIO = """Feature: the contract
  @verify=FIX.1
  Scenario: it holds
    Given a unit
    When the check runs
    Then it exits 0
"""
INVEST = """- [x] **Independent** — one new file, no blocked-by
- [x] **Negotiable** — the parser shape is settled at delivery
- [x] **Valuable** — removes the self-attestation gap
- [x] **Estimable** — baseline main@abc1234 and four files
- [x] **Small** — one issue, one PR
- [x] **Testable** — FIX.1 runs the fixture matrix
"""
ISSUE_BODY = f"""## Goal
The contract is checked.

## Programme
| Field | Value |
|---|---|
| Tranche | 0 |
| Brief | none (tooling) |
| ADM phase/plateau | none (tooling) |
| Benefits | none (tooling) |
| Package | none — no open unit covers it |

## References
| Item | Path |
|---|---|
| Doc | `docs/SPEC.md` |

## Baseline
main@abc1234, 2026-12-01

## Current state
| Part | State |
|---|---|
| P1 | ABSENT |

## User story
{STORY}

## Parts and acceptance criteria

### P1 — the check

```gherkin
{SCENARIO}```

Verify: `true` — FIX.1

## Dependencies
| Type | Issue | State |
|---|---|---|
| related | none | — |

## Definition of ready
{INVEST}
## Definition of done
| Scenario | Evidence at completion | Verify: |
|---|---|---|
| `FIX.1` | exit 0 at the head | `true` |
"""
PR_BODY = f"""Closes #1233

## What
The contract is checked.

## User story
{STORY}

## Acceptance criteria

```gherkin
{SCENARIO}```

## Definition of ready
{INVEST}
## Definition of done
| Scenario | Command / test | Result | SHA |
|---|---|---|---|
| FIX.1 | `bash scripts/ci/tests/x.sh` | pass | {SHA[:7]} |
"""
CREATED = "2026-12-02T09:00:00Z"


def issue(number=1233, body=ISSUE_BODY, created=CREATED, state="open", labels=("unit",)):
    return {"number": number, "title": "t", "state": state, "created_at": created, "body": body,
            "labels": [{"name": name} for name in labels]}


def bundle(pr_body=PR_BODY, **over):
    pull = {"number": 50, "state": "open", "created_at": CREATED, "merged_at": None, "body": pr_body,
            "labels": [], "head": {"ref": "issue/1233-x", "sha": SHA}, "base": {"ref": "main"},
            "changed_files": 1, "commits": 1}
    data = {"schema": "contract-bundle/v1", "repo": REPO, "issue": issue(), "open_units": [issue()],
            "open_units_complete": True, "issues": {}, "pull_request": pull, "changed_files": ["scripts/ci/tests/x.sh"],
            "commits": [SHA], "runs": {}, "open_pull_requests": [pull]}
    data.update(over)
    return data


def without(data, *keys):
    data = copy.deepcopy(data)
    inner = data
    for key in keys[:-1]:
        inner = inner[key]
    del inner[keys[-1]]
    return data


def scenario_2():
    tree = SB / "tree"
    (tree / "scripts/ci/tests").mkdir(parents=True, exist_ok=True)
    (tree / "scripts/ci/tests/x.sh").write_text("# @verify=FIX.1\n")

    def contract(data, *extra):
        return run(PY, "scripts/ci/pr_contract.py", "--bundle", dump("bundle.json", data),
                   "--tree", tree, *extra, env=no_gh_env)

    def by_files(pr_body):
        (SB / "pr.md").write_text(pr_body)
        (SB / "issue.md").write_text(ISSUE_BODY)
        (SB / "changed.txt").write_text("scripts/ci/tests/x.sh\n")
        (SB / "shas.txt").write_text(SHA)
        return run(PY, "scripts/ci/pr_contract.py", "--pr-body", SB / "pr.md", "--issue-body", SB / "issue.md",
                   "--issue-number", "1233", "--issue-created", CREATED[:10], "--tree", tree,
                   "--changed-files", SB / "changed.txt", "--head-sha", SHA, "--commit-shas", SB / "shas.txt",
                   "--head-ref", "issue/1233-x", "--base-ref", "main", "--runs", dump("runs.json", {}),
                   "--issue-labels", dump("labels.json", ["unit"]), "--prs", dump("prs.json", []))

    code, out = contract(bundle())
    check("a complete bundle passes with no gh", code == 0 and gh_untouched(), out)
    check("the file route gives the same verdict", by_files(PR_BODY) == (code, out), by_files(PR_BODY))
    broken = PR_BODY.replace("| FIX.1 | `bash", "| OTHER | `bash")
    code, out = contract(bundle(broken))
    check("an incomplete PR body is refused with the same report as the file route",
          code == 1 and "FIX.1" in out and by_files(broken) == (code, out), out)
    for keys in (("pull_request",), ("pull_request", "head", "sha"), ("pull_request", "base", "ref"),
                 ("changed_files",), ("commits",), ("open_pull_requests",), ("issue",)):
        code, out = contract(without(bundle(), *keys))
        named = keys[0] if keys[0] != "issue" else "issue"
        check(f"absent {'.'.join(keys)} is refused by name", code == 2 and named in out and "bundle refused" in out, out)
    for key in ("changed_files", "commits"):
        for total in (0, 2):
            short = bundle()
            short["pull_request"][key] = total
            code, out = contract(short)
            check(f"{key} that disagrees with the PR's count of {total} is refused",
                  code == 2 and f"`{key}` carries 1 of the {total}" in out, out)
        code, out = contract(without(bundle(), "pull_request", key))
        check(f"a PR object without its {key} count is refused", code == 2 and f"pull_request.{key}" in out, out)
    padded = bundle(changed_files=["scripts/ci/tests/x.sh"] * 2)
    padded["pull_request"]["changed_files"] = 2
    code, out = contract(padded)
    check("a repeated path does not fill a cut list", code == 2 and "carries 1 of the 2" in out, out)
    cited = PR_BODY +"\nRecorded run: https://github.com/nonagenticai/conveyor/actions/runs/1234567\n"
    code, out = contract(bundle(cited))
    check("a cited run with no conclusion in the bundle is refused by name", code == 2 and "runs.1234567" in out, out)
    code, out = contract(bundle(issue=issue(99)))
    check("a bundle that carries another issue is refused", code == 2 and "issue #99, not #1233" in out, out)
    code, out = contract(bundle(repo="x/y"))
    check("a bundle for another repository is refused", code == 2 and "not nonagenticai/conveyor" in out, out)
    code, out = contract(bundle(), "--head-sha", SHA)
    check("a fact passed beside the bundle is refused", code == 2 and "--head-sha" in out, out)

    # Another open PR closes #7 and #8; #8 is the work package of this PR's issue. A PR from
    # 31 December 00:00 CET on is compared with every issue the other PR closes, an older one with
    # the first only. That is the rule of the facts route.
    wp = "wp:00000000-0000-4000-8000-000000000001"

    def beside(created, issues=(7, 8)):
        rows = {7: issue(7), 8: issue(8, labels=("unit", wp))}
        data = bundle(issue=issue(labels=("unit", wp)), issues={str(n): rows[n] for n in issues})
        other = {**copy.deepcopy(data["pull_request"]), "number": 60, "body": "Closes #7\nCloses #8",
                 "head": {"ref": "issue/7-y", "sha": "b" * 40}}
        # #4833: plain issue/ lanes are exempt from duplicate_work_package_pr on shared wp labels;
        # explicit work-package anchors still own the work package's one PR.
        data["pull_request"]["labels"] = [{"name": "work-package"}]
        other["labels"] = [{"name": "work-package"}]
        data["pull_request"]["created_at"] = created
        data["open_pull_requests"] = [data["pull_request"], other]
        return data

    before, start = "2026-12-30T22:59:59Z", "2026-12-30T23:00:00Z"
    code, out = contract(beside(before))
    check("before 31 December 00:00 CET only the first issue of another PR counts",
          "duplicate_work_package_pr" not in out and "bundle refused" not in out, out)
    code, out = contract(beside(start))
    check("from 31 December 00:00 CET every issue of another PR counts",
          code == 1 and "duplicate_work_package_pr" in out, out)
    code, out = contract(beside(before, (7,)))
    check("before the start the second issue is not asked for", "bundle refused" not in out, out)
    code, out = contract(beside(start, (7,)))
    check("from the start an absent second issue is refused by name",
          code == 2 and "issues.8.labels" in out, out)
    code, out = contract(without(bundle(), "pull_request", "created_at"))
    check("a PR object without its creation time is refused", code == 2 and "created_at" in out, out)
    unzoned = bundle()
    unzoned["pull_request"]["created_at"] = "2026-12-31T00:00:00"
    code, out = contract(unzoned)
    check("a creation time without a time zone is refused",
          code == 2 and "pull_request.created_at" in out and "no time zone" in out, out)
    code, out = run(PY, "-c", "import sys; sys.path.insert(0, 'scripts/ci'); import pr_contract; "
                    "pr_contract._enrich_pr_wp_labels('o/r', [], lambda number: [])")
    check("the label function cannot land in another parameter", code == 1 and "TypeError" in out, out)
    check("no bundle case called gh", gh_untouched(), "gh was called")


def scenario_3():
    table = ROOT / "scripts/ci/tests/fixtures/tranches.json"

    def dor(data, number=1233, *extra):
        return run(PY, "scripts/ci/board.py", "--repo", REPO, "--dor", number, "--tranche-table", table,
                   "--bundle", dump("bundle.json", data), *extra, env=no_gh_env)

    code, out = dor(bundle())
    check("a ready issue exits 0 with no gh", code == 0 and gh_untouched(), out)
    unready = issue(body=ISSUE_BODY.replace(STORY, "").replace("@verify=FIX.1", ""))
    code, out = dor(bundle(issue=unready, open_units=[unready]))
    check("an unready issue exits 1 and names the gaps", code == 1 and "story" in out.lower(), out)
    code, out = dor(bundle(), 77)
    check("a bundle for another issue is refused", code == 2 and "issue #1233, not #77" in out, out)
    guarded = issue(created="2026-12-24T09:00:00Z")
    code, out = dor(without(bundle(issue=guarded), "open_units"))
    check("absent open units are refused by name", code == 2 and "open_units" in out, out)
    code, out = dor(bundle(issue=guarded, open_units=[issue(5)]))
    check("a partial open-unit list is refused", code == 2 and "not the whole queue" in out, out)
    whole = bundle(issue=guarded, open_units=[guarded])
    code, out = dor(without(whole, "open_units_complete"))
    check("an open-unit list not marked complete is refused", code == 2 and "open_units_complete" in out, out)
    code, out = dor({**whole, "open_units_complete": False})
    check("an open-unit list marked incomplete is refused", code == 2 and "every page" in out, out)
    blocked = issue(body=ISSUE_BODY + "\nBlocker: #77\n", labels=("unit", "status:ready"))
    code, out = dor(bundle(issue=blocked, open_units=[blocked]))
    check("an absent blocker state is refused by name", code == 2 and "issues.77.state" in out, out)
    code, out = dor(bundle(issue=blocked, open_units=[blocked], issues={"77": issue(77)}))
    check("an open blocker is a named gap", code == 1 and "#77 open" in out, out)
    code, out = run(PY, "scripts/ci/board.py", "--repo", REPO, "--bundle", SB / "bundle.json", env=no_gh_env)
    check("--bundle without --dor is a usage error", code == 2 and "requires --dor" in out, out)
    check("no bundle case called gh", gh_untouched(), "gh was called")


def scenario_4():
    listed = {line for line in (ROOT / "scripts/ci/tests/fixtures/mcp_gate/tools.txt").read_text().splitlines()
              if line and not line.startswith("#")}
    keeps = {
        ".claude/skills/issue-pickup/SKILL.md": "git push -u origin issue/N-<slug>",
        ".claude/skills/issue-create/SKILL.md": "gh issue create --title",
        ".claude/skills/issue-deliver/SKILL.md": "gh pr merge <n> --auto",
        ".claude/skills/issue-verify/SKILL.md": "bash scripts/ci/gate-affected.sh",
        ".claude/skills/issue-sweep/SKILL.md": "gh issue list --state open --label unit",
        ".claude/agents/conveyor-scout.md": "gh issue view N --json state,labels,body",
        ".claude/agents/conveyor-ship.md": "python3 scripts/ci/pr_state.py <pr> --wait 600",
    }
    for name, current in keeps.items():
        text = (ROOT / name).read_text()
        tools = set(re.findall(r"mcp__conveyor__(\w+)", text))
        check(f"{name} names live MCP tools", tools and tools <= listed, tools - listed or "no tool named")
        check(f"{name} prefers the MCP route and keeps the current one",
              "MCP route (preferred" in text and "fallback" in text and current in text, current)
    verify = " ".join((ROOT / ".claude/skills/issue-verify/SKILL.md").read_text().split())
    check("issue-verify's MCP route states preflight is manual dispatch and full CI is at integration",
          "`preflight.yml` is manual `workflow_dispatch` only" in verify
          and "project/tranche integration, `merge_group` and `push: main`" in verify
          and "a green run whose clippy step was skipped" in verify, "missing manual-dispatch route")
    code, out = run(PY, "scripts/check-skills.py", "--check")
    check("check-skills.py passes", code == 0, out)


wanted = sys.argv[1]
for number, scenario in enumerate((scenario_1, scenario_2, scenario_3, scenario_4), 1):
    if wanted in ("all", f"MCPGATE.{number}"):
        print(f"── MCPGATE.{number}")
        before = failed
        scenario()
        if failed == before:
            print(f"ok: MCPGATE.{number}")
print("mcp_gate: FAILED" if failed else "mcp_gate: all cases passed")
sys.exit(1 if failed else 0)
