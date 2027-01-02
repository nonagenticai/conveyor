#!/usr/bin/env bash
# The live walk corpus after a deploy: scripts/ci/walk_live.py and .github/workflows/walk-live.yml.
#
# Offline: every GitHub, git and network reading is a stub. What only main can prove (a real
# deploy, a real corpus, a real issue) is not claimed here.
#
# @verify=walk-live.scope   a push that built no image is "nothing new was deployed", never a pass
# @verify=walk-live.wait    the corpus waits for its commit and never tests an older version
# @verify=walk-live.verdict one scenario that did not pass makes the main run red
# @verify=walk-live.issue   one issue: opened or updated on red, closed by the next complete pass
# @verify=walk-live.proof   a merge is done only when a complete green live run ran on a version with it
# @verify=walk-live.overdue a deployed version without a verdict in time turns the issue red
# @verify=walk-live.wiring  PR checks cannot be touched; permissions and replacement as designed
# @verify=WALKPIN-NORM.1   a reflow that moves a space across a line continuation normalises the same
# @verify=WALKPIN-NORM.2   a trailing space after a trailing backslash is not a continuation
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 - "$@" <<'PY'
import contextlib
import copy
import datetime as dt
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, "scripts/ci")
import walk_live as w

for name in ("GITHUB_OUTPUT", "GITHUB_STEP_SUMMARY"):
    os.environ.pop(name, None)
SCENARIOS = {"WALKLIVE-MOVED.1", "WALKLIVE-MOVED.2", "WALKLIVE-MOVED.3",
             "WALKPIN-NORM.1", "WALKPIN-NORM.2"}
SELECTED = set(sys.argv[1:])
if SELECTED - SCENARIOS:
    print(f"walk_live: unknown scenario(s): {sorted(SELECTED - SCENARIOS)}", file=sys.stderr)
    sys.exit(2)
failures = []


def ok(condition, label, scenario=None):
    if SELECTED and scenario not in SELECTED:
        return
    print(f"{'ok' if condition else 'FAIL'}: {label}")
    if not condition:
        failures.append(label)


def wants(scenario):
    return not SELECTED or scenario in SELECTED


def quiet(call, *args):
    out = io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
        code = call(*args)
    return code, out.getvalue()


OLD, TARGET, NEWER = "a" * 40, "b" * 40, "c" * 40
ORDER = [OLD, TARGET, NEWER]


def contained(newer, older):
    return ORDER.index(newer) >= ORDER.index(older)


# ── scope ───────────────────────────────────────────────────────────────────────────────────
ok([w.decide_scope(s) for s in ("skipped", "success", "failure", "queued", None)]
   == ["nothing-deployed", "deploys", "deploys", "deploys", None],
   "walk-live.scope: only a skipped image job means nothing was deployed; undecided is neither")
real_state = w.image_state
w.image_state = lambda _repo, _sha: "skipped"
code, text = quiet(w.main, ["scope", "--repo", "o/r", "--sha", TARGET, "--event", "push", "--timeout", "0"])
ok(code == 0 and "scope=nothing-deployed" in text and "nothing new was deployed" in text
   and "not a pass" in text, "walk-live.scope: nothing deployed is said, and said not to be a pass")
w.image_state = lambda _repo, _sha: None
code, text = quiet(w.main, ["scope", "--repo", "o/r", "--sha", TARGET, "--event", "push", "--timeout", "0"])
ok("scope=deploys" in text, "walk-live.scope: an unanswered ci is waited for, never dropped")
w.image_state = real_state


# ── wait ────────────────────────────────────────────────────────────────────────────────────
def wait(lives, images, timeout=300):
    clock = [0.0]
    lives, images = list(lives), list(images)

    def take(row):
        return row.pop(0) if len(row) > 1 else row[0]

    def sleep(seconds):
        clock[0] += seconds

    with contextlib.redirect_stdout(io.StringIO()):
        return w.wait_for_deploy(TARGET, lambda: take(lives), lambda: take(images), contained,
                                 timeout, 10, lambda: clock[0], sleep)


ok(wait([OLD, None, OLD, TARGET], ["in_progress", "success"]) == ("arrived", TARGET),
   "walk-live.wait: an older or unreadable version is waited out")
ok(wait([NEWER], ["in_progress"]) == ("arrived", NEWER),
   "walk-live.wait: a newer main version that contains the commit counts")
ok(wait([OLD, NEWER] * 40, ["success"])[0] == "deploy-not-arrived"
   and wait([TARGET, NEWER] * 40, ["success"])[0] == "deploy-not-arrived",
   "walk-live.wait: two pods on two versions are not a live version")
ok(wait([TARGET] * (w.READINGS - 1) + [OLD] * 40, ["success"])[0] == "deploy-not-arrived",
   "walk-live.wait: one answer short of the row does not count")
ok(60 <= (w.READINGS - 1) * w.READING_GAP <= 120, "walk-live.wait: the row takes one to two minutes")


def after(lives):
    clock, row = [0.0], list(lives)
    return w.still_live(TARGET, lambda: row.pop(0) if len(row) > 1 else row[0], contained, 300,
                        lambda: clock[0], lambda seconds: clock.__setitem__(0, clock[0] + seconds))


ok(after([TARGET, None, TARGET, NEWER]) == (True, NEWER),
   "walk-live.wait: after the corpus a newer deploy and one unreadable answer are no rollback")
ok(after([TARGET, TARGET, OLD, TARGET]) == (False, OLD),
   "walk-live.wait: after the corpus one pod on an older version is a rollback")
ok(after([None]) == (False, None), "walk-live.wait: after the corpus an unreadable version is no proof")
real = w.live_sha, w.contains, w.READING_GAP, w.STEADY_TIMEOUT
answers = [TARGET, OLD, TARGET, OLD]
w.live_sha, w.contains, w.READING_GAP, w.STEADY_TIMEOUT = (
    lambda _url: answers.pop(0) if len(answers) > 1 else answers[0]), contained, 0.0, 0.05
ok(quiet(w.main, ["check", "--sha", TARGET, "--version-url", "x"])[0] == 3,
   "walk-live.wait: the check before the corpus needs the same row of answers")
with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp, "e.json")
    path.write_text("{}")
    answers[:] = [TARGET, OLD]
    ok(quiet(w.main, ["after", "--sha", TARGET, "--version-url", "x", "--evidence", str(path)])[0] == 3,
       "walk-live.wait: the check after the corpus reads more than one answer")
    os.environ["GITHUB_RUN_ID"] = "4100"
    for seen, moved in ((TARGET, "false"), (NEWER, "true")):
        path.write_text("{}")
        answers[:] = [seen]
        code, text = quiet(w.main, ["after", "--sha", TARGET, "--version-url", "x", "--evidence", str(path)])
        ok(code == 0 and f"moved={moved}\n" in text and json.loads(path.read_text())["target"]
           == {"deployed_sha": TARGET, "deployed_sha_after": seen, "run_id": 4100},
           f"walk-live.wait: the record names its run and both versions, moved={moved}")
w.live_sha, w.contains, w.READING_GAP, w.STEADY_TIMEOUT = real
ok(wait([OLD], ["success"]) == ("deploy-not-arrived", OLD),
   "walk-live.wait: a deploy that never comes is its own failure")
ok(wait([OLD], ["in_progress", "failure"]) == ("image-not-built", OLD),
   "walk-live.wait: an image that failed to build is its own failure")
ok(wait([OLD], ["skipped"]) == ("nothing-deployed", OLD),
   "walk-live.wait: a late 'no image' is still nothing deployed")

with tempfile.TemporaryDirectory() as tmp:
    def git(*args, cwd):
        return subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid",
                               "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null", *args],
                              cwd=cwd, check=True, capture_output=True, text=True).stdout.strip()

    up, clone = Path(tmp, "up"), Path(tmp, "clone")
    up.mkdir()
    git("init", "-q", "-b", "main", cwd=up)
    commits = []
    for index in range(2):
        git("commit", "-q", "--allow-empty", "-m", f"c{index}", cwd=up)
        commits.append(git("rev-parse", "HEAD", cwd=up))
    git("clone", "-q", str(up), str(clone), cwd=tmp)
    git("commit", "-q", "--allow-empty", "-m", "deployed later", cwd=up)
    commits.append(git("rev-parse", "HEAD", cwd=up))
    git("checkout", "-q", "-b", "side", cwd=up)
    git("commit", "-q", "--allow-empty", "-m", "side", cwd=up)
    side = git("rev-parse", "HEAD", cwd=up)
    here = os.getcwd()
    os.chdir(clone)
    try:
        ok(w.contains(commits[2], commits[1]), "walk-live.wait: a commit newer than the checkout is fetched")
        ok(not w.contains(commits[0], commits[1]), "walk-live.wait: an older commit does not contain the target")
        subprocess.run(["git", "fetch", "-q", "origin", "side"], check=True)
        ok(not w.contains(side, commits[1]), "walk-live.wait: a commit that is not on main does not count")
    finally:
        os.chdir(here)

# ── verdict ─────────────────────────────────────────────────────────────────────────────────
import importlib

corpus = importlib.import_module("run-walk-gherkin").read_corpus(Path("apps/walk/features"))


def record(**changed):
    rows = [{"scenario": s["key"], "run_id": "job-1", "result": "passed", "report": "r.json"} for s in corpus]
    rows[0].update(changed)
    return {"complete": True, "mode": "job", "baseline": {"git_sha": TARGET}, "target": {},
            "features": [{"feature": corpus[0]["feature"], "job_id": "job-1", "status": "succeeded"}],
            "scenarios": rows}


def verdict(value):
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp, "walk-evidence.json")
        path.write_text(json.dumps(value))
        return quiet(w.main, ["verdict", "--sha", TARGET, "--evidence", str(path)])


ok(verdict(record())[0] == 0, "walk-live.verdict: every scenario passed on the live version")
code, text = verdict(record(result="failed", detail="no element matches h1"))
ok(code == 1 and corpus[0]["key"] in text and "no element matches h1" in text,
   "walk-live.verdict: one failed scenario makes the run red and is named with its error")
ok(verdict(record(result="unavailable", reason="login refused"))[0] == 1,
   "walk-live.verdict: a scenario that did not run is red")
short = record()
short["scenarios"].pop()
ok(verdict(short)[0] == 1, "walk-live.verdict: a missing scenario is red")
ok(verdict({**record(), "baseline": {"git_sha": OLD}})[0] == 1,
   "walk-live.verdict: evidence from another version is red")
for state in (False, None):
    ok(verdict({**record(), "complete": state})[0] == 1,
       f"walk-live.verdict: a record with complete={state} is red, also when every row passed")

# ── issue ───────────────────────────────────────────────────────────────────────────────────
GREEN = {"scope": "success", "deploy": "success", "corpus": "success", "publish": "success"}
ok(w.outcome_of(GREEN) == ("green", ""), "walk-live.issue: only a complete chain is green")
ok(w.outcome_of({**GREEN, "corpus": "failure", "publish": "skipped"})[0] == "red"
   and w.outcome_of({**GREEN, "publish": "failure"})[0] == "red", "walk-live.issue: any failure is red")
ok(w.outcome_of({"scope": "success", "deploy": "failure", "corpus": "skipped", "publish": "skipped"})[1]
   == "the deploy did not arrive", "walk-live.issue: a deploy that did not arrive has its own name")
ok(w.outcome_of({"scope": "success", "deploy": "failure"}, "image-not-built")[1].startswith("ci did not build"),
   "walk-live.issue: an image that was not built has its own name")
ok(all(w.outcome_of(r)[0] is None for r in (
    {"scope": "success", "deploy": "skipped", "corpus": "skipped", "publish": "skipped"},)),
   "walk-live.issue: nothing deployed is no verdict")
CANCELLED = ({"scope": "success", "deploy": "cancelled", "corpus": "skipped", "publish": "skipped"},
             {**GREEN, "corpus": "cancelled", "publish": "skipped"},
             {"scope": "cancelled", "deploy": "skipped", "corpus": "skipped", "publish": "skipped"})
ok(all(w.outcome_of(r, "", lambda: True)[0] is None for r in CANCELLED),
   "walk-live.issue: a run that a newer one replaced is no verdict")
ok(all(w.outcome_of(r, "", lambda: False)[0] == "red" for r in CANCELLED),
   "walk-live.issue: a cancelled run that nothing replaced is red")


GREEN_RUN = {"path": ".github/workflows/walk-live.yml", "head_branch": "main", "event": "push", "conclusion": "success"}
MOVED = {**GREEN, "publish": "skipped"}
ok(w.outcome_of(MOVED, "arrived", lambda: True, True)[0] is None
   and w.outcome_of(MOVED, "arrived", lambda: False, True)[0] == "red",
   "walk-live.issue: a deploy in the middle of the corpus is no verdict, and red when no newer run tests it")


class GitHub:
    """The one repository's issues, as gh would keep them."""

    def __init__(self):
        self.issues, self.writes = [], []
        self.published, self.runs, self.active = None, "", ""
        self.run, self.passed, self.size = dict(GREEN_RUN), None, 1

    def __call__(self, args):
        if args[:2] == ["api", "graphql"]:
            text = "Feature: x\n" + "".join(f"  Scenario: s{n}\n    Given x\n" for n in range(self.size))
            entries = [{"name": "x.feature", "object": {"text": text}}, {"name": "README.md", "object": {"text": "Scenario:"}}]
            return json.dumps({"data": {"repository": {"object": {"entries": entries}}}})
        if args[0] == "api":
            path = next(arg for arg in args if arg.startswith("repos/"))
            if "/contents/" in path and self.published is not None:
                return self.published if isinstance(self.published, str) else json.dumps(self.published)
            if "/compare/" in path:
                older, newer = path.rsplit("/", 1)[1].split("...")
                return "ahead\n" if contained(newer, older) else "behind\n"
            if path.endswith("/walk-live.yml/runs?branch=main&per_page=50") and self.active is not None:
                return self.active
            if path.endswith("/walk-live.yml/runs?branch=main&per_page=20") and self.runs is not None:
                return self.runs
            if path.endswith("/actions/runs/4100") and self.run is not None:
                return json.dumps(self.run)
            if "/actions/runs/4100/jobs" in path:
                version = self.published["evidence"]["baseline_sha"]
                return self.passed if self.passed is not None else f"walk-corpus\npublish {version}\n"
            raise w.GitHubError("HTTP 502")
        if args[:2] == ["issue", "list"]:
            return json.dumps(self.issues)
        self.writes.append(" ".join(args[:2]))
        if args[:2] == ["issue", "create"]:
            self.issues.append({"number": 7, "state": "OPEN", "body": self.body(args)})
        elif args[:2] == ["issue", "edit"]:
            self.issues[0]["body"] = self.body(args)
        elif args[1] in ("close", "reopen"):
            self.issues[0]["state"] = "CLOSED" if args[1] == "close" else "OPEN"
        return ""

    @staticmethod
    def body(args):
        return Path(args[args.index("--body-file") + 1]).read_text()


hub = GitHub()
w.gh, w.contains = hub, contained
real_git, history = w.git, []


def fake_git(*args):
    """`git log` over HISTORY (newest first); every other git call fails, and nothing is fetched."""
    if args[0] != "log" or not history:
        return subprocess.CompletedProcess(args, 1, "", "no such revision")
    base, _, _tip = args[-1].rpartition("..")
    rows = []
    for sha, subject in history:
        if sha == base:
            break
        rows.append(f"{sha} {subject}")
    return subprocess.CompletedProcess(args, 0, "\n".join(rows), "")


w.git = fake_git


def published(sha, **evidence):
    """What `publish` puts on walk-live after a complete pass on SHA."""
    key = "apps/walk/features/x.feature::/x opens"
    row = {"status": "verified", "grounded_scenario": key, "run_id": "job-1", "result": "passed"}
    count = {f"{kind}_{name}": value for kind in ("routes", "actions") for name, value in (
        ("total", 1), ("absent", 0), ("ungrounded", 0), ("registered", 0), ("verified", 1), ("excluded", 0),
        ("verified_or_excluded", 1))}
    return {"schema": 1, "baseline": {"git_sha": sha}, "summary": count,
            "routes": [{"pattern": "/x", "walk": "/x", **row}], "actions": [{"name": "x.read", **row}],
            "evidence": {"mode": "job", "complete": True, "baseline_sha": sha,
                         "target": {"deployed_sha": sha, "deployed_sha_after": sha, "run_id": 4100},
                         "counts": {"scenarios_total": 1, "scenarios_passed": 1, "scenarios_failed": 0,
                                    "scenarios_unavailable": 0, "scenarios_without_run": 0},
                         "run_ids": {key: "job-1"}, **evidence}}


def run_report(results, sha, value=None, live=None, state="arrived", moved=None, with_text=False):
    os.environ.update({f"{k.upper()}_RESULT": v for k, v in results.items()}, DEPLOY_STATE=state,
                      GITHUB_RUN_ID="100")
    if moved is None:
        os.environ.pop("CORPUS_MOVED", None)
    else:
        os.environ["CORPUS_MOVED"] = moved
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp, "e.json")
        if value is not None:
            path.write_text(json.dumps(value))
        hub.writes.clear()
        code, text = quiet(w.main, ["report", "--repo", "o/r", "--sha", sha, "--live-sha", live or sha,
                                    "--evidence", str(path), "--run-url", "https://example.invalid/run/1"])
    return (code, list(hub.writes), text) if with_text else (code, list(hub.writes))


RED = {**GREEN, "corpus": "failure", "publish": "skipped"}
bad = record(result="failed", detail="@someone <b>x</b> `y` password=hunter22 at 10.1.2.3")
bad["features"][0].update(status="dead", last_error="attempt 2 died: OOMKilled")
code, writes = run_report(RED, TARGET, bad)
body = hub.issues[0]["body"]
ok(code == 0 and writes == ["label create", "issue create"], "walk-live.issue: the first red opens the issue")
ok(all(s in body for s in (corpus[0]["name"], TARGET, "https://example.invalid/run/1", "OOMKilled")),
   "walk-live.issue: it names the scenario, the live SHA, the run and the job's first error")
ok("hunter22" not in body and "10.1.2.3" not in body
   and all("@someone" not in line or re.search(r"`[^`]*@someone[^`]*`", line) for line in body.splitlines()),
   "walk-live.issue: secrets and addresses are removed and page text stays inert")
ok(run_report(RED, NEWER, bad)[1] == ["issue edit"] and len(hub.issues) == 1,
   "walk-live.issue: the next red updates the same issue")
ok(run_report(GREEN, TARGET, record())[1] == [], "walk-live.issue: a pass on an older version closes nothing")
ok(run_report({**GREEN, "deploy": "skipped", "corpus": "skipped", "publish": "skipped"}, NEWER)[1] == [],
   "walk-live.issue: nothing deployed closes nothing")
ok(run_report(GREEN, NEWER, record())[1] == ["issue edit", "issue close"], "walk-live.issue: a complete pass closes it")
ok(run_report(GREEN, NEWER, record())[1] == [], "walk-live.issue: a further pass writes nothing")
ok(run_report(RED, NEWER)[1] == ["issue edit", "issue reopen"] and len(hub.issues) == 1
   and "No evidence record" in hub.issues[0]["body"],
   "walk-live.issue: red again reopens it, also when the corpus wrote no evidence")
run_report({"scope": "success", "deploy": "failure", "corpus": "skipped", "publish": "skipped"},
           NEWER, live=OLD, state="deploy-not-arrived")
ok(f"sha={NEWER}" in hub.issues[0]["body"] and OLD in hub.issues[0]["body"],
   "walk-live.issue: a deploy that did not arrive is recorded for its own commit, with the old live version")

# A cancelled run: silent only when main has a newer walk-live run.
STOPPED = {**GREEN, "corpus": "cancelled", "publish": "skipped"}
run_report(GREEN, NEWER, record())
hub.runs = "101\n100\n99\n"
ok(run_report(STOPPED, NEWER)[1] == [], "walk-live.issue: a newer run on main took over, so nothing is written")
for runs, label in (("100\n99\n", "no newer run"), (None, "an unreadable list of runs")):
    run_report(GREEN, NEWER, record())
    hub.runs = runs
    ok(run_report(STOPPED, NEWER)[1] == ["issue edit", "issue reopen"]
       and "no newer run took its place" in hub.issues[0]["body"],
       f"walk-live.issue: cancelled with {label} is red")
hub.runs = ""

# The merged pull requests that are not proven live yet.
history[:] = [(NEWER, "third @someone `x` (#303)"), (TARGET, "second (#302)"), (OLD, "first (#301)")]
hub.published = published(OLD)
code, writes = run_report(RED, NEWER, bad)
body = hub.issues[0]["body"]
ok("- PR 303: `third @someone 'x'`" in body and "- PR 302: `second`" in body and "PR 301" not in body,
   "walk-live.issue: it lists the merges after the last green version up to this one, as inert text")
ok("#303" not in body and all(write.split()[0] == "issue" for write in writes) and len(hub.issues) == 1,
   "walk-live.issue: no other issue or pull request is linked, edited or reopened")
hub.published = None
run_report(RED, NEWER, bad)
body = hub.issues[0]["body"]
ok("No version is proven live" in body and all(f"PR {n}:" in body for n in (301, 302, 303)),
   "walk-live.issue: with no readable proof every recent merge is listed as not proven")
history[:] = [(f"{n:040x}", f"change (#{n})") for n in range(60)]
run_report(RED, NEWER, bad)
ok(hub.issues[0]["body"].count("- PR ") == w.MAX_UNPROVEN and "- and 10 older merges" in hub.issues[0]["body"],
   "walk-live.issue: a long list is bounded and says what it leaves out")
history.clear()
run_report(RED, NEWER, bad)
ok("Treat every merge" in hub.issues[0]["body"], "walk-live.issue: an unreadable history is said, not hidden")
run_report(RED, NEWER, {**record(), "complete": False, "scenarios": []})
ok("The corpus stopped early" in hub.issues[0]["body"], "walk-live.issue: a corpus that was cut off is said to be")


# ── proof ───────────────────────────────────────────────────────────────────────────────────
def proof(value, sha=TARGET):
    hub.published = value
    return quiet(w.main, ["proof", "--repo", "o/r", "--sha", sha])


ok(proof(published(TARGET))[0] == 0 and proof(published(NEWER))[0] == 0,
   "walk-live.proof: a merge contained in a version with a complete green live run is proven")
code, text = proof(published(OLD))
ok(code == 1 and "does not contain" in text and OLD in text,
   "walk-live.proof: a merge after the last green version is not proven, and the reason names it")
for label, value in (
    ("nothing published or GitHub unreachable", None),
    ("unreadable JSON", "{"),
    ("a JSON list", []),
    ("the old record without executed evidence", {k: v for k, v in published(TARGET).items() if k != "evidence"}),
    ("an incomplete run", published(TARGET, complete=False)),
    ("a run that does not say it is complete", published(TARGET, complete=None)),
    ("a local run", published(TARGET, mode="local")),
    ("a failed scenario", published(TARGET, counts={"scenarios_total": 2, "scenarios_passed": 1,
                                                    "scenarios_failed": 1, "scenarios_unavailable": 0})),
    ("a run that does not name the live version", published(TARGET, target={"origin": "x"})),
    ("no baseline", published(TARGET, baseline_sha=None)),
    ("a record without its workflow run", published(TARGET, target={"deployed_sha": TARGET, "deployed_sha_after": TARGET})),
    ("a deploy in the middle of the corpus",
     published(TARGET, target={"deployed_sha": TARGET, "deployed_sha_after": NEWER, "run_id": 4100})),
    ("a run GitHub does not know",
     published(TARGET, target={"deployed_sha": TARGET, "deployed_sha_after": TARGET, "run_id": 4101})),
):
    code, text = proof(value)
    ok(code == 1 and "NOT PROVEN LIVE: " in text, f"walk-live.proof: {label} is not proven")
ok(w.live_proof("o/r", "abc")[0] is False and w.live_proof("o/r", "")[0] is False,
   "walk-live.proof: an unknown merge commit is not proven")

# Whoever can push the branch can write the record: what it says is checked against GitHub.
for label, change, needle in (
    ("another workflow's run", {"run": {**GREEN_RUN, "path": ".github/workflows/ci-public.yml"}}, "not a run of"),
    ("a run on another branch", {"run": {**GREEN_RUN, "head_branch": "x"}}, "did not run on main"),
    ("a pull request's run", {"run": {**GREEN_RUN, "event": "pull_request"}}, "did not run on main"),
    ("a cancelled run", {"run": {**GREEN_RUN, "conclusion": "cancelled"}}, "was not completed"),
    ("a run with a red corpus", {"passed": f"walk-live-scope\npublish {TARGET}\n"}, "did not pass"),
    ("a run that is still in its corpus", {"run": {**GREEN_RUN, "conclusion": None}, "passed": "walk-live-scope\n"}, "did not pass"),
    ("a run that did not publish", {"passed": "walk-corpus\n"}, "did not publish"),
    ("a run that published another version", {"passed": f"walk-corpus\npublish {OLD}\n"}, "did not publish"),
    ("fewer scenarios than the corpus has", {"size": 2}, "the corpus of"),
    ("a corpus that cannot be read", {"size": 0}, ""),
):
    kept = {name: getattr(hub, name) for name in change}
    vars(hub).update(change)
    code, text = proof(published(TARGET))
    vars(hub).update(kept)
    ok(code == 1 and "NOT PROVEN LIVE: " in text and needle in text, f"walk-live.proof: {label} proves nothing")

# What happens after the publish says nothing about the corpus, so it does not take the proof away.
for label, conclusion in (("is still reporting", None), ("is red only on its report", "failure")):
    hub.run = {**GREEN_RUN, "conclusion": conclusion}
    code, text = proof(published(TARGET))
    ok(code == 0, f"walk-live.proof: a run that published and {label} is a proof")
hub.run = dict(GREEN_RUN)

# ── overdue ─────────────────────────────────────────────────────────────────────────────────
NOW = dt.datetime(2026, 12, 29, 12, 0, tzinfo=dt.timezone.utc)
FRESH, STALE = ("success", "2026-12-29T11:01:00Z"), ("success", "2026-12-29T10:59:00Z")


def overdue(built, verdicts=()):
    line = [NEWER, TARGET, OLD]
    return w.overdue_version(line, lambda sha: any(contained(v, sha) for v in verdicts),
                             lambda sha: built.get(sha, ("skipped", "")), NOW)


ok(overdue({NEWER: STALE}) == NEWER and overdue({NEWER: FRESH}) is None,
   "walk-live.overdue: the live version is overdue after 1 hour, not before")
ok(overdue({NEWER: FRESH, TARGET: STALE}) == TARGET,
   "walk-live.overdue: a steady stream of new deploys does not hide an older one without a verdict")
ok(overdue({NEWER: STALE}, [NEWER]) is None and overdue({NEWER: FRESH, TARGET: STALE}, [TARGET]) is None,
   "walk-live.overdue: a version that a verdict covers is not overdue")
ok(overdue({NEWER: ("failure", STALE[1]), TARGET: ("in_progress", "")}) is None,
   "walk-live.overdue: an image that was not built was not deployed")

real_live, real_job = w.live_sha, w.image_job


def run_overdue(live, issues, value=None, hours=100, active="", *flags):
    built = ("success", (dt.datetime.now(dt.timezone.utc) - dt.timedelta(hours=hours)).strftime("%Y-%m-%dT%H:%M:%SZ"))
    hub.active = active
    def line_git(*args):
        if args[0] == "rev-list":
            return subprocess.CompletedProcess(args, 0, "\n".join(reversed(ORDER[:ORDER.index(live) + 1])), "")
        if args[0] == "merge-base":
            return subprocess.CompletedProcess(args, 0 if contained(args[3], args[2]) else 1, "", "")
        return fake_git(*args)

    hub.issues, hub.published = issues, value
    hub.writes.clear()
    w.live_sha, w.image_job, w.git = (lambda _url: live), (lambda _repo, _sha: built), line_git
    try:
        return quiet(w.main, ["overdue", "--repo", "o/r", "--version-url", "x", "--run-url", "https://example.invalid/run/2", *flags])[0]
    finally:
        w.live_sha, w.image_job, w.git = real_live, real_job, fake_git


ok(run_overdue(NEWER, []) == 1 and hub.writes == ["label create", "issue create"]
   and "no live-corpus verdict for more than 1 hour(s)" in hub.issues[0]["body"],
   "walk-live.overdue: no verdict opens the issue and fails the scheduled run")
ok(run_overdue(NEWER, hub.issues) == 0 and hub.writes == [], "walk-live.overdue: it is reported once, not every hour")
ok(run_overdue(NEWER, [], published(NEWER)) == 0 and hub.writes == [],
   "walk-live.overdue: the published pass is a verdict")
ok(run_overdue(NEWER, [], published(OLD)) == 1, "walk-live.overdue: a pass on an older version is no verdict on this one")
ok(run_overdue(NEWER, [], None, 2, NEWER) == 0 and run_overdue(NEWER, [], None, 2, OLD) == 1,
   "walk-live.overdue: a run under way that covers the version is waited for, another one is not")
ok(run_overdue(NEWER, [], None, 7, NEWER) == 1 and "more than 6 hour(s)" in hub.issues[0]["body"],
   "walk-live.overdue: a run that stays under way is not waited for longer than its job limits")
ok(run_overdue(NEWER, [], None, 100, None) == 5, "walk-live.overdue: unreadable runs fail the scheduled run")
ok(run_overdue(NEWER, [], None, 100, "", "--dry-run") == 1 and hub.writes == [] and hub.issues == [],
   "walk-live.overdue: a dry run says it and writes nothing")
ok(run_overdue(None, []) == 3, "walk-live.overdue: an unreadable live version fails the scheduled run")
w.git = real_git

# ── wiring ──────────────────────────────────────────────────────────────────────────────────
live = Path(".github/workflows/walk-live.yml").read_text()
EXPECTED_WORKFLOW = json.loads(r'''{
"name": "walk-live", "on": {"push": {"branches": ["main"]}, "workflow_dispatch": null}, "permissions": {}, "jobs": {
"walk-live-scope": {"if": "${{ !github.event.repository.private }}", "runs-on": "ubuntu-latest", "timeout-minutes": 45, "permissions": {"contents": "read", "actions": "read"}, "outputs": {"scope": "${{ steps.scope.outputs.scope }}", "target": "${{ steps.scope.outputs.target }}"}, "steps": [
{"name": "only main is deployed", "if": "${{ github.ref != 'refs/heads/main' }}", "run": ["echo \"::error title=not main::the live corpus tests the deployed main; dispatch it on main\"", "exit 1"]}, {"uses": "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1", "with": {"fetch-depth": 0, "persist-credentials": false}},
{"name": "does this commit deploy anything", "id": "scope", "env": {"GH_TOKEN": "${{ github.token }}"}, "run": ["set -euo pipefail", "python3 scripts/ci/walk_live.py scope --repo \"$GITHUB_REPOSITORY\" --sha \"$GITHUB_SHA\" --event \"$GITHUB_EVENT_NAME\" --timeout 1800"]}
]}, "walk-deploy-arrived": {"if": "${{ needs.walk-live-scope.outputs.scope == 'deploys' }}", "needs": ["walk-live-scope"], "runs-on": "ubuntu-latest", "timeout-minutes": 100, "concurrency": {"group": "walk-live-deploy", "cancel-in-progress": false}, "permissions": {"contents": "read", "actions": "read"}, "outputs": {"state": "${{ steps.wait.outputs.state }}", "live_sha": "${{ steps.wait.outputs.live_sha }}"}, "steps": [
{"uses": "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1", "with": {"fetch-depth": 0, "persist-credentials": false}},
{"name": "the live application reports this commit or a newer one", "id": "wait", "env": {"GH_TOKEN": "${{ github.token }}", "TARGET": "${{ needs.walk-live-scope.outputs.target }}", "VERSION_URL": "${{ vars.WALK_API_BASE }}/version"}, "run": ["set -euo pipefail", "python3 scripts/ci/walk_live.py wait --repo \"$GITHUB_REPOSITORY\" --sha \"$TARGET\" --version-url \"$VERSION_URL\" --timeout 5400"]}
]}, "walk-corpus": {"if": "${{ github.ref == 'refs/heads/main' && needs.walk-deploy-arrived.outputs.state == 'arrived' }}", "needs": ["walk-live-scope", "walk-deploy-arrived"], "runs-on": "arc-medium", "timeout-minutes": 130, "concurrency": {"group": "walk-live-corpus", "cancel-in-progress": false}, "permissions": {"contents": "read"}, "outputs": {"live_sha": "${{ steps.live.outputs.live_sha }}", "moved": "${{ steps.after.outputs.moved }}"}, "steps": [
{"uses": "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1", "with": {"fetch-depth": 0, "persist-credentials": false}},
{"name": "the live version still contains the commit under test", "id": "live", "env": {"TARGET": "${{ needs.walk-live-scope.outputs.target }}", "VERSION_URL": "${{ vars.WALK_API_BASE }}/version"}, "run": ["set -euo pipefail", "python3 scripts/ci/walk_live.py check --sha \"$TARGET\" --version-url \"$VERSION_URL\""]},
{"name": "the corpus of the version that is live", "env": {"LIVE_SHA": "${{ steps.live.outputs.live_sha }}"}, "run": ["git checkout -q --detach \"$LIVE_SHA\""]},
{"name": "materialise the walk credentials", "id": "walk_credentials", "env": {"WALK_API_TOKEN": "${{ secrets.WALK_API_TOKEN }}", "WALK_LOGIN_JSON": "${{ secrets.WALK_LOGIN_JSON }}", "CONVEYOR_CI_SSH_KEY": "${{ secrets.CONVEYOR_CI_SSH_KEY }}", "CONVEYOR_CI_KNOWN_HOSTS": "${{ secrets.CONVEYOR_CI_KNOWN_HOSTS }}"}, "run": ["set -euo pipefail", "umask 077", "key=\"$RUNNER_TEMP/walk-ssh-key\"", "known_hosts=\"$RUNNER_TEMP/walk-known-hosts\"", "api_token_file=\"$RUNNER_TEMP/walk-api-token\"", "login_file=\"$RUNNER_TEMP/walk-login.json\"", "if [ -n \"$CONVEYOR_CI_SSH_KEY\" ]; then printf '%s\\n' \"$CONVEYOR_CI_SSH_KEY\" > \"$key\"; fi", "if [ -n \"$CONVEYOR_CI_KNOWN_HOSTS\" ]; then", "printf '%s\\n' \"$CONVEYOR_CI_KNOWN_HOSTS\" > \"$known_hosts\"", "fi", "if [ -n \"$WALK_API_TOKEN\" ]; then printf '%s' \"$WALK_API_TOKEN\" > \"$api_token_file\"; fi", "if [ -n \"$WALK_LOGIN_JSON\" ]; then printf '%s' \"$WALK_LOGIN_JSON\" > \"$login_file\"; fi", "{", "echo \"ssh_key_path=$key\"", "echo \"known_hosts_path=$known_hosts\"", "echo \"api_token_file=$api_token_file\"", "echo \"login_file=$login_file\"", "} >> \"$GITHUB_OUTPUT\""]},
{"name": "the grounded corpus executes through media.run_gherkin", "id": "corpus", "timeout-minutes": 100, "env": {"WALK_ORIGIN": "${{ vars.WALK_ORIGIN }}", "WALK_API_BASE": "${{ vars.WALK_API_BASE }}", "WALK_API_TOKEN_FILE": "${{ steps.walk_credentials.outputs.api_token_file }}", "WALK_LOGIN_FILE": "${{ steps.walk_credentials.outputs.login_file }}", "WALK_SSH_KEY_FILE": "${{ steps.walk_credentials.outputs.ssh_key_path }}", "WALK_KNOWN_HOSTS_FILE": "${{ steps.walk_credentials.outputs.known_hosts_path }}", "CONVEYOR_HOST": "${{ secrets.CONVEYOR_CI_HOST }}", "LIVE_SHA": "${{ steps.live.outputs.live_sha }}"}, "run": ["set -euo pipefail", "missing=0", "for name in WALK_ORIGIN WALK_API_BASE CONVEYOR_HOST; do", "if [ -z \"${!name:-}\" ]; then", "echo \"::error title=executed walk evidence::$name is not configured\"", "missing=1", "fi", "done", "for name in WALK_API_TOKEN_FILE WALK_LOGIN_FILE WALK_SSH_KEY_FILE WALK_KNOWN_HOSTS_FILE; do", "if [ ! -s \"${!name:-}\" ]; then", "echo \"::error title=executed walk evidence::the secret behind $name is not configured\"", "missing=1", "fi", "done", "if [ \"$missing\" -ne 0 ]; then", "exit 1", "fi", "# programme-record.py puts the action's command line after this prefix, so the host", "# receives exactly one of the two command lines its gate accepts.", "PROGRAMME_RECORD_CMD=\"ssh -i $WALK_SSH_KEY_FILE -o IdentitiesOnly=yes -o BatchMode=yes\"", "PROGRAMME_RECORD_CMD+=\" -o ConnectTimeout=10 -o StrictHostKeyChecking=yes\"", "PROGRAMME_RECORD_CMD+=\" -o UserKnownHostsFile=$WALK_KNOWN_HOSTS_FILE $CONVEYOR_HOST\"", "export PROGRAMME_RECORD_CMD", "python3 scripts/ci/run-walk-gherkin.py --origin \"$WALK_ORIGIN\" --features apps/walk/features --evidence docs/evidence/walk-evidence --mode job --login-file \"$WALK_LOGIN_FILE\" --api-base \"$WALK_API_BASE\" --token-file \"$WALK_API_TOKEN_FILE\" --baseline \"$LIVE_SHA\""]},
{"name": "the live version did not go back during the corpus", "id": "after", "if": "${{ !cancelled() && steps.corpus.outcome != 'skipped' }}", "env": {"LIVE_SHA": "${{ steps.live.outputs.live_sha }}", "VERSION_URL": "${{ vars.WALK_API_BASE }}/version"}, "run": ["set -euo pipefail", "python3 scripts/ci/walk_live.py after --sha \"$LIVE_SHA\" --version-url \"$VERSION_URL\" --evidence docs/evidence/walk-evidence/walk-evidence.json"]},
{"name": "a moved deploy gives no verdict", "if": "${{ !cancelled() && steps.corpus.outcome != 'skipped' && steps.after.outputs.moved == 'true' }}", "env": {"LIVE_SHA": "${{ steps.live.outputs.live_sha }}"}, "run": ["set -euo pipefail", "python3 scripts/ci/walk_live.py moved --sha \"$LIVE_SHA\" --evidence docs/evidence/walk-evidence/walk-evidence.json"]},
{"name": "every scenario passed on the live version", "if": "${{ !cancelled() && steps.corpus.outcome != 'skipped' && steps.after.outputs.moved != 'true' }}", "env": {"LIVE_SHA": "${{ steps.live.outputs.live_sha }}"}, "run": ["set -euo pipefail", "python3 scripts/ci/walk_live.py verdict --sha \"$LIVE_SHA\" --evidence docs/evidence/walk-evidence/walk-evidence.json"]},
{"name": "the instrument reads the executed evidence at the P6 gate", "if": "${{ steps.after.outputs.moved != 'true' }}", "run": ["set -euo pipefail", "if git fetch -q origin +refs/heads/walk-live:refs/remotes/origin/walk-live; then", "git show origin/walk-live:docs/evidence/walk-coverage.json > docs/evidence/walk-coverage.json", "fi", "python3 scripts/build-walk-coverage.py --check --require-verified --gate=P6 --evidence docs/evidence/walk-evidence/walk-evidence.json", "python3 scripts/build-walk-coverage.py --write --evidence docs/evidence/walk-evidence/walk-evidence.json"]},
{"name": "upload the executed evidence", "if": "${{ always() && steps.corpus.outcome != 'skipped' }}", "uses": "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9", "with": {"name": "walk-evidence", "path": "docs/evidence/walk-evidence/walk-evidence.json", "if-no-files-found": "error", "overwrite": true}},
{"name": "upload the coverage record for the publisher", "if": "${{ steps.after.outputs.moved != 'true' }}", "uses": "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9", "with": {"name": "walk-coverage", "path": "docs/evidence/walk-coverage.json", "if-no-files-found": "error", "overwrite": true}}
]}, "publish": {"name": "publish ${{ needs.walk-corpus.outputs.live_sha }}", "if": "${{ github.ref == 'refs/heads/main' && needs.walk-corpus.result == 'success' && needs.walk-corpus.outputs.moved != 'true' }}", "needs": ["walk-corpus"], "runs-on": "ubuntu-latest", "timeout-minutes": 10, "permissions": {"contents": "write"}, "steps": [
{"uses": "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1", "with": {"persist-credentials": true}},
{"uses": "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333", "with": {"name": "walk-coverage", "path": "docs/evidence/"}},
{"uses": "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333", "with": {"name": "walk-evidence", "path": "docs/evidence/walk-evidence/"}},
{"name": "the record must prove every route and action with executed evidence", "env": {"LIVE_SHA": "${{ needs.walk-corpus.outputs.live_sha }}"}, "run": ["set -euo pipefail", "python3 scripts/ci/require-walk-verified.py docs/evidence/walk-coverage.json --evidence docs/evidence/walk-evidence/walk-evidence.json --expected-sha \"$LIVE_SHA\""]},
{"name": "one atomic ref update, never a pull request", "env": {"GIT_AUTHOR_NAME": "walk coverage publisher", "GIT_AUTHOR_EMAIL": "record-publisher@nonagentic.ai", "GIT_COMMITTER_NAME": "walk coverage publisher", "GIT_COMMITTER_EMAIL": "record-publisher@nonagentic.ai", "LIVE_SHA": "${{ needs.walk-corpus.outputs.live_sha }}"}, "run": ["set -euo pipefail", "commit=$(bash scripts/build-walk-ref.sh docs/evidence/walk-coverage.json \"walk-live: from ${LIVE_SHA}\")", "# A force-update of this one ref is atomic: a reader sees the old coverage or the new", "# one, and a failed step above never reaches this one, so the previous ref stands.", "git push --force origin \"$commit:refs/heads/walk-live\""]}
]}, "walk-live-report": {"if": "${{ always() && !github.event.repository.private && github.ref == 'refs/heads/main' }}", "needs": ["walk-live-scope", "walk-deploy-arrived", "walk-corpus", "publish"], "runs-on": "ubuntu-latest", "timeout-minutes": 10, "permissions": {"contents": "read", "actions": "read", "issues": "write"}, "steps": [
{"uses": "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1", "with": {"fetch-depth": 0, "persist-credentials": false}},
{"uses": "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333", "if": "${{ needs.walk-corpus.result != 'skipped' }}", "continue-on-error": true, "with": {"name": "walk-evidence", "path": "walk-evidence/"}},
{"name": "one issue, opened or updated on red and closed by the next complete pass", "env": {"GH_TOKEN": "${{ github.token }}", "SCOPE_RESULT": "${{ needs.walk-live-scope.result }}", "DEPLOY_RESULT": "${{ needs.walk-deploy-arrived.result }}", "DEPLOY_STATE": "${{ needs.walk-deploy-arrived.outputs.state }}", "CORPUS_RESULT": "${{ needs.walk-corpus.result }}", "CORPUS_MOVED": "${{ needs.walk-corpus.outputs.moved }}", "PUBLISH_RESULT": "${{ needs.publish.result }}", "TARGET": "${{ needs.walk-live-scope.outputs.target || github.sha }}", "LIVE_SHA": "${{ needs.walk-corpus.outputs.live_sha || needs.walk-deploy-arrived.outputs.live_sha }}"}, "run": ["set -euo pipefail", "python3 scripts/ci/walk_live.py report --repo \"$GITHUB_REPOSITORY\" --sha \"$TARGET\" --live-sha \"$LIVE_SHA\" --evidence walk-evidence/walk-evidence.json --run-url \"$GITHUB_SERVER_URL/$GITHUB_REPOSITORY/actions/runs/$GITHUB_RUN_ID\""]}
]} }}''')
UPDATE_HINT = "a deliberate workflow change means updating EXPECTED_WORKFLOW in scripts/ci/tests/walk_live.sh"
RUBY = "/usr/bin/ruby" if os.path.exists("/usr/bin/ruby") else "ruby"
_DOC_CACHE = {}


def workflow_document(text):
    """The whole workflow YAML parsed by Ruby's psych; top-level YAML-1.1 `on:` becomes "on"."""
    if text in _DOC_CACHE:
        return _DOC_CACHE[text]
    script = ("require 'yaml'; require 'json'; data = YAML.load(STDIN.read); "
              "raise 'not a mapping' unless data.is_a?(Hash); "
              "out = {}; data.each { |k, v| out[k == true ? 'on' : k.to_s] = v }; "
              "puts JSON.generate(out)")
    try:
        done = subprocess.run([RUBY, "-e", script], input=text, capture_output=True, text=True,
                              timeout=30, check=False)
        doc = json.loads(done.stdout) if done.returncode == 0 else None
    except (OSError, subprocess.SubprocessError, TypeError, ValueError):
        doc = None
    doc = doc if isinstance(doc, dict) else None
    _DOC_CACHE[text] = doc
    return doc


def canonical_shell_line(line):
    """One logical shell line with unquoted whitespace runs collapsed to a single space.

    Quoted text and backslash-escaped characters are kept verbatim, so an escaped space stays
    significant while a line break reflowed with ordinary indentation compares equal.
    """
    out, quote, space = [], None, False
    index, size = 0, len(line)
    while index < size:
        char = line[index]
        if quote:
            out.append(char)
            if quote == '"' and char == "\\" and index + 1 < size:
                out.append(line[index + 1])
                index += 2
                continue
            if char == quote:
                quote = None
        elif char in "'\"":
            if space and out:
                out.append(" ")
            space = False
            quote = char
            out.append(char)
        elif char == "\\" and index + 1 < size:
            if space and out:
                out.append(" ")
            space = False
            out.append(char)
            out.append(line[index + 1])
            index += 2
            continue
        elif char == "#" and (space or not out):
            if space and out:
                out.append(" ")
            out.append(line[index:].rstrip())
            break
        elif char in " \t":
            space = True
        else:
            if space and out:
                out.append(" ")
            space = False
            out.append(char)
        index += 1
    return "".join(out)


def normalise_script(script):
    r"""Logical shell lines: a line continues only when it ends in an odd run of backslashes with
    no whitespace after it; backslash-newline is removed and the next line is appended verbatim
    (its leading whitespace kept), then unquoted whitespace runs collapse to one space. A
    backslash followed by whitespace does not continue the line, as in the shell."""
    logical, pending, continued = [], "", False
    for raw in script.splitlines():
        if not raw.strip() and not continued:
            continue
        pending = pending + raw if continued else raw
        match = re.search(r"(\\+)$", raw)
        if match and len(match.group(1)) % 2 == 1:
            pending, continued = pending[:-1], True
            continue
        line = canonical_shell_line(pending)
        pending, continued = "", False
        if line:
            logical.append(line)
    line = canonical_shell_line(pending)
    if line:
        logical.append(line)
    return logical


def normalise_workflow(value):
    if isinstance(value, dict):
        return {k: (normalise_script(v) if k == "run" and isinstance(v, str) else normalise_workflow(v))
                for k, v in value.items()}
    return [normalise_workflow(v) for v in value] if isinstance(value, list) else value


def first_difference(actual, expected, path=""):
    where = path or "workflow"
    if type(actual) is not type(expected):
        return f"{where} differs: expected {expected!r}, got {actual!r}"
    if isinstance(expected, dict):
        for key in expected:
            if key not in actual:
                return f"{path + '.' if path else ''}{key} is missing"
        for key in actual:
            if key not in expected:
                return f"{path + '.' if path else ''}{key} is not an expected key"
        for key in expected:
            diff = first_difference(actual[key], expected[key], f"{path}.{key}" if path else str(key))
            if diff:
                return diff
        return None
    if isinstance(expected, list):
        base = path or "workflow"
        if len(actual) != len(expected):
            return f"{base} has {len(actual)} entries, expected {len(expected)}"
        for index, (got, want) in enumerate(zip(actual, expected)):
            diff = first_difference(got, want, f"{base}[{index}]")
            if diff:
                return diff
        return None
    return None if actual == expected else f"{where} differs: expected {expected!r}, got {actual!r}"


def workflow_problem(workflow):
    """None when the workflow parses to exactly EXPECTED_WORKFLOW, else the first differing path."""
    doc = workflow_document(workflow)
    if doc is None:
        return f"walk-live.yml is not a readable YAML workflow; {UPDATE_HINT}"
    diff = first_difference(normalise_workflow(doc), EXPECTED_WORKFLOW)
    return f"{diff}; {UPDATE_HINT}" if diff else None


def run_moved_step(workflow, record):
    """Execute the workflow's parsed moved-step script in a temp fixture; (rc, output) or None."""
    doc = workflow_document(workflow)
    jobs = doc.get("jobs") if isinstance(doc, dict) else None
    job = jobs.get("walk-corpus") if isinstance(jobs, dict) else None
    steps = job.get("steps") if isinstance(job, dict) else None
    steps = steps if isinstance(steps, list) else []
    step = next((s for s in steps if isinstance(s, dict)
                 and s.get("name") == "a moved deploy gives no verdict"), None)
    script = step.get("run") if isinstance(step, dict) and isinstance(step.get("run"), str) else ""
    if not script:
        return None
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "scripts/ci").mkdir(parents=True)
        shutil.copy2(Path("scripts/ci/walk_live.py"), root / "scripts/ci/walk_live.py")
        evidence = root / "docs/evidence/walk-evidence/walk-evidence.json"
        evidence.parent.mkdir(parents=True)
        evidence.write_text(json.dumps(record), encoding="utf-8")
        try:
            done = subprocess.run(["bash", "-c", script], cwd=root, env=dict(os.environ, LIVE_SHA=TARGET),
                                  capture_output=True, text=True, timeout=60, check=False)
        except (OSError, subprocess.SubprocessError):
            return None
    return done.returncode, (done.stdout or "") + (done.stderr or "")


def workflow_with_doc(change, run_extra=0):
    """Dump a mutated parsed workflow as YAML (fixtures only)."""
    doc = workflow_document(live)
    if doc is None:
        return live
    doc = copy.deepcopy(doc)
    if change(doc) is not True:
        return live
    try:
        done = subprocess.run([RUBY, "-ryaml", "-rjson", "-e", "puts YAML.dump(JSON.parse(STDIN.read))"],
                              input=json.dumps(doc), capture_output=True, text=True, check=True)
    except (OSError, subprocess.SubprocessError):
        return live
    body = [line for line in done.stdout.splitlines() if line != "---"]
    if run_extra:
        out, block = [], None
        for line in body:
            indent = len(line) - len(line.lstrip(" "))
            if block is not None and line.strip() and indent <= block:
                block = None
            if block is not None and line.strip():
                line = " " * run_extra + line
            out.append(line)
            if line.rstrip().endswith(": |"):
                block = indent
        body = out
    return "\n".join(body) + "\n"


def job_mutate(job_name, mutate):
    def change(doc):
        jobs = doc.get("jobs")
        job = jobs.get(job_name) if isinstance(jobs, dict) else None
        return mutate(job) if isinstance(job, dict) else False
    return change


def edit_dict(key, mutate):
    def change(obj):
        value = obj.get(key)
        if not isinstance(value, dict):
            return False
        mutate(value)
        return True
    return change


def step_index(job, key, value):
    steps = job.get("steps") if isinstance(job, dict) else None
    return next((i for i, s in enumerate(steps if isinstance(steps, list) else [])
                 if isinstance(s, dict) and s.get(key) == value), None)


def change_step(job, key, value, mutate):
    index = step_index(job, key, value)
    return index is not None and mutate(job["steps"][index]) is not False


def replace_key(key, value):
    return lambda obj: (obj.__setitem__(key, value), True)[1]


def replace_env(key, value):
    def change(step):
        env = step.get("env")
        if not isinstance(env, dict):
            return False
        env.pop(key, None) if value is None else env.__setitem__(key, value)
        return True
    return change


def replace_run(lines):
    return replace_key("run", "\n".join(lines) + "\n")


def trail_runs(doc):
    def trail(obj):
        if isinstance(obj, dict):
            if isinstance(obj.get("run"), str):
                # Trailing spaces are harmless on a complete line; after a trailing backslash they
                # stop the continuation, so the fixture only trails non-continued lines.
                obj["run"] = "\n".join(
                    l + "   " if l.strip() and not re.search(r"(?:^|[^\\])(?:\\\\)*\\$", l) else l
                    for l in obj["run"].split("\n"))
            for v in obj.values():
                trail(v)
        elif isinstance(obj, list):
            for v in obj:
                trail(v)
    trail(doc)
    return True


def steps_change(func):
    def change(job):
        steps = job.get("steps")
        if not isinstance(steps, list):
            return False
        result = func(steps)
        if result is False:
            return False
        if isinstance(result, list):
            job["steps"] = result
        return True
    return change


def move_step(steps, from_key, from_value, before_key, before_value):
    fi = next((i for i, s in enumerate(steps)
               if isinstance(s, dict) and s.get(from_key) == from_value), None)
    bi = next((i for i, s in enumerate(steps)
               if isinstance(s, dict) and s.get(before_key) == before_value), None)
    if fi is None or bi is None:
        return False
    steps.insert(bi - 1 if fi < bi else bi, steps.pop(fi))
    return steps


def drop_step(name):
    def change(job):
        steps = job.get("steps")
        if not isinstance(steps, list):
            return False
        kept = [s for s in steps if not (isinstance(s, dict) and s.get("name") == name)]
        if len(kept) == len(steps):
            return False
        job["steps"] = kept
        return True
    return change


ok(workflow_problem(live) is None, f"walk-live.wiring: {workflow_problem(live) or 'as designed'}")
MOVED_NAME = "a moved deploy gives no verdict"
CORPUS = EXPECTED_WORKFLOW["jobs"]["walk-corpus"]
EXPECTED_MOVED_SCRIPT = next(s for s in CORPUS["steps"] if s.get("name") == MOVED_NAME)["run"]
wj = lambda change, **style: workflow_with_doc(change, **style)
corpus_job = lambda mutate: job_mutate("walk-corpus", mutate)
on_moved = lambda mutate: corpus_job(lambda job: change_step(job, "name", MOVED_NAME, mutate))
CHECKOUT = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1"
SCOPE_RUN = ["set -euo pipefail", 'python3 scripts/ci/walk_live.py scope --repo "$GITHUB_REPOSITORY" --sha "$GITHUB_SHA" --event "$GITHUB_EVENT_NAME" --timeout 1800']
WAIT_RUN = ["set -euo pipefail", 'python3 scripts/ci/walk_live.py wait --repo "$GITHUB_REPOSITORY" --sha "$TARGET" --version-url "$VERSION_URL" --timeout 5400']
VERIFY_RUN = ["set -euo pipefail", 'python3 scripts/ci/require-walk-verified.py docs/evidence/walk-coverage.json --evidence docs/evidence/walk-evidence/walk-evidence.json --expected-sha "$LIVE_SHA"']


def reverse_keys(value):
    if isinstance(value, dict):
        return {k: reverse_keys(value[k]) for k in reversed(list(value))}
    return [reverse_keys(v) for v in value] if isinstance(value, list) else value


def reorder_everything(doc):
    ordered = reverse_keys(doc)
    doc.clear()
    doc.update(ordered)
    return True


if not SELECTED:
    for label, variant in (
        ("mapping keys reordered", wj(reorder_everything)),
        ("run blocks reindented +2", wj(lambda doc: True, run_extra=2)),
        ("trailing spaces in run blocks", wj(trail_runs)),
        ("collapsed continuation", wj(on_moved(replace_run(EXPECTED_MOVED_SCRIPT)))),
        ("blank line inside a run block", wj(on_moved(replace_run([EXPECTED_MOVED_SCRIPT[0], "", EXPECTED_MOVED_SCRIPT[1]])))),
        ("another step's run reformatted", wj(job_mutate("walk-live-scope", lambda job: change_step(job, "id", "scope", replace_run(["set -euo pipefail", "", '  python3 scripts/ci/walk_live.py scope --repo "$GITHUB_REPOSITORY" --sha "$GITHUB_SHA" --event "$GITHUB_EVENT_NAME" --timeout 1800   ']))))),
        ("quoted values", wj(lambda doc: True)),
    ):
        ok(variant != live and workflow_problem(variant) is None, f"walk-live.wiring: accepts {label}")

    for label, mutant, hint in (
        ("on pull_request added", wj(edit_dict("on", lambda on: on.__setitem__("pull_request", {}))), "on"),
        ("on push removed", wj(edit_dict("on", lambda on: on.pop("push", None))), "on"),
        ("name changed", wj(replace_key("name", "walk-live-renamed")), "name"),
        ("permissions write-all", wj(replace_key("permissions", "write-all")), "permissions"),
        ("permissions mapping", wj(replace_key("permissions", {"contents": "read"})), "permissions"),
        ("workflow defaults shell true {0}", wj(replace_key("defaults", {"run": {"shell": "true {0}"}})), "defaults"),
        ("workflow env added", wj(replace_key("env", {"LIVE_SHA": "deadbeef"})), "env"),
        ("scope run altered", wj(job_mutate("walk-live-scope", lambda job: change_step(job, "id", "scope", replace_run(SCOPE_RUN[:-1] + [SCOPE_RUN[-1].replace("1800", "1801")])))), "jobs.walk-live-scope"),
        ("scope if altered", wj(job_mutate("walk-live-scope", lambda job: change_step(job, "name", "only main is deployed", replace_key("if", "${{ github.ref == 'refs/heads/main' }}")))), "jobs.walk-live-scope"),
        ("scope with altered", wj(job_mutate("walk-live-scope", lambda job: change_step(job, "uses", CHECKOUT, replace_key("with", {"fetch-depth": 1, "persist-credentials": False})))), "jobs.walk-live-scope"),
        ("deploy if altered", wj(job_mutate("walk-deploy-arrived", replace_key("if", "${{ always() }}"))), "jobs.walk-deploy-arrived"),
        ("deploy needs altered", wj(job_mutate("walk-deploy-arrived", replace_key("needs", []))), "jobs.walk-deploy-arrived"),
        ("deploy run altered", wj(job_mutate("walk-deploy-arrived", lambda job: change_step(job, "id", "wait", replace_run(WAIT_RUN[:-1] + [WAIT_RUN[-1].replace("5400", "5401")])))), "jobs.walk-deploy-arrived"),
        ("deploy with altered", wj(job_mutate("walk-deploy-arrived", lambda job: change_step(job, "uses", CHECKOUT, replace_key("with", {"fetch-depth": 2, "persist-credentials": False})))), "jobs.walk-deploy-arrived"),
        ("publish if altered", wj(job_mutate("publish", replace_key("if", "${{ always() }}"))), "jobs.publish"),
        ("publish needs altered", wj(job_mutate("publish", replace_key("needs", []))), "jobs.publish"),
        ("publish run altered", wj(job_mutate("publish", lambda job: change_step(job, "name", "the record must prove every route and action with executed evidence", replace_run(VERIFY_RUN[:-1] + [VERIFY_RUN[-1] + " || true"])))), "jobs.publish"),
        ("publish with altered", wj(job_mutate("publish", lambda job: change_step(job, "uses", CHECKOUT, replace_key("with", {"persist-credentials": False})))), "jobs.publish"),
        ("report if altered", wj(job_mutate("walk-live-report", replace_key("if", "${{ always() }}"))), "jobs.walk-live-report"),
        ("report needs altered", wj(job_mutate("walk-live-report", replace_key("needs", ["walk-corpus"]))), "jobs.walk-live-report"),
        ("report run altered", wj(job_mutate("walk-live-report", lambda job: change_step(job, "name", "one issue, opened or updated on red and closed by the next complete pass", replace_run(["set -euo pipefail", "python3 scripts/ci/walk_live.py report --help"])))), "jobs.walk-live-report"),
        ("report with altered", wj(job_mutate("walk-live-report", lambda job: change_step(job, "uses", "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333", replace_key("with", {"name": "walk-evidence", "path": "walk-evidence-2/"})))), "jobs.walk-live-report"),
        ("job defaults.run.shell true {0}", wj(corpus_job(replace_key("defaults", {"run": {"shell": "true {0}"}}))), "jobs.walk-corpus"),
        ("job env added", wj(corpus_job(replace_key("env", {"LIVE_SHA": "deadbeef"}))), "jobs.walk-corpus"),
        ("job continue-on-error", wj(corpus_job(replace_key("continue-on-error", True))), "jobs.walk-corpus"),
        ("job outputs moved altered", wj(corpus_job(lambda job: (job["outputs"].__setitem__("moved", "${{ steps.live.outputs.live_sha }}"), True)[1])), "jobs.walk-corpus"),
        ("moved step before after", wj(corpus_job(steps_change(lambda steps: move_step(steps, "name", MOVED_NAME, "id", "after")))), "jobs.walk-corpus"),
        ("verdict step before moved step", wj(corpus_job(steps_change(lambda steps: move_step(steps, "name", "every scenario passed on the live version", "name", MOVED_NAME)))), "jobs.walk-corpus"),
        ("after id renamed afterx", wj(corpus_job(lambda job: change_step(job, "id", "after", replace_key("id", "afterx")))), "jobs.walk-corpus"),
        ("live id renamed", wj(corpus_job(lambda job: change_step(job, "id", "live", replace_key("id", "livex")))), "jobs.walk-corpus"),
        ("corpus id renamed", wj(corpus_job(lambda job: change_step(job, "id", "corpus", replace_key("id", "corpusx")))), "jobs.walk-corpus"),
        ("steps truncated", wj(corpus_job(steps_change(lambda steps: steps[:-1]))), "jobs.walk-corpus"),
        ("steps duplicated", wj(corpus_job(steps_change(lambda steps: steps + [copy.deepcopy(steps[-1])]))), "jobs.walk-corpus"),
        ("moved step removed", wj(corpus_job(drop_step(MOVED_NAME))), "jobs.walk-corpus"),
        ("moved step guard skipped when the corpus passes", wj(on_moved(replace_key("if", "${{ !cancelled() && steps.corpus.outcome == 'failure' && steps.after.outputs.moved == 'true' }}"))), "jobs.walk-corpus"),
        ("moved step swallows exit 1", wj(on_moved(replace_run([EXPECTED_MOVED_SCRIPT[0], EXPECTED_MOVED_SCRIPT[1] + " || [ $? -eq 1 ]"]))), "jobs.walk-corpus"),
        ("moved step wrapped in if ! true", wj(on_moved(replace_run([EXPECTED_MOVED_SCRIPT[0], f"if ! {EXPECTED_MOVED_SCRIPT[1]}; then true; fi"]))), "jobs.walk-corpus"),
        ("moved step || true", wj(on_moved(replace_run([EXPECTED_MOVED_SCRIPT[0], EXPECTED_MOVED_SCRIPT[1] + " || true"]))), "jobs.walk-corpus"),
        ("moved step trailing exit 0", wj(on_moved(replace_run(EXPECTED_MOVED_SCRIPT + ["exit 0"]))), "jobs.walk-corpus"),
        ("moved step set +e", wj(on_moved(replace_run(["set +e", EXPECTED_MOVED_SCRIPT[1]]))), "jobs.walk-corpus"),
        ("moved step altered --dry-run", wj(on_moved(replace_run([EXPECTED_MOVED_SCRIPT[0], EXPECTED_MOVED_SCRIPT[1].replace("walk_live.py moved ", "walk_live.py moved --dry-run ", 1)]))), "jobs.walk-corpus"),
        ("moved step altered --dryrun", wj(on_moved(replace_run([EXPECTED_MOVED_SCRIPT[0], EXPECTED_MOVED_SCRIPT[1].replace("walk_live.py moved ", "walk_live.py moved --dryrun ", 1)]))), "jobs.walk-corpus"),
        ("moved step shell true {0}", wj(on_moved(replace_key("shell", "true {0}"))), "jobs.walk-corpus"),
        ("moved step shell bash", wj(on_moved(replace_key("shell", "bash"))), "jobs.walk-corpus"),
        ("moved step shell sh", wj(on_moved(replace_key("shell", "sh"))), "jobs.walk-corpus"),
        ("moved step continue-on-error", wj(on_moved(replace_key("continue-on-error", True))), "jobs.walk-corpus"),
        ("moved step added id", wj(on_moved(replace_key("id", "moved"))), "jobs.walk-corpus"),
        ("moved step working-directory", wj(on_moved(replace_key("working-directory", "/tmp"))), "jobs.walk-corpus"),
        ("moved step env LIVE_SHA deadbeef", wj(on_moved(replace_env("LIVE_SHA", "deadbeef"))), "jobs.walk-corpus"),
        ("moved step extra env key", wj(on_moved(replace_env("EXTRA", "x"))), "jobs.walk-corpus"),
        ("moved step missing env LIVE_SHA", wj(on_moved(replace_env("LIVE_SHA", None))), "jobs.walk-corpus"),
        ("verdict step run altered", wj(corpus_job(lambda job: change_step(job, "name", "every scenario passed on the live version", replace_run(["set -euo pipefail", 'python3 scripts/ci/walk_live.py verdict --sha "$LIVE_SHA" --evidence docs/evidence/walk-evidence/walk-evidence.json || true'])))), "jobs.walk-corpus"),
        ("after step run altered", wj(corpus_job(lambda job: change_step(job, "id", "after", replace_run(["set -euo pipefail", "true"])))), "jobs.walk-corpus"),
    ):
        problem = workflow_problem(mutant) if mutant != live else None
        ok(mutant != live and problem is not None and hint in problem and "EXPECTED_WORKFLOW in scripts/ci/tests/walk_live.sh" in problem, f"walk-live.wiring: refuses {label}")

ran_moved_step = run_moved_step(live, {"complete": True, "mode": "job", "baseline": {"git_sha": TARGET}, "target": {"deployed_sha": TARGET, "deployed_sha_after": NEWER, "run_id": 4100}, "scenarios": []})
ok(ran_moved_step is not None and ran_moved_step[0] == 1 and "deployed version moved" in ran_moved_step[1], "walk-live.wiring: the moved step's own parsed run script exits 1 on a moved record")


# ── WALKLIVE-MOVED: a deploy that moves mid-run gives no verdict, never success ──────────────
MOVED_RESULTS = {**GREEN, "corpus": "failure", "publish": "skipped"}
real_git_moved = w.git


def moved_record(**changed):
    value = record(**changed)
    value["target"] = {"deployed_sha": TARGET, "deployed_sha_after": NEWER, "run_id": 4100}
    return value


def unmoved_record(**changed):
    value = record(**changed)
    value["target"] = {"deployed_sha": TARGET, "deployed_sha_after": TARGET, "run_id": 4100}
    return value


def rollback_record(**changed):
    value = record(**changed)
    value["target"] = {"deployed_sha": TARGET, "deployed_sha_after": OLD, "run_id": 4100}
    return value


def run_moved(value, live=TARGET):
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp, "walk-evidence.json")
        path.write_text(json.dumps(value))
        try:
            return quiet(w.main, ["moved", "--sha", live, "--evidence", str(path)])
        except SystemExit as error:
            print(f"FAIL: walk_live.py moved exited with SystemExit({error.code!r})", flush=True)
            return (error.code if isinstance(error.code, int) else 2), ""


# @verify=WALKLIVE-MOVED.1
if wants("WALKLIVE-MOVED.1"):
    moved_failed = moved_record(result="failed", detail="no element matches h1")
    code, text = run_moved(moved_failed)
    ok(code == 1,
       "WALKLIVE-MOVED.1 a moved deploy with failed rows fails the corpus job (run conclusion not success)",
       "WALKLIVE-MOVED.1")
    ok(corpus[0]["key"] in text and "no element matches h1" in text
       and "no verdict was given because the deployed version moved" in text,
       "WALKLIVE-MOVED.1 the run names the failed scenario and that no verdict was given because the deployed version moved",
       "WALKLIVE-MOVED.1")
    ok(w.outcome_of(MOVED_RESULTS, "arrived", lambda: True, True)[0] is None
       and w.outcome_of(MOVED_RESULTS, "arrived", lambda: False, True)[0] == "red"
       and "a newer version went live during the corpus and no newer run tests it"
       in w.outcome_of(MOVED_RESULTS, "arrived", lambda: False, True)[1],
       "WALKLIVE-MOVED.1 moved is judged before the failed stage: no verdict when a newer run exists, red without one",
       "WALKLIVE-MOVED.1")
    hub.issues, hub.writes, hub.runs, hub.published = [], [], "101\n100\n99\n", None
    w.git = fake_git
    code, writes, text = run_report(MOVED_RESULTS, TARGET, moved_failed, moved="true", with_text=True)
    ok(code == 0 and writes == [],
       "WALKLIVE-MOVED.1 moved with failed rows opens no walk-live-red issue while a newer run exists",
       "WALKLIVE-MOVED.1")
    ok(corpus[0]["key"] in text and "no element matches h1" in text
       and "no verdict was given because the deployed version moved" in text,
       "WALKLIVE-MOVED.1 the report log names the failed scenario and records no verdict because the deployed version moved",
       "WALKLIVE-MOVED.1")
    hub.issues, hub.writes, hub.runs = [], [], "100\n99\n"
    code, writes = run_report(MOVED_RESULTS, TARGET, moved_failed, moved="true")
    ok(writes == ["label create", "issue create"]
       and "a newer version went live during the corpus and no newer run tests it" in hub.issues[0]["body"]
       and corpus[0]["key"] in hub.issues[0]["body"],
       "WALKLIVE-MOVED.1 with no newer run the red no-newer-run outcome stays and names the failed scenario",
       "WALKLIVE-MOVED.1")
    # A rollback is not a moved deploy: the run went back, so it is always red, never "no verdict".
    rollback_failed = rollback_record(result="failed", detail="no element matches h1")
    ok(w.outcome_of(RED, "arrived", lambda: True, False)[0] == "red"
       and w.outcome_of(RED, "arrived", lambda: False, False)[0] == "red",
       "WALKLIVE-MOVED.1 a rollback record is red whether or not a newer run exists",
       "WALKLIVE-MOVED.1")
    for runs, which in (("101\n100\n99\n", "with a newer run"), ("", "with no newer run")):
        hub.issues, hub.writes, hub.runs, hub.published = [], [], runs, None
        w.git = fake_git
        code, writes, text = run_report(RED, TARGET, rollback_failed, with_text=True)
        ok(code == 0 and writes == ["label create", "issue create"]
           and "the live corpus did not pass" in hub.issues[0]["body"]
           and "no verdict" not in text
           and not re.search(r"\bmoved\b", text, re.I)
           and not re.search(r"\bmoved\b", hub.issues[0]["body"], re.I),
           f"WALKLIVE-MOVED.1 a rollback {which} stays red with no moved or no-verdict text",
           "WALKLIVE-MOVED.1")
    hub.issues, hub.writes, hub.runs, hub.published = [], [], "101\n100\n99\n", None
    w.git = fake_git
    code, writes, text = run_report(MOVED_RESULTS, TARGET, None, moved="true", with_text=True)
    ok(f"({TARGET} -> {TARGET})" not in text and "version unknown" in text,
       "WALKLIVE-MOVED.1 a moved report with no evidence record names no fake versions",
       "WALKLIVE-MOVED.1")
    ok(workflow_problem(live) is None,
       "WALKLIVE-MOVED.1 the workflow carries the non-success step that makes the run conclusion not success",
       "WALKLIVE-MOVED.1")

# @verify=WALKLIVE-MOVED.2
if wants("WALKLIVE-MOVED.2"):
    moved_passed = moved_record()
    code, text = run_moved(moved_passed)
    ok(code == 1 and "no verdict was given because the deployed version moved" in text
       and TARGET in text and NEWER in text,
       "WALKLIVE-MOVED.2 a moved deploy with every scenario passing fails the run and names both deployed versions",
       "WALKLIVE-MOVED.2")
    ok(w.outcome_of(MOVED_RESULTS, "arrived", lambda: True, True)[0] is None
       and w.outcome_of({**GREEN, "publish": "skipped"}, "arrived", lambda: False, True)[0] == "red"
       and w.outcome_of({**GREEN, "publish": "skipped"}, "arrived", lambda: False, True)[1]
       == "a newer version went live during the corpus and no newer run tests it",
       "WALKLIVE-MOVED.2 moved with a newer run is no verdict; without one the existing red outcome stays",
       "WALKLIVE-MOVED.2")
    hub.issues, hub.writes, hub.runs = [], [], "101\n100\n99\n"
    w.git = fake_git
    code, writes, text = run_report(MOVED_RESULTS, TARGET, moved_passed, moved="true", with_text=True)
    ok(code == 0 and writes == [] and "no verdict was given because the deployed version moved" in text,
       "WALKLIVE-MOVED.2 no walk-live-red issue is written for the superseded version while a newer run exists",
       "WALKLIVE-MOVED.2")
    hub.issues, hub.writes, hub.runs = [], [], "100\n99\n"
    code, writes = run_report(MOVED_RESULTS, TARGET, moved_passed, moved="true")
    ok(writes == ["label create", "issue create"]
       and "a newer version went live during the corpus and no newer run tests it" in hub.issues[0]["body"],
       "WALKLIVE-MOVED.2 with no newer run the existing red outcome still opens the issue",
       "WALKLIVE-MOVED.2")
    guard_mutant = wj(corpus_job(drop_step(MOVED_NAME)))
    ok(guard_mutant != live and workflow_problem(guard_mutant) is not None,
       "WALKLIVE-MOVED.2 removing the moved non-success guard is refused",
       "WALKLIVE-MOVED.2")

# @verify=WALKLIVE-MOVED.3
if wants("WALKLIVE-MOVED.3"):
    unmoved_passed = unmoved_record()
    ok(w.outcome_of(GREEN, "arrived", lambda: False, False) == ("green", "")
       and verdict(unmoved_passed)[0] == 0,
       "WALKLIVE-MOVED.3 an unmoved all-passed record keeps the green verdict and runs publish",
       "WALKLIVE-MOVED.3")
    hub.issues, hub.writes, hub.runs = [], [], ""
    w.git = fake_git
    code, writes = run_report(GREEN, TARGET, unmoved_passed, moved="false")
    ok(code == 0 and writes == [],
       "WALKLIVE-MOVED.3 an unmoved all-passed record writes no red issue",
       "WALKLIVE-MOVED.3")
    unmoved_failed = unmoved_record(result="failed", detail="no element matches h1")
    code, text = verdict(unmoved_failed)
    ok(code == 1 and corpus[0]["key"] in text and "no element matches h1" in text,
       "WALKLIVE-MOVED.3 an unmoved failed scenario row makes the verdict step red and names it",
       "WALKLIVE-MOVED.3")
    ok(w.outcome_of({**GREEN, "corpus": "failure", "publish": "skipped"}, "arrived", lambda: False, False)
       == ("red", "the live corpus did not pass"),
       "WALKLIVE-MOVED.3 an unmoved failed corpus keeps the red verdict",
       "WALKLIVE-MOVED.3")
    hub.issues, hub.writes, hub.runs = [], [], ""
    code, writes = run_report({**GREEN, "corpus": "failure", "publish": "skipped"}, TARGET, unmoved_failed,
                              moved="false")
    ok(writes == ["label create", "issue create"]
       and "the live corpus did not pass" in hub.issues[0]["body"]
       and corpus[0]["key"] in hub.issues[0]["body"],
       "WALKLIVE-MOVED.3 an unmoved failed corpus reports the walk-live-red issue",
       "WALKLIVE-MOVED.3")

w.git = real_git_moved

# @verify=WALKPIN-NORM.1
if wants("WALKPIN-NORM.1"):
    pinned = "echo foo \\\n  bar\n"
    reflowed = "echo foo\\\n bar\n"
    ok(normalise_script(pinned) == normalise_script(reflowed) == ["echo foo bar"],
       "WALKPIN-NORM.1 a reflow that moves the space before a backslash to the next line normalises the same",
       "WALKPIN-NORM.1")
    ok(normalise_script("echo foo\\\nbar\n") == ["echo foobar"]
       and ["echo foobar"] != normalise_script("echo foo bar\n"),
       "WALKPIN-NORM.1 joining with no separating space keeps the shell's single word",
       "WALKPIN-NORM.1")
    reflowed_run = EXPECTED_MOVED_SCRIPT[1].replace(" --evidence", "\\\n  --evidence", 1)
    reflowed_workflow = wj(on_moved(replace_run([EXPECTED_MOVED_SCRIPT[0], reflowed_run])))
    ok(reflowed_workflow != live and workflow_problem(reflowed_workflow) is None,
       "WALKPIN-NORM.1 the workflow pin accepts the moved script reflowed with the space on the next line",
       "WALKPIN-NORM.1")

# @verify=WALKPIN-NORM.2
if wants("WALKPIN-NORM.2"):
    pinned_space = "echo foo \\ \nbar\n"
    continued_line = "echo foo \\\nbar\n"
    ok(normalise_script(pinned_space) == ["echo foo \\ ", "bar"],
       "WALKPIN-NORM.2 a line ending in backslash-space is complete, as the shell reads it",
       "WALKPIN-NORM.2")
    ok(normalise_script(pinned_space) != normalise_script(continued_line),
       "WALKPIN-NORM.2 a script that continues that line is refused",
       "WALKPIN-NORM.2")
    space_workflow = wj(on_moved(replace_run([
        EXPECTED_MOVED_SCRIPT[0],
        EXPECTED_MOVED_SCRIPT[1].replace(" --evidence", " \\ \n--evidence", 1)])))
    problem = workflow_problem(space_workflow) if space_workflow != live else None
    ok(space_workflow != live and problem is not None
       and "EXPECTED_WORKFLOW in scripts/ci/tests/walk_live.sh" in problem,
       "WALKPIN-NORM.2 a workflow whose pinned script ends a line in backslash-space is refused",
       "WALKPIN-NORM.2")

print(f"walk_live: {len(failures)} failing")
sys.exit(1 if failures else 0)
PY
