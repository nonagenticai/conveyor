#!/usr/bin/env python3
"""queue_heal.py — heal a mechanical queue red with one commit, without a session.

WHY THIS EXISTS
---------------
A merge-queue red that is mechanical (a stale served-spec lock, unformatted Rust, a stale
generated file) does not need a session: the same deterministic command that CI ran to detect it
also produces the fix. This script runs that command, proves it with the class's own local gate,
and pushes ONE commit to the PR's head — never to `main`, never to a fork, never twice per head.

CLOSED CLASS TABLE (exactly these three; anything else is refused)
------------------------------------------------------------------
  served-spec-lock  step == "served-spec lock (a stale lock must not merge)"
                    fix:  cargo run -p conveyor-server -- --print-openapi --write-lock
                    gate: scripts/ci/tests/served-spec-lock.py if present, else gate-affected.sh
  fmt               step contains "cargo fmt"
                    fix:  cargo fmt --all
                    gate: cargo fmt --all -- --check
  generated-data    step names a generated-set path or the design-pack / documents index
                    fix:  bash scripts/ci/build-design-pack.sh --no-fetch
                    gate: bash scripts/ci/design-pack.sh --data
  (seed/programme.json is in the CI generated set but the design-pack list has no generator that
   writes it, so a step naming only that file is not healed — this class is narrower by design.)

GUARDRAILS, each enforced in code and tested offline (scripts/ci/tests/queue-heal.py)
-------------------------------------------------------------------------------------
  * never push to main/master, a non-`issue/<n>-*` head, a fork, or a closed PR;
  * at most one heal per head sha: a `queue-heal:<sha>` comment marker refuses a repeat;
  * the class's local gate runs before the push, and a non-zero exit refuses the push;
  * --dry-run prints the class, the exact command and "one commit", touching nothing;
  * an unclassified red or a refused head pushes nothing, keeps `queue-red`, and posts one
    comment naming the failing step and what the fix would be.

Usage:
    python3 scripts/ci/queue_heal.py --pr 2101 --step "cargo fmt" --dry-run
    python3 scripts/ci/queue_heal.py --pr 2101 --step "cargo fmt" --apply
    python3 scripts/ci/queue_heal.py --run 46842798928 --apply       # derive pr/step from a run
    python3 scripts/ci/queue_heal.py --classify-step "cargo fmt"     # print class, exit 1 if none
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import Callable

sys.path.insert(0, str(Path(__file__).resolve().parent))
import queue_alarm  # noqa: E402  (same directory: the classifier is shared, not copied)

ROOT = Path(__file__).resolve().parents[2]
# The canonical lane shape lives in queue_alarm: `issue/<issue#>-<slug>`, independent of the PR
# number (canonical source: scripts/ci/served-spec-lock.py `ISSUE_BRANCH`).
ISSUE_BRANCH = queue_alarm.ISSUE_BRANCH
HEAL_MARKER = "<!-- queue-heal:{sha} -->"
# conveyor requires a Developer Certificate of Origin sign-off on every branch commit, so the
# heal commit carries one from the Actions bot — the identity that actually pushed it.
BOT_NAME = "github-actions[bot]"
BOT_EMAIL = "41898282+github-actions[bot]@users.noreply.github.com"

# The CI generated set (ci-public.yml classify) and the design-pack generator list
# (scripts/ci/design-pack.sh --data / build-design-pack.sh) overlap on these paths.
GENERATED_TOKENS = ("docs/design/data", "docs/design/docs", "design-pack",
                    "pack's data", "pack's surfaces", "documents index")


def _served_spec_gate() -> list[str]:
    if (ROOT / "scripts/ci/tests/served-spec-lock.py").is_file():
        return ["python3", "scripts/ci/tests/served-spec-lock.py"]
    return ["bash", "scripts/ci/gate-affected.sh"]


def _matches_generated(step: str) -> bool:
    low = step.lower()
    return any(token in low for token in GENERATED_TOKENS)


@dataclass(frozen=True)
class HealClass:
    name: str
    matches: Callable[[str], bool]
    fix: list[str]
    gate: list[str]
    # A class may delegate the whole fix+push to a script that keeps its own guardrails. The lock
    # class does: `served-spec-lock.py` regenerates, byte-compares, and publishes through the REST
    # API only, so no local git hook in a PR's checkout can hijack the push (#2101).
    handler: Callable[["argparse.Namespace", dict, str], int] | None = None


def _lock_argv(args, state: dict, script) -> list[str]:
    """The lock script's own invocation; `--apply` is valid only for `pull_request`.

    ⛔ `--event` IS REQUIRED AND WAS MISSING. The script's argparse refuses anything without
    `--event` or `--regenerate-out` (`parser.error("choose --event or --regenerate-out")`, exit
    2) BEFORE any apply can run, so every invocation of this heal aborted and no lock was ever
    regenerated — the mechanism read as live and did nothing. The heal only ever writes a PR
    HEAD ref, never a queue ref, so the event it claims is `pull_request` even when the run that
    redded was a `merge_group` one.
    """
    return [sys.executable, "-I", str(script), "--apply", "--event", "pull_request",
            "--repo", args.repo,
            "--head-ref", state.get("headRefName") or "",
            "--pr", str(args.pr)]


def _lock_env() -> dict:
    """The App token, not the repo token: the lock script publishes a REST commit.

    A commit created with `secrets.GITHUB_TOKEN` starts no workflow run, so a head healed that
    way carries no checks at its new sha — the same trap the git path avoids by pushing as the
    App. The script touches only the REST API (it never runs `git push`), so an App token minted
    `contents: write` is exactly what it needs.
    """
    env = dict(os.environ)
    heal = env.get("HEAL_TOKEN")
    if heal:
        env["GH_TOKEN"] = heal
    return env


def _lock_handler(args, state: dict, sha: str) -> int:
    """Delegate `served-spec-lock` to the lock script: one commit, REST only, its own refusals.

    The script answers every refusal from local facts (a protected branch, a fork remote, a
    missing token, a non-`issue/<n>-*` head, a tip that is already the heal commit) and then
    publishes through the API, so no git hook planted in the PR's checkout can hijack the push.
    It regenerates inside the checkout, so it runs in the same prepared root the generic path
    would use — and it gets no `--root` of its own, because it resolves the tree itself.
    """
    script = ROOT / "scripts/ci/served-spec-lock.py"
    if not script.is_file():
        return refuse(args, state, f"{script.name} is missing from the checkout",
                      "served-spec lock (a stale lock must not merge)")
    try:
        root, base, cleanup = prepare_root(args, sha) if sha else (args.root or ".", None, None)
    except RuntimeError as exc:
        print(f"queue_heal: cannot prepare a checkout at {sha}: {exc}", file=sys.stderr)
        return 2
    try:
        cp = sh(_lock_argv(args, state, script), cwd=root, timeout=1800,
                env=_lock_env())
        sys.stdout.write(cp.stdout)
        sys.stderr.write(cp.stderr)
        return cp.returncode
    finally:
        if cleanup and base:
            sh(["git", "-C", base, "worktree", "remove", "--force", cleanup])


CLASSES: list[HealClass] = [
    HealClass(
        "served-spec-lock",
        lambda step: step.strip().lower() == "served-spec lock (a stale lock must not merge)",
        ["cargo", "run", "-p", "conveyor-server", "--", "--print-openapi", "--write-lock"],
        _served_spec_gate(),
        handler=_lock_handler,
    ),
    HealClass(
        "fmt",
        lambda step: "cargo fmt" in step.lower(),
        ["cargo", "fmt", "--all"],
        ["cargo", "fmt", "--all", "--", "--check"],
    ),
    HealClass(
        "generated-data",
        _matches_generated,
        ["bash", "scripts/ci/build-design-pack.sh", "--no-fetch"],
        ["bash", "scripts/ci/design-pack.sh", "--data"],
    ),
]


def class_for_step(step: str) -> HealClass | None:
    """The first class whose matcher accepts the failing step, or None (an unclassified red)."""
    for entry in CLASSES:
        if entry.matches(step or ""):
            return entry
    return None


def head_guard(state: dict, pr: int) -> str | None:
    """None when a push to this PR's head is allowed; a human-readable refusal otherwise.

    This is the whole safety surface of the push: open, same-repo, a non-default `issue/<n>-*`
    head. It is pure so the test can prove every refusal without a network.
    """
    if (state.get("state") or "").upper() != "OPEN":
        return "the PR is not open"
    if state.get("isCrossRepository"):
        return "the PR head is a fork (a heal must never push to a fork)"
    ref = state.get("headRefName") or ""
    if ref in ("main", "master"):
        return f"the head branch {ref!r} is the default branch"
    if not ISSUE_BRANCH.match(ref):
        return f"the head branch {ref!r} is not an issue/<n>-* branch"
    return None


def already_healed(bodies: list[str], sha: str) -> bool:
    """True when this head sha already carries the one-heal marker."""
    return bool(sha) and any(f"queue-heal:{sha}" in body for body in bodies)


def stale_head(state: dict, sha: str) -> bool:
    """True when the run measured a head the PR has since moved off (nothing to heal)."""
    current = (state.get("headRefOid") or "").lower()
    return bool(sha) and bool(current) and sha.lower() != current


def plan(entry: HealClass) -> str:
    """The --dry-run report: class, the exact command, and the promise of one commit."""
    return "\n".join([
        f"class: {entry.name}",
        f"command: {' '.join(entry.fix)}",
        "one commit",
    ])


def sh(cmd: list[str], cwd: str | None = None, stdin: str | None = None,
       timeout: int = 300, env: dict | None = None) -> subprocess.CompletedProcess:
    try:
        return subprocess.run(cmd, input=stdin, capture_output=True, text=True,
                              cwd=cwd, timeout=timeout, env=env)
    except subprocess.TimeoutExpired as exc:
        out = exc.stdout if isinstance(exc.stdout, str) else (exc.stdout or b"").decode("utf-8", "replace")
        err = exc.stderr if isinstance(exc.stderr, str) else (exc.stderr or b"").decode("utf-8", "replace")
        return subprocess.CompletedProcess(cmd, 124, out, (err or "") + f"\ntimeout after {timeout}s")


def gh_json(args: list[str]) -> object:
    cp = sh(["gh", *args])
    if cp.returncode != 0:
        raise RuntimeError(f"gh {' '.join(args[:3])} failed: {cp.stderr.strip()[:300]}")
    return json.loads(cp.stdout or "{}")


def pr_state(repo: str, n: int) -> dict:
    return gh_json(["pr", "view", str(n), "-R", repo,
                    "--json", "state,headRefOid,headRefName,baseRefName,isCrossRepository,"
                              "comments,labels"])


def heal_implicated(entries: tuple[queue_alarm.GroupEntry, ...], step: str,
                    log_text: str, changed_by_pr: dict[int, dict[str, str] | None]) -> list[int]:
    """PRs in a batch whose diff contains the mechanical file the failing class fixes.

    Zero hits (or the class is unclassified) is ambiguous; the caller heals only exactly one.
    """
    entry_class = class_for_step(step)
    if entry_class is None:
        return []
    out: list[int] = []
    for entry in entries:
        files = changed_by_pr.get(entry.pr) or {}
        names = set(files.keys())
        if entry_class.name == "served-spec-lock":
            if "served-spec.lock.json" in names:
                out.append(entry.pr)
        elif entry_class.name == "fmt":
            paths = {m.strip() for m in re.findall(r"Diff in (\S+\.rs)", log_text or "")}
            if any(p.lstrip("/").endswith(name) or name.endswith(p.lstrip("/"))
                   for p in paths for name in names):
                out.append(entry.pr)
        elif entry_class.name == "generated-data" and any(
                name.startswith(("docs/design/data/", "docs/design/docs/"))
                or name == "seed/programme.json" for name in names):
            out.append(entry.pr)
    return out


def choose_heal_pr(entries: tuple[queue_alarm.GroupEntry, ...],
                   changed_by_pr: dict[int, dict[str, str] | None],
                   entry_blobs_by_pr: dict[int, dict[str, str] | None],
                   step: str, log_text: str, *,
                   head_matches: dict[int, bool | None] | None = None
                   ) -> tuple[int | None, str]:
    """(pr, refusal): the one implicated batch member with a verified head, else a refusal."""
    implicated = heal_implicated(entries, step, log_text, changed_by_pr)
    if len(implicated) != 1:
        named = ", ".join(f"#{n}" for n in implicated) or "none"
        return None, (
            f"the run was a batch of {len(entries)} PRs and the mechanical fix implicates "
            f"{named}; refusing to push to any branch")
    entry = next(e for e in entries if e.pr == implicated[0])
    if head_matches is not None and entry.pr in head_matches:
        match = head_matches[entry.pr]
    elif entry.commit:
        match = queue_alarm.blobs_match(entry_blobs_by_pr.get(entry.pr),
                                        changed_by_pr.get(entry.pr))
    else:
        match = None
    if match is not True:
        # Return the implicated PR (not None) so the refusal comment lands on the PR that was
        # implicated, never on the ref PR which may be a victim.
        return entry.pr, (
            f"PR #{entry.pr} is implicated but its current head does not match the queued "
            "commit (or could not be verified); nothing is pushed")
    return entry.pr, ""


def pr_head_sha(repo: str, n: int) -> str | None:
    """The PR's current head sha, or None when unreadable."""
    cp = sh(["gh", "api", f"repos/{repo}/pulls/{n}", "--jq", ".head.sha"])
    if cp.returncode != 0:
        return None
    sha = (cp.stdout or "").strip().strip('"').lower()
    return sha or None


def derive_from_run(repo: str, run_id: str) -> tuple[int, str, str, str, str] | None:
    """(pr, head sha, failing step, class, refusal) from a failed ci run, or None.

    A `merge_group` run's ref names only the last entry and the base commit; the group's members
    come from `queue_alarm.resolve_group`. A batch is healable only when exactly one entry's diff
    contains the mechanical file the failing class fixes and its current head matches the queued
    commit; otherwise the refusal is returned (the caller comments and pushes nothing).

    The sha is returned only for a `pull_request` run, where `head_sha` IS the PR's head. A
    merge-group heal targets the resolved PR's current head (left empty), whose content was
    verified against the queued commit.
    """
    data = gh_json(["api", f"repos/{repo}/actions/runs/{run_id}"])
    event = data.get("event") or ""
    if event not in ("merge_group", "pull_request"):
        return None
    if (data.get("conclusion") or "") != "failure":
        return None
    sha = ""
    if event == "pull_request":
        prs = data.get("pull_requests") or []
        if not prs:
            return None
        pr = int(prs[0].get("number"))
        sha = (data.get("head_sha") or "").lower()
        cp = sh(["gh", "run", "view", str(run_id), "-R", repo, "--log-failed"], timeout=300)
        cls, step, _reason = queue_alarm.classify(cp.stdout or "")
        return pr, sha, step, cls, ""
    m = queue_alarm.REF_RE.search(data.get("head_branch") or "")
    if not m:
        return None
    ref_pr = int(m.group("n"))
    base_sha = m.group("sha")
    base_branch = m.group("base")
    head_sha = (data.get("head_sha") or "").lower()
    group = queue_alarm.resolve_group(repo, ref_pr, base_sha, head_sha,
                                      base_branch=base_branch)
    cp = sh(["gh", "run", "view", str(run_id), "-R", repo, "--log-failed"], timeout=300)
    log_text = cp.stdout or ""
    cls, step, _reason = queue_alarm.classify(log_text)
    if cls == "infra":
        return ref_pr, "", step, cls, ""
    if group.source == "ref-fallback":
        return ref_pr, "", step, cls, (
            "the merge group could not be resolved from the queue commit; refusing to heal")
    if len(group.entries) == 1:
        entry = group.entries[0]
        if not entry.commit:
            return entry.pr, "", step, cls, (
                "the entry's queued commit could not be resolved; refusing to heal")
        changed = queue_alarm.pr_file_blobs(repo, entry.pr)
        pr_head = pr_head_sha(repo, entry.pr) or ""
        match = queue_alarm.entry_head_match(repo, entry, pr_head, changed)
        if match is not True:
            return entry.pr, "", step, cls, (
                "the PR's current head does not match the queued commit (or could not be "
                "verified); nothing is pushed")
        return entry.pr, "", step, cls, ""
    changed_by_pr = {e.pr: queue_alarm.pr_file_blobs(repo, e.pr) for e in group.entries}
    entry_blobs_by_pr = {e.pr: queue_alarm.entry_file_blobs(repo, e) for e in group.entries}
    head_matches: dict[int, bool | None] = {}
    earlier_changed: set[str] = set()
    for e in group.entries:
        changed = changed_by_pr.get(e.pr)
        head_matches[e.pr] = queue_alarm.entry_head_match(
            repo, e, pr_head_sha(repo, e.pr) or "", changed,
            extra_changed=earlier_changed)
        if changed:
            earlier_changed |= set(changed)
    pr, refusal = choose_heal_pr(group.entries, changed_by_pr, entry_blobs_by_pr, step,
                                 log_text, head_matches=head_matches)
    return (pr if pr is not None else ref_pr), "", step, cls, refusal


def refuse(args, state: dict, reason: str, step: str, *, add_label: bool = True) -> int:
    """Push nothing; comment and label only when a heal class was actually refused.

    An UNCLASSIFIED red is not this script's business: the alarm already reported the failing
    step, and a "nothing was pushed" comment on every ordinary clap/lint/test red would be noise
    on every PR. So an unclassified step prints and stops. A matched class that could not push
    (fork, repeat, gate failure) does comment, because the reader is left wondering why the
    mechanical fix did not arrive — and it keeps `queue-red`, so the janitor does not re-enqueue.
    `add_label=False` is for a batch/ambiguous refusal: the alarm owns labelling and the ref PR
    may be a victim, so the refusal only comments.
    """
    entry = class_for_step(step)
    if entry is None:
        print(f"queue_heal: no closed heal class matches step {step or '(unknown)'} — nothing to do",
              file=sys.stderr)
        if getattr(args, "dry_run", False):
            print("nothing pushed; one comment only for a matched class")
        return 0
    fix = f"The fix, when a session runs it, is `{' '.join(entry.fix)}`."
    label_note = ("and `queue-red` stays." if add_label
                  else "and no `queue-red` label is applied by this refusal.")
    body = (f"**Queue heal refused.** Nothing was pushed {label_note}\n\n"
            f"- failing step: `{step or '(unknown)'}`\n"
            f"- reason: {reason}\n"
            f"- {fix}")
    if getattr(args, "dry_run", False):
        # --dry-run touches nothing: no label, no comment.
        print(body)
        print(f"queue_heal: would refuse — {reason}", file=sys.stderr)
        return 0
    names = [l.get("name") for l in state.get("labels") or []]
    if add_label and "queue-red" not in names:
        sh(["gh", "label", "create", "queue-red", "-R", args.repo, "--color", "B60205",
            "--description", "merge-group build failed at this head; not re-enqueued"])
        sh(["gh", "pr", "edit", str(args.pr), "-R", args.repo, "--add-label", "queue-red"])
    sh(["gh", "pr", "comment", str(args.pr), "-R", args.repo, "--body-file", "-"], stdin=body)
    print(f"queue_heal: refused — {reason}", file=sys.stderr)
    return 0


def commit_and_push(args, state: dict, entry: HealClass, step: str) -> int:
    ref = state.get("headRefName") or ""
    if ref in ("main", "master") or not ISSUE_BRANCH.match(ref):
        return refuse(args, state, f"refusing to push to {ref!r}", step)
    root = args.root
    cp = sh(["git", "-C", root, "add", "-A"])
    if cp.returncode != 0:
        return refuse(args, state, f"git add failed: {cp.stderr.strip()[:200]}", step)
    msg = (f"chore(ci): heal {entry.name} queue red\n\n"
           f"Automated queue heal: `{' '.join(entry.fix)}` after step {step!r}.\n"
           "The class's local gate passed before this commit.")
    cp = sh(["git", "-C", root,
             "-c", f"user.name={BOT_NAME}", "-c", f"user.email={BOT_EMAIL}",
             "commit", "-s", "-m", msg])
    if cp.returncode != 0:
        return refuse(args, state, "the fix produced no change (nothing to commit)", step)
    cp = sh(["git", "-C", root, "push", "origin", f"HEAD:{ref}"], timeout=300)
    if cp.returncode != 0:
        return refuse(args, state, f"the push to {ref!r} failed: {cp.stderr.strip()[:200]}", step)
    sha = sh(["git", "-C", root, "rev-parse", "HEAD"]).stdout.strip()
    body = (HEAL_MARKER.format(sha=sha).strip() + "\n"
            f"**Queue heal pushed one commit.** `{entry.name}` repaired at step {step!r} by "
            f"`{' '.join(entry.fix)}`; the class's local gate passed. `queue-heal:{sha}` records "
            "this head so it is healed at most once.")
    cp = sh(["gh", "pr", "comment", str(args.pr), "-R", args.repo, "--body-file", "-"], stdin=body)
    if cp.returncode != 0:
        # The push already landed, so the heal itself worked. But the marker is the ONLY thing that
        # stops this same head being healed again, so a silent failure here becomes an endless
        # chain of heal commits. Say it on the run summary instead of printing a clean "pushed".
        print(f"::warning title=Queue heal marker not posted::healed {sha} on {ref} but the "
              f"queue-heal marker comment failed (gh exited {cp.returncode}): "
              f"{cp.stderr.strip()[:200]}")
        print(f"queue_heal: pushed {sha} to {ref} (marker not posted)", file=sys.stderr)
        return 0
    print(f"queue_heal: pushed {sha} to {ref}")
    return 0


def _early_classify_step(argv: list[str]) -> int | None:
    if "--classify-step" not in argv:
        return None
    i = argv.index("--classify-step")
    step = argv[i + 1] if i + 1 < len(argv) else ""
    entry = class_for_step(step)
    if entry is None:
        return 1
    print(entry.name)
    return 0


def prepare_root(args, sha: str) -> tuple[str, str | None, str | None]:
    """A worktree at the failing head when no --root was given.

    Returns (root, main_repo_root, cleanup_path): the cleanup path is removed from the main repo,
    not from the worktree it names."""
    if args.root:
        return args.root, None, None
    base = sh(["git", "rev-parse", "--show-toplevel"]).stdout.strip() or "."
    worktree = tempfile.mkdtemp(prefix="queue-heal-")
    sh(["git", "-C", base, "fetch", "--no-tags", "origin", sha], timeout=300)
    cp = sh(["git", "-C", base, "worktree", "add", "--detach", worktree, sha], timeout=300)
    if cp.returncode != 0:
        raise RuntimeError(f"cannot create a worktree at {sha}: {cp.stderr.strip()[:200]}")
    return worktree, base, worktree


def main(argv: list[str]) -> int:
    early = _early_classify_step(argv)
    if early is not None:
        return early

    ap = argparse.ArgumentParser()
    ap.add_argument("--pr", type=int)
    ap.add_argument("--run", help="a merge-group run id; derives --pr and the failing step")
    ap.add_argument("--step", help="the failing step name (default: classify the run's log)")
    mode = ap.add_mutually_exclusive_group(required=True)
    mode.add_argument("--dry-run", action="store_true")
    mode.add_argument("--apply", action="store_true")
    ap.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY",
                                                     "nonagenticai/conveyor"))
    ap.add_argument("--root", help="the checkout to fix and push from (default: a temp worktree)")
    args = ap.parse_args(argv)

    sha = ""
    step = args.step or ""
    derived_refusal = ""
    if args.run:
        try:
            derived = derive_from_run(args.repo, args.run)
        except RuntimeError as exc:
            print(f"queue_heal: cannot read run {args.run}: {exc}", file=sys.stderr)
            return 2
        if derived is None:
            print(f"queue_heal: run {args.run} is not a failed merge-group run — nothing to heal")
            return 0
        pr, sha, derived_step, cls, derived_refusal = derived
        args.pr = args.pr or pr
        step = step or derived_step
        if cls == "infra":
            print("queue_heal: the failure classifies as infra; the retry path owns it")
            return 0
    if not args.pr:
        print("queue_heal: one of --pr or --run is required", file=sys.stderr)
        return 2

    try:
        state = pr_state(args.repo, args.pr)
    except RuntimeError as exc:
        print(f"queue_heal: cannot read PR #{args.pr}: {exc}", file=sys.stderr)
        return 2

    if derived_refusal:
        # A batch/ambiguous refusal owns no PR: check it before head_guard so a closed/fork ref
        # PR cannot turn it into a labelled refusal on the wrong PR.
        return refuse(args, state, derived_refusal, step, add_label=False)
    refusal = head_guard(state, args.pr)
    if refusal:
        return refuse(args, state, refusal, step)

    sha = (sha or state.get("headRefOid") or "").lower()
    if stale_head(state, sha):
        return refuse(args, state,
                      f"the run measured an older head ({sha}); the PR head is "
                      f"{state.get('headRefOid')}", step)
    bodies = [c.get("body") or "" for c in state.get("comments") or []]
    if already_healed(bodies, sha):
        print(f"queue_heal: PR #{args.pr} is already healed at {sha}; refusing a repeat")
        return 0

    entry = class_for_step(step)
    if entry is None:
        return refuse(args, state, f"no heal class matches step {step!r}", step)

    if args.dry_run:
        print(plan(entry))
        return 0

    # A class with its own handler runs it instead of the generic fix/gate/commit path. The lock
    # class is the one: its script builds, compares, and pushes through the API with its own
    # refusals, so running the generic `git commit` path as well would push twice.
    if entry.handler is not None:
        return entry.handler(args, state, sha)

    try:
        root, base, cleanup = prepare_root(args, sha) if sha else (args.root or ".", None, None)
    except RuntimeError as exc:
        print(f"queue_heal: cannot prepare a checkout at {sha}: {exc}", file=sys.stderr)
        return 2
    args.root = root
    try:
        cp = sh(entry.fix, cwd=root, timeout=1800)
        if cp.returncode != 0:
            return refuse(args, state,
                          f"the fix command failed: {(cp.stderr or cp.stdout).strip()[:200]}", step)
        cp = sh(entry.gate, cwd=root, timeout=3600)
        if cp.returncode != 0:
            gate = " ".join(entry.gate)
            return refuse(args, state, f"the local gate `{gate}` failed", step)
        return commit_and_push(args, state, entry, step)
    finally:
        if cleanup and base:
            sh(["git", "-C", base, "worktree", "remove", "--force", cleanup])


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
