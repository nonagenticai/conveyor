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
# @verify=walk-live.wiring  PR checks cannot be touched; permissions and replacement as designed
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 - <<'PY'
import contextlib
import io
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, "scripts/ci")
import walk_live as w

for name in ("GITHUB_OUTPUT", "GITHUB_STEP_SUMMARY"):
    os.environ.pop(name, None)
failures = []


def ok(condition, label):
    print(f"{'ok' if condition else 'FAIL'}: {label}")
    if not condition:
        failures.append(label)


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
def wait(lives, images, timeout=100):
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
    return {"mode": "job", "baseline": {"git_sha": TARGET}, "target": {},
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
    {"scope": "success", "deploy": "skipped", "corpus": "skipped", "publish": "skipped"},
    {"scope": "success", "deploy": "cancelled", "corpus": "skipped", "publish": "skipped"},
    {**GREEN, "corpus": "cancelled", "publish": "skipped"})),
   "walk-live.issue: nothing deployed and a replaced run are no verdict")


class GitHub:
    """The one repository's issues, as gh would keep them."""

    def __init__(self):
        self.issues, self.writes = [], []

    def __call__(self, args):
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


def run_report(results, sha, value=None, live=None, state="arrived"):
    os.environ.update({f"{k.upper()}_RESULT": v for k, v in results.items()}, DEPLOY_STATE=state)
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp, "e.json")
        if value is not None:
            path.write_text(json.dumps(value))
        hub.writes.clear()
        code, _ = quiet(w.main, ["report", "--repo", "o/r", "--sha", sha, "--live-sha", live or sha,
                                 "--evidence", str(path), "--run-url", "https://example.invalid/run/1"])
    return code, list(hub.writes)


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

# ── wiring ──────────────────────────────────────────────────────────────────────────────────
live = Path(".github/workflows/walk-live.yml").read_text()
gate = Path(".github/workflows/walk.yml").read_text()


def jobs(text):
    parts = re.split(r"(?m)^  ([a-z][a-z-]*):\n", text[text.index("\njobs:\n"):])
    return dict(zip(parts[1::2], parts[2::2]))


def wiring_gaps(live, gate):
    gaps, rows = [], jobs(live)
    on = live[live.index("\non:\n"):live.index("\npermissions:")]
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
    if "merge_proven" in live:
        gaps.append("a proven push skips the live corpus")
    if "if: ${{ always()" not in rows["walk-live-report"]:
        gaps.append("a failed corpus is not reported")
    if "continue-on-error" in "".join(body for job, body in rows.items() if job != "walk-live-report"):
        gaps.append("a failure is swallowed")
    if "walk-corpus" in gate or "CORPUS_RESULT" in gate:
        gaps.append("walk-gate knows the live corpus")
    return gaps


ok(wiring_gaps(live, gate) == [], f"walk-live.wiring: {wiring_gaps(live, gate) or 'as designed'}")
for label, mutant in (
    ("a pull_request trigger", (live.replace("\non:\n", "\non:\n  pull_request:\n", 1), gate)),
    ("a cancelled running corpus", (live.replace("cancel-in-progress: false", "cancel-in-progress: true", 1), gate)),
    ("an extra write permission", (live.replace("      actions: read", "      actions: write", 1), gate)),
    ("a gate that waits for the corpus", (live, gate.replace("  walk-gate:\n", "  walk-gate:\n    needs: [walk-corpus]\n", 1))),
):
    ok(mutant != (live, gate) and wiring_gaps(*mutant) != [], f"walk-live.wiring: refuses {label}")

done = subprocess.run([sys.executable, "scripts/ci/run-walk-gherkin.py", "--self-test"],
                      capture_output=True, text=True)
ok(done.returncode == 0, f"walk-live.runner: its self-test passes {done.stdout[-600:] if done.returncode else ''}")

print(f"walk_live: {len(failures)} failing")
sys.exit(1 if failures else 0)
PY
