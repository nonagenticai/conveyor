#!/usr/bin/env python3
"""pr-contract judges every issue a pull request closes. Offline: fact files and a stub `gh`.

  python3 -I scripts/ci/tests/test_pr_every_issue.py [PRALL.N]

@verify=PRALL.1 every closed issue is judged, and the output names the one that fails
@verify=PRALL.2 the closed issues come from GitHub's list, the body and the commit messages
@verify=PRALL.3 a fact that is unreadable or cut short refuses the pull request
@verify=PRALL.4 a task passes only beside its anchor
@verify=PRALL.5 a roll-up is held to its marker, and each anchor it closes is judged
@verify=MAINPUSH.5 the one-PR rule binds work-package lanes, not an ordinary issue lane
@verify=PRALL.6 the CI job judges the live facts on every run, body edits included
"""

import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
os.chdir(ROOT)
os.environ.pop("GITHUB_EVENT_PATH", None)
sys.path.insert(0, str(ROOT / "scripts/ci"))
import pr_facts  # noqa: E402

SB = Path(tempfile.mkdtemp(prefix="pr-every-issue."))
REPO, SHA = "nonagenticai/conveyor", "a" * 40
WP = "11111111-2222-4333-8444-555555555555"
failed = False


def check(name, good, detail=""):
    global failed
    print(f"{'ok' if good else 'FAIL'}: {name}" + ("" if good else f"\n    {str(detail)[-1500:]}"))
    failed = failed or not good


# A `gh` that answers from files named after the request, and fails for any request without one.
STUB = SB / "bin"
STUB.mkdir()
(STUB / "gh").write_text(f"""#!{sys.executable}
import json, os, subprocess, sys
args = sys.argv[1:]
known = json.load(open({str(SB / 'gh.json')!r}))
if "graphql" in args:
    key = "graphql"
else:
    key = next(a for a in args if a.startswith("repos/")).split("?")[0]
if key not in known:
    print("gh: Not Found (HTTP 404) " + key, file=sys.stderr); sys.exit(1)
text = json.dumps(known[key])
if "--jq" in args:
    done = subprocess.run(["jq", "-r", args[args.index("--jq") + 1]], input=text, capture_output=True, text=True)
    sys.stdout.write(done.stdout); sys.exit(done.returncode)
print(text)
""")
(STUB / "gh").chmod(0o755)
ENV = {**os.environ, "PATH": f"{STUB}:{os.environ['PATH']}"}
pr_facts.time.sleep = lambda _seconds: None


def run(*argv, known=None, env=ENV):
    (SB / "gh.json").write_text(json.dumps(known or {}))
    done = subprocess.run([sys.executable, *map(str, argv)], capture_output=True, text=True, env=env)
    return done.returncode, done.stdout + done.stderr


def dump(name, value):
    path = SB / name
    path.write_text(value if isinstance(value, str) else json.dumps(value))
    return path


def story(n):
    return f"As a reviewer, I want issue {n} judged, so that nothing merges unread."


def scenario(n):
    return f"```gherkin\n@verify=FIX.{n}\nScenario: case {n}\n  Given a\n  When b\n  Then c\n```"


INVEST = "\n".join(f"- [x] **{w}** — measured for this unit: file x.sh, #{i + 40}" for i, w in enumerate(
    ("Independent", "Negotiable", "Valuable", "Estimable", "Small", "Testable")))


def issue(n, labels=("unit",), body=None):
    text = body if body is not None else (
        f"## User story\n{story(n)}\n\n## Parts and acceptance criteria\n{scenario(n)}\n")
    # Created before the readiness gate, so this file tests which issues are judged, not that gate.
    return {"number": n, "state": "open", "created_at": "2026-12-05T09:00:00Z", "body": text,
            "labels": [{"name": name} for name in labels]}


def part(n, ids=None):
    rows = "\n".join(f"| FIX.{i} | `bash scripts/ci/tests/x.sh` | pass | {SHA[:7]} |" for i in (ids or [n]))
    cases = "\n\n".join(scenario(i) for i in (ids or [n]))
    return (f"## #{n}: part\n\n### User story\n{story(n)}\n\n### Acceptance criteria\n{cases}\n\n"
            f"### Definition of ready\n{INVEST}\n\n### Definition of done\n"
            f"| Scenario | Command | Result | SHA |\n|---|---|---|---|\n{rows}\n")


def pull(body, head="issue/1-x", base="main", **over):
    return {"number": 50, "state": "open", "draft": False, "created_at": "2026-12-30T23:00:00Z",
            "merged_at": None, "body": body, "labels": [], "changed_files": 1, "commits": 1,
            "user": {"login": "someone", "type": "User"},
            "head": {"ref": head, "sha": SHA, "repo": {"full_name": REPO}}, "base": {"ref": base}, **over}


TREE = SB / "tree/scripts/ci/tests"
TREE.mkdir(parents=True)
(TREE / "x.sh").write_text("".join(f"# @verify=FIX.{n}\n" for n in range(1, 10)))


RECORD = {
    "tranches": [{"id": "tr0", "number": 0, "name": "Tranche 0", "state": "authorised"}],
    "projects": [{"id": "p1", "key": "ALPHA", "status": "active", "meta": {"tranche": 0}}],
    "wbs_nodes": [{"id": WP, "kind": "work_package", "project_id": "p1", "status": "accepted"}],
    "project_baselines": [{"id": "b1", "project_id": "p1", "kind": "scope", "approved_by": "a", "taken_by": "t",
                           "snapshot": {"frozen": True, "wbs": [{"id": WP}]}}]}


def judge(body, issues, known=None, files=("scripts/ci/tests/x.sh",), **over):
    facts = {"schema": pr_facts.SCHEMA, "repo": REPO, "pull_request": pull(body, **over),
             "changed_files": list(files),
             "commits": [{"sha": SHA, "commit": {"message": "x"}}], "closing_issues": issues,
             "closing_elsewhere": [], "author_permission": None}
    record = dump("record.json", RECORD)
    return run("scripts/ci/pr_contract.py", "--facts", dump("facts.json", facts), "--tree", SB / "tree",
               "--record", record, "--sequencing-table", record, known={f"repos/{REPO}/pulls": []} if known is None else known)


def scenario_1():
    check("the date is the one this file tests", str(pr_facts.EVERY_ISSUE_SINCE) == "2026-12-31 00:00:00+01:00",
          pr_facts.EVERY_ISSUE_SINCE)
    both = "Closes #1\nCloses #2\n\n" + part(1) + "\n" + part(2)
    code, out = judge(both, [issue(1), issue(2)])
    check("two issues, each with its own part, pass", code == 0 and "ok issue #1" in out and "ok issue #2" in out, out)
    broken = both.replace("| FIX.2 |", "| OTHER |")
    code, out = judge(broken, [issue(1), issue(2)])
    check("a gap in the second issue refuses the PR and names it",
          code == 1 and "refuses #2, of 2 issues" in out and "REFUSED issue #2" in out and "ok issue #1" in out, out)
    code, out = judge("Closes #1\nCloses #2\n\n" + part(1), [issue(1), issue(2)])
    check("a second issue with no part is refused and told where its artefacts go",
          code == 1 and "REFUSED issue #2" in out and "## #2" in out, out)
    # Evidence for one issue may not stand in for another, even when the text is somewhere in the body.
    moved = "Closes #1\nCloses #2\n\n" + part(1, [1, 2]) + "\n" + part(2).replace("| FIX.2 |", "| OTHER |")
    code, out = judge(moved, [issue(1), issue(2)])
    check("a row in another issue's part does not count", code == 1 and "refuses #2" in out, out)
    single = part(1).replace("## #1: part\n\n", "").replace("### ", "## ")
    code, out = judge("Closes #1\n\n" + single, [issue(1)])
    check("one issue needs no part of its own", code == 0, out)
    early = {"created_at": "2026-12-30T22:59:59Z"}
    code, out = judge(broken, [issue(1), issue(2)], **early)
    check("a PR GitHub opened before the start is told, not refused, about its later issues",
          code == 0 and "NOTICE issue #2" in out, out)
    # Another open PR closes #3 and, second, #4 of the same work package as this PR's own issue.
    # Both are work-package anchor lanes: an ordinary issue lane is not held to the rule (#4833).
    mine, api = issue(1, ("unit", "work-package", f"wp:{WP}")), f"repos/{REPO}"
    programme = "\n## Programme\n\n| Field | Value |\n|---|---|\n| Project | ALPHA |\n| Tranche | 0 |\n"
    mine["body"] += programme + f"| Work package | wp:{WP} |\n"
    other = {**pull("Closes #3\nCloses #4", head="issue/3-y"), "number": 60,
             "labels": [{"name": "work-package"}]}
    known = {f"{api}/pulls": [other], f"{api}/issues/3": issue(3), f"{api}/issues/4": issue(4, ("unit", f"wp:{WP}"))}
    code, out = judge("Closes #1\n\n" + single, [mine], known=known)
    check("a later issue of another open PR counts for the one-PR rule",
          code == 1 and "duplicate_work_package_pr" in out and "PR #60 (issue/3-y)" in out and "combine the two" in out, out)
    lane = {**known, f"{api}/pulls": [{**other, "labels": []}]}
    code, out = judge("Closes #1\n\n" + single, [mine], known=lane)
    check("but an ordinary issue lane beside it does not (#4833)", code == 0, out)
    code, out = judge("Closes #1\n\n" + single, [mine], known=known, **early)
    check("but not against a PR from before the start (measured: PR #4516)", code == 0, out)
    code, out = judge(both.replace("| FIX.1 |", "| OTHER |"), [issue(1), issue(2)], **early)
    check("and still refused for its first", code == 1 and "refuses #1" in out, out)


def collected(body="x", github=(), message="x", base="main", known=None, head="wp/A-11111111-x", **over):
    """Run the live collector against the stub; the known answers are GitHub's shapes."""
    api = f"repos/{REPO}"
    answers = {
        f"{api}/pulls/50": pull(body, base=base, head=head, **over),
        f"{api}/pulls/50/files": [{"filename": "scripts/ci/tests/x.sh"}],
        f"{api}/pulls/50/commits": [{"sha": SHA, "commit": {"message": message}}],
        "graphql": {"data": {"repository": {"pullRequest": {"closingIssuesReferences": {
            "totalCount": len(github),
            "nodes": [{"number": n, "repository": {"nameWithOwner": REPO}} for n in github]}}}}},
        **{f"{api}/issues/{n}": issue(n) for n in range(1, 10)},
        **(known or {}),
    }
    answers = {key: value for key, value in answers.items() if value is not None}
    out_file = SB / "collected.json"
    out_file.unlink(missing_ok=True)
    code, out = run("scripts/ci/pr_facts.py", "--repo", REPO, "--pr", "50", "--out", out_file, known=answers)
    facts = json.loads(out_file.read_text()) if out_file.exists() else {}
    return code, out, [row["number"] for row in facts.get("closing_issues", [])], facts


def scenario_2():
    code, out, numbers, _ = collected("Closes #1, fixes #2\nResolved: #3", [4], "add: x\n\nCloses #5")
    check("GitHub's list, every closing keyword in the body and the commit messages are joined",
          code == 0 and sorted(numbers) == [1, 2, 3, 4, 5], (numbers, out))
    check("the body's order comes first", numbers[:3] == [1, 2, 3], numbers)
    code, out, numbers, _ = collected("Closes #1", title="login page, fixes #7")
    check("a keyword in the title counts: a squash merge can use it as the commit's subject", numbers == [1, 7], (numbers, out))
    code, out, numbers, _ = collected("Closes #1", title="#7 add: a login page")
    check("an issue number alone in the title closes nothing", numbers == [1], (numbers, out))
    code, out, numbers, _ = collected("Closes #1\n<!-- Closes #2 -->\n`Closes #3`\n```\nCloses #4\n```\nsee #5, encloses #6")
    check("a comment, code and a plain mention close nothing", numbers == [1], (numbers, out))
    code, out, numbers, _ = collected(f"Closes {REPO}#1 and closes https://github.com/{REPO}/issues/2")
    check("the long forms count", numbers == [1, 2], (numbers, out))
    code, out, numbers, facts = collected("Closes other/place#7")
    check("an issue of another repository is kept apart", numbers == [] and facts["closing_elsewhere"] == ["other/place#7"], out)
    code, out = run("scripts/ci/pr_contract.py", "--facts", SB / "collected.json", "--tree", SB / "tree")
    check("and it refuses the PR", code == 1 and "closes_other_repository" in out and "other/place#7" in out, out)
    code, out, numbers, _ = collected("Closes #9", known={f"repos/{REPO}/issues/9": {**issue(9), "pull_request": {}}})
    check("a closing keyword on a pull request number closes nothing", code == 0 and numbers == [], (numbers, out))


def scenario_3():
    def refused(name, what, **kwargs):
        code, out, _, facts = collected(**kwargs)
        check(name, code == 2 and "pr_fact_unreadable" in out and what in out and not facts, out)

    api = f"repos/{REPO}"
    refused("an issue that cannot be read refuses the PR and names it", "issue #2",
            body="Closes #1\nCloses #2", known={f"{api}/issues/2": None})
    refused("GitHub's list cannot be read", "links to this pull request", known={"graphql": None})
    refused("GitHub's list answers with an error object", "links to this pull request",
            known={"graphql": {"data": {"repository": None}, "errors": [{"message": "x"}]}})
    cut = {"data": {"repository": {"pullRequest": {"closingIssuesReferences": {
        "totalCount": 101, "nodes": [{"number": 1, "repository": {"nameWithOwner": REPO}}]}}}}}
    refused("a list longer than one page is refused, not cut", "counts 101 and returned 1", known={"graphql": cut})
    refused("fewer files than the PR counts", "the changed files", changed_files=2)
    refused("fewer commits than the PR counts", "the commits", commits=2)
    # A tranche is larger than GitHub's own lists: 250 commits, 3,000 files, 100 issues to a page.
    large = pull("x", head="tranche/0-x", commits=250, changed_files=3000)
    large["base"]["sha"], head = "b" * 40, large["head"]["sha"]
    span = f"{api}/compare/{'b' * 40}...{head}"

    def answers(paths=3000, commits=250, truncated=False, links=101):
        def page(rows, more):
            return {"data": {"repository": {"pullRequest": {"closingIssuesReferences": {
                "totalCount": 101, "pageInfo": {"hasNextPage": more, "endCursor": "c1"},
                "nodes": [{"number": n, "repository": {"nameWithOwner": REPO}} for n in rows]}}}}}

        def gh(_what, *args):
            path = next((a for a in args if a.startswith("repos/")), "")
            if "graphql" in args:
                return json.dumps(page(range(101, links + 1), False) if "after=c1" in args else page(range(1, 101), True))
            if path == f"{api}/pulls/50":
                return json.dumps(large)
            if path.startswith(span):
                return json.dumps({"base": "m" * 40}) if "per_page=1&" in path + "&" else "\n".join(
                    json.dumps({"sha": str(n), "commit": {"message": "x"}}) for n in range(commits))
            if "/git/trees/" in path:
                new = head in path
                return json.dumps({"truncated": truncated, "files": [["same", "100644", "1"]] + [
                    [f"f{n}", "100644", "2" if new else "1"] for n in range(paths)]})
            return json.dumps({"number": int(path.rsplit("/", 1)[1]), "body": ""})  # an issue; a cut list has no answer here
        return gh
    real = pr_facts.gh
    try:
        pr_facts.gh = answers()
        facts = pr_facts.collect(REPO, 50)
        check("a tranche past every page limit is read whole",
              (len(facts["commits"]), len(facts["changed_files"]), len(facts["closing_issues"])) == (250, 3000, 101)
              and "same" not in facts["changed_files"], "")
        for name, change in (("commits", {"commits": 249}), ("files", {"paths": 2999}), ("a cut file tree", {"truncated": True}),
                             ("linked issues", {"links": 100})):
            pr_facts.gh = answers(**change)
            try:
                pr_facts.collect(REPO, 50)
                check(f"a large tranche with too few {name} is refused", False, "admitted")
            except pr_facts.Unreadable as error:
                check(f"a large tranche with too few {name} is refused", True, error)
    finally:
        pr_facts.gh = real
    code, out = judge("Closes #1\n\n" + part(1), [issue(1)], known={})
    check("an unreadable list of open PRs refuses the PR", code == 1 and "work_package_pr_list_unreadable" in out, out)
    for name, text in (("absent", None), ("not JSON", "{"), ("of another schema", {"schema": "x"}),
                       ("incomplete", {"schema": pr_facts.SCHEMA})):
        path = SB / "none.json" if text is None else dump("bad.json", text)
        code, out = run("scripts/ci/pr_contract.py", "--facts", path, "--tree", SB / "tree")
        check(f"a facts file that is {name} is exit 2", code == 2, out)


ANCHOR = issue(1, ("work-package", f"wp:{WP}"), f"## Programme\n\n| Field | Value |\n|---|---|\n"
               f"| Project | ALPHA |\n| Tranche | 0 |\n| Work package | wp:{WP} |\n")


def scenario_4():
    task = issue(2, ("task", f"wp:{WP}"), "Do one thing.")
    code, out = judge("Closes #1\nCloses #2\n\n" + part(1), [ANCHOR, task])
    check("a task beside its anchor owes no artefacts of its own", code == 0 and "a task of anchor #1" in out, out)
    code, out = judge("Closes #2\n\n" + part(2), [task])
    check("a task without its anchor is refused", code == 1 and "task_pr_forbidden" in out, out)
    other = issue(2, ("task", "wp:99999999-2222-4333-8444-555555555555"), "Do one thing.")
    code, out = judge("Closes #1\nCloses #2\n\n" + part(1), [ANCHOR, other])
    check("another package's anchor does not shelter it", code == 1 and "task_pr_forbidden" in out, out)
    declared = issue(2, ("task", f"wp:{WP}"), f"## Parts and acceptance criteria\n{scenario(2)}")
    code, out = judge("Closes #1\nCloses #2\n\n" + part(1), [ANCHOR, declared])
    check("a task that declares a scenario owes its evidence", code == 1 and "refuses #2" in out and "FIX.2" in out, out)
    code, out = judge("Closes #1\nCloses #2\n\n" + part(1, [1, 2]), [ANCHOR, declared])
    check("the anchor's part may carry it", code == 0, out)


def scenario_5():
    rollup = {"head": "project/ALPHA", "base": "tranche/0-tranche-0"}
    listed = f"\n## Parts and acceptance criteria\n\n### `wp:{WP}` the package\n\n{scenario(1)}\n"
    marked = "Rolls-up: project ALPHA\nCloses #1\n\n" + part(1) + listed
    code, out = judge(marked, [ANCHOR], **rollup)
    check("a marked project roll-up with its anchor's artefacts passes", code == 0, out)
    code, out = judge(marked.replace("Rolls-up: project ALPHA", ""), [ANCHOR], **rollup)
    check("the marker is required", code == 1 and "rollup_marker_missing" in out, out)
    code, out = judge(marked.replace("Rolls-up: project ALPHA", "<!-- Rolls-up: project ALPHA -->"), [ANCHOR], **rollup)
    check("a marker in a comment is no marker", code == 1 and "rollup_marker_missing" in out, out)
    second = {**issue(3, ("work-package", "wp:99999999-2222-4333-8444-555555555555"), "anchor"), "number": 3}
    code, out = judge(marked.replace("Closes #1", "Closes #1\nCloses #3"), [ANCHOR, second], **rollup)
    check("a second anchor without its artefacts is refused by number", code == 1 and "REFUSED issue #3" in out, out)
    code, out = judge("nothing", [], **rollup)
    check("a roll-up that closes no issue is still held to its marker", code == 1 and "rollup_marker_missing" in out, out)
    code, out = judge("nothing", [], head="automation/issue-registry-1")
    check("an automation refresh that closes no issue passes", code == 0, out)
    code, out = judge("nothing", [], head="feature/x")
    check("any other branch shape is refused without an issue too", code == 1 and "unknown_branch_shape" in out, out)


def step_script(job, marker):
    found = [s for s in re.split(r"\n(?=      - )", job) if marker in s]
    check(f"one step of pr-contract runs {marker}", len(found) == 1, len(found))
    header, body = found[0].split("        run: |\n", 1)
    lines = []
    for line in body.split("\n"):
        if line.strip() and not line.startswith(" " * 10):
            break
        lines.append(line[10:])
    return header, "\n".join(lines)


def scenario_6():
    workflow = (ROOT / ".github/workflows/ci-public.yml").read_text()
    check("a body edit starts a run", re.search(r"types: \[[^\]]*\bedited\b", workflow), "types")
    job = re.split(r"\n  [\w-]+:\n", workflow.split("\n  pr-contract:\n", 1)[1])[0]
    header, script = step_script(job, "scripts/ci/pr_facts.py")
    check("the step is skipped only when a running code run will read the live body",
          re.findall(r"(?m)^        if: (.*)$", header) == ["${{ steps.in_flight.outputs.redundant != 'true' }}"]
          and "continue-on-error" not in header, header)
    env = {**ENV, "RUNNER_TEMP": str(SB), "REPO": REPO, "PR_NUMBER": "50", "HEAD_REF": "issue/1-x",
           "GITHUB_WORKSPACE": str(SB / "tree"), "GITHUB_STEP_SUMMARY": str(SB / "summary.md")}

    def step(body, issue_two=True, text=script):
        api = f"repos/{REPO}"
        known = {f"{api}/pulls/50": pull(body), f"{api}/pulls/50/files": [{"filename": "scripts/ci/tests/x.sh"}],
                 f"{api}/pulls/50/commits": [{"sha": SHA, "commit": {"message": "x"}}], f"{api}/pulls": [],
                 f"{api}/issue": {}, f"{api}/activity": [{"timestamp": "2026-12-20T00:00:00Z"}],
                 "graphql": {"data": {"repository": {"pullRequest": {"closingIssuesReferences": {
                     "totalCount": 0, "nodes": []}}}}}, f"{api}/issues/1": issue(1)}
        if issue_two:
            known[f"{api}/issues/2"] = issue(2)
        (SB / "gh.json").write_text(json.dumps(known))
        (SB / "summary.md").write_text("")
        done = subprocess.run(["bash", "-c", text], capture_output=True, text=True, env=env, cwd=ROOT)
        return done.returncode, done.stdout + done.stderr

    good = "Closes #1\nCloses #2\n\n" + part(1) + "\n" + part(2)
    code, out = step(good)
    check("the step passes two complete issues", code == 0, out)
    code, out = step(good.replace("| FIX.2 |", "| OTHER |"))
    check("an edit that breaks the second issue fails the step and names it in the annotation and summary",
          code == 1 and re.search(r"::error title=pr-contract::.*refuses #2", out)
          and "refuses #2" in (SB / "summary.md").read_text(), out)
    code, out = step(good, issue_two=False)
    check("an unreadable issue fails the step", code != 0 and "::error title=pr-facts::" in out and "issue #2" in out, out)
    mutant = script.replace("exit \"$rc\"", "exit 0")
    code, out = step(good.replace("| FIX.2 |", "| OTHER |"), text=mutant)
    check("mutation control: swallowing the exit code would pass", mutant != script and code == 0, out)


SCENARIOS = {f"PRALL.{n}": globals()[f"scenario_{n}"] for n in range(1, 7)}
wanted = sys.argv[1:] or list(SCENARIOS)
if set(wanted) - set(SCENARIOS):
    sys.exit(f"unknown scenario: {wanted}")
for name in wanted:
    print(f"── {name}")
    SCENARIOS[name]()
print("pr_every_issue: FAILED" if failed else "pr_every_issue: all cases passed")
sys.exit(failed)
