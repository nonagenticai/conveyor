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
SCENARIOS = {"WALKLIVE-MOVED.1", "WALKLIVE-MOVED.2", "WALKLIVE-MOVED.3"}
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
gate = Path(".github/workflows/walk.yml").read_text()


def jobs(text):
    start = text.find("\njobs:\n")
    if start < 0:
        return {}
    parts = re.split(r"(?m)^  ([a-z][a-z-]*):\n", text[start:])
    return dict(zip(parts[1::2], parts[2::2]))


PUBLISH_IF = ("${{ github.ref == 'refs/heads/main' && needs.walk-corpus.result == 'success'"
              " && needs.walk-corpus.outputs.moved != 'true' }}")
MOVED_IF = ("${{ !cancelled() && steps.corpus.outcome != 'skipped'"
            " && steps.after.outputs.moved == 'true' }}")
MOVED_SCRIPT = [
    "set -euo pipefail",
    'python3 scripts/ci/walk_live.py moved --sha "$LIVE_SHA" '
    '--evidence docs/evidence/walk-evidence/walk-evidence.json',
]
MOVED_ENV = {"LIVE_SHA": "${{ steps.live.outputs.live_sha }}"}
RUBY = "/usr/bin/ruby" if os.path.exists("/usr/bin/ruby") else "ruby"
_STEPS_CACHE = {}


def workflow_steps(text):
    """walk-corpus steps parsed from the workflow YAML by Ruby's psych (real parser, no regex)."""
    if text in _STEPS_CACHE:
        return _STEPS_CACHE[text]
    script = (
        "require 'yaml'; require 'json'; data = YAML.load(STDIN.read); "
        "jobs = data.is_a?(Hash) ? data['jobs'] : nil; "
        "corpus = jobs.is_a?(Hash) ? jobs['walk-corpus'] : nil; "
        "steps = corpus.is_a?(Hash) ? corpus['steps'] : nil; "
        "puts JSON.generate(steps.is_a?(Array) ? steps : [])"
    )
    try:
        done = subprocess.run([RUBY, "-e", script], input=text, capture_output=True, text=True,
                              timeout=30, check=False)
        steps = json.loads(done.stdout) if done.returncode == 0 else None
    except (OSError, subprocess.SubprocessError, TypeError, ValueError):
        steps = None
    steps = steps if isinstance(steps, list) else None
    _STEPS_CACHE[text] = steps
    return steps


def moved_step(workflow):
    steps = workflow_steps(workflow)
    if steps is None:
        return None
    found = [s for s in steps if isinstance(s, dict) and s.get("name") == "a moved deploy gives no verdict"]
    return found[0] if len(found) == 1 else None


def normalise_script(script):
    """Logical shell lines: blank lines dropped, trailing space stripped, continuations joined."""
    logical, pending = [], ""
    for raw in script.splitlines():
        line = raw.strip()
        if not line:
            continue
        pending = f"{pending} {line}" if pending else line
        if pending.endswith("\\"):
            pending = pending[:-1].rstrip()
        else:
            logical.append(pending)
            pending = ""
    if pending:
        logical.append(pending)
    return logical


def moved_step_problem(workflow):
    """None when the moved step parses as exactly the designed object, else what differs."""
    steps = workflow_steps(workflow)
    if steps is None:
        return "the workflow could not be parsed as YAML with a walk-corpus steps list"
    found = [s for s in steps if isinstance(s, dict) and s.get("name") == "a moved deploy gives no verdict"]
    if len(found) != 1:
        return f"the moved deploy guard step appears {len(found)} time(s)"
    step = found[0]
    actual = {key: value for key, value in step.items() if key != "run"}
    script = step.get("run")
    actual["run"] = normalise_script(script if isinstance(script, str) else "")
    expected = {"name": "a moved deploy gives no verdict", "if": MOVED_IF, "env": MOVED_ENV,
                "run": MOVED_SCRIPT}
    if actual != expected:
        return f"the moved deploy guard keys are {sorted(map(str, step))}"
    return None


def moved_step_location(workflow):
    """Line span of the moved step in the workflow text, for building YAML fixture variants only."""
    lines = workflow.splitlines()
    for index, line in enumerate(lines):
        if line.strip() == "- name: a moved deploy gives no verdict":
            indent = len(line) - len(line.lstrip(" "))
            end = index + 1
            while end < len(lines):
                rest = lines[end]
                if rest.strip() and (len(rest) - len(rest.lstrip(" "))) <= indent:
                    break
                end += 1
            return lines, index, end
    return None


def render_step(step, run_indent=10, trailing="", quote=False):
    lines = []
    for key, value in step.items():
        if key == "name":
            lines.append(f"      - name: {value}")
        elif key == "env" and isinstance(value, dict):
            lines.append("        env:")
            for env_key, env_value in value.items():
                text = json.dumps(str(env_value)) if quote else str(env_value)
                lines.append(f"          {env_key}: {text}")
        elif key == "run" and isinstance(value, str):
            lines.append("        run: |")
            body = value[:-1] if value.endswith("\n") else value
            for script_line in body.split("\n"):
                lines.append("" if script_line == "" else " " * run_indent + script_line + trailing)
        elif key == "if" and isinstance(value, str):
            lines.append(f"        if: {json.dumps(value) if quote else value}")
        elif isinstance(value, bool):
            lines.append(f"        {key}: {'true' if value else 'false'}")
        else:
            lines.append(f"        {key}: {json.dumps(str(value))}")
    return lines


def edit_moved_step(workflow, mutate, **style):
    """Rewrite the moved step from its parsed object; returns workflow unchanged if impossible."""
    step = moved_step(workflow)
    location = moved_step_location(workflow)
    if step is None or location is None:
        return workflow
    step = copy.deepcopy(step)
    if mutate(step) is not True:
        return workflow
    lines, start, end = location
    rendered = render_step(step, **style)
    return "\n".join(lines[:start] + rendered + lines[end:]) + ("\n" if workflow.endswith("\n") else "")


def remove_moved_step(workflow):
    location = moved_step_location(workflow)
    if location is None:
        return workflow
    lines, start, end = location
    return "\n".join(lines[:start] + lines[end:]) + ("\n" if workflow.endswith("\n") else "")


def set_step(key, value):
    def change(step):
        step[key] = value
        return True
    return change


def set_script(lines):
    def change(step):
        step["run"] = "\n".join(lines) + "\n"
        return True
    return change


def edit_env(change_env):
    def change(step):
        env = step.get("env")
        if not isinstance(env, dict):
            return False
        change_env(env)
        step["env"] = env
        return True
    return change


def run_moved_step(workflow, record):
    """Execute the workflow's parsed moved-step script in a temp fixture; (rc, output) or None."""
    step = moved_step(workflow)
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
            done = subprocess.run(["bash", "-c", script], cwd=root,
                                  env=dict(os.environ, LIVE_SHA=TARGET),
                                  capture_output=True, text=True, timeout=60, check=False)
        except (OSError, subprocess.SubprocessError):
            return None
    return done.returncode, (done.stdout or "") + (done.stderr or "")


def wiring_gaps(live, gate):
    gaps, rows = [], jobs(live)
    on_start, perm_start = live.find("\non:\n"), live.find("\npermissions:")
    on = live[on_start:perm_start] if 0 <= on_start < perm_start else live
    if "pull_request" in on or "merge_group" in on:
        gaps.append("the live corpus runs on a pull request or in the queue")
    if "\npermissions: {}\n" not in live:
        gaps.append("the workflow grants permissions to every job")
    writes = {(job, m) for job, body in rows.items() for m in re.findall(r"(?m)^      ([a-z-]+): write$", body)}
    if writes != {("publish", "contents"), ("walk-live-report", "issues")}:
        gaps.append(f"write permissions are {sorted(writes)}")
    groups = {job: re.findall(r"(?m)^      group: (\S+)$", body) for job, body in rows.items()}
    if groups != {"walk-live-scope": [], "walk-deploy-arrived": ["walk-live-deploy"],
                  "walk-corpus": ["walk-live-corpus"], "publish": [], "walk-live-report": []}:
        gaps.append(f"concurrency groups are {groups}")
    if "cancel-in-progress: true" in live or "\nconcurrency:" in live:
        gaps.append("a newer push can cancel a running corpus")
    if re.search(r"x-access-token|https://[^ ]*TOKEN|secrets\.GITHUB_TOKEN", live):
        gaps.append("a token stands in a push URL")
    kept = [job for job, body in rows.items() if "persist-credentials: true" in body]
    if kept != ["publish"]:
        gaps.append(f"checkout keeps its credential in {kept}, not only where it pushes")
    report = rows.get("walk-live-report", "")
    publish = rows.get("publish", "")
    corpus = rows.get("walk-corpus", "")
    if "actions: read" not in report:
        gaps.append("the report cannot see whether a cancelled run was replaced")
    if live.count("steps.after.outputs.moved != 'true'") != 3 or "outputs.moved != 'true'" not in publish:
        gaps.append("a corpus that ran on two versions gives a verdict")
    if moved_step_problem(live) is not None:
        gaps.append("a moved deploy is not a non-success outcome")
    if "\n    name: publish ${{ needs.walk-corpus.outputs.live_sha }}\n" not in publish:
        gaps.append("the run does not say which version it published")
    if "CORPUS_MOVED: ${{ needs.walk-corpus.outputs.moved }}" not in report:
        gaps.append("the report does not know that the version changed")
    if "merge_proven" in live:
        gaps.append("a proven push skips the live corpus")
    if "if: ${{ always()" not in report:
        gaps.append("a failed corpus is not reported")
    if "continue-on-error" in "".join(body for job, body in rows.items() if job != "walk-live-report"):
        gaps.append("a failure is swallowed")
    if re.search(r"\|\| *(true|:|exit 0|echo)|set \+e|; *true *$|^ *exit 0 *$", live, re.M):
        gaps.append("a command's failure is thrown away")
    if re.search(r"(?m)^    name:", corpus):
        gaps.append("the proof looks for a passed job called walk-corpus")
    if "needs: [walk-corpus]" not in publish and "\n    needs: walk-corpus\n" not in publish:
        gaps.append("the publisher does not wait for the corpus")
    if "walk_live.py verdict" not in corpus:
        gaps.append("nothing judges the corpus")
    if re.findall(r"(?m)^    if: (.*)$", publish) != [PUBLISH_IF]:
        gaps.append("the proof is published without a green corpus")
    if "walk-corpus" in gate or "CORPUS_RESULT" in gate:
        gaps.append("walk-gate knows the live corpus")
    return gaps


ok(wiring_gaps(live, gate) == [], f"walk-live.wiring: {wiring_gaps(live, gate) or 'as designed'}")
for label, mutant in (
    ("a pull_request trigger", (live.replace("\non:\n", "\non:\n  pull_request:\n", 1), gate)),
    ("a cancelled running corpus", (live.replace("cancel-in-progress: false", "cancel-in-progress: true", 1), gate)),
    ("an extra write permission", (live.replace("      actions: read", "      actions: write", 1), gate)),
    ("a publish without its version in the name", (live.replace("    name: publish ${{ needs.walk-corpus.outputs.live_sha }}\n", "", 1), gate)),
    ("a publish after a deploy in the middle", (live.replace(" && needs.walk-corpus.outputs.moved != 'true'", "", 1), gate)),
    ("a verdict whose failure is thrown away", (re.sub(r"(walk_live\.py verdict .*\n.*walk-evidence\.json)", r"\1 || true", live, count=1), gate)),
    ("a shell that does not stop on failure", (live.replace("set -euo pipefail", "set -uo pipefail; set +e", 1), gate)),
    ("a corpus job under another name", (live.replace("\n  walk-corpus:\n", "\n  walk-corpus:\n    name: corpus\n", 1), gate)),
    ("a corpus without its verdict", (live.replace("walk_live.py verdict", "walk_live.py --help", 1), gate)),
    ("a moved deploy with no non-success guard", (remove_moved_step(live), gate)),
    ("a moved deploy guard skipped when the corpus passes",
     (edit_moved_step(live, set_step("if", "${{ !cancelled() && steps.corpus.outcome == 'failure'"
                                            " && steps.after.outputs.moved == 'true' }}")), gate)),
    ("a publish on always()", (live.replace(PUBLISH_IF, "${{ always() }}", 1), gate)),
    ("a publish on always() beside the old condition", (live.replace(PUBLISH_IF, PUBLISH_IF.replace("${{ ", "${{ always() || "), 1), gate)),
    ("a gate that waits for the corpus", (live, gate.replace("  walk-gate:\n", "  walk-gate:\n    needs: [walk-corpus]\n", 1))),
):
    ok(mutant != (live, gate) and wiring_gaps(*mutant) != [], f"walk-live.wiring: refuses {label}")

# The moved step is one parsed object and its script is executed: every added key or swallowed
# exit is refused, and harmless YAML/shell formatting still passes.
def reorder_step(step):
    ordered = {key: step[key] for key in ("name", "run", "env", "if") if key in step}
    step.clear()
    step.update(ordered)
    return True


for label, variant in (
    ("run block reindented +2", edit_moved_step(live, lambda step: True, run_indent=12)),
    ("trailing spaces in the run block", edit_moved_step(live, lambda step: True, trailing="   ")),
    ("collapsed continuation", edit_moved_step(live, set_script(MOVED_SCRIPT))),
    ("blank line inside the run block",
     edit_moved_step(live, set_script([MOVED_SCRIPT[0], "", MOVED_SCRIPT[1]]))),
    ("reordered step keys", edit_moved_step(live, reorder_step)),
    ("quoted if: and env: values", edit_moved_step(live, lambda step: True, quote=True)),
):
    ok(variant != live and moved_step_problem(variant) is None and wiring_gaps(variant, gate) == [],
       f"walk-live.wiring: accepts {label}")

for label, mutant in (
    ("a moved deploy guard that swallows exit 1",
     (edit_moved_step(live, set_script([MOVED_SCRIPT[0], MOVED_SCRIPT[1] + " || [ $? -eq 1 ]"])), gate)),
    ("a moved deploy guard wrapped in if ! and true",
     (edit_moved_step(live, set_script([MOVED_SCRIPT[0], f"if ! {MOVED_SCRIPT[1]}; then true; fi"])), gate)),
    ("a moved deploy guard with || true",
     (edit_moved_step(live, set_script([MOVED_SCRIPT[0], MOVED_SCRIPT[1] + " || true"])), gate)),
    ("a moved deploy guard with a trailing exit 0",
     (edit_moved_step(live, set_script(MOVED_SCRIPT + ["exit 0"])), gate)),
    ("a moved deploy guard with set +e",
     (edit_moved_step(live, set_script(["set +e", MOVED_SCRIPT[1]])), gate)),
    ("a moved deploy guard with an altered command",
     (edit_moved_step(live, set_script([MOVED_SCRIPT[0],
                                        MOVED_SCRIPT[1].replace("walk_live.py moved ", "walk_live.py moved --dry-run ", 1)])), gate)),
    ("a moved deploy guard with an altered --dryrun command",
     (edit_moved_step(live, set_script([MOVED_SCRIPT[0],
                                        MOVED_SCRIPT[1].replace("walk_live.py moved ", "walk_live.py moved --dryrun ", 1)])), gate)),
    ("a moved deploy guard with shell true {0}",
     (edit_moved_step(live, set_step("shell", "true {0}")), gate)),
    ("a moved deploy guard with shell bash",
     (edit_moved_step(live, set_step("shell", "bash")), gate)),
    ("a moved deploy guard with shell sh",
     (edit_moved_step(live, set_step("shell", "sh")), gate)),
    ("a moved deploy guard with continue-on-error",
     (edit_moved_step(live, set_step("continue-on-error", True)), gate)),
    ("a moved deploy guard with an added id",
     (edit_moved_step(live, set_step("id", "moved")), gate)),
    ("a moved deploy guard with a working directory",
     (edit_moved_step(live, set_step("working-directory", "/tmp")), gate)),
    ("a moved deploy guard with env LIVE_SHA deadbeef",
     (edit_moved_step(live, edit_env(lambda env: env.update(LIVE_SHA="deadbeef"))), gate)),
    ("a moved deploy guard with an extra env key",
     (edit_moved_step(live, edit_env(lambda env: env.update(EXTRA="x"))), gate)),
    ("a moved deploy guard with a missing env LIVE_SHA",
     (edit_moved_step(live, edit_env(lambda env: env.pop("LIVE_SHA", None))), gate)),
):
    ok(mutant != (live, gate) and "a moved deploy is not a non-success outcome" in wiring_gaps(*mutant),
       f"walk-live.wiring: refuses {label}")

moved_fixture = {"complete": True, "mode": "job", "baseline": {"git_sha": TARGET},
                 "target": {"deployed_sha": TARGET, "deployed_sha_after": NEWER, "run_id": 4100},
                 "scenarios": []}
ran_moved_step = run_moved_step(live, moved_fixture)
ok(ran_moved_step is not None and ran_moved_step[0] == 1
   and "deployed version moved" in ran_moved_step[1],
   "walk-live.wiring: the moved step's own parsed run script exits 1 on a moved record")

mutant = live.replace("git push --force origin", 'git push --force "https://x-access-token:${GITHUB_TOKEN}@github.com/x.git"')
ok(mutant != live and wiring_gaps(mutant, gate) != [], "walk-live.wiring: refuses a token in the push URL")
done = subprocess.run([sys.executable, "scripts/ci/run-walk-gherkin.py", "--self-test"],
                      capture_output=True, text=True)
ok(done.returncode == 0, f"walk-live.runner: its self-test passes {done.stdout[-600:] if done.returncode else ''}")
# The runner reads the job's status at the top level of `jobs.get`; the server flattens it there.
views = Path("crates/actions/src/views.rs").read_text()
answer = views[views.index("pub struct JobGetOut {"):].split("\n}", 1)[0]
ok("#[serde(flatten)]\n    pub job: JobView," in answer,
   "walk-live.runner: jobs.get carries the job's status where the runner reads it")

flow = Path(".github/workflows/merge-flow.yml").read_text()
late = jobs(flow).get("walk-live-overdue", "")
ok("walk_live.py overdue" in late and "issues: write" in late and "contents: write" not in late
   and "schedule:" in flow, "walk-live.wiring: an existing scheduled workflow looks for a missing verdict")
ok("DRY_RUN: ${{ github.event_name == 'workflow_dispatch' && inputs.dry_run }}" in late
   and late.count('if [ "$DRY_RUN" = "true" ]; then args+=(--dry-run); fi') == 1
   and late.count('if [ "$DRY_RUN" != "true" ]; then args+=(--apply); fi') == 1
   and late.count("DRY_RUN: ${{") == late.count("python3 scripts/ci/") == 2,
   "walk-live.wiring: every step of that job honours the dry run of merge-flow")
ok(late.count("python3 scripts/ci/issue_integrity.py --unproven-closures") == 1
   and "if: ${{ !cancelled() }}" in late.partition("issue_integrity.py --unproven-closures")[0].partition("walk_live.py overdue")[2]
   and "pull-requests: read" in late and "|| true" not in late,
   "walk-live.wiring: the list of unproven closures is kept there, also after an overdue version")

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


if wants("WALKLIVE-MOVED.1"):
    moved_failed = moved_record(result="failed", detail="no element matches h1")
    code, text = run_moved(moved_failed)
    ok(code == 1,
       "WALKLIVE-MOVED.1: a moved deploy with failed rows fails the corpus job (run conclusion not success)",
       "WALKLIVE-MOVED.1")
    ok(corpus[0]["key"] in text and "no element matches h1" in text
       and "no verdict was given because the deployed version moved" in text,
       "WALKLIVE-MOVED.1: the run names the failed scenario and that no verdict was given because the deployed version moved",
       "WALKLIVE-MOVED.1")
    ok(w.outcome_of(MOVED_RESULTS, "arrived", lambda: True, True)[0] is None
       and w.outcome_of(MOVED_RESULTS, "arrived", lambda: False, True)[0] == "red"
       and "a newer version went live during the corpus and no newer run tests it"
       in w.outcome_of(MOVED_RESULTS, "arrived", lambda: False, True)[1],
       "WALKLIVE-MOVED.1: moved is judged before the failed stage: no verdict when a newer run exists, red without one",
       "WALKLIVE-MOVED.1")
    hub.issues, hub.writes, hub.runs, hub.published = [], [], "101\n100\n99\n", None
    w.git = fake_git
    code, writes, text = run_report(MOVED_RESULTS, TARGET, moved_failed, moved="true", with_text=True)
    ok(code == 0 and writes == [],
       "WALKLIVE-MOVED.1: moved with failed rows opens no walk-live-red issue while a newer run exists",
       "WALKLIVE-MOVED.1")
    ok(corpus[0]["key"] in text and "no element matches h1" in text
       and "no verdict was given because the deployed version moved" in text,
       "WALKLIVE-MOVED.1: the report log names the failed scenario and records no verdict because the deployed version moved",
       "WALKLIVE-MOVED.1")
    hub.issues, hub.writes, hub.runs = [], [], "100\n99\n"
    code, writes = run_report(MOVED_RESULTS, TARGET, moved_failed, moved="true")
    ok(writes == ["label create", "issue create"]
       and "a newer version went live during the corpus and no newer run tests it" in hub.issues[0]["body"]
       and corpus[0]["key"] in hub.issues[0]["body"],
       "WALKLIVE-MOVED.1: with no newer run the red no-newer-run outcome stays and names the failed scenario",
       "WALKLIVE-MOVED.1")
    # A rollback is not a moved deploy: the run went back, so it is always red, never "no verdict".
    rollback_failed = rollback_record(result="failed", detail="no element matches h1")
    ok(w.outcome_of(RED, "arrived", lambda: True, False)[0] == "red"
       and w.outcome_of(RED, "arrived", lambda: False, False)[0] == "red",
       "WALKLIVE-MOVED.1: a rollback record is red whether or not a newer run exists",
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
           f"WALKLIVE-MOVED.1: a rollback {which} stays red with no moved or no-verdict text",
           "WALKLIVE-MOVED.1")
    hub.issues, hub.writes, hub.runs, hub.published = [], [], "101\n100\n99\n", None
    w.git = fake_git
    code, writes, text = run_report(MOVED_RESULTS, TARGET, None, moved="true", with_text=True)
    ok(f"({TARGET} -> {TARGET})" not in text and "version unknown" in text,
       "WALKLIVE-MOVED.1: a moved report with no evidence record names no fake versions",
       "WALKLIVE-MOVED.1")
    ok(moved_step_problem(live) is None,
       "WALKLIVE-MOVED.1: the workflow carries the non-success step that makes the run conclusion not success",
       "WALKLIVE-MOVED.1")

if wants("WALKLIVE-MOVED.2"):
    moved_passed = moved_record()
    code, text = run_moved(moved_passed)
    ok(code == 1 and "no verdict was given because the deployed version moved" in text
       and TARGET in text and NEWER in text,
       "WALKLIVE-MOVED.2: a moved deploy with every scenario passing fails the run and names both deployed versions",
       "WALKLIVE-MOVED.2")
    ok(w.outcome_of(MOVED_RESULTS, "arrived", lambda: True, True)[0] is None
       and w.outcome_of({**GREEN, "publish": "skipped"}, "arrived", lambda: False, True)[0] == "red"
       and w.outcome_of({**GREEN, "publish": "skipped"}, "arrived", lambda: False, True)[1]
       == "a newer version went live during the corpus and no newer run tests it",
       "WALKLIVE-MOVED.2: moved with a newer run is no verdict; without one the existing red outcome stays",
       "WALKLIVE-MOVED.2")
    hub.issues, hub.writes, hub.runs = [], [], "101\n100\n99\n"
    w.git = fake_git
    code, writes, text = run_report(MOVED_RESULTS, TARGET, moved_passed, moved="true", with_text=True)
    ok(code == 0 and writes == [] and "no verdict was given because the deployed version moved" in text,
       "WALKLIVE-MOVED.2: no walk-live-red issue is written for the superseded version while a newer run exists",
       "WALKLIVE-MOVED.2")
    hub.issues, hub.writes, hub.runs = [], [], "100\n99\n"
    code, writes = run_report(MOVED_RESULTS, TARGET, moved_passed, moved="true")
    ok(writes == ["label create", "issue create"]
       and "a newer version went live during the corpus and no newer run tests it" in hub.issues[0]["body"],
       "WALKLIVE-MOVED.2: with no newer run the existing red outcome still opens the issue",
       "WALKLIVE-MOVED.2")
    publish_if = re.search(r"(?m)^    if: (.*)$", jobs(live)["publish"]).group(1)
    ok(publish_if == PUBLISH_IF and "needs.walk-corpus.result == 'success'" in publish_if
       and "needs.walk-corpus.outputs.moved != 'true'" in publish_if,
       "WALKLIVE-MOVED.2: publish stays skipped when the deployed version moved",
       "WALKLIVE-MOVED.2")
    guard_mutant = remove_moved_step(live)
    ok(guard_mutant != live and wiring_gaps(guard_mutant, gate) != [],
       "WALKLIVE-MOVED.2: removing the moved non-success guard is refused",
       "WALKLIVE-MOVED.2")

if wants("WALKLIVE-MOVED.3"):
    unmoved_passed = unmoved_record()
    ok(w.outcome_of(GREEN, "arrived", lambda: False, False) == ("green", "")
       and verdict(unmoved_passed)[0] == 0
       and re.search(r"(?m)^    if: (.*)$", jobs(live)["publish"]).group(1) == PUBLISH_IF,
       "WALKLIVE-MOVED.3: an unmoved all-passed record keeps the green verdict and runs publish",
       "WALKLIVE-MOVED.3")
    hub.issues, hub.writes, hub.runs = [], [], ""
    w.git = fake_git
    code, writes = run_report(GREEN, TARGET, unmoved_passed, moved="false")
    ok(code == 0 and writes == [],
       "WALKLIVE-MOVED.3: an unmoved all-passed record writes no red issue",
       "WALKLIVE-MOVED.3")
    unmoved_failed = unmoved_record(result="failed", detail="no element matches h1")
    code, text = verdict(unmoved_failed)
    ok(code == 1 and corpus[0]["key"] in text and "no element matches h1" in text,
       "WALKLIVE-MOVED.3: an unmoved failed scenario row makes the verdict step red and names it",
       "WALKLIVE-MOVED.3")
    ok(w.outcome_of({**GREEN, "corpus": "failure", "publish": "skipped"}, "arrived", lambda: False, False)
       == ("red", "the live corpus did not pass"),
       "WALKLIVE-MOVED.3: an unmoved failed corpus keeps the red verdict",
       "WALKLIVE-MOVED.3")
    hub.issues, hub.writes, hub.runs = [], [], ""
    code, writes = run_report({**GREEN, "corpus": "failure", "publish": "skipped"}, TARGET, unmoved_failed,
                              moved="false")
    ok(writes == ["label create", "issue create"]
       and "the live corpus did not pass" in hub.issues[0]["body"]
       and corpus[0]["key"] in hub.issues[0]["body"],
       "WALKLIVE-MOVED.3: an unmoved failed corpus reports the walk-live-red issue",
       "WALKLIVE-MOVED.3")

w.git = real_git_moved

print(f"walk_live: {len(failures)} failing")
sys.exit(1 if failures else 0)
PY
