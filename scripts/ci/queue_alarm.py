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
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from merge_flow import Held, is_held, refuse_if_held  # noqa: E402  (one `hold` rule)

MARKER = "<!-- queue-alarm {head} -->"
# The ref is `gh-readonly-queue/<base>/pr-<n>-<base_sha>`: `<n>` is the LAST entry of the group
# and `<sha>` is the base commit the queue built the group on (measured live 2026-12-15 on PR
# 2612 and 2564: the suffix equals the synthetic merge commit's parent, not the PR head).
# `run.headSha` is the synthetic squash chain tip of every entry, so a group's members and their
# measured content come from `resolve_group`, never from the ref's one PR number.
REF_RE = re.compile(
    r"gh-readonly-queue/(?P<base>[^/]+)/pr-(?P<n>[0-9]+)-(?P<sha>[0-9a-f]{7,40})"
)

# A delivery lane is `issue/<issue#>-<slug>`; its issue number is the unit's issue, NOT the PR
# number (they differ whenever an issue has a re-audit or follow-up PR, e.g. PR #3706 on
# issue/2178-adr-sources-reaudit). Canonical shape, same as scripts/ci/served-spec-lock.py.
ISSUE_BRANCH = re.compile(r"^issue/(\d+)-")


@dataclass(frozen=True)
class GroupEntry:
    """One PR in a merge group: its squash-chain commit and the commit it was built on."""
    pr: int
    commit: str = ""
    parent: str = ""


@dataclass(frozen=True)
class Group:
    """The constituent PRs of a merge_group run, oldest entry first."""
    entries: tuple[GroupEntry, ...]
    source: str          # compare+title | compare+title+ref | ref-fallback
    base_sha: str = ""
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


def sh(args: list[str], stdin: str | None = None, timeout: int = 180,
       env: dict[str, str] | None = None) -> subprocess.CompletedProcess:
    try:
        return subprocess.run(args, input=stdin, capture_output=True, text=True,
                              timeout=timeout, env=env)
    except subprocess.TimeoutExpired as exc:
        out = exc.stdout if isinstance(exc.stdout, str) else (exc.stdout or b"").decode("utf-8", "replace")
        err = exc.stderr if isinstance(exc.stderr, str) else (exc.stderr or b"").decode("utf-8", "replace")
        return subprocess.CompletedProcess(args, 124, out, (err or "") + f"\ntimeout after {timeout}s")


def gh_json(args: list[str], timeout: int = 180, env: dict[str, str] | None = None):
    cp = sh(["gh", *args], timeout=timeout, env=env)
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


PR_SUBJECT_RE = re.compile(r"\(#(?P<n>[0-9]+)\)")


def pr_number_from_subject(subject: str) -> int | None:
    """The PR number GitHub appends to a squash subject, or None. The LAST `(#N)` is the PR;
    a conveyor PR title may itself end with its issue reference `(#issue)`."""
    hits = PR_SUBJECT_RE.findall(subject or "")
    return int(hits[-1]) if hits else None


def entries_from_compare(ref_pr: int, base_sha: str, payload: dict) -> list[GroupEntry]:
    """One entry per commit of a base...head compare, in chain order, parent tracked."""
    commits = payload.get("commits") or []
    entries: list[GroupEntry] = []
    seen: set[int] = set()
    parent = base_sha
    for commit in commits:
        sha = str(commit.get("sha") or "")
        parents = commit.get("parents") or []
        if isinstance(parents, list) and parents and isinstance(parents[0], dict):
            listed = str(parents[0].get("sha") or "")
            if listed:
                parent = listed
        message = ((commit.get("commit") or {}).get("message") or "")
        subject = message.split("\n", 1)[0]
        n = pr_number_from_subject(subject)
        if n is not None:
            # A PR with more than one commit in the chain is still one entry: span from the
            # commit before its first commit to its last commit.
            existing = next((i for i, e in enumerate(entries) if e.pr == n), None)
            if existing is None:
                entries.append(GroupEntry(n, sha, parent))
                seen.add(n)
            else:
                first_parent = entries[existing].parent
                entries[existing] = GroupEntry(n, sha, first_parent)
        parent = sha or parent
    return entries


def _compare(repo: str, base: str, head: str) -> dict | None:
    cp = sh(["gh", "api", f"repos/{repo}/compare/{base}...{head}"], timeout=120)
    if cp.returncode != 0:
        return None
    try:
        payload = json.loads(cp.stdout or "{}")
    except json.JSONDecodeError:
        return None
    return payload if isinstance(payload, dict) else None


def resolve_group(repo: str, ref_pr: int, base_sha: str, head_sha: str,
                  base_branch: str = "") -> Group:
    """Resolve every PR in a merge group; fall back to the ref's PR when the API is unreadable.

    GitHub HEADGREEN chains the queue commits: each entry is one squash commit whose parent is
    the previous entry's commit, so the ref's trailing sha (the run's `base_sha`) is only the
    PREVIOUS entry for a multi-entry group. `compare(base_sha...head)` would therefore see
    just the last entry (measured live 2026-12-15 on the 5-entry group 04a8025540). The whole
    group is `compare(<base branch>...head)`: every commit after the base branch merge-base,
    each subject ending `(#<pr>)`. Fall back to `compare(base_sha...head)` only when the base
    branch is unknown or unreadable (legacy single-entry shape). Any failure returns the ref PR
    only with source `ref-fallback`, which callers treat as un-attributable (comment only,
    never label or heal)."""
    fallback = Group((GroupEntry(ref_pr),), "ref-fallback", base_sha)
    if not head_sha:
        return fallback
    payload: dict | None = None
    start = base_sha
    if base_branch:
        # With the base branch known, an unreadable/empty compare is NOT a legacy single-entry
        # group: base_sha is the previous entry's commit under HEADGREEN, so comparing
        # base_sha...head would see only the last entry and could blame the wrong PR. Fail
        # closed to ref-fallback (comment only, no label/heal).
        payload = _compare(repo, base_branch, head_sha)
        if payload is None or not (payload.get("commits") or []):
            return fallback
        start = str((payload.get("merge_base_commit") or {}).get("sha") or base_sha)
    else:
        if not base_sha:
            return fallback
        payload = _compare(repo, base_sha, head_sha)
        if payload is None:
            return fallback
        start = base_sha
    entries = entries_from_compare(ref_pr, start, payload)
    if not entries:
        return fallback
    source = "compare+title"
    if ref_pr not in {entry.pr for entry in entries}:
        entries.append(GroupEntry(ref_pr))
        source = "compare+title+ref"
    return Group(tuple(entries), source, base_sha)


def _pages(data: object) -> list:
    """Flatten `gh api --paginate --slurp` pages into one list."""
    if not isinstance(data, list):
        return []
    flat: list = []
    for page in data:
        if isinstance(page, list):
            flat.extend(page)
        else:
            flat.append(page)
    return flat


def entry_file_blobs(repo: str, entry: GroupEntry) -> dict[str, str] | None:
    """filename -> blob sha for one entry's squash commit against its parent; None on failure."""
    if not entry.commit or not entry.parent:
        return None
    cp = sh(["gh", "api", f"repos/{repo}/compare/{entry.parent}...{entry.commit}"], timeout=120)
    if cp.returncode != 0:
        return None
    try:
        payload = json.loads(cp.stdout or "{}")
    except json.JSONDecodeError:
        return None
    files = payload.get("files")
    if not isinstance(files, list):
        return None
    return {str(f.get("filename")): str(f.get("sha") or "")
            for f in files if isinstance(f, dict) and f.get("filename")}


def pr_file_blobs(repo: str, n: int) -> dict[str, str] | None:
    """filename -> blob sha at the PR's current head; None when unreadable."""
    cp = sh(["gh", "api", f"repos/{repo}/pulls/{n}/files", "--paginate", "--slurp"],
            timeout=120)
    if cp.returncode != 0:
        return None
    try:
        data = json.loads(cp.stdout or "[]")
    except json.JSONDecodeError:
        return None
    files = _pages(data)
    return {str(f.get("filename")): str(f.get("sha") or "")
            for f in files if isinstance(f, dict) and f.get("filename")}


def head_matches_blobs(entry_blobs: dict[str, str] | None,
                       pr_blobs: dict[str, str] | None,
                       base_changed: set[str] | None) -> bool | None:
    """True when the PR's current head has the content the group commit measured.

    A file the base branch also changed after the PR branched appears in the queue squash as
    the merge result, not the PR-head blob, so its blob sha is skipped; the changed-file list
    must still match exactly and every other blob sha must match."""
    if entry_blobs is None or pr_blobs is None or base_changed is None:
        return None
    if set(entry_blobs) != set(pr_blobs):
        return False
    # A file the base branch or an earlier group entry changed carries the merge result in
    # the queue commit, not the PR-head blob. A push that changed only such a file cannot be
    # verified from blob shas — fail closed (None) instead of skipping its equality check.
    if set(entry_blobs) & set(base_changed):
        return None
    return all(entry_blobs[name] == pr_blobs[name] for name in entry_blobs)


def blobs_match(entry_blobs: dict[str, str] | None,
                pr_blobs: dict[str, str] | None) -> bool | None:
    """Strict match with no base-side changes (the simple case and legacy callers)."""
    return head_matches_blobs(entry_blobs, pr_blobs, set())


def base_changed_files(repo: str, base_sha: str, pr_head: str) -> set[str] | None:
    """Files changed on the base branch between the PR's merge base and the queue base."""
    if not base_sha or not pr_head:
        return None
    cp = sh(["gh", "api", f"repos/{repo}/compare/{base_sha}...{pr_head}"], timeout=120)
    if cp.returncode != 0:
        return None
    try:
        data = json.loads(cp.stdout or "{}")
    except json.JSONDecodeError:
        return None
    merge_base = str((data.get("merge_base_commit") or {}).get("sha") or "")
    if not merge_base:
        return None
    if merge_base == base_sha:
        return set()
    cp = sh(["gh", "api", f"repos/{repo}/compare/{merge_base}...{base_sha}"], timeout=120)
    if cp.returncode != 0:
        return None
    try:
        diff = json.loads(cp.stdout or "{}")
    except json.JSONDecodeError:
        return None
    files = diff.get("files")
    if not isinstance(files, list):
        return None
    return {str(f.get("filename")) for f in files
            if isinstance(f, dict) and f.get("filename")}


def entry_head_match(repo: str, entry: GroupEntry, pr_head: str,
                     changed: dict[str, str] | None,
                     extra_changed: set[str] | None = None) -> bool | None:
    """Whether the PR's current head still matches the queued content for this entry.

    The entry's own parent is the commit the queue built it on (main plus every earlier entry).
    Comparing the PR's merge base against the entry's parent — not against the run's ref base,
    which for an earlier entry is its own or a later commit — finds exactly the files the PR
    inherited different content for. `extra_changed` adds files modified by EARLIER entries of
    the same group (the squash commit sits on their result, so those blobs are merge results
    too and their sha cannot be compared with the PR head blob)."""
    if not entry.commit or not entry.parent or not pr_head or changed is None:
        return None
    entry_blobs = entry_file_blobs(repo, entry)
    if entry_blobs is None or set(entry_blobs) != set(changed):
        return None if entry_blobs is None else False
    base_changed = base_changed_files(repo, entry.parent, pr_head)
    if base_changed is None:
        return None
    return head_matches_blobs(entry_blobs, changed,
                              base_changed | set(extra_changed or ()))


@dataclass(frozen=True)
class Blame:
    pr: int
    entry: GroupEntry
    state: dict
    current: str
    files: list[str]
    implicated: bool | None
    head_match: bool | None

    @property
    def stale(self) -> bool:
        return self.head_match is not True


def blame_entry(entry: GroupEntry, state: dict, changed: dict[str, str] | None,
                parsed: dict, directory: str | None) -> Blame:
    """Attribute one entry: does its diff touch the failing package, and is its head current?"""
    current = (state.get("headRefOid") or "").lower()
    files = list((changed or {}).keys())
    if directory is not None and changed is not None:
        implicated: bool | None = changed_under(files, directory)
    else:
        implicated = None
    return Blame(entry.pr, entry, state, current, files, implicated, None)


def plan_attribution(entries: tuple[GroupEntry, ...], states: dict[int, dict],
                     changed_by_pr: dict[int, dict[str, str] | None],
                     entry_blobs_by_pr: dict[int, dict[str, str] | None],
                     directory: str | None, *,
                     head_matches: dict[int, bool | None] | None = None
                     ) -> tuple[list[Blame], dict[int, str], int | None]:
    """Blames, per-PR roles and the single culprit PR (None when ambiguous or unknown).

    Roles: culprit (exactly one implicated PR), victim (does not touch the failing directory),
    ambiguous (one of several implicated PRs), unknown (failing package not mapped)."""
    blames: list[Blame] = []
    for entry in entries:
        state = states[entry.pr]
        changed = changed_by_pr.get(entry.pr)
        base = blame_entry(entry, state, changed, {}, directory)
        if head_matches is not None and entry.pr in head_matches:
            head_match = head_matches[entry.pr]
        else:
            head_match = blobs_match(entry_blobs_by_pr.get(entry.pr), changed)
        blames.append(Blame(base.pr, base.entry, base.state, base.current, base.files,
                            base.implicated, head_match))
    hits = [b for b in blames if b.implicated is True]
    culprit_pr = hits[0].pr if len(hits) == 1 else None
    roles: dict[int, str] = {}
    for b in blames:
        if b.pr == culprit_pr:
            roles[b.pr] = "culprit"
        elif b.implicated is False:
            roles[b.pr] = "victim"
        elif b.implicated is True:
            roles[b.pr] = "ambiguous"
        else:
            roles[b.pr] = "unknown"
    return blames, roles, culprit_pr


def label_target(blames: list[Blame], culprit_pr: int | None) -> int | None:
    """The PR allowed a `queue-red` label: the unique culprit, only at a verified current head."""
    if culprit_pr is None:
        return None
    b = next((b for b in blames if b.pr == culprit_pr), None)
    return culprit_pr if b is not None and b.head_match is True else None


def comment_body(run: dict, pr: int, failed_jobs: list[str], parsed: dict, culprit: bool | None,
                 repo: str, measured: str, current: str, *,
                 group_rows: list[dict] | None = None, role: str = "",
                 head_match: bool | None = None, group_source: str = "",
                 dir_name: str = "") -> str:
    """The alarm comment on one PR. `measured` is the queued commit's sha when known; for a
    single-entry legacy caller passing equal measured/current it still reads as current."""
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
    if dir_name:
        lines.append(f"- failing package directory: `{dir_name}`")
    lines.append("")
    legacy_stale = (head_match is None and not group_source and measured and current
                    and measured.lower() != current.lower())
    if head_match is False or legacy_stale:
        lines.append(
            f"This PR's head has changed since the queue built this run (queued commit "
            f"`{measured or '?'}`; the PR head is now `{current}`). The failure cannot be "
            "attributed to the current head, so no `queue-red` is applied and a stale "
            "`queue-red` is removed (the quarantine is per head).")
    elif head_match is None and group_source == "ref-fallback":
        lines.append(
            "The merge group's entries could not be resolved from the queue commit "
            f"(`{group_source}`); this comment is informational, no PR is attributed and no "
            "`queue-red` is applied.")
    elif head_match is None and role == "culprit":
        lines.append(
            "The PR's current head could not be verified against the queued commit; no "
            "`queue-red` label is applied. Check the run and re-queue after confirming the "
            "head.")
    elif role == "culprit" or (culprit is True and head_match is None and not group_source):
        lines.append(f"This PR's diff touches `{dir_name}`, so it is the likely cause. "
                     "The `queue-red` label stops the queue re-enqueueing this head; push a fix "
                     "(a new head removes it) and re-enqueue if the janitor does not.")
    elif role == "victim" or culprit is False:
        lines.append(f"This PR's diff does not touch `{dir_name}`; the failure comes "
                     "from another entry in this merge group. You will be re-enqueued once the "
                     "culprit is fixed.")
    elif role == "ambiguous":
        lines.append(f"More than one entry in this merge group touches `{dir_name}`; no single "
                     "PR is attributed and no `queue-red` label is applied. The blame table "
                     "below lists each entry.")
    else:
        lines.append("The failing package could not be mapped to a directory, so no PR is "
                     "attributed. Fix the failing test where it lives.")
    if group_rows:
        lines += ["", f"Batch entries (oldest first; resolved via `{group_source}`):", ""]
        for row in group_rows:
            state = ("head current" if row.get("head_match") is True else
                     "head changed" if row.get("head_match") is False else "head unverified")
            if row.get("implicated") is True:
                why = f"touches `{dir_name}`"
            elif row.get("implicated") is False:
                why = f"does not touch `{dir_name}`"
            else:
                why = "not attributable"
            lines.append(f"- #{row['pr']} — {why}; {state}")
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
ENQUEUE_TOKEN_ENV = "ENQUEUE_TOKEN"
WORKFLOW_TOKEN_ENVS = ("GH_TOKEN", "GITHUB_TOKEN")
TOKEN_REFUSAL_REASON = (
    "GitHub starts no workflow runs for merge_group events caused by GITHUB_TOKEN"
)


def enqueue_token() -> str:
    """The GitHub App token for the enqueue mutation, checked before it is used (#4643).

    GitHub starts no workflow runs for `merge_group` events caused by a workflow's own
    GITHUB_TOKEN, so the enqueue must be an App action. A missing App token (ENQUEUE_TOKEN) is
    refused without falling back to the workflow token, and the workflow's own token passed in
    its place is refused, naming the token and the reason.
    """
    app = (os.environ.get(ENQUEUE_TOKEN_ENV) or "").strip()
    if not app:
        raise RuntimeError(
            f"refusing to enqueue: the App token is missing ({ENQUEUE_TOKEN_ENV} is unset or "
            "empty); the workflow's own token (GH_TOKEN/GITHUB_TOKEN) is not used instead "
            f"because {TOKEN_REFUSAL_REASON}"
        )
    own = [name for name in WORKFLOW_TOKEN_ENVS
           if (os.environ.get(name) or "").strip() == app]
    if own:
        raise RuntimeError(
            f"refusing to enqueue with the workflow's own token: {ENQUEUE_TOKEN_ENV} equals "
            f"{'/'.join(own)} (secrets.GITHUB_TOKEN), not a GitHub App token; "
            f"{TOKEN_REFUSAL_REASON}"
        )
    return app


def enqueue(repo: str, n: int) -> dict:
    """Enqueue PR <n> with the GitHub App token; every other call stays on the workflow token."""
    token = enqueue_token()
    node = gh_json(["pr", "view", str(n), "-R", repo, "--json", "id"]).get("id")
    if not node:
        raise RuntimeError("the PR node id is unreadable")
    env = dict(os.environ)
    env["GH_TOKEN"] = token
    return gh_json(["api", "graphql", "-f", f"query={ENQUEUE_Q}", "-F", f"id={node}"],
                   env=env)


HOLD_GUARD = "the `hold` label is set"


def enqueue_guards(state: dict, pr: int, enqueued: str, current: str) -> list[str]:
    """Why the same head may NOT be enqueued after a green infra re-run (empty list = allowed).

    An enqueue is a write to the merge queue, so it carries the same shape guards a push does:
    the PR must be open, same-repo, on its `issue/<n>-*` head, still at the head that passed, and
    without the `hold` label.
    """
    reasons: list[str] = []
    if (state.get("state") or "").upper() != "OPEN":
        reasons.append("the PR is not open")
    if state.get("isCrossRepository"):
        reasons.append("the PR head is a fork")
    ref = state.get("headRefName") or ""
    if not ISSUE_BRANCH.match(ref):
        reasons.append(f"the head {ref!r} is not an issue/<n>-* branch")
    if enqueued and current and enqueued.lower() != current.lower():
        reasons.append(f"the head moved ({enqueued} -> {current})")
    try:
        if is_held(state):
            reasons.append(HOLD_GUARD)
    except RuntimeError as exc:
        reasons.append(str(exc))
    return reasons


def infra_failed(args, run: dict, pr: int, state: dict, stale: bool, replayed: bool,
                 handled: bool, step: str, reason: str, *,
                 head_match: bool | None = None, group_size: int = 1) -> int:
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
        elif group_size == 1 and head_match is True:
            print(f"--- PR #{pr} (dry run): infra re-run still red; would switch to queue-red ---")
        else:
            print(f"--- PR #{pr} (dry run): infra re-run still red; would NOT label queue-red "
                  f"(group_size={group_size}, head_verified={head_match is True}) ---")
        return 0
    if not replayed:
        ok, err = add_label(args.repo, pr, INFRA_LABEL, "1D76DB",
                            "infrastructure flake; one automatic re-run is in flight")
        if not ok:
            print(f"PR #{pr}: could not apply {INFRA_LABEL}: {err}", file=sys.stderr)
        cp = sh(["gh", "run", "rerun", str(rid), "-R", args.repo, "--failed"], timeout=180)
        if cp.returncode != 0:
            detail = cp.stderr.strip()[:240] or "no stderr"
            if group_size == 1 and head_match is True:
                add_label(args.repo, pr, "queue-red", "B60205",
                          "merge-group build failed at this head; not re-enqueued")
                print(f"PR #{pr}: the infra re-run was refused ({detail}); queue-red applied. "
                      "The token may lack actions:write — re-run by hand.", file=sys.stderr)
            else:
                print(f"PR #{pr}: the infra re-run was refused ({detail}); no queue-red applied "
                      f"(group_size={group_size}, head_verified={head_match is True}). "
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
    # A batched group or an unverified head is never labelled: the red cannot be pinned to one PR.
    drop_label(args.repo, pr, INFRA_LABEL)
    if group_size != 1 or head_match is not True:
        why = (f"the run was a batch of {group_size} entries" if group_size != 1
               else "the queued head could not be verified against the PR's current head")
        body = (INFRA_DONE.format(run=rid).strip() + "\n"
                f"**Infra re-run still red.** Run {rid} failed again at `{step or '?'}`; {why}, "
                "so no `queue-red` label is applied. Investigate the run.")
        if args.dry_run:
            print(body)
        else:
            sh(["gh", "pr", "comment", str(pr), "-R", args.repo, "--body-file", "-"], stdin=body)
        print(f"PR #{pr}: infra re-run still red; not labelled ({why})")
        return 0
    add_label(args.repo, pr, "queue-red", "B60205",
              "merge-group build failed at this head; not re-enqueued")
    body = (INFRA_DONE.format(run=rid).strip() + "\n"
            f"**Infra re-run still red.** Run {rid} failed again at `{step or '?'}`; this now "
            "needs a fix commit. `queue-red` applied; not enqueued.")
    sh(["gh", "pr", "comment", str(pr), "-R", args.repo, "--body-file", "-"], stdin=body)
    print(f"PR #{pr}: infra re-run still red; queue-red applied")
    return 0


def infra_green(args, run: dict, pr: int, state: dict, enqueued: str, current: str, *,
                head_match: bool | None = None, group_size: int = 1) -> int:
    """The green re-run path: clear queue-infra and enqueue the same head exactly once."""
    rid = run["databaseId"]
    guards = enqueue_guards(state, pr, enqueued, current)
    if group_size != 1:
        guards.append(f"the run was a batch of {group_size} entries; re-enqueueing one PR is "
                      "not safe")
    if head_match is not True:
        guards.append("the queued head could not be verified against the PR's current head")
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
               + "; ".join(guards) + ".")
        if HOLD_GUARD not in guards:
            msg += " The next push's run will queue it."
    else:
        try:
            refuse_if_held(gh_json(["pr", "view", str(pr), "-R", args.repo, "--json", "labels"]))
            enqueue(args.repo, pr)
            msg = "Infra re-run is green; the same head was re-enqueued once."
        except Held as exc:
            msg = f"Infra re-run is green, but this head was not re-enqueued: {exc}."
        except RuntimeError as exc:
            msg = (f"Infra re-run is green, but the enqueue failed: {exc}. "
                   "Re-enqueue by hand (a missing App token or one without contents/pull-requests "
                   "write cannot enqueue).")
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
    ref_pr = int(m.group("n"))
    base_sha = m.group("sha")
    base_branch = m.group("base")
    head_sha = run.get("headSha") or ""
    if conclusion == "success" and attempt <= 1:
        # An ordinary green queue build: nothing to do, and no extra gh reads.
        print(f"run {args.run}: green (attempt {attempt}); no pending infra action")
        return 0
    group = resolve_group(args.repo, ref_pr, base_sha, head_sha, base_branch=base_branch)

    states: dict[int, dict] = {}
    unreadable: list[tuple[int, str]] = []
    for entry in group.entries:
        try:
            states[entry.pr] = pr_state(args.repo, entry.pr)
        except RuntimeError as exc:
            unreadable.append((entry.pr, str(exc)))
    if unreadable and len(group.entries) > 1:
        print(f"run {args.run}: could not read group member(s) {[p for p, _ in unreadable]}; "
              "collapsing to the ref PR only (no attribution)", file=sys.stderr)
        group = Group((GroupEntry(ref_pr),), "ref-fallback", base_sha)
        states = {}
        try:
            states[ref_pr] = pr_state(args.repo, ref_pr)
        except RuntimeError as exc:
            unreadable = [(ref_pr, str(exc))]
        else:
            unreadable = []
    if not states or any(entry.pr not in states for entry in group.entries):
        detail = unreadable[0][1] if unreadable else "no PR state"
        print(f"PR #{ref_pr}: cannot read the PR ({detail}); nothing is labelled or posted",
              file=sys.stderr)
        return 1
    ref_entry = next((e for e in group.entries if e.pr == ref_pr), group.entries[-1])
    ref_state = states[ref_entry.pr]
    ref_current = (ref_state.get("headRefOid") or "").lower()
    if not ref_current:
        print(f"PR #{ref_entry.pr}: the PR's head is unreadable; nothing is labelled or posted",
              file=sys.stderr)
        return 1
    if conclusion == "success":
        # A green run only matters when it is a re-run of an infra failure.
        bodies = comment_bodies(ref_state)
        replay = has_marker(bodies, INFRA_REPLAY.format(run=args.run))
        if not replay or has_marker(bodies, INFRA_DONE.format(run=args.run)):
            print(f"run {args.run}: green (attempt {attempt}); no pending infra action")
            return 0
        ref_changed = pr_file_blobs(args.repo, ref_entry.pr)
        ref_head_match = entry_head_match(args.repo, ref_entry, ref_current, ref_changed)
        return infra_green(args, run, ref_entry.pr, ref_state, ref_current, ref_current,
                           head_match=ref_head_match, group_size=len(group.entries))

    ref_changed = pr_file_blobs(args.repo, ref_entry.pr)
    ref_head_match = entry_head_match(args.repo, ref_entry, ref_current, ref_changed)
    ref_stale = ref_head_match is False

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
        # green re-run's own workflow_run event re-enqueue the same head (single-entry groups
        # only; a batch is never re-enqueued one PR at a time).
        bodies = comment_bodies(ref_state)
        replayed = attempt > 1 or has_marker(bodies, INFRA_REPLAY.format(run=args.run))
        handled = has_marker(bodies, INFRA_DONE.format(run=args.run))
        return infra_failed(args, run, ref_entry.pr, ref_state, ref_stale, replayed, handled,
                            infra_step, infra_reason, head_match=ref_head_match,
                            group_size=len(group.entries))
    parsed = parse_failed(log)
    directory: str | None = None
    if parsed.get("crate"):
        directory = crate_dirs(Path.cwd()).get(parsed["crate"])
        if directory is not None:
            parsed["dir"] = directory

    changed_by_pr = {e.pr: pr_file_blobs(args.repo, e.pr) for e in group.entries}
    head_matches: dict[int, bool | None] = {}
    earlier_changed: set[str] = set()
    for e in group.entries:
        changed = changed_by_pr.get(e.pr)
        head_matches[e.pr] = entry_head_match(
            args.repo, e, (states[e.pr].get("headRefOid") or "").lower(),
            changed, extra_changed=earlier_changed)
        if changed:
            earlier_changed |= set(changed)
    blames, roles, culprit_pr = plan_attribution(
        group.entries, states, changed_by_pr, {}, directory, head_matches=head_matches)
    allowed_label = label_target(blames, culprit_pr)
    group_rows = [] if len(blames) > 1 else None
    if group_rows is not None:
        for b in blames:
            group_rows.append({"pr": b.pr, "implicated": b.implicated,
                               "head_match": b.head_match})

    marker = MARKER.format(head=head_sha).strip()
    for b in blames:
        role = roles[b.pr]
        pr = b.pr
        state = b.state
        measured = b.entry.commit or base_sha
        culprit_flag = b.implicated
        body = comment_body(run, pr, failed_jobs, parsed, culprit_flag, args.repo,
                            measured, b.current, group_rows=group_rows, role=role,
                            head_match=b.head_match, group_source=group.source,
                            dir_name=directory or "")
        posted = False
        if has_marker(comment_bodies(state), marker):
            print(f"PR #{pr}: already alarmed for this head")
        elif args.dry_run:
            print(f"--- PR #{pr} comment (dry run) ---\n{body}")
            posted = True
        else:
            cp = sh(["gh", "pr", "comment", str(pr), "-R", args.repo, "--body-file", "-"],
                    stdin=body)
            if cp.returncode != 0:
                print(f"PR #{pr}: comment failed: {cp.stderr.strip()[:200]}", file=sys.stderr)
                return 1
            print(f"PR #{pr}: alarm comment posted")
            posted = True

        # The quarantine is per head (#1421): clear a stale label, label only the one current
        # implicated PR. An unverified head is fail-closed (no label, no removal).
        if b.head_match is False:
            if "queue-red" in label_names(state):
                if args.dry_run:
                    print(f"PR #{pr}: would remove queue-red (the queued commit does not match "
                          "the current head)")
                else:
                    cp = sh(["gh", "pr", "edit", str(pr), "-R", args.repo,
                             "--remove-label", "queue-red"])
                    print(f"PR #{pr}: queue-red removed"
                          if cp.returncode == 0
                          else f"PR #{pr}: queue-red removal failed: {cp.stderr.strip()[:200]}")
            else:
                print(f"PR #{pr}: no queue-red label to clear (head changed since the queued "
                      "commit)")
        elif role == "culprit" and b.pr == allowed_label and not args.dry_run:
            sh(["gh", "label", "create", "queue-red", "-R", args.repo, "--color", "B60205",
                "--description", "merge-group build failed at this head; not re-enqueued until "
                "a fix"], timeout=60)
            cp = sh(["gh", "pr", "edit", str(pr), "-R", args.repo, "--add-label", "queue-red"])
            if cp.returncode == 0:
                print(f"PR #{pr}: queue-red applied")
            else:
                print(f"PR #{pr}: queue-red failed: {cp.stderr.strip()[:200]}",
                      file=sys.stderr)
        elif role == "culprit":
            print(f"PR #{pr}: not labelled queue-red (queued head could not be verified)")

        if not posted:
            continue
        issue = None
        hit = CLOSES_RE.search(state.get("body") or "")
        if hit:
            issue = int(hit.group("n"))
            if has_marker(issue_comment_bodies(args.repo, issue), marker):
                print(f"issue #{issue}: already alarmed for this head")
            elif args.dry_run:
                print(f"--- issue #{issue} comment (dry run) ---\n"
                      f"{issue_body(run, pr, parsed, args.repo)}")
            else:
                cp = sh(["gh", "issue", "comment", str(issue), "-R", args.repo,
                         "--body-file", "-"],
                        stdin=issue_body(run, pr, parsed, args.repo))
                print(f"issue #{issue}: " + ("alarm comment posted" if cp.returncode == 0
                                             else f"comment failed: {cp.stderr.strip()[:200]}"))
        else:
            print(f"PR #{pr}: no closing issue reference; issue comment skipped")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
