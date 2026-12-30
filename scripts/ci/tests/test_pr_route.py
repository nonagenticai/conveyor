#!/usr/bin/env python3
"""Which branch may target main. Offline: fact files and a stub `gh`.

  python3 -I scripts/ci/tests/test_pr_route.py [PRROUTE.N]

@verify=PRROUTE.1 a new issue/ branch is refused, and a lane from before the start may finish
@verify=PRROUTE.2 the age comes from GitHub's own record and an unreadable one refuses
@verify=PRROUTE.3 an urgent fix needs a stated reason that a closed issue records
@verify=PRROUTE.4 fix/ is for an outside contributor's fork, never for a bot or a session
@verify=PRROUTE.5 no name alone exempts a head from the rules
"""

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
os.chdir(ROOT)
sys.path.insert(0, str(ROOT / "scripts/ci"))
import pr_facts  # noqa: E402

SB = Path(tempfile.mkdtemp(prefix="pr-route."))
REPO, SHA = "nonagenticai/conveyor", "a" * 40
BEFORE, START, AFTER = "2027-01-03T23:59:59Z", "2027-01-04T00:00:00Z", "2027-01-05T00:00:00Z"
OWNER = {"login": "georgiedekker", "type": "User"}
SESSION = {"login": "nonagenticai-claude[bot]", "type": "Bot"}
GUEST = {"login": "guest", "type": "User"}
WHY = "Urgent-fix: the login page answers 500 for every tenant"
# The live rule has no date yet, so the dated cases run the same script with one set. The date is not
# a flag or a variable of the script: a job could then be told another one.
DATED = """import sys; sys.path.insert(0, "scripts/ci")
import datetime as dt, pr_facts
pr_facts.ROUTE_SINCE = dt.datetime(2027, 1, 4, tzinfo=dt.timezone.utc)
import {0}; sys.exit({0}.main())"""
failed = False


def script(name, dated):
    return [sys.executable, "-c", DATED.format(name)] if dated else [sys.executable, f"scripts/ci/{name}.py"]


def check(name, good, detail=""):
    global failed
    print(f"{'ok' if good else 'FAIL'}: {name}" + ("" if good else f"\n    {str(detail)[-1200:]}"))
    failed = failed or not good


def issue(n=12, created=BEFORE, body=""):
    return {"number": n, "created_at": created, "body": body, "labels": []}


def admit(head="issue/12-x", branch=BEFORE, issues=None, body="Closes #12", user=OWNER, source=REPO,
          permission=None, base="main", draft=False, dated=True):
    facts = {"schema": pr_facts.SCHEMA, "repo": REPO, "changed_files": [], "closing_elsewhere": [],
             "commits": [{"sha": SHA, "commit": {"message": "#12 add: x"}}],
             "closing_issues": [issue()] if issues is None else issues,
             "branch_created_at": branch, "author_permission": permission,
             "pull_request": {"draft": draft, "body": body, "user": user, "base": {"ref": base},
                              "head": {"ref": head, "sha": SHA, "repo": source and {"full_name": source}}}}
    path = SB / "facts.json"
    path.write_text(json.dumps(facts))
    done = subprocess.run([*script("pr_admission", dated), "--facts", str(path)],
                          capture_output=True, text=True)
    return done.returncode, done.stdout + done.stderr


def expect(name, code, word="", **kwargs):
    got, out = admit(**kwargs)
    check(name, got == code and word in out, f"exit {got}: {out}")


def scenario_1():
    check("the route rule has no date yet: set it here and in pr_facts.py once a batch route works",
          pr_facts.ROUTE_SINCE is None, pr_facts.ROUTE_SINCE)
    late = {"branch": None, "issues": [issue(12, AFTER)], "dated": False}
    expect("without a date a new issue/ branch still reaches main", 0, **late)
    expect("without a date a fix/ branch in this repository is refused, and sent to the route that is open", 1,
           "use an `issue/<n>-<slug>` branch", head="fix/x", **late)
    expect("a branch GitHub recorded before the start may finish", 0)
    expect("a branch from the start itself is refused", 1, "new_issue_branch", branch=START)
    expect("a later branch is refused and told the route", 1, "tranche/<n>-<slug>", branch=AFTER)
    expect("an old issue does not carry a new branch", 1, "new_issue_branch", branch=AFTER, issues=[issue(12, "2026-11-20T00:00:00Z")])
    expect("an old branch does not carry a new issue", 1, "opened on", issues=[issue(12, AFTER)])
    expect("an old branch does not carry another issue's work", 1, "does not close", issues=[issue(99)])
    expect("an old lane may close newer defects beside its own issue", 0, issues=[issue(), issue(99, AFTER)])
    expect("\"batch\" in the name changes nothing", 1, "new_issue_branch", head="issue/12-batch-9", branch=AFTER)
    expect("a fork's new issue/ branch is refused too", 1, "new_issue_branch", branch=AFTER, user=GUEST,
           source="guest/conveyor", permission="read")
    expect("another base is branch_model's business", 0, branch=AFTER, base="project/ALPHA")


def collected(head, activity, source=REPO, user=OWNER, permission="read", dated=True):
    """pr_facts.py against a `gh` that records its calls."""
    calls = SB / "calls"
    calls.write_text("")
    api = f"repos/{REPO}"
    empty = {"data": {"repository": {"pullRequest": {"closingIssuesReferences": {"totalCount": 0, "nodes": []}}}}}
    known = {
        f"{api}/pulls/50": {"number": 50, "body": "x", "user": user, "changed_files": 0, "commits": 0,
                            "base": {"ref": "main"},
                            "head": {"ref": head, "sha": SHA, "repo": source and {"full_name": source}}},
        f"{api}/pulls/50/files": "", f"{api}/pulls/50/commits": "", "graphql": empty,
        f"repos/{source}/activity": "\n".join(json.dumps(t) for t in activity) if activity is not None else None,
        f"{api}/collaborators/{user['login']}/permission": {"permission": permission} if permission else None,
    }
    (SB / "known.json").write_text(json.dumps(known))
    stub = SB / "bin"
    stub.mkdir(exist_ok=True)
    (stub / "gh").write_text(f"""#!{sys.executable}
import json, sys
args = sys.argv[1:]
open({str(calls)!r}, "a").write(" ".join(args) + "\\n")
key = "graphql" if "graphql" in args else next(a for a in args if a.startswith("repos/")).split("?")[0]
value = json.load(open({str(SB / 'known.json')!r})).get(key)
if value is None:
    sys.exit("HTTP 404 " + key)
print(value if isinstance(value, str) else json.dumps(value))
""")
    (stub / "gh").chmod(0o755)
    out_file = SB / "out.json"
    out_file.unlink(missing_ok=True)
    done = subprocess.run([*script("pr_facts", dated), "--repo", REPO, "--pr", "50", "--out", str(out_file)],
                          capture_output=True, text=True, env={**os.environ, "PATH": f"{stub}:{os.environ['PATH']}"})
    facts = json.loads(out_file.read_text()) if out_file.exists() else None
    return done.returncode, done.stdout + done.stderr, facts, calls.read_text()


def scenario_2():
    code, out, facts, calls = collected("issue/12-x", [BEFORE])
    check("the age is GitHub's branch_creation record for the exact branch",
          code == 0 and facts["branch_created_at"] == BEFORE
          and "ref=refs/heads/issue/12-x" in calls and "activity_type=branch_creation" in calls, (out, calls))
    code, out, facts, _ = collected("issue/12-x", [BEFORE, AFTER, BEFORE])
    check("a deleted and recreated branch counts from its latest creation", facts["branch_created_at"] == AFTER, out)
    code, out, facts, calls = collected("issue/12-x", [AFTER], source="guest/conveyor")
    check("a fork's branch is read in the fork", code == 0 and "repos/guest/conveyor/activity" in calls, calls)
    for name, activity, source in (("an unreadable record", None, REPO), ("no record", [], REPO), ("a deleted fork", [BEFORE], None)):
        code, out, facts, _ = collected("issue/12-x", activity, source=source)
        check(f"{name} refuses, it never passes as old", code == 2 and "pr_fact_unreadable" in out and facts is None, out)
    code, out, facts, calls = collected("issue/12-x", None, dated=False)
    check("without a date the age is not read, so its record cannot stop a PR", code == 0 and "activity" not in calls, out)
    expect("a facts file without the age is unreadable input", 2, branch=None)
    expect("an age without a time zone is unreadable input", 2, branch="2027-01-01T00:00:00")
    check("no commit or author date is read", "committer" not in (ROOT / "scripts/ci/pr_facts.py").read_text(), "")


def scenario_3():
    recorded = [issue(12, AFTER, f"## Goal\nx\n\n{WHY}\n")]
    for head, user in (("issue/12-login", OWNER), ("fix/login", OWNER), ("fix/login", SESSION)):
        got, out = admit(head=head, branch=AFTER, user=user, issues=recorded, body=f"Closes #12\n{WHY}")
        check(f"{head} by {user['login']} passes, and the log names who, which issue and why",
              got == 0 and "::notice" in out and user["login"] in out and "#12" in out and "answers 500" in out, out)
    late = {"head": "issue/12-login", "branch": AFTER}
    expect("a reason the issue does not record is refused", 1, "no issue this PR closes carries the same line",
           body=f"Closes #12\n{WHY}", **late)
    expect("another reason in the issue is refused", 1, "new_issue_branch", body=f"Closes #12\n{WHY}",
           issues=[issue(12, AFTER, "Urgent-fix: something else entirely, stated here")], **late)
    expect("a PR that closes no issue has no record", 1, "new_issue_branch", body=WHY, issues=[], **late)
    expect("the issue alone does not grant it", 1, "new_issue_branch", issues=recorded, **late)
    for text in ("Urgent-fix:", "Urgent-fix: asap", "Urgent-fix: <the reason this cannot wait>",
                 f"<!-- {WHY} -->", f"`{WHY}`", f"```\n{WHY}\n```"):
        expect(f"not a reason: {text!r}", 1, "new_issue_branch", body=f"Closes #12\n{text}",
               issues=[issue(12, AFTER, text)], **late)
    expect("an urgent draft is still a draft", 1, "draft_pr", body=f"Closes #12\n{WHY}", issues=recorded, draft=True, **late)


def scenario_4():
    outside = {"head": "fix/typo", "source": "guest/conveyor", "user": GUEST, "permission": "read"}
    expect("an outside contributor's fix/ needs no unit issue and says so", 0, "small fix", issues=[], body="a typo", **outside)
    expect("and may close a unit issue", 0, **outside)
    for name, change in (
        ("a session's bot in this repository", {"source": REPO, "user": SESSION, "permission": None}),
        ("the owner's account in this repository, which sessions also use", {"source": REPO, "user": OWNER, "permission": None}),
        ("the owner's account from a fork", {"source": "georgiedekker/conveyor", "user": OWNER, "permission": "admin"}),
        ("a writer from a fork", {"permission": "write"}),
        ("a bot from a fork", {"user": SESSION, "permission": "none"}),
        ("a fork whose author's permission is unknown", {"permission": None}),
        ("a fork that no longer exists", {"source": None}),
    ):
        expect(f"{name} is refused", 1, "fix_branch_reserved", **{**outside, **change})
    _, out, facts, calls = collected("fix/typo", None, source="guest/conveyor", user=GUEST)
    check("the permission is GitHub's answer for the PR author",
          facts and facts["author_permission"] == "read" and "collaborators/guest/permission" in calls, out)
    code, out, _, _ = collected("fix/typo", None, source="guest/conveyor", user=GUEST, permission=None)
    check("an unreadable permission refuses", code == 2 and "the permission of guest" in out, out)
    guide = (ROOT / "CONTRIBUTING.md").read_text()
    check("CONTRIBUTING.md documents the same route", "from your fork" in guide and "`fix/<short-slug>`" in guide, "")


def scenario_5():
    bots = {"automation/issue-registry-1": "nonagenticai-ci-bot[bot]", "automation/x": "github-actions[bot]",
            "dependabot/cargo/x": "dependabot[bot]"}
    for head, login in bots.items():
        expect(f"{head} by {login} passes without an issue", 0, head=head, issues=[], body="refresh",
               user={"login": login, "type": "Bot"})
        for user in (SESSION, OWNER):
            expect(f"{head.split('/')[0]}/ by {user['login']} is refused", 1, "automation_head_forbidden",
                   head=head, issues=[], body="refresh", user=user)
    expect("a batch owes the issues it closes", 1, "unit_reference_missing", head="wp/A-11111111-batch", issues=[], body="x")
    docs = {"schema": pr_facts.SCHEMA, "repo": REPO, "changed_files": ["docs/a.md"], "commits": [],
            "closing_issues": [], "closing_elsewhere": [], "branch_created_at": None, "author_permission": None}

    def contract(head, body, base="main"):
        path = SB / "contract.json"
        path.write_text(json.dumps({**docs, "pull_request": {
            "number": 50, "body": body, "created_at": AFTER, "user": OWNER, "draft": False, "labels": [], "state": "open",
            "head": {"ref": head, "sha": SHA, "repo": {"full_name": REPO}}, "base": {"ref": base}}}))
        done = subprocess.run([sys.executable, "scripts/ci/pr_contract.py", "--facts", str(path)], capture_output=True, text=True)
        return done.returncode, done.stdout + done.stderr

    code, out = contract("issue/12-batch-9", "x")
    check("\"batch\" in the name does not admit a docs-only PR", code == 1 and "docs_only_pr" in out, out)
    record = SB / "record.json"
    record.write_text(json.dumps({"tranches": [{"id": "tr0", "number": 0, "state": "authorised"}], "projects": [{"id": "p1", "key": "ALPHA", "status": "active", "meta": {"tranche": 0}}], "wbs_nodes": []}))
    for head, base in (("project/ALPHA", "tranche/0-x"), ("tranche/0-x", "main")):
        path = SB / "contract.json"
        contract(head, "<!-- Rolls-up: tranche 0 -->", base)
        done = subprocess.run([sys.executable, "scripts/ci/pr_contract.py", "--facts", str(path), "--record", str(record)],
                              capture_output=True, text=True)
        check(f"{head} without its Rolls-up marker is refused", done.returncode == 1 and "rollup_marker_missing" in done.stdout, done.stdout)


SCENARIOS = {f"PRROUTE.{n}": globals()[f"scenario_{n}"] for n in range(1, 6)}
wanted = sys.argv[1:] or list(SCENARIOS)
if set(wanted) - set(SCENARIOS):
    sys.exit(f"unknown scenario: {wanted}")
for name in wanted:
    print(f"── {name}")
    SCENARIOS[name]()
print("pr_route: FAILED" if failed else "pr_route: all cases passed")
sys.exit(failed)
