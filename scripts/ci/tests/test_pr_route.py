#!/usr/bin/env python3
"""Which branch may target main. Offline: fact files and a stub `gh`.

  python3 -I scripts/ci/tests/test_pr_route.py [PRROUTE.N]

@verify=PRROUTE.1 from the start only finished tranches reach main, whatever the age of the branch
@verify=PRROUTE.2 the merge queue judges every pull request of the group again, by the time it runs
@verify=PRROUTE.3 an urgent fix needs a stated reason that a closed issue records
@verify=PRROUTE.4 fix/ is for an outside contributor's fork, never for a bot or a session
@verify=PRROUTE.5 no name alone exempts a head from the rules
@verify=PRROUTE.6 an urgent fix shows its undo and a reviewer at the exact head
@verify=PRROUTE.7 who may agree to an urgent fix, with what GitHub really sends, and never its maker
@verify=PRROUTE.8 work the owner named goes straight to main once, until the list ends, and nothing else does
@verify=PRROUTE.9 the carrier entry stays amendable after its own issue lands, and nothing else changes
"""

import json
import os
import re
import shlex
import subprocess
import sys
import tempfile
import types
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
os.chdir(ROOT)
sys.path.insert(0, str(ROOT / "scripts/ci"))
import pr_facts  # noqa: E402

SB = Path(tempfile.mkdtemp(prefix="pr-route."))
REPO, SHA = "nonagenticai/conveyor", "a" * 40
BEFORE, START, AFTER = "2026-12-30T22:59:59Z", "2026-12-30T23:00:00Z", "2027-02-01T09:00:00Z"
OWNER = {"login": "georgiedekker", "type": "User"}
SESSION = {"login": "nonagenticai-claude[bot]", "type": "Bot"}
GUEST = {"login": "guest", "type": "User"}
WHY = "Urgent-fix: the login page answers 500 for every tenant"
LINK = f"https://github.com/{REPO}/pull/50#issuecomment-900"
UNDO = "## Undo\n\nRevert the merge commit; no data changes.\n"
MADE = "Made-by: conveyor-contributor, session 9f8e7d6c"
FULL = f"Closes #12\n{WHY}\n{MADE}\nUrgent-review: {SHA} {LINK}\n\n{UNDO}"


WHO = "Reviewed-by: conveyor-reviewer, session 0a1b2c3d\nChecked: the diff, the failing request and the rollback at this commit"
AGREED = f"Urgent-review: agreed {SHA}\n{WHO}"


def review(login="reviewer", text=AGREED, **change):
    """What GitHub says about the comment the PR points to."""
    return {"url": LINK, "number": 50, "login": login, "text": text, "state": None, "commit": None, "standing": "writer", **change}


# The same script, with the clock of the runner set. The clock is not a flag or a variable of the
# script: a job could then be told another time.
AT = """import sys; sys.path.insert(0, "scripts/ci")
import datetime as dt, types, pr_facts
class Clock(dt.datetime):
    @classmethod
    def now(cls, tz=None):
        return dt.datetime.fromisoformat({0!r}).astimezone(tz)
pr_facts.dt = types.SimpleNamespace(datetime=Clock, timezone=dt.timezone)
import {1}; sys.exit({1}.main())"""
failed = False


def script(name, now):
    return [sys.executable, "-c", AT.format(now.replace("Z", "+00:00"), name)]


def check(name, good, detail=""):
    global failed
    print(f"{'ok' if good else 'FAIL'}: {name}" + ("" if good else f"\n    {str(detail)[-1200:]}"))
    failed = failed or not good


def issue(n=12, created=BEFORE, body=""):
    return {"number": n, "created_at": created, "body": body, "labels": []}


def pull(n=50, head="issue/12-x", body="Closes #12", user=OWNER, source=REPO, base="main"):
    return {"number": n, "body": body, "user": user, "base": {"ref": base}, "changed_files": 0, "commits": 0,
            "head": {"ref": head, "sha": SHA, "repo": source and {"full_name": source}}}


def admit(issues=None, permission=None, now=AFTER, agreed=None, **kwargs):
    facts = {"schema": pr_facts.SCHEMA, "repo": REPO, "changed_files": [], "closing_elsewhere": [], "commits": [],
             "closing_issues": [issue()] if issues is None else issues,
             "author_permission": permission, "urgent_review": agreed, "pull_request": pull(**kwargs)}
    path = SB / "facts.json"
    path.write_text(json.dumps(facts))
    done = subprocess.run([*script("pr_route", now), "--facts", str(path)], capture_output=True, text=True)
    return done.returncode, done.stdout + done.stderr


def expect(name, code, word="", **kwargs):
    got, out = admit(**kwargs)
    check(name, got == code and word in out, f"exit {got}: {out}")


def scenario_1():
    check("the start is midnight, 31 December 2026, in the Netherlands",
          pr_facts.ROUTE_SINCE.isoformat() == "2026-12-31T00:00:00+01:00", pr_facts.ROUTE_SINCE)
    expect("one second before the start an issue/ branch may still go to main", 0, now=BEFORE)
    expect("before the start a refusal points to the route that is open", 1, "use an `issue/<n>-<slug>` branch",
           head="fix/x", now=BEFORE)
    expect("from the start itself it is refused", 1, "tranche_route_only", now=START)
    got, out = admit()
    check("the refusal names the tranche route and the urgent route",
          got == 1 and "tranche/<n>-<slug>" in out and "Urgent-fix: <reason>" in out, out)
    for head in ("fix/x", "automation/x"):
        got, out = admit(head=head)
        check(f"so does the refusal of {head}", got == 1 and "tranche/<n>-<slug>" in out and "Urgent-fix: <reason>" in out
              and "use an `issue/" not in out, out)
    expect("an old issue changes nothing", 1, "tranche_route_only", issues=[issue(12, "2026-11-01T00:00:00Z")])
    expect("\"batch\" in the name changes nothing", 1, "tranche_route_only", head="issue/12-batch-9")
    expect("a fork's issue/ branch is refused too", 1, "tranche_route_only", user=GUEST, source="guest/conveyor",
           permission="read")
    for head in ("wp/A-11111111-x", "project/ALPHA", "lane/x", "publish/x", "tranche-0"):
        expect(f"{head} is refused", 1, "tranche_route_only", head=head)
    for now in (BEFORE, AFTER):
        expect(f"the console's publish/design- branch is refused by name ({now})", 1, "publish_branch_retired", head="publish/design-20261120-115239-01a1f8cd", now=now)
    got, out = admit(head="publish/design-7")
    check("and it names the way that publishes the pack", "run publish-pack.yml" in out and "tranche_route_only" not in out, out)
    expect("a tranche roll-up is admitted here and judged by branch_model", 0, head="tranche/0-x")
    for source in ("guest/conveyor", None):
        expect(f"a tranche/ branch of {source} is not a roll-up", 1, "tranche_fork_forbidden", head="tranche/0-x", source=source)
    expect("another base is branch_model's business", 0, base="project/ALPHA")
    text = (ROOT / "scripts/ci/pr_facts.py").read_text() + (ROOT / "scripts/ci/pr_route.py").read_text()
    check("no variable of the job can move the start", "environ" not in text and "getenv" not in text, "")


def stubbed(name, argv, known, now=AFTER):
    """The script against a `gh` that records its calls and fails on anything unknown."""
    calls = SB / "calls"
    calls.write_text("")
    empty = {"data": {"repository": {"pullRequest": {"closingIssuesReferences": {"totalCount": 0, "nodes": []}}}}}
    (SB / "known.json").write_text(json.dumps({"graphql": empty, **known}))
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
    done = subprocess.run([*script(name, now), *argv], capture_output=True, text=True,
                          env={**os.environ, "PATH": f"{stub}:{os.environ['PATH']}"})
    return done.returncode, done.stdout + done.stderr, calls.read_text()


def reads(row):
    api = f"repos/{REPO}/pulls/{row['number']}"
    return {api: row, f"{api}/files": "", f"{api}/commits": "", f"repos/{REPO}/issues/12": issue()}


def collected(head, source=REPO, user=OWNER, permission="read", body="x", extra=None):
    out_file = SB / "out.json"
    out_file.unlink(missing_ok=True)
    known = {**reads(pull(head=head, body=body, source=source, user=user)), **(extra or {})}
    known[f"repos/{REPO}/collaborators/{user['login']}/permission"] = {"permission": permission} if permission else None
    code, out, calls = stubbed("pr_facts", ["--repo", REPO, "--pr", "50", "--out", str(out_file)], known)
    return code, out, json.loads(out_file.read_text()) if out_file.exists() else None, calls


def queue(rows, now=AFTER, subjects=None, total=None, ref=None, missing=None):
    subjects = subjects or [f"#12 add: x (#{row['number']})\n\nCloses #1 (#99)" for row in rows]
    known = {f"repos/{REPO}/compare/main...{SHA}": {
        "total_commits": len(subjects) if total is None else total,
        "commits": [{"sha": SHA, "commit": {"message": text}} for text in subjects]}}
    for row in rows:
        known.update(reads(row))
    known.pop(missing, None)
    ref = ref or f"refs/heads/gh-readonly-queue/main/pr-{rows[-1]['number']}-{'b' * 40}"
    return stubbed("pr_route", ["--queue", "--repo", REPO, "--ref", ref, "--head", SHA], known, now)


def ends(text, env, code, name, word=""):
    """The step's own shell text, run as it stands: a refusal must be the exit code of the step."""
    text = "".join(line[10:] + "\n" for line in text.split("\n\n")[0].splitlines())
    known = {**os.environ, "RUNNER_TEMP": str(SB), "GITHUB_STEP_SUMMARY": str(SB / "summary"), **env}
    # The queue step only warns before the start, so its clock is set as in `script`.
    shim = SB / "shim"
    shim.mkdir(exist_ok=True)
    (shim / "python3").write_text(f"#!/usr/bin/env bash\nwhile [ \"$1\" != scripts/ci/pr_route.py ]; do shift; done\nshift\n"
                                  f"exec {shlex.join(script('pr_route', AFTER))} \"$@\"\n")
    (shim / "python3").chmod(0o755)
    known["PATH"] = f"{shim}:{known['PATH']}"

    def runs(shell):
        return subprocess.run(["bash", "-c", shell], capture_output=True, text=True, env=known)
    done = runs(text)
    check(f"a refusal is the exit code of the {name}", done.returncode == code and word in done.stdout,
          f"exit {done.returncode}: {done.stdout}{done.stderr}")
    for tail in ("|| true", "|| :"):
        check(f"mutation control: with `{tail}` the {name} would pass", runs(f"{text.rstrip()} {tail}\n").returncode == 0, "")


def scenario_2():
    bot = {"login": "nonagenticai-ci-bot[bot]", "type": "Bot"}
    lane, clean = pull(50), pull(51, "automation/x", "refresh", bot)
    code, out, _ = queue([lane])
    check("a PR that was green before the start is refused in the queue after it", code == 1 and "tranche_route_only" in out, out)
    code, out, calls = queue([lane, clean])
    check("a clean last PR does not carry an earlier one through", code == 1 and "PR #50 (`issue/12-x`)" in out
          and "pulls/51" in calls, out)
    code, out, _ = queue([clean, pull(52, "tranche/0-x", "Rolls-up: tranche 0")])
    check("a bot's PR and a tranche roll-up pass together", code == 0, out)
    known = pull(53, "issue/12-login", f"Closes #12\n{WHY}")
    code, out, _ = queue([known])
    check("an urgent fix without its record is refused here too", code == 1 and "no issue this PR closes" in out, out)
    code, out, _ = queue([lane], now=BEFORE)
    check("before the start the queue step only reports", code == 0 and "rehearsal" in out and "::error" not in out, out)
    for name, change in (
        ("a group that cannot be read", {"missing": f"repos/{REPO}/compare/main...{SHA}"}),
        ("a PR that cannot be read", {"missing": f"repos/{REPO}/pulls/51"}),
        ("a list that was cut short", {"total": 3}),
        ("a commit that names no PR", {"subjects": ["#12 add: x", "x (#51)"]}),
        ("a number that is not at the end of the subject", {"subjects": ["x (#50) y", "x (#51)"]}),
        ("a group that does not end in the PR of its ref", {"subjects": ["x (#51)", "x (#50)"]}),
        ("a ref of another shape", {"ref": "refs/heads/main"}),
    ):
        code, out, _ = queue([clean, clean], **change)
        check(f"{name} refuses", code == 2 and "::error" in out and "pr_fact_unreadable" in out, out)
        code, out, _ = queue([clean, clean], now=BEFORE, **change)
        check(f"{name} is a warning before the start", code == 0 and "::warning" in out, out)
    flow = (ROOT / ".github/workflows/ci-public.yml").read_text()
    job = flow[flow.index("\n  checks:\n"):flow.index("\n  merge-verdict:\n")]
    step = job[job.index("every branch in this merge group may target main"):job.index("the PR contract holds, and a body edit")]
    check("the required `checks` job runs it in the queue, and a failure is a failure",
          [line.strip() for line in step.splitlines() if re.match(r" +(if|continue-on-error):", line)]
          == ["if: ${{ github.event_name == 'merge_group' }}"] and "pr_route.py --queue" in step
          and not re.search(r"(?m)^    continue-on-error:", job), step)
    ends(step.partition("        run: |\n")[2], {"QUEUE_REF": "refs/heads/main", "QUEUE_HEAD": SHA, "REPO": REPO}, 2, "queue step")
    check("the job may read issues and pull requests", "issues: read" in job and "pull-requests: read" in job, "")
    # The same question in the pr-contract job, run as it stands there. `fix/` in this repository is
    # refused on any date.
    step = flow[flow.index("      - name: the PR's branch may target main\n"):]
    header, _, rest = step.partition("        run: |\n")
    contract = flow[flow.index("\n  pr-contract:\n"):flow.index("\n  checks:\n")]
    check("a red pr-contract job stays red", not re.search(r"(?m)^    continue-on-error:", contract), "")
    facts = {"schema": pr_facts.SCHEMA, "repo": REPO, "changed_files": [], "closing_elsewhere": [], "commits": [],
             "closing_issues": [issue()], "author_permission": None, "pull_request": pull(head="fix/x")}
    (SB / "pr-facts.json").write_text(json.dumps(facts))

    check("the step runs in every pr-contract job that is not a repeat", header.strip().splitlines()[1:] == [
        "        if: ${{ !cancelled() && steps.in_flight.outputs.redundant != 'true' }}"], header)
    ends(rest, {}, 1, "pr-contract step", "fix_branch_reserved")
    now, slept = [pr_facts.STARTED], []

    def slow(*_args, timeout, **_kwargs):
        now[0] += timeout
        raise subprocess.TimeoutExpired("gh", timeout)
    real = pr_facts.subprocess.run, pr_facts.time
    pr_facts.subprocess.run = slow
    pr_facts.time = types.SimpleNamespace(monotonic=lambda: now[0], sleep=lambda s: (slept.append(s), now.__setitem__(0, now[0] + s)))
    try:
        for _ in range(20):
            try:
                pr_facts.gh("x", "y")
            except pr_facts.Unreadable:
                pass
    finally:
        pr_facts.subprocess.run, pr_facts.time = real
    spent = now[0] - pr_facts.STARTED
    minutes = int(re.search(r"timeout-minutes: (\d+)", job)[1])
    check("when GitHub does not answer, all reads together end within half the time of the job",
          slept and spent <= minutes * 60 / 2, f"{spent} s of {minutes * 60} s")


def scenario_3():
    recorded = [issue(12, AFTER, f"## Goal\nx\n\n{WHY}\n")]
    for head, user in (("issue/12-login", OWNER), ("fix/login", OWNER), ("fix/login", SESSION)):
        got, out = admit(head=head, user=user, issues=recorded, body=FULL, agreed=review())
        check(f"{head} by {user['login']} passes, and the log names who, which issue and why",
              got == 0 and "::notice" in out and user["login"] in out and "#12" in out and "answers 500" in out, out)
    late = {"head": "issue/12-login"}
    expect("a reason the issue does not record is refused", 1, "no issue this PR closes carries the same line",
           body=f"Closes #12\n{WHY}", **late)
    expect("another reason in the issue is refused", 1, "tranche_route_only", body=f"Closes #12\n{WHY}",
           issues=[issue(12, AFTER, "Urgent-fix: something else entirely, stated here")], **late)
    expect("a PR that closes no issue has no record", 1, "tranche_route_only", body=WHY, issues=[], **late)
    expect("the issue alone does not grant it", 1, "tranche_route_only", issues=recorded, **late)
    for text in ("Urgent-fix:", "Urgent-fix: asap", "Urgent-fix: <the reason this cannot wait>",
                 f"<!-- {WHY} -->", f"`{WHY}`", f"```\n{WHY}\n```"):
        expect(f"not a reason: {text!r}", 1, "tranche_route_only", body=f"Closes #12\n{text}",
               issues=[issue(12, AFTER, text)], **late)


def scenario_6():
    """What an urgent fix must show. The four conditions are those of the owner decision of 2026-12-31."""
    recorded = [issue(12, AFTER, f"## Goal\nx\n\n{WHY}\n")]

    def said(name, code, word, body=FULL, agreed=review(), head="issue/12-login", **kwargs):
        expect(name, code, word, head=head, issues=recorded, body=body, agreed=agreed, **kwargs)

    said("a reviewer at the exact head and an undo are enough", 0, f"agreed at {SHA}")
    for name, body in (("no undo section", FULL.replace(UNDO, "")), ("an empty undo section", FULL.replace("Revert the merge commit; no data changes.", "")),
                       ("an undo of one word", FULL.replace("Revert the merge commit; no data changes.", "revert")),
                       ("the undo as a placeholder", FULL.replace("Revert the merge commit; no data changes.", "<how to go back to the state before>")),
                       ("the undo in a comment", FULL.replace(UNDO, f"<!--\n{UNDO}-->"))):
        said(f"{name} is refused", 1, "`## Undo`", body=body)
    said("an undo that is only a command counts", 0, "urgent fix by", body=FULL.replace("Revert the merge commit; no data changes.", "```\ngit revert <merge commit>\n```"))
    said("no reviewer line is refused", 1, "Urgent-review", body=FULL.replace("Urgent-review:", "Reviewed:"), agreed=None)
    said("a short commit id is refused", 1, "Urgent-review", body=FULL.replace(SHA, SHA[:10]), agreed=None)
    said("a push after the review makes it void", 1, "is not the current head", body=FULL.replace(SHA, "b" * 40), agreed=review(text=AGREED.replace(SHA, "b" * 40)))
    said("a new id in the PR does not renew the review", 1, "does not say", agreed=review(text=AGREED.replace(SHA, "b" * 40)))
    said("a comment that refuses is no agreement", 1, "does not say", agreed=review(text=AGREED.replace("agreed", "refused")))
    said("a comment that quotes the line in code is no agreement", 1, "does not say", agreed=review(text=f"`Urgent-review: agreed {SHA}`\n{WHO}"))
    said("a comment on another PR is refused", 1, "belongs to", agreed=review(number=51))
    said("a comment on the issue counts", 0, "agreed at", agreed=review(number=12))
    said("an approving review at this commit with the same lines counts", 0, "agreed at", agreed=review(state="APPROVED", commit=SHA))
    said("an approving review without a text does not", 1, "does not say", agreed=review(text="", state="APPROVED", commit=SHA))
    said("an approving review of another commit does not", 1, "does not say", agreed=review(state="APPROVED", commit="b" * 40))
    said("a dismissed review does not", 1, "does not say", agreed=review(state="DISMISSED", commit=SHA))
    for name, text, word in (
        ("without who reviewed", AGREED.replace("Reviewed-by", "By"), "who reviewed"),
        ("with a role and no session", AGREED.replace(", session 0a1b2c3d", ""), "who reviewed"),
        ("with the placeholder for the reviewer", AGREED.replace("conveyor-reviewer, session 0a1b2c3d", "<agent role>, session <id>"), "who reviewed"),
        ("without what was checked", AGREED.split("\nChecked")[0], "what was checked"),
        ("with one word for what was checked", AGREED.split("Checked:")[0] + "Checked: all", "what was checked"),
        ("with the placeholder for what was checked", AGREED.split("Checked:")[0] + "Checked: <what was checked, in one line>", "what was checked"),
    ):
        said(f"an agreement {name} is refused", 1, word, agreed=review(text=text))
    said("an agreement of github-actions[bot] is refused", 1, "is an automation account", agreed=review(login="github-actions[bot]", standing="automation"))
    said("a review that asks for changes is no agreement", 1, "does not say", agreed=review(state="CHANGES_REQUESTED", commit=SHA))
    said("the word of an account from outside does not count", 1, "from outside", agreed=review(standing="outsider"))
    open_question = "NOT checked: whether the reviewer is independent"
    said("one app for both: the log says that independence is not checked", 0, open_question, user=SESSION, agreed=review(login=SESSION["login"], standing="session"))
    said("two logins: the log says the same", 0, open_question)
    said("a refusal says it too", 1, open_question, agreed=review(text="fine"))
    said("the log names the role, the session and what was checked", 0,
         "conveyor-reviewer, session 0a1b2c3d, agreed at " + SHA)
    said("the log repeats what was checked", 0, "checked: the diff, the failing request")
    said("that it is one problem is not checked, and the log says so", 0, "NOT checked: that it solves one problem")
    said("the log says that the order of the tranches does not hold", 0, "the order of the tranches")
    got, out = admit(head="issue/12-login", issues=recorded, body=FULL, agreed=review())
    check("nothing calls the review proven or independent", got == 0 and "proven" not in out and out.count("independent") == 1, out)
    for head in ("wp/A-11111111-x", "project/ALPHA", "lane/x"):
        said(f"{head} never qualifies", 1, "tranche_route_only", head=head)


# What GitHub sent on 2027-01-01 for this repository, without the fields that nothing reads.
OWNER_ROW = {"user": {"login": "georgiedekker", "id": 11147883, "type": "User"}, "author_association": "CONTRIBUTOR", "performed_via_github_app": None}
SESSION_APP = {"id": 4751912, "slug": "nonagenticai-claude", "owner": {"login": "nonagenticai", "id": 243552026, "type": "Organization"}}
SESSION_ROW = {"user": {"login": "nonagenticai-claude[bot]", "id": 322182435, "type": "Bot"}, "author_association": "CONTRIBUTOR",
               "performed_via_github_app": SESSION_APP}
ACTIONS_ROW = {"user": {"login": "github-actions[bot]", "id": 41898282, "type": "Bot"}, "author_association": "CONTRIBUTOR",
               "performed_via_github_app": {"id": 15368, "slug": "github-actions"}}
BUMP_ROW = {"user": {"login": "nonagentic-security-bump[bot]", "id": 351958980, "type": "Bot"}, "author_association": "CONTRIBUTOR",
            "performed_via_github_app": {"id": 5594797, "slug": "nonagentic-security-bump"}}
# An outsider with one merged pull request gets the same association as the owner.
GUEST_ROW = {"user": {"login": "guest", "id": 583231, "type": "User"}, "author_association": "CONTRIBUTOR", "performed_via_github_app": None}


def scenario_7():
    """From GitHub's answer to the verdict: `pr_facts.py` reads, `pr_route.py` decides."""
    comment = f"repos/{REPO}/issues/comments/900"
    formal = f"repos/{REPO}/pulls/50/reviews/900"
    levels = {"georgiedekker": "admin", "guest": "read"}

    def said(name, row, code, word, body=FULL, text=AGREED, user=SESSION, at=comment, source=REPO, drop=(), **answers):
        row = {"body": text, "issue_url": f"https://api.github.com/repos/{REPO}/issues/50", **row}
        if at == formal:  # a review has other fields, and none that names an app
            row = {**{key: value for key, value in row.items() if key not in ("performed_via_github_app", "issue_url")}, "state": "APPROVED", "commit_id": SHA}
            body = body.replace("#issuecomment-", "#pullrequestreview-")
        known = {at: row, f"repos/{REPO}/issues/12": issue(body=WHY),
                 **{f"repos/{REPO}/collaborators/{login}/permission": {"permission": level} for login, level in {**levels, **answers}.items() if login not in drop}}
        got, out, facts, _ = collected("issue/12-login", source=source, body=body, user=user, permission=levels.get(user["login"], "none"), extra=known)
        if facts:
            (SB / "real.json").write_text(json.dumps(facts))
            done = subprocess.run([*script("pr_route", AFTER), "--facts", str(SB / "real.json")], capture_output=True, text=True)
            got, out = done.returncode, done.stdout + done.stderr
        check(name, got == code and word in out, f"exit {got}: {out}")

    by_hand = AGREED.replace("conveyor-reviewer, session 0a1b2c3d", "owner, session none")
    said("the owner, whom GitHub calls a CONTRIBUTOR, is admitted", OWNER_ROW, 0, f"agreed at {SHA}")
    said("also without an agent", OWNER_ROW, 0, f"agreed at {SHA}", text=by_hand)
    said("also in a review", OWNER_ROW, 0, f"agreed at {SHA}", at=formal)
    said("the app of the sessions is admitted", SESSION_ROW, 0, f"agreed at {SHA}")
    said("also in a review", SESSION_ROW, 0, f"agreed at {SHA}", at=formal)
    said("also on a repair that the owner's account opened", SESSION_ROW, 0, f"agreed at {SHA}", user=OWNER)
    for level in ("maintain", "write"):
        said(f"a person with {level} access is admitted", GUEST_ROW, 0, f"agreed at {SHA}", guest=level)

    bot, outside = "is an automation account", "is an account from outside"
    for level in ("read", "triage", "none"):
        said(f"an outsider with one merged pull request and {level} access is refused", GUEST_ROW, 1, outside, guest=level)
    for association in ("OWNER", "MEMBER", "COLLABORATOR"):
        said(f"{association} beside a name decides nothing", {**GUEST_ROW, "author_association": association}, 1, outside)
    said("the author of a fork is refused on a fork", GUEST_ROW, 1, outside, source="guest/conveyor", user=GUEST)
    said("an access that cannot be read refuses", GUEST_ROW, 2, "the permission of guest", drop=("guest",))
    said("github-actions[bot], as which any workflow can write, is refused", ACTIONS_ROW, 1, bot)
    said("also in a review", ACTIONS_ROW, 1, bot, at=formal)
    said("another app of the same organisation is refused", BUMP_ROW, 1, bot)
    said("an app with the name of the sessions' app is refused", {**SESSION_ROW, "user": {**SESSION_ROW["user"], "id": 999}, "performed_via_github_app": {**SESSION_APP, "id": 998}}, 1, bot)
    said("also in a review", {**SESSION_ROW, "user": {**SESSION_ROW["user"], "id": 999}}, 1, bot, at=formal)
    said("a comment of that account through another app is refused", {**SESSION_ROW, "performed_via_github_app": {"id": 998}}, 1, bot)
    said("and one that names no app", {**SESSION_ROW, "performed_via_github_app": None}, 1, bot)
    said("a comment that an app wrote under the owner's name is refused", {**OWNER_ROW, "performed_via_github_app": {"id": 998}}, 1, bot)
    said("an organisation is refused", {**OWNER_ROW, "user": {"login": "nonagenticai", "id": 243552026, "type": "Organization"}}, 1, bot)
    said("the app needs its three lines as well", SESSION_ROW, 1, "does not say who reviewed", text=f"Urgent-review: agreed {SHA}")
    said("the app cannot do without a session", SESSION_ROW, 1, "names no session", text=by_hand)

    made = "made this repair and cannot agree"
    mine = AGREED.replace("0a1b2c3d", "9f8e7d6c")
    said("the session that made the repair is refused", SESSION_ROW, 1, made, text=mine)
    said("also under the owner's account", OWNER_ROW, 1, made, text=mine)
    said("also with the long form of its id", SESSION_ROW, 1, made, text=AGREED.replace("0a1b2c3d", "9F8E7D6C-3a27-4311-921b-acc75d4cfd6b"))
    said("also as the second of two makers", SESSION_ROW, 1, made, body=FULL.replace(MADE, f"{MADE}\nMade-by: helper, session 0a1b2c3d"))
    said("the owner does not agree to a repair that the same account opened", OWNER_ROW, 1, "opened this PR and cannot agree", user=OWNER)
    said("a repair that names no maker is refused", SESSION_ROW, 1, "`Made-by:", body=FULL.replace(MADE + "\n", ""))
    said("a maker in a comment of the body is none", SESSION_ROW, 1, "`Made-by:", body=FULL.replace(MADE, f"<!-- {MADE} -->"))
    none = FULL.replace("session 9f8e7d6c", "session none")
    said("the app cannot say that it made a repair without a session", OWNER_ROW, 1, "is not a person", body=none)
    said("a person can", SESSION_ROW, 0, f"agreed at {SHA}", body=none, user=OWNER)

    code, out, _, _ = collected(head="issue/12-login", body=FULL, extra={f"repos/{REPO}/issues/12": issue()})
    check("a comment that does not exist refuses", code == 2 and "Urgent-review" in out, out)


def scenario_4():
    outside = {"head": "fix/typo", "source": "guest/conveyor", "user": GUEST, "permission": "read"}
    expect("an outside contributor's fix/ needs no unit issue", 0, issues=[], body="a typo", **outside)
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
    _, out, facts, calls = collected("fix/typo", source="guest/conveyor", user=GUEST)
    check("the permission is GitHub's answer for the PR author",
          facts and facts["author_permission"] == "read" and "collaborators/guest/permission" in calls, out)
    code, out, _, _ = collected("fix/typo", source="guest/conveyor", user=GUEST, permission=None)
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
    docs = {"schema": pr_facts.SCHEMA, "repo": REPO, "changed_files": ["docs/a.md"], "commits": [],
            "closing_issues": [], "closing_elsewhere": [], "author_permission": None}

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
    record.write_text(json.dumps({"tranches": [{"id": "tr0", "number": 0, "name": "Tranche 0", "state": "authorised"}], "projects": [{"id": "p1", "key": "ALPHA", "status": "active", "meta": {"tranche": 0}}], "wbs_nodes": []}))
    for head, base in (("project/ALPHA", "tranche/0-tranche-0"), ("tranche/0-tranche-0", "main")):
        path = SB / "contract.json"
        contract(head, "<!-- Rolls-up: tranche 0 -->", base)
        done = subprocess.run([sys.executable, "scripts/ci/pr_contract.py", "--facts", str(path), "--record", str(record)],
                              capture_output=True, text=True)
        check(f"{head} without its Rolls-up marker is refused", done.returncode == 1 and "rollup_marker_missing" in done.stdout, done.stdout)


def scenario_8():
    """The one-time list, in the pull request's own check and in the merge queue."""
    data = json.loads((ROOT / "scripts/ci/route_once.json").read_text())
    end = pr_facts.when(data["until"])
    now = (end - pr_facts.dt.timedelta(seconds=1)).isoformat()
    numbers = [number for row in data["entries"] for number in row["issues"]]
    check("no issue is on the list twice", len(numbers) == len(set(numbers)), numbers)
    check("every entry has its conditions, and a ruling or none yet", all(
        row["conditions"] and (row["ruling"] is None or row["ruling"].startswith("owner decision of ")) for row in data["entries"]), data)
    sent = {"state": "open", "state_reason": None}

    proof = f"Reviewed-head: {SHA}\nReviewed-by: conveyor-reviewer, session 0a1b2c3d"

    def both(name, code, word, head, closes, now=now, files=(), source=REPO, proof=proof, elsewhere=(), **change):
        rows = [{**issue(n), **sent, **change} for n in closes]
        body = " ".join(f"Closes #{n}" for n in closes) + "".join(f" Closes {where}" for where in elsewhere) + f"\n{proof}"
        facts = {"schema": pr_facts.SCHEMA, "repo": REPO, "changed_files": list(files), "closing_elsewhere": list(elsewhere), "commits": [],
                 "closing_issues": rows, "author_permission": None, "urgent_review": None,
                 "pull_request": {**pull(head=head, source=source, body=body), "changed_files": len(files)}}
        (SB / "facts.json").write_text(json.dumps(facts))
        done = subprocess.run([*script("pr_route", now), "--facts", str(SB / "facts.json")], capture_output=True, text=True)
        out = done.stdout + done.stderr
        check(name, done.returncode == code and word in out, f"exit {done.returncode}: {out}")
        known = {f"repos/{REPO}/compare/main...{SHA}": {"total_commits": 1, "commits": [{"sha": SHA, "commit": {"message": "add: x (#50)"}}]},
                 **reads(facts["pull_request"]), f"repos/{REPO}/pulls/50/files": "\n".join(json.dumps(path) for path in files),
                 **{f"repos/{REPO}/issues/{row['number']}": row for row in rows}}
        ref = f"refs/heads/gh-readonly-queue/main/pr-50-{'b' * 40}"
        got, out, _ = stubbed("pr_route", ["--queue", "--repo", REPO, "--ref", ref, "--head", SHA], known, now)
        check(f"{name}, in the queue", got == code and word in out, f"exit {got}: {out}")

    for row in data["entries"]:
        code, word = (0, "NOT checked here: " + row["conditions"]) if row["ruling"] else (1, "has not decided")
        both(f"{row['issues']}: {'admitted, with its conditions' if row['ruling'] else 'refused without a ruling'}", code, word,
             f"issue/{row['issues'][0]}-any-name", row["issues"])
    # #4626 itself may change the list, so it is no example.
    one = next(row["issues"] for row in data["entries"] if row["ruling"] and len(row["issues"]) == 1 and row["issues"] != [4626])
    two = next(row["issues"] for row in data["entries"] if row["ruling"] and len(row["issues"]) == 2)
    head = f"issue/{one[0]}-x"
    no = "tranche_route_only"
    both("work that is not on the list is refused", 1, no, "issue/12-x", [12])
    both("a listed branch that closes other work is refused", 1, "must close exactly", head, [12])
    both("a listed branch that closes more is refused", 1, "must close exactly", head, [*one, 12])
    both("a listed branch that closes its issue in another repository is refused", 1, "must close exactly", head, one,
         elsewhere=["other/repo#12"])
    both("a listed branch that closes nothing is refused", 1, "must close exactly", head, [])
    both("half of a pair is refused", 1, "must close exactly", f"issue/{two[0]}-x", two[:1])
    both("other work that closes a listed issue is refused", 1, no, "issue/12-x", one)
    both("a pull request that only refers to a listed part is refused", 1, no, "issue/4717-x", [])
    both("a fork is refused", 1, "not in this repository", head, one, source="guest/conveyor")
    both("an entry that landed is used up", 1, "used up", head, one, state="closed", state_reason="completed")
    both("also when its issue is opened again", 1, "used up", head, one, state_reason="reopened")
    both("from its end the list admits nothing", 1, "the list ended", head, one, now=end.isoformat())
    both("nobody changes the list and uses it", 1, "changes the list", head, one, files=["scripts/ci/route_once.json"])
    for name, text in (("no reviewed head", proof.split("\n")[1]), ("no reviewer", proof.split("\n")[0]),
                       ("a head from before a push", proof.replace(SHA, "b" * 40)), ("an old head beside the new one", f"Reviewed-head: {'b' * 40}\n{proof}"),
                       ("a short commit id", proof.replace(SHA, SHA[:12])), ("the lines in a comment", f"<!--\n{proof}\n-->")):
        both(f"{name} is refused", 1, "the body does not say once", head, one, proof=text)
    for other in (f"wp/A-11111111-{one[0]}", "project/ALPHA", f"fix/{one[0]}-x"):
        both(f"{other} is refused", 1, "", other, one)

    # The list waives nothing else: no workflow reads it, and the route check is only run, never used as a condition.
    flows = {file.name: file.read_text() for file in (ROOT / ".github/workflows").glob("*.yml")}
    check("no workflow reads the list", not any("route_once" in text for text in flows.values()), "")
    runs = [line.strip() for text in flows.values() for line in text.splitlines() if "scripts/ci/pr_route.py" in line]
    check("the route check runs as its own test, in pr-static, the pull request and the queue, and nowhere else",
          len(runs) == 3 and all(line.startswith("python3 ") for line in runs), runs)
    check("and it hands no result to another step", "GITHUB_OUTPUT" not in (ROOT / "scripts/ci/pr_route.py").read_text(), "")

    # Listed work is not its project's one pull request, and does not wait for it: that is `pr_contract.py`.
    done = subprocess.run([sys.executable, "-I", "scripts/ci/tests/test_rollup_scenarios.py", "PRROUTE.8"], capture_output=True, text=True)
    print(done.stdout.rstrip())
    check("one PR per project: every case of listed work", done.returncode == 0 and "ok: PRROUTE.8" in done.stdout, done.stdout + done.stderr)


def scenario_9():
    """The carrier entry stays the list's amend mechanism after its own issue lands (#4829).

    The carrier (#4626, `LIST_ISSUE`) is the only entry that may change the list, and its issue has
    landed, so it is closed. The entry must not be spent by that, or no pull request could correct or
    extend the list before `until`. Everything else holds: a non-carrier entry is still used up by its
    landing, a pull request that is not the carrier may not change the list, an entry with no ruling is
    still refused, and `until` still bounds the carrier.
    """
    import pr_route
    data = json.loads((ROOT / "scripts/ci/route_once.json").read_text())
    end = pr_facts.when(data["until"])
    now = (end - pr_facts.dt.timedelta(seconds=1)).isoformat()
    carrier = [pr_route.LIST_ISSUE]
    other = next(row for row in data["entries"]
                 if row["ruling"] and row["issues"] != carrier and len(row["issues"]) == 1)
    proof = f"Reviewed-head: {SHA}\nReviewed-by: conveyor-reviewer, session 0a1b2c3d"

    def run(name, code, word, head, closes, state, files=(), now=now, proof=proof):
        rows = [{"number": n, "state": state, "state_reason": None if state == "open" else "completed",
                 "created_at": BEFORE, "body": "", "labels": []} for n in closes]
        body = " ".join(f"Closes #{n}" for n in closes) + f"\n{proof}"
        facts = {"schema": pr_facts.SCHEMA, "repo": REPO, "changed_files": list(files), "closing_elsewhere": [],
                 "commits": [], "closing_issues": rows, "author_permission": None, "urgent_review": None,
                 "pull_request": {**pull(head=head, body=body), "changed_files": len(files)}}
        (SB / "facts9.json").write_text(json.dumps(facts))
        done = subprocess.run([*script("pr_route", now), "--facts", str(SB / "facts9.json")],
                              capture_output=True, text=True)
        out = done.stdout + done.stderr
        check(name, done.returncode == code and word in out, f"exit {done.returncode}: {out}")

    head = f"issue/{carrier[0]}-x"
    # The fix (#4829): the carrier is not spent by its own issue landing. These two are red without it.
    run("the carrier amends the list after its issue landed", 0, "on the one-time list", head, carrier, "closed",
        files=["scripts/ci/route_once.json"])
    run("the carrier is admitted after its issue landed, without changing the list", 0, "on the one-time list",
        head, carrier, "closed")
    run("the carrier is admitted while its issue is still open", 0, "on the one-time list", head, carrier, "open")
    # What the fix must not change.
    run(f"the {other['issues'][0]} entry that landed is still used up", 1, "used up",
        f"issue/{other['issues'][0]}-x", other["issues"], "closed")
    run("a pull request that is not the carrier may not change the list", 1, "changes the list",
        f"issue/{other['issues'][0]}-x", other["issues"], "open", files=["scripts/ci/route_once.json"])
    run("the carrier is refused once the list has ended", 1, "the list ended", head, carrier, "closed", now=end.isoformat())

    # An entry with no ruling is still refused. The real list has none without a ruling, so the entry is built here.
    real = pr_route.read_list
    try:
        pr_route.read_list = lambda: {"schema": "route-once/v1", "until": data["until"],
                                      "entries": [{"issues": [999999], "what": "x", "ruling": None, "conditions": "c"}]}
        entry, why = pr_route.listed({"schema": pr_facts.SCHEMA, "repo": REPO, "changed_files": [],
            "closing_elsewhere": [], "commits": [],
            "closing_issues": [{"number": 999999, "state": "open", "state_reason": None}],
            "author_permission": None, "urgent_review": None,
            "pull_request": pull(head="issue/999999-x", body="Closes #999999\n" + proof)})
        check("an entry with no ruling is still refused", entry is None and "has not decided" in why, why)
    finally:
        pr_route.read_list = real


SCENARIOS = {f"PRROUTE.{n}": globals()[f"scenario_{n}"] for n in range(1, 10)}
wanted = sys.argv[1:] or list(SCENARIOS)
if set(wanted) - set(SCENARIOS):
    sys.exit(f"unknown scenario: {wanted}")
for name in wanted:
    print(f"── {name}")
    SCENARIOS[name]()
print("pr_route: FAILED" if failed else "pr_route: all cases passed")
sys.exit(failed)
