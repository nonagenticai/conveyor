#!/usr/bin/env python3
"""Acceptance tests for #3549 — scripts/ci/merge_flow.py and .github/workflows/merge-flow.yml.

# @verify=MQFLOW.1 a conflicted head gets one comment and a failing named check, and a clean head turns it green
# @verify=MQFLOW.2 a ready PR with a failing non-required check is enqueued once
# @verify=MQFLOW.3 a red required context or a conflict is never enqueued; the report names each blocker
# @verify=MQFLOW.4 an unreadable classic protection falls back to aggregate checks and checks-fast; a failed aggregate context blocks
# @verify=MQFLOW.5 a PR already carrying a mergeQueueEntry is reported queued without enqueueing again
# @verify=MQFLOW.6 the enqueue mutation answering already-in-queue is verified via mergeQueueEntry and treated as success
# @verify=MQFLOW.7 the conflict check uses each PR's own baseRefName and only a main-based PR is enqueued
# @verify=MQTOKEN.1 a ready pull request is enqueued with the App token; every other call uses the workflow token
# @verify=MQTOKEN.2 the workflow's own token in place of the App token is refused, naming the token and the reason
# @verify=MQTOKEN.3 a missing App token is refused without falling back to the workflow token
# @verify=MQTOKEN.4 a queue entry waiting over ten minutes with no run is reported once per queue commit
# @verify=MQTOKEN.5 merge-flow mints the App token with contents and pull-requests write only; only the sweep step gets it and the job token cannot write contents

Offline: a fake `gh` on PATH records every call and serves fixture JSON, and a real temp git repo
(bare origin + checkout) is the merge-tree fixture. No network, no auth, no compile.

Usage: python3 scripts/ci/tests/test_merge_flow.py [MQFLOW.1|MQFLOW.2|MQFLOW.3|MQFLOW.4|MQFLOW.5|MQFLOW.6|MQFLOW.7|MQTOKEN.1|MQTOKEN.2|MQTOKEN.3|MQTOKEN.4|MQTOKEN.5|all]
"""

from __future__ import annotations

import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from datetime import datetime, timedelta, timezone
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
REPO = "nonagenticai/conveyor"
REQUIRED = ["no-private-refs", "image", "secret-scan", "service-image", "walk-gate",
            "web-gate", "design-pack", "checks-fast", "checks"]

DESCRIPTIONS = {
    "MQFLOW.1": "a conflicted head gets one comment and a failing named check; a clean head turns it green",
    "MQFLOW.2": "a ready PR with a failing non-required preflight check is enqueued once",
    "MQFLOW.3": "a red required context or a conflict is never enqueued; the report names each blocker",
    "MQFLOW.4": "an unreadable classic protection falls back to aggregate checks and checks-fast and is fail-closed",
    "MQFLOW.5": "a PR already carrying a mergeQueueEntry is reported queued without enqueueing again",
    "MQFLOW.6": "the enqueue mutation answering already-in-queue is verified via mergeQueueEntry and treated as success",
    "MQFLOW.7": "the conflict check uses each PR's own baseRefName and only a main-based PR is enqueued",
    "MQTOKEN.1": "a ready pull request is enqueued with the App token; every other call uses the workflow token",
    "MQTOKEN.2": "the workflow's own token in place of the App token is refused, naming the token and the reason",
    "MQTOKEN.3": "a missing App token is refused without falling back to the workflow token",
    "MQTOKEN.4": "a queue entry waiting over ten minutes with no run is reported once per queue commit",
    "MQTOKEN.5": "merge-flow mints the App token with contents and pull-requests write only; only the sweep step gets it and the job token cannot write contents",
}

WORKFLOW_TOKEN = "ghs_workflow_token_under_test"
APP_TOKEN = "ghs_ci_bot_app_token_under_test"

FAKE_GH = r'''#!/usr/bin/env python3
import json, os, re, sys

STATE = os.environ["FAKE_GH_STATE"]
CALLS = os.environ["FAKE_GH_CALLS"]


def load():
    with open(STATE) as f:
        return json.load(f)


def save(st):
    with open(STATE, "w") as f:
        json.dump(st, f, indent=1)


def record(rec):
    rec.setdefault("token", os.environ.get("GH_TOKEN", ""))
    with open(CALLS, "a") as f:
        f.write(json.dumps(rec) + "\n")


def die(msg):
    print("fake gh: " + msg, file=sys.stderr)
    sys.exit(99)


def flag(name, args):
    if name in args:
        i = args.index(name)
        if i + 1 < len(args):
            return args[i + 1]
    for a in args:
        if a.startswith(name + "="):
            return a[len(name) + 1:]
    return ""


args = sys.argv[1:]
record({"op": "call", "argv": args})

if args[:1] == ["pr"]:
    st = load()
    sub = args[1] if len(args) > 1 else ""
    if sub == "list":
        record({"op": "list"})
        print(json.dumps(st["prs"]))
        sys.exit(0)
    n = args[2]
    if sub == "view":
        fields = flag("--json", args)
        record({"op": "view", "pr": n, "fields": fields})
        if fields == "comments":
            print(json.dumps({"comments": [{"body": b} for b in st["comments"].get(n, [])]}))
        elif set(fields.split(",")) <= {"id", "labels"}:
            # The labels as they are now; `list` serves them as they were at list time.
            out = {"id": st.get("node_to_pr", {}).get(n, "PR_" + n)}
            if "labels" in fields:
                out.update(st.get("labels_now", {}).get(n, {"labels": []}))
            print(json.dumps(out))
        else:
            print(json.dumps(st["pr_view"][n]))
        sys.exit(0)
    if sub == "comment":
        body = flag("--body", args)
        if not body:
            body = sys.stdin.read()
        st.setdefault("comments", {}).setdefault(n, []).append(body)
        save(st)
        record({"op": "comment", "pr": n, "body": body})
        print("https://github.com/%s/pull/%s#issuecomment-1" % (st["repo"], n))
        sys.exit(0)
    die("unsupported pr subcommand: %s" % sub)

if args[:1] == ["api"]:
    st = load()
    method = flag("-X", args) or "GET"
    stdin_payload = None
    if "--input" in args:
        raw = sys.stdin.read()
        stdin_payload = json.loads(raw) if raw.strip() else {}
    fields = {}
    i = 0
    while i < len(args):
        a = args[i]
        if a in ("-f", "-F") and i + 1 < len(args):
            k, _, v = args[i + 1].partition("=")
            fields[k] = v
            i += 2
            continue
        i += 1
    skip = False
    path = ""
    for a in args[1:]:
        if skip:
            skip = False
            continue
        if a in ("-X", "-f", "-F", "--input", "-H"):
            skip = True
            continue
        if a.startswith("-"):
            continue
        path = a
        break
    repo = st["repo"]
    if path == "graphql":
        q = fields.get("query", "")
        if "enqueuePullRequest" in q:
            pr = st.get("node_to_pr", {}).get(fields.get("id", ""), "")
            if not pr:
                die("unknown pull request node: %r" % fields.get("id"))
            record({"op": "enqueue", "pr": pr})
            if st.get("enqueue_refuses_queued"):
                st.setdefault("queue", {})[pr] = {"position": 2, "state": "AWAITING_CHECKS"}
                save(st)
                print("gh: Pull request is already in the queue", file=sys.stderr)
                sys.exit(1)
            st.setdefault("queue", {})[pr] = {"position": 1, "state": "AWAITING_CHECKS"}
            save(st)
            print(json.dumps({"data": {"enqueuePullRequest": {
                "mergeQueueEntry": st["queue"][pr]}}}))
            sys.exit(0)
        if "mergeQueueEntry" in q:
            pr = str(fields.get("number", ""))
            print(json.dumps({"data": {"repository": {"pullRequest": {
                "id": "PR_" + pr,
                "mergeQueueEntry": st.get("queue", {}).get(pr)}}}}))
            sys.exit(0)
        if "mergeQueue(" in q:
            print(json.dumps({"data": {"repository": {"mergeQueue": {
                "entries": {"nodes": st.get("merge_queue", [])}}}}}))
            sys.exit(0)
        die("unsupported graphql query: " + q[:80])
    m = re.match(r"^repos/[^/]+/[^/]+/commits/([0-9a-fA-F]+)/check-runs", path)
    if m and method.upper() == "GET":
        sha = m.group(1)
        runs = st.setdefault("check_runs", {}).get(sha, [])
        print(json.dumps({"total_count": len(runs), "check_runs": runs}))
        sys.exit(0)
    if path == "repos/%s/check-runs" % repo and method.upper() == "POST":
        payload = stdin_payload or {}
        nid = st.get("next_check_id", 5000)
        st["next_check_id"] = nid + 1
        out = payload.get("output") or {}
        run = {"id": nid, "name": payload.get("name"),
               "status": payload.get("status", "completed"),
               "conclusion": payload.get("conclusion"),
               "head_sha": payload.get("head_sha"), "output": out}
        st.setdefault("check_runs", {}).setdefault(payload.get("head_sha", ""), []).append(run)
        save(st)
        record({"op": "create_check", "sha": payload.get("head_sha"), "name": run["name"],
                "conclusion": run["conclusion"], "title": out.get("title", ""),
                "summary": out.get("summary", "")})
        print(json.dumps(run))
        sys.exit(0)
    if path == "repos/%s/rulesets" % repo and method.upper() == "GET":
        print(json.dumps([{"id": st["ruleset"]["id"], "name": st["ruleset"]["name"]}]))
        sys.exit(0)
    if path == "repos/%s/rulesets/%s" % (repo, st["ruleset"]["id"]) and method.upper() == "GET":
        print(json.dumps(st["ruleset"]))
        sys.exit(0)
    if path == "repos/%s/branches/main/protection" % repo and method.upper() == "GET":
        if st.get("protection_403"):
            print("gh: Resource not accessible by integration (HTTP 403)", file=sys.stderr)
            sys.exit(1)
        print(json.dumps(st["protection"]))
        sys.exit(0)
    if path.startswith("repos/%s/compare/" % repo) and method.upper() == "GET":
        print(json.dumps({"status": "ahead", "ahead_by": 1, "behind_by": 0}))
        sys.exit(0)
    m = re.match(r"^repos/[^/]+/[^/]+/git/matching-refs/(.*)$", path)
    if m and method.upper() == "GET":
        prefix = "refs/" + m.group(1)
        refs = [r for r in st.get("queue_refs", [])
                if str(r.get("ref", "")).startswith(prefix)]
        print(json.dumps(refs))
        sys.exit(0)
    m = re.match(r"^repos/[^/]+/[^/]+/actions/runs(?:\?(.*))?$", path)
    if m and method.upper() == "GET":
        sha = ""
        for part in (m.group(1) or "").split("&"):
            k, _, v = part.partition("=")
            if k == "head_sha":
                sha = v
        runs = st.get("workflow_runs", {}).get(sha, [])
        print(json.dumps({"total_count": len(runs), "workflow_runs": runs}))
        sys.exit(0)
    die("unsupported api call: %s %s" % (method, path))

die("unsupported gh call: " + " ".join(args))
'''


def git(cwd: Path, *args: str) -> str:
    cp = subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True)
    if cp.returncode != 0:
        raise RuntimeError(f"git {' '.join(args)} failed: {cp.stderr.strip()[:300]}")
    return cp.stdout.strip()


def build_git(tmp: Path) -> dict:
    """A bare origin with main + refs/pull/<n>/head branches, and a checkout for merge-tree."""
    origin = tmp / "origin.git"
    work = tmp / "work"
    git(tmp, "init", "-q", "--bare", str(origin))
    git(tmp, "clone", "-q", str(origin), str(work))
    git(work, "config", "user.email", "t@example.test")
    git(work, "config", "user.name", "t")

    def commit_and_push(ref: str, files: dict[str, str], msg: str, push: str) -> str:
        for name, body in files.items():
            (work / name).write_text(body)
        git(work, "add", "-A")
        git(work, "commit", "-q", "-m", msg)
        sha = git(work, "rev-parse", "HEAD")
        git(work, "push", "-q", "origin", f"{sha}:{push}")
        return sha

    git(work, "checkout", "-q", "-b", "main")
    base = commit_and_push("main", {"a.txt": "base\n"}, "base", "refs/heads/main")
    main_tip = commit_and_push("main", {"a.txt": "main\n"}, "main advance", "refs/heads/main")
    git(origin, "symbolic-ref", "HEAD", "refs/heads/main")

    git(work, "checkout", "-q", "-b", "conflict", base)
    sha101 = commit_and_push("conflict", {"a.txt": "feat\n"}, "conflict", "refs/pull/101/head")

    git(work, "checkout", "-q", "-b", "clean", main_tip)
    sha202 = commit_and_push("clean", {"c.txt": "c\n"}, "clean", "refs/pull/202/head")

    git(work, "checkout", "-q", "-b", "clean303", main_tip)
    sha303 = commit_and_push("clean303", {"d.txt": "d\n"}, "clean303", "refs/pull/303/head")

    git(work, "checkout", "-q", "-b", "conflict2", base)
    sha304 = commit_and_push("conflict2", {"a.txt": "other\n"}, "conflict2", "refs/pull/304/head")

    git(work, "checkout", "-q", "-b", "clean101", main_tip)
    sha101b = commit_and_push("clean101", {"e.txt": "e\n"}, "clean101", "refs/pull/101/clean")

    checkout = tmp / "checkout"
    git(tmp, "clone", "-q", str(origin), str(checkout))
    return {
        "origin": origin, "work": work, "checkout": checkout, "base": base,
        "main_tip": main_tip, "sha101": sha101, "sha202": sha202, "sha303": sha303,
        "sha304": sha304, "sha101b": sha101b,
    }


def prl(n: int, sha: str, ref: str, base: str = "main") -> dict:
    return {"number": n, "headRefOid": sha, "headRefName": ref, "baseRefName": base,
            "isDraft": False, "isCrossRepository": False, "mergeable": "MERGEABLE",
            "labels": []}


def pr_view(sha: str, ref: str, mergeable: str = "MERGEABLE") -> dict:
    return {"state": "OPEN", "mergeStateStatus": "CLEAN", "mergeable": mergeable,
            "headRefOid": sha, "headRefName": ref, "baseRefName": "main",
            "url": "https://github.com/%s/pull/1" % REPO, "title": "t",
            "autoMergeRequest": None}


def check_runs_for(sha: str, *, failing=(), pending=(), extra=()) -> list[dict]:
    runs = []
    rid = 1
    for name in REQUIRED:
        if name in pending:
            status, conclusion = "in_progress", None
        elif name in failing:
            status, conclusion = "completed", "failure"
        else:
            status, conclusion = "completed", "success"
        runs.append({"id": rid, "name": name, "status": status,
                     "conclusion": conclusion, "head_sha": sha})
        rid += 1
    for name, conclusion in extra:
        runs.append({"id": rid, "name": name, "status": "completed",
                     "conclusion": conclusion, "head_sha": sha})
        rid += 1
    return runs


def base_state(prs, pr_views, check_runs) -> dict:
    return {
        "repo": REPO,
        "prs": prs,
        "pr_view": pr_views,
        "comments": {},
        "queue": {},
        "merge_queue": [],
        "queue_refs": [],
        "workflow_runs": {},
        "check_runs": check_runs,
        "next_check_id": 5000,
        "node_to_pr": {f"PR_{n}": str(n) for n in pr_views},
        "protection": {"required_status_checks": {"contexts": REQUIRED, "checks": []}},
        "ruleset": {"id": 27178695, "name": "main", "rules": [
            {"type": "merge_queue",
             "parameters": {"grouping_strategy": "ALLGREEN", "max_entries_to_build": 3}}]},
    }


def make_env(tmp: Path, state: dict, *, workflow_token: str = WORKFLOW_TOKEN,
             enqueue_token: str | None = APP_TOKEN):
    bindir = tmp / "bin"
    bindir.mkdir(exist_ok=True)
    gh = bindir / "gh"
    gh.write_text(FAKE_GH)
    gh.chmod(0o755)
    state_path = tmp / "gh_state.json"
    calls_path = tmp / "gh_calls.jsonl"
    state_path.write_text(json.dumps(state))
    calls_path.write_text("")
    env = os.environ.copy()
    env["PATH"] = f"{bindir}{os.pathsep}{env.get('PATH', '')}"
    env["FAKE_GH_STATE"] = str(state_path)
    env["FAKE_GH_CALLS"] = str(calls_path)
    env["GH_TOKEN"] = workflow_token
    env["GITHUB_TOKEN"] = workflow_token
    if enqueue_token is None:
        env.pop("ENQUEUE_TOKEN", None)
    else:
        env["ENQUEUE_TOKEN"] = enqueue_token
    return env, state_path, calls_path


def run_sweep(fx: dict, env: dict) -> subprocess.CompletedProcess:
    return subprocess.run(
        [sys.executable, str(ROOT / "scripts/ci/merge_flow.py"), "--repo", REPO,
         "--dir", str(fx["checkout"]), "--apply"],
        env=env, capture_output=True, text=True, timeout=180)


def calls(calls_path: Path) -> list[dict]:
    return [json.loads(line) for line in calls_path.read_text().splitlines() if line.strip()]


def check_wiring() -> None:
    wf = (ROOT / ".github" / "workflows" / "merge-flow.yml").read_text()
    assert "merge_flow.py" in wf, "workflow does not run scripts/ci/merge_flow.py"
    assert "checks: write" in wf, "workflow cannot create the merge-conflict check run"
    assert "pull-requests: write" in wf, "workflow cannot post the conflict/stall comments"
    assert "actions/create-github-app-token@" in wf, "workflow does not mint the App token"
    assert "permission-contents: write" in wf, "App token cannot call enqueuePullRequest"
    assert "permission-pull-requests: write" in wf, "App token cannot write pull requests"
    assert "ENQUEUE_TOKEN: ${{ steps.app-token.outputs.token }}" in wf, \
        "the App token is not passed to the sweep as the enqueue token"
    gates = json.loads((ROOT / "scripts/ci/workflow_gates.json").read_text())
    entry = gates["workflows"].get("merge-flow.yml")
    assert entry is not None, "workflow_gates.json has no merge-flow.yml entry"
    assert entry["class"] == "non-pr-event", entry["class"]


def add_pr_ref(fx: dict, n: int, label: str) -> str:
    """A clean PR head off main_tip for PR <n>, pushed as refs/pull/<n>/head."""
    work = fx["work"]
    git(work, "checkout", "-q", "-b", f"qtok{n}", fx["main_tip"])
    (work / f"qtok-{n}.txt").write_text(f"{label}\n")
    git(work, "add", "-A")
    git(work, "commit", "-q", "-m", f"qtok {label}")
    sha = git(work, "rev-parse", "HEAD")
    git(work, "push", "-q", "origin", f"{sha}:refs/pull/{n}/head")
    return sha


def load_queue_alarm():
    module_path = ROOT / "scripts/ci/queue_alarm.py"
    spec = importlib.util.spec_from_file_location("queue_alarm_qtok", module_path)
    qa = importlib.util.module_from_spec(spec)
    sys.modules["queue_alarm_qtok"] = qa
    spec.loader.exec_module(qa)
    return qa


def enqueue_call_records(calls_list: list[dict]) -> list[dict]:
    return [c for c in calls_list
            if c.get("op") == "enqueue"
            or (c.get("op") == "call"
                and any("enqueuePullRequest" in str(a) for a in c.get("argv", [])))]


def _job_block(text: str, name: str) -> list[str]:
    lines = text.splitlines()
    start = next((i for i, line in enumerate(lines) if line == f"  {name}:"), None)
    assert start is not None, f"workflow has no job {name}"
    end = len(lines)
    for j in range(start + 1, len(lines)):
        line = lines[j]
        if line.startswith("  ") and not line.startswith("    ") and line.rstrip().endswith(":"):
            end = j
            break
    return lines[start:end]


def _steps(block: list[str]) -> list[list[str]]:
    steps: list[list[str]] = []
    cur: list[str] | None = None
    for line in block:
        if line.startswith("      - "):
            if cur is not None:
                steps.append(cur)
            cur = [line]
        elif cur is not None:
            cur.append(line)
    if cur is not None:
        steps.append(cur)
    return steps


# ── MQFLOW.1 ───────────────────────────────────────────────────────────────────────────────────
def scenario_1(tmp: Path) -> None:
    fx = build_git(tmp)
    sha101 = fx["sha101"]
    st = base_state(
        prs=[prl(101, sha101, "issue/101-conflict")],
        pr_views={"101": pr_view(sha101, "issue/101-conflict")},
        check_runs={sha101: check_runs_for(sha101)},
    )
    env, sp, cp = make_env(tmp, st)

    r1 = run_sweep(fx, env)
    assert r1.returncode == 0, f"sweep 1 exited {r1.returncode}: {r1.stderr}"
    calls1 = calls(cp)
    comment_calls = [c for c in calls1 if c["op"] == "comment"]
    assert len(comment_calls) == 1, f"expected one comment, got {comment_calls}"
    body = comment_calls[0]["body"]
    assert "a.txt" in body, f"comment does not name the conflicted path: {body!r}"
    assert f"<!-- merge-flow-conflict:{sha101} -->" in body, "comment marker missing"
    state = json.loads(sp.read_text())
    assert len(state["comments"]["101"]) == 1
    runs = [r for r in state["check_runs"][sha101] if r["name"] == "merge-conflict"]
    assert len(runs) == 1 and runs[0]["conclusion"] == "failure", runs
    text = (runs[0]["output"].get("title", "") + " " + runs[0]["output"].get("summary", "")).lower()
    assert "a.txt" in text and "conflict" in text, f"check run does not name the conflict: {text!r}"
    assert "CONFLICT" in r1.stdout, r1.stdout
    assert not any(c["op"] == "enqueue" for c in calls1), "a conflicted PR was enqueued"

    r2 = run_sweep(fx, env)
    assert r2.returncode == 0, f"sweep 2 exited {r2.returncode}: {r2.stderr}"
    calls2 = calls(cp)[len(calls1):]
    wrote = [c for c in calls2 if c["op"] in ("comment", "create_check", "enqueue")]
    assert not wrote, f"second sweep for the same head wrote again: {wrote}"
    state = json.loads(sp.read_text())
    assert len(state["comments"]["101"]) == 1
    assert len([r for r in state["check_runs"][sha101] if r["name"] == "merge-conflict"]) == 1

    # A later clean head sets the merge-conflict check run to success.
    git(fx["origin"], "update-ref", "refs/pull/101/head", fx["sha101b"])
    state = json.loads(sp.read_text())
    state["prs"] = [prl(101, fx["sha101b"], "issue/101-conflict")]
    state["pr_view"]["101"] = pr_view(fx["sha101b"], "issue/101-conflict")
    state["check_runs"][fx["sha101b"]] = check_runs_for(fx["sha101b"], pending=("checks",))
    sp.write_text(json.dumps(state))
    r3 = run_sweep(fx, env)
    assert r3.returncode == 0, f"sweep 3 exited {r3.returncode}: {r3.stderr}"
    state = json.loads(sp.read_text())
    ok_runs = [r for r in state["check_runs"][fx["sha101b"]]
               if r["name"] == "merge-conflict" and r["conclusion"] == "success"]
    assert len(ok_runs) == 1, f"clean head did not get merge-conflict success: {state['check_runs'].get(fx['sha101b'])}"
    assert not any(c["op"] == "enqueue" for c in calls(cp)), "a pending head was enqueued"


# @verify=ciflow.mergeflow.1
# ── MQFLOW.2 ───────────────────────────────────────────────────────────────────────────────────
def scenario_2(tmp: Path) -> None:
    fx = build_git(tmp)
    sha202 = fx["sha202"]
    st = base_state(
        prs=[prl(202, sha202, "issue/202-ready")],
        pr_views={"202": pr_view(sha202, "issue/202-ready")},
        check_runs={sha202: check_runs_for(sha202, extra=[("preflight", "failure")])},
    )
    env, sp, cp = make_env(tmp, st)

    r1 = run_sweep(fx, env)
    assert r1.returncode == 0, f"sweep 1 exited {r1.returncode}: {r1.stderr}"
    calls1 = calls(cp)
    enq = [c for c in calls1 if c["op"] == "enqueue"]
    assert len(enq) == 1 and enq[0]["pr"] == "202", f"expected one enqueue of #202, got {enq}"
    state = json.loads(sp.read_text())
    assert state["queue"].get("202") is not None, "mergeQueueEntry not verified/non-null"
    assert "enqueued" in r1.stdout, r1.stdout
    assert not state["comments"], f"a clean PR got a comment: {state['comments']}"
    mc = [r for r in state["check_runs"][sha202] if r["name"] == "merge-conflict"]
    assert len(mc) == 1 and mc[0]["conclusion"] == "success", mc

    r2 = run_sweep(fx, env)
    assert r2.returncode == 0, f"sweep 2 exited {r2.returncode}: {r2.stderr}"
    calls2 = calls(cp)
    assert len([c for c in calls2 if c["op"] == "enqueue"]) == 1, \
        f"second sweep enqueued again: {[c for c in calls2 if c['op'] == 'enqueue']}"
    state = json.loads(sp.read_text())
    assert len([r for r in state["check_runs"][sha202] if r["name"] == "merge-conflict"]) == 1
    assert "queued" in r2.stdout, r2.stdout


# ── MQFLOW.3 ───────────────────────────────────────────────────────────────────────────────────
def scenario_3(tmp: Path) -> None:
    fx = build_git(tmp)
    sha303, sha304 = fx["sha303"], fx["sha304"]
    st = base_state(
        prs=[prl(303, sha303, "issue/303-red"), prl(304, sha304, "issue/304-conflict")],
        pr_views={"303": pr_view(sha303, "issue/303-red"),
                  "304": pr_view(sha304, "issue/304-conflict", "CONFLICTING")},
        check_runs={sha303: check_runs_for(sha303, failing=("checks",)),
                    sha304: check_runs_for(sha304)},
    )
    env, sp, cp = make_env(tmp, st)

    r = run_sweep(fx, env)
    assert r.returncode == 0, f"sweep exited {r.returncode}: {r.stderr}"
    assert not any(c["op"] == "enqueue" for c in calls(cp)), \
        f"an ineligible PR was enqueued: {[c for c in calls(cp) if c['op'] == 'enqueue']}"
    assert "required context 'checks' is FAIL" in r.stdout, r.stdout
    assert "PR #303: blocked" in r.stdout, r.stdout
    assert "PR #304: conflict" in r.stdout and "a.txt" in r.stdout, r.stdout


# @verify=ciflow.mergeflow.2
# ── MQFLOW.4 ───────────────────────────────────────────────────────────────────────────────────
def scenario_4(tmp: Path) -> None:
    fx = build_git(tmp)
    sha202, sha303 = fx["sha202"], fx["sha303"]
    st = base_state(
        prs=[prl(202, sha202, "issue/202-fallback"), prl(303, sha303, "issue/303-fallback-red")],
        pr_views={"202": pr_view(sha202, "issue/202-fallback"),
                  "303": pr_view(sha303, "issue/303-fallback-red")},
        check_runs={sha202: check_runs_for(sha202),
                    sha303: check_runs_for(sha303, failing=("checks-fast",))},
    )
    st["protection_403"] = True
    env, sp, cp = make_env(tmp, st)

    r = run_sweep(fx, env)
    assert r.returncode == 0, f"sweep exited {r.returncode}: {r.stderr}"
    enq = [c for c in calls(cp) if c["op"] == "enqueue"]
    assert len(enq) == 1 and enq[0]["pr"] == "202", f"expected only #202 enqueued, got {enq}"
    state = json.loads(sp.read_text())
    assert state["queue"].get("202") is not None, "mergeQueueEntry not verified/non-null"
    assert "fallback readiness" in r.stdout and "PR #202: enqueued" in r.stdout, r.stdout
    assert "PR #303: blocked" in r.stdout, r.stdout
    assert "checks-fast failure" in r.stdout, r.stdout


# @verify=MQFLOW.5
# ── MQFLOW.5 ───────────────────────────────────────────────────────────────────────────────────
def scenario_5(tmp: Path) -> None:
    fx = build_git(tmp)
    sha202 = fx["sha202"]
    st = base_state(
        prs=[prl(202, sha202, "issue/202-already-queued")],
        pr_views={"202": pr_view(sha202, "issue/202-already-queued")},
        check_runs={sha202: check_runs_for(sha202)},
    )
    st["protection_403"] = True
    st["queue"]["202"] = {"position": 2, "state": "AWAITING_CHECKS"}
    env, sp, cp = make_env(tmp, st)

    r = run_sweep(fx, env)
    assert r.returncode == 0, f"sweep exited {r.returncode}: {r.stderr}"
    enq = [c for c in calls(cp) if c["op"] == "enqueue"]
    assert not enq, f"an already-queued PR was enqueued again: {enq}"
    assert "PR #202: queued" in r.stdout, r.stdout
    assert "already queued" in r.stdout and "position 2" in r.stdout, r.stdout
    state = json.loads(sp.read_text())
    assert state["queue"]["202"] == {"position": 2, "state": "AWAITING_CHECKS"}, state["queue"]


# @verify=MQFLOW.6
# ── MQFLOW.6 ───────────────────────────────────────────────────────────────────────────────────
def scenario_6(tmp: Path) -> None:
    fx = build_git(tmp)
    sha202 = fx["sha202"]
    st = base_state(
        prs=[prl(202, sha202, "issue/202-enqueue-race")],
        pr_views={"202": pr_view(sha202, "issue/202-enqueue-race")},
        check_runs={sha202: check_runs_for(sha202)},
    )
    st["enqueue_refuses_queued"] = True
    env, sp, cp = make_env(tmp, st)

    r = run_sweep(fx, env)
    assert r.returncode == 0, f"sweep exited {r.returncode}: {r.stderr}"
    enq = [c for c in calls(cp) if c["op"] == "enqueue"]
    assert len(enq) == 1 and enq[0]["pr"] == "202", f"expected one enqueue attempt, got {enq}"
    assert "PR #202: enqueued" in r.stdout, r.stdout
    assert "already queued" in r.stdout and "position 2" in r.stdout, r.stdout
    assert "ERROR" not in r.stderr, r.stderr
    state = json.loads(sp.read_text())
    assert state["queue"].get("202") is not None, "mergeQueueEntry not verified/non-null"


# @verify=MQFLOW.7
# ── MQFLOW.7 ───────────────────────────────────────────────────────────────────────────────────
def scenario_7(tmp: Path) -> None:
    """ADR 0044: conflicts are checked against each PR's own base; only main has a merge queue."""
    fx = build_git(tmp)
    work = fx["work"]

    def commit_push(branch: str, start: str, files: dict[str, str], msg: str, push: str) -> str:
        git(work, "checkout", "-q", "-b", branch, start)
        for name, body in files.items():
            (work / name).write_text(body)
        git(work, "add", "-A")
        git(work, "commit", "-q", "-m", msg)
        sha = git(work, "rev-parse", "HEAD")
        git(work, "push", "-q", "origin", f"{sha}:{push}")
        return sha

    # A project/T1 branch at main_tip, a conflicting and a clean work-package PR into it.
    git(work, "checkout", "-q", "-b", "project/T1", fx["main_tip"])
    git(work, "push", "-q", "origin", "project/T1:refs/heads/project/T1")
    sha_conflict = commit_push("wpconflict", fx["main_tip"], {"p.txt": "wp side\n"},
                               "wp conflict", "refs/pull/401/head")
    git(work, "checkout", "-q", "project/T1")
    (work / "p.txt").write_text("project side\n")
    git(work, "add", "-A")
    git(work, "commit", "-q", "-m", "project advance")
    git(work, "push", "-q", "origin", "project/T1:refs/heads/project/T1")
    sha_clean = commit_push("wpclean", fx["main_tip"], {"q.txt": "q\n"},
                            "wp clean", "refs/pull/402/head")

    sha202 = fx["sha202"]
    st = base_state(
        prs=[prl(401, sha_conflict, "wp/T1-11111111-conflict", "project/T1"),
             prl(402, sha_clean, "wp/T1-22222222-clean", "project/T1"),
             prl(202, sha202, "issue/202-ready")],
        pr_views={"401": pr_view(sha_conflict, "wp/T1-11111111-conflict"),
                  "402": pr_view(sha_clean, "wp/T1-22222222-clean"),
                  "202": pr_view(sha202, "issue/202-ready")},
        check_runs={sha202: check_runs_for(sha202)},
    )
    env, sp, cp = make_env(tmp, st)

    r = run_sweep(fx, env)
    assert r.returncode == 0, f"sweep exited {r.returncode}: {r.stderr}"
    enq = [c for c in calls(cp) if c["op"] == "enqueue"]
    assert len(enq) == 1 and enq[0]["pr"] == "202", f"expected only #202 enqueued, got {enq}"
    assert "PR #401: conflict" in r.stdout and "p.txt" in r.stdout, r.stdout
    assert "project/T1" in r.stdout, r.stdout
    assert "PR #402: no-queue" in r.stdout, r.stdout
    assert "PR #202: enqueued" in r.stdout, r.stdout
    state = json.loads(sp.read_text())
    body = state["comments"].get("401", [""])[0]
    assert "project/T1" in body and "p.txt" in body, body
    runs401 = [x for x in state["check_runs"][sha_conflict] if x["name"] == "merge-conflict"]
    assert runs401 and runs401[0]["conclusion"] == "failure", runs401
    runs402 = [x for x in state["check_runs"][sha_clean] if x["name"] == "merge-conflict"]
    assert runs402 and runs402[0]["conclusion"] == "success", runs402
    assert state["queue"].get("402") is None, "a project/T1 PR was enqueued"
    assert state["queue"].get("202") is not None, "the main-based PR was not enqueued"


# @verify=MQTOKEN.1
# ── MQTOKEN.1 ──────────────────────────────────────────────────────────────────────────────────
def scenario_mqtoken_1(tmp: Path) -> None:
    fx = build_git(tmp)
    sha202 = fx["sha202"]
    st = base_state(
        prs=[prl(202, sha202, "issue/202-app-token")],
        pr_views={"202": pr_view(sha202, "issue/202-app-token")},
        check_runs={sha202: check_runs_for(sha202)},
    )
    env, sp, cp = make_env(tmp, st)
    r = run_sweep(fx, env)
    assert r.returncode == 0, f"sweep exited {r.returncode}: {r.stderr}"
    all_calls = [c for c in calls(cp) if c["op"] == "call"]
    enq_calls = [c for c in all_calls
                 if any("enqueuePullRequest" in str(a) for a in c.get("argv", []))]
    assert len(enq_calls) == 1, f"expected one enqueue invocation, got {enq_calls}"
    assert enq_calls[0]["token"] == APP_TOKEN, \
        f"the enqueue used {enq_calls[0]['token']!r}, not the App token"
    others = [c for c in all_calls if c not in enq_calls]
    assert others, "the sweep made no other gh call"
    bad = [c for c in others if c["token"] != WORKFLOW_TOKEN]
    assert not bad, f"non-enqueue calls did not use the workflow token: {bad[:3]}"
    state = json.loads(sp.read_text())
    assert state["queue"].get("202") is not None, "mergeQueueEntry not verified/non-null"
    assert "PR #202: enqueued" in r.stdout, r.stdout

    # queue_alarm.py's enqueue carries the same split: the App token for the enqueue, the
    # workflow token for the node-id read.
    qa = load_queue_alarm()
    before = len(calls(cp))
    with mock.patch.dict(os.environ, env, clear=True):
        qa.enqueue(REPO, 202)
    qa_calls = [c for c in calls(cp)[before:] if c["op"] == "call"]
    qa_enq = [c for c in qa_calls
              if any("enqueuePullRequest" in str(a) for a in c.get("argv", []))]
    assert len(qa_enq) == 1 and qa_enq[0]["token"] == APP_TOKEN, qa_enq
    qa_other = [c for c in qa_calls if c not in qa_enq]
    assert qa_other and all(c["token"] == WORKFLOW_TOKEN for c in qa_other), qa_other


# @verify=MQTOKEN.2
# ── MQTOKEN.2 ──────────────────────────────────────────────────────────────────────────────────
def scenario_mqtoken_2(tmp: Path) -> None:
    fx = build_git(tmp)
    sha202 = fx["sha202"]
    st = base_state(
        prs=[prl(202, sha202, "issue/202-workflow-token")],
        pr_views={"202": pr_view(sha202, "issue/202-workflow-token")},
        check_runs={sha202: check_runs_for(sha202)},
    )
    env, sp, cp = make_env(tmp, st, enqueue_token=WORKFLOW_TOKEN)
    r = run_sweep(fx, env)
    assert r.returncode != 0, \
        f"the sweep accepted the workflow token for the enqueue: {r.stdout}"
    enq = enqueue_call_records(calls(cp))
    assert not enq, f"the workflow token was used to enqueue: {enq}"
    msg = r.stderr + r.stdout
    assert "workflow's own token" in msg.lower(), msg
    assert "GITHUB_TOKEN" in msg, msg
    assert "no workflow runs" in msg, msg
    state = json.loads(sp.read_text())
    assert state["queue"].get("202") is None, "the PR was enqueued despite the refusal"

    qa = load_queue_alarm()
    with mock.patch.dict(os.environ, env, clear=True), \
            mock.patch.object(qa, "gh_json") as gh:
        try:
            qa.enqueue(REPO, 202)
        except RuntimeError as exc:
            qa_msg = str(exc)
        else:
            raise AssertionError("queue_alarm.enqueue accepted the workflow token")
    assert gh.call_count == 0, "queue_alarm.enqueue called gh before refusing the token"
    assert "workflow's own token" in qa_msg.lower(), qa_msg
    assert "GITHUB_TOKEN" in qa_msg and "no workflow runs" in qa_msg, qa_msg


# @verify=MQTOKEN.3
# ── MQTOKEN.3 ──────────────────────────────────────────────────────────────────────────────────
def scenario_mqtoken_3(tmp: Path) -> None:
    fx = build_git(tmp)
    sha202 = fx["sha202"]
    st = base_state(
        prs=[prl(202, sha202, "issue/202-missing-app-token")],
        pr_views={"202": pr_view(sha202, "issue/202-missing-app-token")},
        check_runs={sha202: check_runs_for(sha202)},
    )
    env, sp, cp = make_env(tmp, st, enqueue_token=None)
    r = run_sweep(fx, env)
    assert r.returncode != 0, f"the sweep enqueued without an App token: {r.stdout}"
    enq = enqueue_call_records(calls(cp))
    assert not enq, f"the workflow token was used as a fallback: {enq}"
    msg = r.stderr + r.stdout
    assert "App token" in msg, msg
    assert "ENQUEUE_TOKEN" in msg, msg
    assert "not used" in msg, msg
    state = json.loads(sp.read_text())
    assert state["queue"].get("202") is None, "the PR was enqueued without an App token"

    qa = load_queue_alarm()
    with mock.patch.dict(os.environ, env, clear=True), \
            mock.patch.object(qa, "gh_json") as gh:
        try:
            qa.enqueue(REPO, 202)
        except RuntimeError as exc:
            qa_msg = str(exc)
        else:
            raise AssertionError("queue_alarm.enqueue accepted a missing App token")
    assert gh.call_count == 0, "queue_alarm.enqueue called gh before refusing the missing token"
    assert "App token" in qa_msg and "ENQUEUE_TOKEN" in qa_msg, qa_msg
    assert "not used" in qa_msg and "GITHUB_TOKEN" in qa_msg, qa_msg


# @verify=MQTOKEN.4
# ── MQTOKEN.4 ──────────────────────────────────────────────────────────────────────────────────
def scenario_mqtoken_4(tmp: Path) -> None:
    fx = build_git(tmp)
    now = datetime.now(timezone.utc)
    old = (now - timedelta(minutes=20)).strftime("%Y-%m-%dT%H:%M:%SZ")
    older = (now - timedelta(minutes=30)).strftime("%Y-%m-%dT%H:%M:%SZ")
    recent = (now - timedelta(minutes=2)).strftime("%Y-%m-%dT%H:%M:%SZ")
    q_stall, q_runs, q_recent, q_started = "9a" * 20, "8b" * 20, "7c" * 20, "6d" * 20
    entries_spec = [
        (410, "stalled", q_stall, old, []),
        (411, "with-runs", q_runs, older,
         [{"id": 9001, "event": "merge_group", "status": "completed",
           "conclusion": "success", "head_sha": q_runs}]),
        (412, "recent", q_recent, recent, []),
        (413, "runs-just-started", q_started, older,
         [{"id": 9002, "event": "merge_group", "status": "in_progress",
           "conclusion": None, "head_sha": q_started}]),
    ]
    prs, pr_views, check_runs = [], {}, {}
    nodes, refs, runs_by_sha, queue = [], [], {}, {}
    for pos, (n, label, qsha, enqueued_at, runs) in enumerate(entries_spec, start=1):
        sha = add_pr_ref(fx, n, label)
        prs.append(prl(n, sha, f"issue/{n}-{label}"))
        pr_views[str(n)] = pr_view(sha, f"issue/{n}-{label}")
        check_runs[sha] = check_runs_for(sha)
        queue[str(n)] = {"position": pos, "state": "AWAITING_CHECKS"}
        nodes.append({
            "position": pos, "state": "AWAITING_CHECKS", "enqueuedAt": enqueued_at,
            "baseCommit": {"oid": fx["main_tip"]}, "headCommit": {"oid": sha},
            "pullRequest": {"number": n},
        })
        refs.append({"ref": f"refs/heads/gh-readonly-queue/main/pr-{n}-{fx['main_tip']}",
                     "object": {"sha": qsha, "type": "commit"}})
        runs_by_sha[qsha] = runs
    st = base_state(prs, pr_views, check_runs)
    st["queue"] = queue
    st["merge_queue"] = nodes
    st["queue_refs"] = refs
    st["workflow_runs"] = runs_by_sha
    env, sp, cp = make_env(tmp, st)

    r1 = run_sweep(fx, env)
    assert r1.returncode == 0, f"sweep 1 exited {r1.returncode}: {r1.stderr}"
    state = json.loads(sp.read_text())
    stalled_comments = state["comments"].get("410", [])
    assert len(stalled_comments) == 1, \
        f"expected one stall comment on #410, got {stalled_comments}"
    body = stalled_comments[0]
    assert q_stall in body, f"comment does not name the queue commit {q_stall}: {body!r}"
    assert "next step" in body.lower(), f"comment does not name the next step: {body!r}"
    for other in ("411", "412", "413"):
        assert not state["comments"].get(other), \
            f"PR #{other} should get no stall comment: {state['comments'].get(other)}"
    assert not [c for c in calls(cp) if c["op"] == "enqueue"], "a queued PR was enqueued"
    assert "PR #410" in r1.stdout and "queue stall" in r1.stdout, r1.stdout

    r2 = run_sweep(fx, env)
    assert r2.returncode == 0, f"sweep 2 exited {r2.returncode}: {r2.stderr}"
    state = json.loads(sp.read_text())
    assert len(state["comments"].get("410", [])) == 1, \
        f"the second sweep commented again: {state['comments'].get('410')}"
    for other in ("411", "412", "413"):
        assert not state["comments"].get(other), state["comments"].get(other)


# @verify=MQTOKEN.5
# ── MQTOKEN.5 ──────────────────────────────────────────────────────────────────────────────────
def scenario_mqtoken_5(tmp: Path) -> None:
    wf = (ROOT / ".github" / "workflows" / "merge-flow.yml").read_text()
    lines = wf.splitlines()

    # The workflow-level token stays read-only.
    top = next((i for i, line in enumerate(lines) if line == "permissions:"), None)
    assert top is not None, "workflow has no top-level permissions block"
    wf_perms = []
    for line in lines[top + 1:]:
        if line.strip() and not line.startswith("  "):
            break
        if line.startswith("  ") and line.strip():
            wf_perms.append(line.strip())
    assert "contents: read" in wf_perms, wf_perms
    assert not [p for p in wf_perms if p.endswith(": write")], wf_perms

    job = _job_block(wf, "merge-flow")
    # The job's own token cannot write contents.
    jp = next((i for i, line in enumerate(job) if line.rstrip() == "    permissions:"), None)
    assert jp is not None, "the merge-flow job has no permissions block"
    job_perms = []
    for line in job[jp + 1:]:
        if line.strip() and not line.startswith("      "):
            break
        stripped = line.split("#", 1)[0].strip()
        if stripped:
            job_perms.append(stripped)
    assert "contents: write" not in job_perms, \
        f"the merge-flow job's own token can write contents: {job_perms}"
    assert "checks: write" in job_perms and "pull-requests: write" in job_perms, job_perms

    steps = _steps(job)
    mint = [s for s in steps if any(line.strip() == "id: app-token" for line in s)]
    assert len(mint) == 1, f"expected one App token step, found {len(mint)}"
    mint_text = "\n".join(mint[0])
    assert "actions/create-github-app-token@f418cff399f7aef4c2f0ad47e25ca7a6abbdd6fc" in mint_text
    assert "app-id: ${{ secrets.CI_BOT_APP_ID }}" in mint_text
    assert "private-key: ${{ secrets.CI_BOT_APP_PRIVATE_KEY }}" in mint_text
    perms = re.findall(r"^\s*permission-([a-z][a-z-]*):\s*(read|write)\s*(?:#.*)?$",
                       mint_text, re.M)
    assert sorted(perms) == [("contents", "write"), ("pull-requests", "write")], \
        f"the App token is not scoped to contents and pull-requests write only: {perms}"

    sweep = [s for s in steps
             if any("python3 scripts/ci/merge_flow.py" in line for line in s)]
    assert len(sweep) == 1, "expected one sweep step running merge_flow.py"
    sweep_text = "\n".join(sweep[0])
    holders = [line for line in lines
               if not line.lstrip().startswith("#")
               and "steps.app-token.outputs.token" in line]
    assert len(holders) == 1, f"the App token is passed more than once: {holders}"
    assert holders[0] == "          ENQUEUE_TOKEN: ${{ steps.app-token.outputs.token }}", \
        holders[0]
    assert holders[0] in sweep_text, "the App token is not in the sweep step's env"
    assert "GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}" in sweep_text, sweep_text
    for other in [s for s in steps if s is not sweep[0]]:
        assert "steps.app-token.outputs.token" not in "\n".join(other), \
            "only the sweep step may receive the App token"


SCENARIOS = {"MQFLOW.1": scenario_1, "MQFLOW.2": scenario_2, "MQFLOW.3": scenario_3,
             "MQFLOW.4": scenario_4, "MQFLOW.5": scenario_5, "MQFLOW.6": scenario_6,
             "MQFLOW.7": scenario_7,
             "MQTOKEN.1": scenario_mqtoken_1, "MQTOKEN.2": scenario_mqtoken_2,
             "MQTOKEN.3": scenario_mqtoken_3, "MQTOKEN.4": scenario_mqtoken_4,
             "MQTOKEN.5": scenario_mqtoken_5}


def main(argv: list[str]) -> int:
    want = argv[1] if len(argv) > 1 else "all"
    if want != "all" and want not in SCENARIOS:
        print(f"usage: {argv[0]} MQFLOW.1|MQFLOW.2|MQFLOW.3|MQFLOW.4|MQFLOW.5|MQFLOW.6|MQFLOW.7|"
              "MQTOKEN.1|MQTOKEN.2|MQTOKEN.3|MQTOKEN.4|MQTOKEN.5|all", file=sys.stderr)
        return 2
    selected = list(SCENARIOS) if want == "all" else [want]
    failed = 0
    for sid in selected:
        tmp = Path(tempfile.mkdtemp(prefix="merge-flow-"))
        try:
            check_wiring()
            SCENARIOS[sid](tmp)
            print(f"ok: {sid} {DESCRIPTIONS[sid]}")
            if sid in {"MQFLOW.2", "MQFLOW.4"}:
                alias = "ciflow.mergeflow.1" if sid == "MQFLOW.2" else "ciflow.mergeflow.2"
                print(f"ok: {alias} {DESCRIPTIONS[sid]}")
        except (AssertionError, RuntimeError) as exc:
            failed = 1
            print(f"FAIL: {sid}: {exc}", file=sys.stderr)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
