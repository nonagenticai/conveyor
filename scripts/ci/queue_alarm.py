#!/usr/bin/env python3
"""queue_alarm.py — turn a red merge-group build into a comment on the PR that owns it.

WHY THIS EXISTS
---------------
Measured 2026-12-02: conveyor's merge queue rebuilt the same five entries at 08:36, 08:50 and
08:56Z with no fix between them. The failing test was named nowhere a session looks — it sat in
the raw `checks-shard (2)` job log, which nobody reads unless they already suspect a failure.
The queue blocked seventeen PRs and the session that owned the failing one never heard.

WHAT IT DOES
------------
Given a `ci` run id whose event is `merge_group` and whose conclusion is `failure`:

 1. the PR is the one named in the run's ref `gh-readonly-queue/<base>/pr-<n>-<sha>`;
 2. the failed jobs come from `gh run view --json jobs`; the first `FAIL [ ... ] <crate>::<binary>
    <test>` line and the following `panicked at <path>:<line>` line come from `--log-failed`;
 3. the failing crate's package directory is read from the checkout's Cargo.toml files; if the
    PR's diff touches it, the PR is the likely culprit and is labelled `queue-red` (the janitor
    blocks on that label, so the same head is not re-enqueued); otherwise the PR is told it is a
    victim and gets no label;
 4. the failure is attributed to the head the ref names (`pr-<n>-<sha>`, the PR head when the
    queue composed the group), never to `run.headSha` — that is the synthetic merge-group
    commit. When the PR's current head differs, the run measured an older head: no label is
    applied and a stale `queue-red` is removed, because the quarantine is per head (#1421;
    measured 2026-12-03 on #1413, whose fix preceded the re-label of its older run);
 5. one comment is posted on the PR and one on its linked issue (`Closes #N`), each carrying
    `<!-- queue-alarm <run head sha> -->` so a re-run or a dispatch never double-posts.

A pull-request `synchronize` event removes `queue-red` from the PR (the alarm workflow does it):
a new head clears the quarantine by itself, exactly like the janitor's own one-retry guard.

Fail OPEN on the comment path: an unreadable log still posts the failed job names and the run URL,
because "the queue is red" is the alarm; the test name is the detail. An unreadable PR or ref is
an error (exit 1) — there is nobody to tell.

Usage:
    python3 scripts/ci/queue_alarm.py --run 46842798928 [--dry-run] [--repo owner/name]
"""

import argparse
import json
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

MARKER = "<!-- queue-alarm {head} -->"
# The ref is `gh-readonly-queue/<base>/pr-<n>-<sha>`; `<sha>` is the PR's head when the queue
# composed the group — the head the run measured. `run.headSha` is the synthetic merge-group
# commit, so it can never be compared with the PR's current head.
REF_RE = re.compile(
    r"gh-readonly-queue/(?P<base>[^/]+)/pr-(?P<n>[0-9]+)-(?P<sha>[0-9a-f]{7,40})"
)
FAIL_RE = re.compile(
    # nextest right-aligns the running count to the total's width, so a red on a small shard
    # renders `( 192/1521)` (#1490, run 47272169340). The spaces are part of the production
    # shape; without them the alarm fell back to the first ##[error] and named no test.
    r"FAIL\s+\[\s*[0-9.]+s\]\s+\(\s*[0-9]+\s*/\s*[0-9]+\s*\)\s+"
    r"(?P<crate>[A-Za-z0-9_.\-]+)::(?P<binary>[^\s]+)\s+(?P<test>\S+)"
)
PANIC_RE = re.compile(r"panicked at (?P<path>[^\s:]+):(?P<line>[0-9]+)")
ERROR_RE = re.compile(r"##\[error\](?P<text>.+)")
CLOSES_RE = re.compile(r"(?:closes|fixes|resolves)\s+#(?P<n>[0-9]+)", re.IGNORECASE)

INFRA_LABEL = "queue-infra"
# Per-run comment markers. INFRA_REPLAY proves the one allowed re-run was requested; INFRA_DONE
# proves its outcome was acted on. Both are keyed by the run id, so a run can never be re-run
# twice and its outcome can never be applied twice.
INFRA_REPLAY = "<!-- queue-infra-replay run={run} -->"
INFRA_DONE = "<!-- queue-infra-done run={run} -->"

# The closed table of infrastructure signatures. A match means the failure is not the PR's
# defect: re-running costs no commit. Everything else is `red` (a mechanical defect). Kept as
# data so the classifier is auditable and stays a pure function over text (no network, no clock).
INFRA_PATTERNS: list[tuple[str, object]] = [
    (r"E: Unable to locate package", None),
    (r"Could not get lock", None),
    (r"Unable to acquire the dpkg frontend lock", None),
    (r"Could not resolve host", None),
    (r"Connection timed out", None),
    (r"curl: \((?:7|28|35|52|56)\)", None),
    (r"\b429\b", None),
    (r"\b503\b", None),
    (r"\b502\b", None),
    (r"##\[error\]The runner has received a shutdown signal", None),
    (r"The operation was canceled", None),
    (r"No space left on device",
     lambda line: any(k in line.lower() for k in ("/tmp", "docker", "layer", "overlay"))),
    (r"OCI runtime create failed",
     lambda line: any(k in line.lower() for k in ("pull", "image", "docker"))),
]
INFRA_RE = [(re.compile(pattern, re.IGNORECASE), cond) for pattern, cond in INFRA_PATTERNS]


def step_of(line: str) -> str:
    """The step name of a `gh run view --log-failed` line (`job<TAB>step<TAB>time msg`)."""
    parts = line.split("\t")
    if len(parts) >= 2 and parts[1].strip() and not parts[1].strip()[:1].isdigit():
        return parts[1].strip()
    return ""


def classify(log_text: str) -> tuple[str, str, str]:
    """(class, step, reason) from a failed run's text. Pure: no network, no clock, no state.

    `infra` when any line matches the closed table (case-insensitively; 429/502/503 count as
    HTTP transients), subject to the cause for the two conditional signatures: a full disk only
    when the line names the runner's /tmp or a docker layer, and `OCI runtime create failed` only
    on an image pull. Everything else is `red`. The step is the last `job<TAB>step<TAB>` header
    seen before the match, so the caller can name it to the PR.
    """
    step = ""
    error = ""
    for line in (log_text or "").splitlines():
        here = step_of(line)
        if here:
            step = here
        for pattern, cond in INFRA_RE:
            if pattern.search(line) and (cond is None or cond(line)):
                return "infra", step, line.strip()[:240]
        if not error:
            e = ERROR_RE.search(line)
            if e:
                error = e.group("text").strip()
    return "red", step, error


def classify_main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(prog="queue_alarm.py --classify")
    ap.add_argument("logfile")
    args = ap.parse_args(argv)
    text = Path(args.logfile).read_text(errors="replace")
    cls, step, reason = classify(text)
    print(f"{cls}\t{step}" if step else cls)
    if reason:
        print(f"reason: {reason}", file=sys.stderr)
    return 0


def sh(args: list[str], stdin: str | None = None, timeout: int = 180) -> subprocess.CompletedProcess:
    return subprocess.run(args, input=stdin, capture_output=True, text=True, timeout=timeout)


def gh_json(args: list[str], timeout: int = 180):
    cp = sh(["gh", *args], timeout=timeout)
    if cp.returncode != 0:
        raise RuntimeError(f"gh {' '.join(args[:3])} failed: {cp.stderr.strip()[:300]}")
    return json.loads(cp.stdout)


def parse_failed(text: str) -> dict:
    """The first nextest failure, its source line, or the first ##[error] line as a fallback.

    Pure function: the unit test feeds it saved log text, and the live path feeds it
    `gh run view --log-failed`. Never raises on unparseable input — a red with no named test
    still has job names and a URL to report."""
    out: dict[str, str] = {}
    m = FAIL_RE.search(text or "")
    if m:
        out["crate"] = m.group("crate")
        out["binary"] = m.group("binary")
        out["test"] = m.group("test")
        tail = text[m.end():]
        p = PANIC_RE.search(tail)
        if p:
            out["source"] = f"{p.group('path')}:{p.group('line')}"
        return out
    e = ERROR_RE.search(text or "")
    if e:
        out["error"] = e.group("text").strip()
    return out


def crate_dirs(root: Path) -> dict[str, str]:
    """crate name -> package directory, from the checkout. Later manifests win only if the
    first one seen is the workspace root (which has no [package])."""
    found: dict[str, str] = {}
    for manifest in root.rglob("Cargo.toml"):
        if "/target/" in str(manifest) or "/.git/" in str(manifest):
            continue
        try:
            data = tomllib.loads(manifest.read_text())
        except (OSError, tomllib.TOMLDecodeError):
            continue
        name = (data.get("package") or {}).get("name")
        if name and name not in found:
            found[name] = str(manifest.parent.relative_to(root))
    return found


def pr_files(repo: str, n: int) -> list[str]:
    cp = sh(["gh", "api", f"repos/{repo}/pulls/{n}/files", "--paginate",
             "--jq", ".[].filename"], timeout=120)
    if cp.returncode != 0:
        return []  # unattributed is a valid answer; the comment says so
    return [line for line in cp.stdout.splitlines() if line.strip()]


def changed_under(files: list[str], directory: str) -> bool:
    prefix = directory.rstrip("/") + "/"
    return any(path == directory or path.startswith(prefix) for path in files)


def comment_body(run: dict, pr: int, failed_jobs: list[str], parsed: dict, culprit: bool | None,
                 repo: str, enqueued: str, current: str) -> str:
    head = run.get("headSha") or ""
    lines = [MARKER.format(head=head).strip(),
             f"**Merge queue red** — {', '.join(f'`{j}`' for j in failed_jobs) or '`ci`'} failed "
             f"in [run {run['databaseId']}]({run.get('url') or ''}).", ""]
    if parsed.get("crate"):
        lines.append(f"- failing test: `{parsed['crate']}::{parsed['binary']}` — "
                     f"`{parsed['test']}`")
        if parsed.get("source"):
            lines.append(f"- source: `{parsed['source']}`")
    elif parsed.get("error"):
        lines.append(f"- first error: `{parsed['error']}`")
    else:
        lines.append("- the failed log named no test (see the run link above)")
    lines.append("")
    if enqueued and current and enqueued.lower() != current.lower():
        lines.append(
            f"This run measured head `{enqueued}` — the PR's head when the queue composed the "
            f"group; the PR's head is now `{current}`. The failure cannot be attributed to the "
            "current head, so no `queue-red` is applied and a stale `queue-red` is removed "
            "(the quarantine is per head).")
    elif culprit is True:
        lines.append(f"This PR's diff touches `{parsed.get('dir', '')}`, so it is the likely cause. "
                     "The `queue-red` label stops the queue re-enqueueing this head; push a fix "
                     "(a new head removes it) and re-enqueue if the janitor does not.")
    elif culprit is False:
        lines.append(f"This PR's diff does not touch `{parsed.get('dir', '')}`; the failure comes "
                     "from another queue entry. You will be re-enqueued once the culprit is fixed.")
    else:
        lines.append("The failing package could not be mapped to a directory, so no PR is "
                     "attributed. Fix the failing test where it lives.")
    lines += ["", f"Poll: `gh run view {run['databaseId']} -R {repo}`"]
    return "\n".join(lines)


def issue_body(run: dict, pr: int, parsed: dict, repo: str) -> str:
    head = run.get("headSha") or ""
    what = ("`{}::{}` fails at `{}`".format(parsed["crate"], parsed["test"], parsed.get("source", "?"))
            if parsed.get("crate") else f"the merge group for PR #{pr} is red")
    return (f"{MARKER.format(head=head).strip()}\nQueue red on PR #{pr}: {what}. "
            f"Run {run['databaseId']} — `gh run view {run['databaseId']} -R {repo}`")


def pr_state(repo: str, n: int) -> dict:
    """One read of the PR: current head, labels, body, comment bodies.

    The comment bodies dedup the alarm; the head and the labels are the #1421 reconcile.
    Fetching them together means everything the alarm reasons about is one snapshot."""
    return gh_json(["pr", "view", str(n), "-R", repo,
                    "--json", "headRefOid,labels,body,comments,state,headRefName,"
                              "isCrossRepository"])


def label_names(state: dict) -> list[str]:
    return [label.get("name") or "" for label in state.get("labels") or []]


def comment_bodies(state: dict) -> list[str]:
    return [comment.get("body") or "" for comment in state.get("comments") or []]


def has_marker(bodies: list[str], marker: str) -> bool:
    return any(marker in body for body in bodies)


def issue_comment_bodies(repo: str, n: int) -> list[str]:
    data = gh_json(["issue", "view", str(n), "-R", repo, "--json", "comments"])
    return [c.get("body") or "" for c in data.get("comments") or []]


def add_label(repo: str, n: int, label: str, color: str, description: str) -> tuple[bool, str]:
    sh(["gh", "label", "create", label, "-R", repo, "--color", color,
        "--description", description], timeout=60)
    cp = sh(["gh", "pr", "edit", str(n), "-R", repo, "--add-label", label])
    return cp.returncode == 0, cp.stderr.strip()[:200]


def drop_label(repo: str, n: int, label: str) -> bool:
    cp = sh(["gh", "pr", "edit", str(n), "-R", repo, "--remove-label", label])
    return cp.returncode == 0


ENQUEUE_Q = ("mutation($id: ID!) { enqueuePullRequest(input: { pullRequestId: $id }) "
             "{ mergeQueueEntry { position state } } }")


def enqueue(repo: str, n: int) -> dict:
    node = gh_json(["pr", "view", str(n), "-R", repo, "--json", "id"]).get("id")
    if not node:
        raise RuntimeError("the PR node id is unreadable")
    return gh_json(["api", "graphql", "-f", f"query={ENQUEUE_Q}", "-F", f"id={node}"])


def enqueue_guards(state: dict, pr: int, enqueued: str, current: str) -> list[str]:
    """Why the same head may NOT be enqueued after a green infra re-run (empty list = allowed).

    An enqueue is a write to the merge queue, so it carries the same shape guards a push does:
    the PR must be open, same-repo, on its `issue/<n>-*` head, and still at the head that passed.
    """
    reasons: list[str] = []
    if (state.get("state") or "").upper() != "OPEN":
        reasons.append("the PR is not open")
    if state.get("isCrossRepository"):
        reasons.append("the PR head is a fork")
    ref = state.get("headRefName") or ""
    if not ref.startswith(f"issue/{pr}-"):
        reasons.append(f"the head {ref!r} is not issue/{pr}-*")
    if enqueued and current and enqueued.lower() != current.lower():
        reasons.append(f"the head moved ({enqueued} -> {current})")
    return reasons


def infra_failed(args, run: dict, pr: int, state: dict, stale: bool, replayed: bool,
                 handled: bool, step: str, reason: str) -> int:
    """The failure path for an `infra` class: label, one re-run, then green-enqueue or queue-red.

    The per-run marker is the guard: a run whose marker is present is never re-run again; it is
    either the still-red re-run (switch to queue-red) or an already-acted-on outcome (no-op)."""
    rid = run["databaseId"]
    if handled:
        print(f"PR #{pr}: infra outcome for run {rid} already applied")
        return 0
    if stale:
        print(f"PR #{pr}: run {rid} measured an older head; no infra action (a new head will run)")
        return 0
    if args.dry_run:
        if not replayed:
            print(f"--- PR #{pr} (dry run): infra red at `{step or '?'}` ({reason}); would apply "
                  f"{INFRA_LABEL} and re-run {rid} once ---")
        else:
            print(f"--- PR #{pr} (dry run): infra re-run still red; would switch to queue-red ---")
        return 0
    if not replayed:
        ok, err = add_label(args.repo, pr, INFRA_LABEL, "1D76DB",
                            "infrastructure flake; one automatic re-run is in flight")
        if not ok:
            print(f"PR #{pr}: could not apply {INFRA_LABEL}: {err}", file=sys.stderr)
        cp = sh(["gh", "run", "rerun", str(rid), "-R", args.repo, "--failed"], timeout=180)
        if cp.returncode != 0:
            detail = cp.stderr.strip()[:240] or "no stderr"
            add_label(args.repo, pr, "queue-red", "B60205",
                      "merge-group build failed at this head; not re-enqueued")
            print(f"PR #{pr}: the infra re-run was refused ({detail}); queue-red applied. "
                  "The token may lack actions:write — re-run by hand.", file=sys.stderr)
            return 0
        body = (INFRA_REPLAY.format(run=rid).strip() + "\n"
                f"**Infra flake — re-run in flight.** `{step or '?'}` failed with an "
                f"infrastructural signature (`{reason}`), not a PR defect; no commit is needed. "
                f"Run {rid} was re-run once. A green re-run clears `{INFRA_LABEL}` and re-enqueues "
                "the same head; a second red switches to `queue-red`.")
        if not has_marker(comment_bodies(state), INFRA_REPLAY.format(run=rid)):
            sh(["gh", "pr", "comment", str(pr), "-R", args.repo, "--body-file", "-"], stdin=body)
        print(f"PR #{pr}: {INFRA_LABEL} applied; run {rid} re-run once")
        return 0
    # The one allowed re-run is still red: this now needs a fix commit, not another re-run.
    drop_label(args.repo, pr, INFRA_LABEL)
    add_label(args.repo, pr, "queue-red", "B60205",
              "merge-group build failed at this head; not re-enqueued")
    body = (INFRA_DONE.format(run=rid).strip() + "\n"
            f"**Infra re-run still red.** Run {rid} failed again at `{step or '?'}`; this now "
            "needs a fix commit. `queue-red` applied; not enqueued.")
    sh(["gh", "pr", "comment", str(pr), "-R", args.repo, "--body-file", "-"], stdin=body)
    print(f"PR #{pr}: infra re-run still red; queue-red applied")
    return 0


def infra_green(args, run: dict, pr: int, state: dict, enqueued: str, current: str) -> int:
    """The green re-run path: clear queue-infra and enqueue the same head exactly once."""
    rid = run["databaseId"]
    guards = enqueue_guards(state, pr, enqueued, current)
    if args.dry_run:
        if guards:
            print(f"--- PR #{pr} (dry run): infra re-run of {rid} is green; would clear "
                  f"{INFRA_LABEL} and NOT enqueue ({'; '.join(guards)}) ---")
        else:
            print(f"--- PR #{pr} (dry run): infra re-run of {rid} is green; would clear "
                  f"{INFRA_LABEL} and enqueue the same head once ---")
        return 0
    drop_label(args.repo, pr, INFRA_LABEL)
    if guards:
        msg = ("Infra re-run is green, but this head was not re-enqueued: "
               + "; ".join(guards) + ". The next push's run will queue it.")
    else:
        try:
            enqueue(args.repo, pr)
            msg = "Infra re-run is green; the same head was re-enqueued once."
        except RuntimeError as exc:
            msg = (f"Infra re-run is green, but the enqueue failed: {exc}. "
                   "Re-enqueue by hand (the token may lack contents:write).")
            print(f"PR #{pr}: enqueue failed: {exc}", file=sys.stderr)
    body = INFRA_DONE.format(run=rid).strip() + "\n" + msg
    sh(["gh", "pr", "comment", str(pr), "-R", args.repo, "--body-file", "-"], stdin=body)
    print(f"PR #{pr}: {msg}")
    return 0


def main(argv: list[str]) -> int:
    if argv and argv[0] == "--classify":
        return classify_main(argv[1:])
    ap = argparse.ArgumentParser()
    ap.add_argument("--run", required=True, help="a ci run id (a failure, or a green re-run)")
    ap.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY", "nonagenticai/conveyor"))
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--log-file", help="read the failed log from this file (tests)")
    args = ap.parse_args(argv)

    run = gh_json(["run", "view", args.run, "-R", args.repo,
                   "--json", "databaseId,event,conclusion,headBranch,headSha,url,jobs,attempt"])
    conclusion = run.get("conclusion") or ""
    attempt = int(run.get("attempt") or 1)
    if (run.get("event") or "") != "merge_group" or conclusion not in ("failure", "success"):
        print(f"run {args.run}: event={run.get('event')} conclusion={conclusion}; "
              "not a merge-group failure or re-run — nothing to do")
        return 0
    m = REF_RE.search(run.get("headBranch") or "")
    if not m:
        print(f"run {args.run}: head branch {run.get('headBranch')!r} is not a merge-queue ref",
              file=sys.stderr)
        return 1
    pr = int(m.group("n"))
    enqueued = m.group("sha")
    try:
        state = pr_state(args.repo, pr)
    except RuntimeError as exc:
        print(f"PR #{pr}: cannot read the PR ({exc}); nothing is labelled or posted",
              file=sys.stderr)
        return 1
    current = (state.get("headRefOid") or "").lower()
    if not current:
        print(f"PR #{pr}: the PR's head is unreadable; nothing is labelled or posted",
              file=sys.stderr)
        return 1
    stale = enqueued.lower() != current
    if conclusion == "success":
        # A green run only matters when it is a re-run of an infra failure. attempt == 1 means an
        # ordinary green queue build: nothing to do (and no extra gh read beyond the PR state).
        bodies = comment_bodies(state)
        replay = has_marker(bodies, INFRA_REPLAY.format(run=args.run))
        if attempt <= 1 or not replay or has_marker(bodies, INFRA_DONE.format(run=args.run)):
            print(f"run {args.run}: green (attempt {attempt}); no pending infra action")
            return 0
        return infra_green(args, run, pr, state, enqueued, current)
    failed_jobs = [j.get("name") or "" for j in run.get("jobs") or []
                   if (j.get("conclusion") or "") == "failure"]
    if args.log_file:
        log = Path(args.log_file).read_text()
    else:
        cp = sh(["gh", "run", "view", args.run, "-R", args.repo, "--log-failed"], timeout=300)
        log = cp.stdout or ""  # a failed log download must not lose the alarm
    cls, infra_step, infra_reason = classify(log)
    if cls == "infra":
        # An infrastructure flake must never cost a fix commit: label, re-run once, and let the
        # green re-run's own workflow_run event re-enqueue the same head.
        bodies = comment_bodies(state)
        replayed = attempt > 1 or has_marker(bodies, INFRA_REPLAY.format(run=args.run))
        handled = has_marker(bodies, INFRA_DONE.format(run=args.run))
        return infra_failed(args, run, pr, state, stale, replayed, handled,
                            infra_step, infra_reason)
    parsed = parse_failed(log)

    culprit = None
    if parsed.get("crate"):
        dirs = crate_dirs(Path.cwd())
        directory = dirs.get(parsed["crate"])
        if directory is not None:
            parsed["dir"] = directory
            culprit = changed_under(pr_files(args.repo, pr), directory)

    pr_body = comment_body(run, pr, failed_jobs, parsed, culprit, args.repo,
                           enqueued, current)
    marker = MARKER.format(head=run.get("headSha") or "").strip()
    posted = False
    if has_marker(comment_bodies(state), marker):
        print(f"PR #{pr}: already alarmed for this head")
    elif args.dry_run:
        print(f"--- PR #{pr} comment (dry run) ---\n{pr_body}")
        posted = True
    else:
        cp = sh(["gh", "pr", "comment", str(pr), "-R", args.repo, "--body-file", "-"], stdin=pr_body)
        if cp.returncode != 0:
            print(f"PR #{pr}: comment failed: {cp.stderr.strip()[:200]}", file=sys.stderr)
            return 1
        print(f"PR #{pr}: alarm comment posted")
        posted = True

    # The quarantine is per head (#1421). A label from a run measured on an older head must never
    # block the current head, so a stale one is cleared here — even when the comment is deduped.
    if stale:
        if "queue-red" in label_names(state):
            if args.dry_run:
                print(f"PR #{pr}: would remove queue-red (the label describes {enqueued})")
            else:
                cp = sh(["gh", "pr", "edit", str(pr), "-R", args.repo,
                         "--remove-label", "queue-red"])
                print(f"PR #{pr}: queue-red removed"
                      if cp.returncode == 0
                      else f"PR #{pr}: queue-red removal failed: {cp.stderr.strip()[:200]}")
        else:
            print(f"PR #{pr}: no queue-red label to clear "
                  f"(run head {enqueued} != PR head {current})")
    elif culprit is True and not args.dry_run:
        sh(["gh", "label", "create", "queue-red", "-R", args.repo, "--color", "B60205",
            "--description", "merge-group build failed at this head; not re-enqueued until a fix"],
           timeout=60)
        cp = sh(["gh", "pr", "edit", str(pr), "-R", args.repo, "--add-label", "queue-red"])
        if cp.returncode == 0:
            print(f"PR #{pr}: queue-red applied")
        else:
            print(f"PR #{pr}: queue-red failed: {cp.stderr.strip()[:200]}", file=sys.stderr)

    if not posted:
        return 0
    issue = None
    hit = CLOSES_RE.search(state.get("body") or "")
    if hit:
        issue = int(hit.group("n"))
        if has_marker(issue_comment_bodies(args.repo, issue), marker):
            print(f"issue #{issue}: already alarmed for this head")
        elif args.dry_run:
            print(f"--- issue #{issue} comment (dry run) ---\n{issue_body(run, pr, parsed, args.repo)}")
        else:
            cp = sh(["gh", "issue", "comment", str(issue), "-R", args.repo, "--body-file", "-"],
                    stdin=issue_body(run, pr, parsed, args.repo))
            print(f"issue #{issue}: " + ("alarm comment posted" if cp.returncode == 0
                                         else f"comment failed: {cp.stderr.strip()[:200]}"))
    else:
        print(f"PR #{pr}: no closing issue reference; issue comment skipped")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
