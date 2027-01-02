#!/usr/bin/env python3
"""PreToolUse hook: deny `gh pr create` in conveyor unless it is an issue, project or tranche PR.

The delivery protocol (docs/plans/03-DELIVERY.md § The PR — exactly one) says: the PR head is
`issue/<n>-<slug>` and the body carries `Closes #<n>`. Measured 2026-11-11: PR #35/#36 were opened
from `lane/*` with no issue and no closing reference — two PRs and two CI runs for one commit, and
the queue could not see the work.

A project has one PR (owner decision of 2026-12-31, ADR 0044): `project/<KEY>` -> its tranche. The
body lists every work package by its full `wp:<uuid>` with its scenarios; `scripts/ci/branch_model.py`
judges that list in CI, not this hook. A work package lands on the project branch as commits, or
from a `wp/<project-key>-<wp8>-<slug>` branch merged into it without a PR. So a new PR from a `wp/`
head is always refused (`package_pr_retired`); the ones opened before the change finish without
passing here. A task issue (`task` label) never owns a PR. The legacy `issue/<n>-<slug>` head keeps
its rules for grandfathered in-flight work.

DENIED in this repo:
  * a head branch that is not `issue/<n>-<slug>`, `project/<KEY>` or `tranche/<n>-<slug>`,
  * a body with no `Closes`/`Fixes`/`Resolves #<n>`,
  * a body that does not carry the four delivery-contract headings `scripts/ci/pr_contract.py`
    reads — `User story`, `Acceptance criteria` (or `Parts and acceptance criteria`),
    `Definition of ready`, `Definition of done`,
  * a task issue owning a PR (`task_pr_forbidden`), and a `wp/` head (`package_pr_retired`).

ADR 0044 (`docs/decisions/0044-hierarchical-branch-merge-ci.md`) layers the branch hierarchy on
top from 2026-12-27: `main` <- `tranche/<n>-<slug>` <- `project/<KEY>` <- package work. A
`project/<KEY>` PR targets a `tranche/<n>-<slug>` branch and carries `Rolls-up: project <KEY>`; a `tranche/<n>-<slug>` roll-up
targets `main` and carries `Rolls-up: tranche <n>`; a `task/...` branch and any wrong base are
refused (`wrong_base`, `task_branch_forbidden`, `rollup_marker_missing`). The legacy
`issue/<n>-<slug>` head still targets `main`.

A second open PR of a project is refused `duplicate_work_package_pr` before it is opened. A
`project/<KEY>` or `wp/<KEY>-...` head names its project through the branch; a transitional `issue/<anchor>-<slug>`
head names it through the anchor issue's project-key label (`<KEY>` or `project:<KEY>`). The
open-PR list is `gh pr list --state open` (10 s timeout, fail open) or the `CONVEYOR_PR_OPEN_PRS_JSON`
test pin; `CONVEYOR_PR_ISSUES_JSON` alone runs the hook offline with an empty open-PR list.

An urgent repair is the exception (`scripts/ci/pr_route.py`): `issue/<n>-<slug>` to main with
`Urgent-fix: <reason>` in the body and in issue <n>, a `## Undo` section and the lines `Made-by:` and `Urgent-review:`. It
does not wait for the project PR. This hook checks the text and logs it in `~/.claude/urgent-fix-audit.log`
(`URGENT_FIX_AUDIT_LOG`); whether the reviewer agreed at the head, and is not the maker, is judged in CI.
Nothing checks that the stated sessions are true.

The heading rule is measured 2026-12-12: seven PRs (#2332, #2349, #2350, #2351, #2355, #2366,
#2370) red on `pr-contract` for a body missing those sections while the advisory PR template
carried them. The required `checks` context still owns the deeper rules (story text, Gherkin
`@verify` binding, INVEST evidence, DoD rows); this hook only refuses the missing heading before
the PR is opened. `gh pr edit` is checked the same way when the command supplies a body; an edit
that only changes labels or the title is not.

There is no admission cap at PR creation: the WIP cap is checked at claim time
(`python3 scripts/ci/board.py --claim-check <n>`), not here. The cap #1111/#1113 added was removed
by the owner's decision of 2026-12-01 and re-introduced at claim time by the owner's direction of
2026-12-07 (four active lanes, audited `--override-reason`); this hook's admission rule is the
branch shape and the closing line. A count read at create time cannot see whether the queue is
healthy, and the cap failed open under races.

ALLOWED: everything else, including PRs in other repos (`-R`), and `--body-file -` (stdin), which
this hook cannot read without consuming it — fail open, and the protocol still requires the line.

FAILS OPEN on anything it cannot resolve: an unparseable command, a detached HEAD, an unreadable
body file, a git error. A wrong deny blocks PR creation for every session in this repo.
`CONVEYOR_PR_GATE=off` is the one human override: it disables this hook for that command, so an
operator can open a PR whose body the parser cannot read. It is documented, explicit and never
set by the hook itself.

Tested by `.claude/hooks/tests/test-guards.py` through the same JSON payload the harness sends.
"""

from __future__ import annotations

import datetime as dt
import json
import os
import re
import shlex
import subprocess
import sys
from typing import NoReturn

REPO = "nonagenticai/conveyor"
HEAD_RE = re.compile(r"^issue/[0-9]+-.+")
# The work-package head shape of ADR 0043: `wp/<project-key>-<wp8>-<slug>` where wp8 is the
# last 8 hex characters (`short_id` there) of the WBS work_package node UUID. Mirrors
# `scripts/ci/work_package_lineage.py:WP_BRANCH_RE` (the canonical parser).
WP_HEAD_RE = re.compile(
    r"^wp/(?P<project>[A-Za-z0-9][A-Za-z0-9._-]*)-(?P<wp8>[0-9a-f]{8})-(?P<slug>[a-z0-9][a-z0-9-]*)$"
)
# The ADR 0044 hierarchy shapes (mirrors scripts/ci/branch_model.py:parse_branch).
# Brings main into its tranche; CI proves with `scripts/ci/sync_main.py` that it carries nothing else.
SYNC_HEAD_RE = re.compile(r"^sync/(?P<number>\d+)-main$")
PROJECT_HEAD_RE = re.compile(r"^project/(?P<key>[A-Za-z0-9][A-Za-z0-9._-]*)$")
TRANCHE_HEAD_RE = re.compile(r"^tranche/(?P<number>\d+)-(?P<slug>[a-z0-9][a-z0-9-]*)$")
TASK_HEAD_RE = re.compile(r"^tasks?/")
ROLLUP_RE = re.compile(
    r"(?im)^\s*rolls-up:\s*(?P<kind>project|tranche)\s+(?P<value>[A-Za-z0-9._-]+)\s*$"
)
DEFAULT_BASE = "main"
# The documented test/emergency pin for the issue-label lookup: a JSON object mapping the issue
# number (string) to `{"labels": [...], "state": "OPEN"}`. Set, the hook never calls `gh`.
ISSUES_PIN_ENV = "CONVEYOR_PR_ISSUES_JSON"
# The documented test pin for the open-PR lookup (owner direction 2026-12-28, one project = one
# PR): a JSON array of open PRs `[{"number": N, "head_ref": "project/<KEY>", ...}]` (or objects
# in `gh pr list` shape with `headRefName`). When only `CONVEYOR_PR_ISSUES_JSON` is set (the
# offline hook-test pin) the open-PR list is read as empty so the suite never calls `gh`.
OPEN_PRS_PIN_ENV = "CONVEYOR_PR_OPEN_PRS_JSON"
CLOSES_RE = re.compile(r"(?i)\b(?:closes|fixes|resolves)\s*:?\s*#\d+\b")
# Every issue the body CLOSES, captured. A consolidation lane closes several issues legitimately
# (measured: PR #3266 closes six), so the declared unit is a SET, not the first match.
CLOSES_NUM_RE = re.compile(r"(?i)\b(?:closes|fixes|resolves)\s*:?\s*#(\d+)\b")

# A lane's claim commit, written by `claim-before-branch.py`'s protocol:
# `claim: conveyor#<n> <slug> (nonce <uuid>)`. It is the one artifact in a branch's history that
# DECLARES a unit, which is what makes it the signal for "this branch carries another unit".
#
# Measured 2026-12-22: PR #3357 (head `issue/3352-bash32-test-fixes`, body `Closes #3352`) carried
# unit #3318's three commits — 381 insertions across 10 files, including its claim commit — and
# every guard passed it, because this hook and the global `block-duplicate-pr.py` both read the
# PR's DECLARED identity (head shape, the closing line, file overlap) and neither ran `git log`
# over the commits the branch actually carries.
#
# Why the claim and not "any commit mentioning #<n>": measured on `origin/main`, 643 of 767 merged
# subjects (83.8%) name a DIFFERENT `#N` than their own PR, because the issue number and the PR
# number differ on almost every commit and cross-references are normal. A mention rule would
# refuse nearly every legitimate PR. The claim is precise and machine-written; a second, different
# claim is proof of a second unit.
CLAIM_RE = re.compile(r"^claim:\s*conveyor#(\d+)\b", re.IGNORECASE)

# The body sections `scripts/ci/pr_contract.py` reads, with the spellings it looks for. The
# heading is canonicalised exactly as `scripts/ci/issue_contract.py:canonical_heading` does
# (lowercase, a descriptive suffix after a whitespace separator dropped), so
# `## Definition of ready — INVEST` counts the same as `## Definition of ready`. The Gherkin
# section has two accepted names: the PR template's `Acceptance criteria` and the unit issue's
# `Parts and acceptance criteria`.
SECTION_RE = re.compile(r"^(#{2,3})\s+(.*?)\s*#*\s*$")
HEADING_SEPARATOR_RE = re.compile(r"\s+(?:[(\[—–\-:/])")
REQUIRED_SECTIONS: tuple[tuple[str, tuple[str, ...]], ...] = (
    ("User story", ("user story",)),
    ("Acceptance criteria", ("acceptance criteria", "parts and acceptance criteria")),
    ("Definition of ready", ("definition of ready",)),
    ("Definition of done", ("definition of done",)),
)


def canonical_heading(text: str) -> str:
    """The heading without a descriptive suffix, lowercased (the issue contract's rule)."""
    text = text.strip().lower()
    match = HEADING_SEPARATOR_RE.search(text)
    return text[: match.start()].strip() if match else text


def missing_sections(body: str) -> list[str]:
    """The delivery-contract headings the body does not carry, in the template's order."""
    found = {
        canonical_heading(match.group(2))
        for line in body.splitlines()
        if (match := SECTION_RE.match(line))
    }
    return [
        label for label, names in REQUIRED_SECTIONS if not found.intersection(names)
    ]


def allow() -> NoReturn:
    sys.exit(0)


def deny(reason: str) -> NoReturn:
    print(
        json.dumps(
            {
                "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "permissionDecision": "deny",
                    "permissionDecisionReason": reason,
                }
            }
        )
    )
    sys.exit(0)


WRAPPERS = {"env", "command", "exec", "nohup", "time", "nice", "sudo", "caffeinate"}

# A heredoc BODY is data: writing a document that mentions a PR command must not be denied.
HEREDOC = re.compile(r"<<-?\s*(['\"]?)([A-Za-z_][A-Za-z0-9_]*)\1")


def strip_heredocs(command: str) -> str:
    lines = command.split("\n")
    kept: list[str] = []
    i = 0
    while i < len(lines):
        line = lines[i]
        kept.append(line)
        match = HEREDOC.search(line)
        if match:
            delim = match.group(2)
            i += 1
            while i < len(lines) and lines[i].strip() != delim:
                i += 1
        i += 1
    return "\n".join(kept)


def split_simple(command: str) -> list[str]:
    parts: list[str] = []
    buf: list[str] = []
    quote: str | None = None
    i = 0
    while i < len(command):
        ch = command[i]
        if quote:
            buf.append(ch)
            if ch == "\\" and quote == '"':
                i += 1
                if i < len(command):
                    buf.append(command[i])
            elif ch == quote:
                quote = None
        elif ch in "'\"":
            quote = ch
            buf.append(ch)
        elif command.startswith("&&", i) or command.startswith("||", i):
            parts.append("".join(buf))
            buf = []
            i += 2
            continue
        elif ch == "(" and i > 0 and command[i - 1] == "$":
            # `$(` opens a command substitution, not a new simple command. Splitting on it
            # would expose the substituted command word and defeat the `--help` exemption
            # the substitution scan governs. (conveyor#3318)
            buf.append(ch)
        elif ch in ";|&()\n":
            parts.append("".join(buf))
            buf = []
            i += 1
            continue
        else:
            buf.append(ch)
        i += 1
    if quote:
        raise ValueError("unbalanced quote")
    parts.append("".join(buf))
    return [p.strip() for p in parts if p.strip()]


def tokens_of(part: str) -> list[str] | None:
    try:
        return shlex.split(part, comments=True, posix=True)
    except ValueError:
        return None


def strip_wrappers(tokens: list[str]) -> list[str]:
    i = 0
    while i < len(tokens):
        tok = tokens[i]
        if "=" in tok and tok.split("=", 1)[0].isidentifier():
            i += 1
            continue
        if tok in WRAPPERS:
            i += 1
            continue
        break
    return tokens[i:]


def _git(args: list[str], cwd: str) -> list[str] | None:
    try:
        out = subprocess.run(
            ["git", "-C", cwd, *args], capture_output=True, text=True, timeout=3, check=False
        )
    except (OSError, subprocess.SubprocessError):
        return None
    if out.returncode != 0:
        return None
    return out.stdout.splitlines()


def _repo_common_root(here: str) -> str | None:
    lines = _git(["rev-parse", "--git-common-dir"], here)
    if not lines:
        return None
    common = lines[0].strip()
    if not os.path.isabs(common):
        common = os.path.join(here, common)
    return os.path.dirname(os.path.realpath(common))


def _shell_command_flag(tokens: list[str]) -> int | None:
    """The index of `-c` even when clustered (`-lc`, `-ec`); None when the shell has no -c."""
    for i, tok in enumerate(tokens[1:], start=1):
        if tok.startswith("--"):
            continue
        if tok.startswith("-") and "c" in tok[1:]:
            return i
    return None


def _flag(tokens: list[str], *names: str) -> str | None:
    for i, tok in enumerate(tokens):
        for name in names:
            if tok == name:
                return tokens[i + 1] if i + 1 < len(tokens) else None
            if tok.startswith(name + "="):
                return tok.split("=", 1)[1]
    return None


def _pr_create(tokens: list[str]) -> bool:
    """`gh` must be the COMMAND WORD (or an absolute path ending in /gh), not a quoted mention."""
    if not tokens or not (tokens[0] == "gh" or tokens[0].endswith("/gh")):
        return False
    rest = tokens[1:]
    return len(rest) >= 2 and rest[0] == "pr" and rest[1] == "create"


def _pr_create_rest(tokens: list[str]) -> bool:
    """Whether this simple command creates a pull request through the REST API.

    `gh api -X POST repos/OWNER/REPO/pulls …` and its `curl` equivalent create a pull request
    without the `gh pr create` shape the token scan recognises, so they used to sail through
    every PR-creation guard (conveyor#3256).

    The scope stops at that shape and at this repository: a read, a POST to any other endpoint,
    or another repository's `pulls` collection is not this guard's subject. An explicit POST
    method is required — `curl -d …` without `-X POST` is not recognised. Building a general
    command interpreter is a different unit.
    """
    if not tokens:
        return False
    word = tokens[0]
    if word not in ("gh", "curl") and not (word.endswith("/gh") or word.endswith("/curl")):
        return False
    rest = tokens[1:]
    posted = False
    prev = None
    for tok in rest:
        if prev in ("-X", "--request") and tok.upper() == "POST":
            posted = True
        elif tok in ("-XPOST", "--request=POST"):
            posted = True
        prev = tok
    if not posted:
        return False
    for tok in rest:
        match = re.search(r"repos/([^/\s]+)/([^/\s]+)/pulls/?$", tok.rstrip("/"))
        if match and f"{match.group(1)}/{match.group(2)}".lower() == REPO.lower():
            return True
    return False


def _pr_edit(tokens: list[str]) -> bool:
    """`gh pr edit` — the body rule applies only when the command supplies a body."""
    if not tokens or not (tokens[0] == "gh" or tokens[0].endswith("/gh")):
        return False
    rest = tokens[1:]
    return len(rest) >= 2 and rest[0] == "pr" and rest[1] == "edit"


def _has_unquoted_expansion(part: str) -> bool:
    """Whether a simple command runs a `$` or a backtick outside single quotes.

    `shlex` discards the quoting, so a literal backtick in `--body 'a ``` code ``` block'` is
    indistinguishable from a command substitution in the token. Scanning the raw part keeps
    both rules true: a body in single quotes is read (and judged), while `-b "$(cat body.md)"`
    and `-b "$BODY"` still fail open.
    """
    quote: str | None = None
    i = 0
    while i < len(part):
        ch = part[i]
        if quote == "'":
            if ch == "'":
                quote = None
        elif quote == '"':
            if ch == "\\":
                i += 1
            elif ch == '"':
                quote = None
            elif ch in "$`":
                return True
        else:
            if ch in "'\"":
                quote = ch
            elif ch in "$`":
                return True
        i += 1
    return False


def _body_from_flags(
    tokens: list[str], raw: str, current: str | None, cwd: str, *, create: bool
) -> tuple[bool, str | None, str | None]:
    """(supplied, body, fail-open reason) for a `gh pr create`/`gh pr edit` command.

    `supplied` is False for an edit that names no body flag (a label or title edit). A create
    with no body flag supplies the empty body and is judged like any other. A reason means the
    hook cannot read the body and must allow.
    """
    if create and ("--fill" in tokens or "-f" in tokens):
        return True, None, "a filled body cannot be read by the hook"
    body = _flag(tokens, "-b", "--body")
    if body is not None and _has_unquoted_expansion(raw):
        return True, None, "a shell-expanded body cannot be read by the hook"
    if body is not None:
        return True, body, None
    body_file = _flag(tokens, "-F", "--body-file")
    if body_file is None:
        return (True, "", None) if create else (False, None, None)
    if body_file == "-":
        return True, None, "body on stdin cannot be read without consuming it"
    path = body_file if os.path.isabs(body_file) else os.path.join(current or cwd, body_file)
    try:
        with open(path, encoding="utf-8") as fh:
            return True, fh.read(), None
    except OSError:
        return True, None, "body file cannot be read"


def _section_denial(body: str) -> str | None:
    """The refusal naming every delivery-contract heading the body is missing, or None."""
    missing = missing_sections(body)
    if not missing:
        return None
    named = ", ".join(f"`{label}`" for label in missing)
    return (
        f"PR denied: the body is missing the delivery-contract heading(s) {named}.\n"
        "The body carries the linked issue's four artefacts — the story, the Gherkin "
        "acceptance, the INVEST ready table and the per-scenario done table — which "
        "`scripts/ci/pr_contract.py` reads.\n"
        "Copy those sections from the issue and the advisory PR template.\n"
        "A human override is `CONVEYOR_PR_GATE=off`.\n"
        "Protocol: docs/plans/03-DELIVERY.md § Issue content contract.\n"
        "Full catalog: the `conveyor-refusals` skill."
    )


def _base_of(tokens: list[str]) -> str:
    """The PR base from `-B`/`--base`, else the repository default branch (`main`)."""
    return _flag(tokens, "-B", "--base") or DEFAULT_BASE


def _rollup_marker(body: str) -> tuple[str, str] | None:
    """(kind, value) of a `Rolls-up: project <KEY>` / `Rolls-up: tranche <n>` line, or None."""
    match = ROLLUP_RE.search(body or "")
    if not match:
        return None
    return match.group("kind").lower(), match.group("value")


def _wrong_base_denial(head: str, base: str, expected: str) -> str:
    return (
        f"PR denied: head `{head}` must target `{expected}`, not `{base}` (`wrong_base`).\n"
        "ADR 0044 hierarchy: project/<KEY> -> tranche/<n>-<slug>; tranche/<n>-<slug> -> main; "
        "legacy issue/<n>-<slug> -> main.\n"
        "Protocol: docs/plans/03-DELIVERY.md § Integration branch policy.\n"
        "Full catalog: the `conveyor-refusals` skill."
    )


def _rollup_marker_denial(head: str, kind: str, value: str) -> str:
    return (
        f"PR denied: head `{head}` is a {kind} roll-up and its body must carry "
        f"`Rolls-up: {kind} {value}` (`rollup_marker_missing`).\n"
        "A roll-up PR is not a unit PR: it carries no `Closes #<unit>`, only its "
        "`Rolls-up:` marker.\n"
        "Protocol: docs/plans/03-DELIVERY.md § Integration branch policy.\n"
        "Full catalog: the `conveyor-refusals` skill."
    )


def _hierarchy_denial(head: str, base: str, body: str) -> str | None:
    """The ADR 0044 target/marker refusal for a head/base pair, or None when it is valid."""
    if TASK_HEAD_RE.match(head):
        return (
            f"PR denied: `{head}` is a task branch (`task_branch_forbidden`).\n"
            "A task is a commit on its work package's branch (or a nested task issue closed by "
            "the project PR); it never owns a branch or PR.\n"
            "Protocol: docs/plans/03-DELIVERY.md § Integration branch policy.\n"
            "Full catalog: the `conveyor-refusals` skill."
        )
    wp = WP_HEAD_RE.match(head)
    if wp is not None:
        project = f"project/{wp.group('project')}"
        return (
            f"PR denied: a work package has no PR of its own (`package_pr_retired`); `{head}` goes "
            f"into `{project}` without one.\n"
            f"Merge it there (`git fetch origin && git switch {project} && git merge {head} && "
            f"git push origin {project}`) and list the package by its full `wp:<uuid>`, with its "
            f"scenarios, in the one PR of the project: `{project}` -> `tranche/<n>-<slug>`.\n"
            "Protocol: docs/plans/03-DELIVERY.md § The PR — exactly one.\n"
            "Full catalog: the `conveyor-refusals` skill."
        )
    project = PROJECT_HEAD_RE.match(head)
    if project is not None:
        if not TRANCHE_HEAD_RE.match(base):
            return _wrong_base_denial(head, base, "tranche/<n>-<slug>")
        key = project.group("key")
        marker = _rollup_marker(body)
        if marker is None or marker[0] != "project" or marker[1] != key:
            return _rollup_marker_denial(head, "project", key)
        return None
    tranche = TRANCHE_HEAD_RE.match(head)
    if tranche is not None:
        if base != DEFAULT_BASE:
            return _wrong_base_denial(head, base, DEFAULT_BASE)
        number = tranche.group("number")
        marker = _rollup_marker(body)
        if marker is None or marker[0] != "tranche" or marker[1] != number:
            return _rollup_marker_denial(head, "tranche", number)
        return None
    sync = SYNC_HEAD_RE.match(head)
    if sync is not None:
        into = TRANCHE_HEAD_RE.match(base)
        if into is None or int(into.group("number")) != int(sync.group("number")):
            return _wrong_base_denial(head, base, f"tranche/{sync.group('number')}-<slug>")
        return None
    if HEAD_RE.match(head):
        if base != DEFAULT_BASE:
            return _wrong_base_denial(head, base, DEFAULT_BASE)
        return None
    return (
        f"PR denied: head `{head}` must be `issue/<n>-<slug>`, `project/<KEY>`, `tranche/<n>-<slug>` or `sync/<n>-main` "
        "(ADR 0044 hierarchy).\n"
        "The unit is a GitHub issue (issue-pickup creates the branch); a `lane/*` or "
        "`slice/*` PR is outside the delivery model.\n"
        "Protocol: docs/plans/03-DELIVERY.md § The PR — exactly one.\n"
        "Full catalog: the `conveyor-refusals` skill."
    )


def declared_issues(body: str) -> set[str]:
    """Every issue number the body closes. A consolidation lane closes several legitimately."""
    return {match.group(1) for match in CLOSES_NUM_RE.finditer(body or "")}


def _issue_labels(number: int) -> dict | None:
    """`{"labels": [...], "state": ...}` for issue `number`, or None when unreadable.

    `CONVEYOR_PR_ISSUES_JSON` is the documented test/emergency pin: a JSON object mapping the
    issue number (string) to `{"labels": [...], "state": "OPEN"}`. Otherwise `gh issue view` is
    read with a 10 s timeout. Any failure returns None and the caller fails open: the hook must
    never block every PR on a network hiccup, and the required `checks` context owns the
    server-side verdict.
    """
    pinned = os.environ.get(ISSUES_PIN_ENV, "").strip()
    if pinned:
        try:
            data = json.loads(pinned)
        except json.JSONDecodeError:
            return None
        if not isinstance(data, dict):
            return None
        raw = data.get(str(number))
        if not isinstance(raw, dict):
            return None
        labels = raw.get("labels") or []
        state = str(raw.get("state") or "OPEN").upper()
    else:
        try:
            out = subprocess.run(
                [
                    "gh", "issue", "view", str(number), "--repo", REPO,
                    "--json", "number,labels,state,body",
                ],
                capture_output=True,
                text=True,
                timeout=10,
                check=False,
            )
        except (OSError, subprocess.SubprocessError):
            return None
        if out.returncode != 0:
            return None
        try:
            raw = json.loads(out.stdout or "")
        except json.JSONDecodeError:
            return None
        if not isinstance(raw, dict):
            return None
        labels = raw.get("labels") or []
        state = str(raw.get("state") or "OPEN").upper()
    names: list[str] = []
    for label in labels:
        name = label.get("name") if isinstance(label, dict) else label
        if isinstance(name, str) and name.strip():
            names.append(name.strip())
    return {"labels": names, "state": state, "body": str(raw.get("body") or "")}


def _open_prs() -> list[dict] | None:
    """Other open PRs in this repository (`number`, `head_ref`), or None when unreadable.

    `CONVEYOR_PR_OPEN_PRS_JSON` is the documented test pin. When it is unset but
    `CONVEYOR_PR_ISSUES_JSON` is set, the hook is running offline and returns an empty list.
    Otherwise `gh pr list --state open` is read with a 10 s timeout; any failure returns None
    and the caller fails open, exactly like `_issue_labels`.
    """
    pinned = os.environ.get(OPEN_PRS_PIN_ENV, "").strip()
    if pinned:
        try:
            data = json.loads(pinned)
        except json.JSONDecodeError:
            return None
        if isinstance(data, dict):
            data = data.get("pull_requests")
        if not isinstance(data, list):
            return None
        return [row for row in data if isinstance(row, dict)]
    if os.environ.get(ISSUES_PIN_ENV, "").strip():
        return []  # the issue pin runs the hook offline; no live gh lookup
    try:
        out = subprocess.run(
            [
                "gh", "pr", "list", "--repo", REPO, "--state", "open",
                "--limit", "200", "--json", "number,headRefName,baseRefName,labels,body",
            ],
            capture_output=True,
            text=True,
            timeout=10,
            check=False,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    if out.returncode != 0:
        return None
    try:
        data = json.loads(out.stdout or "[]")
    except json.JSONDecodeError:
        return None
    if not isinstance(data, list):
        return None
    rows: list[dict] = []
    for row in data:
        if not isinstance(row, dict):
            continue
        rows.append(
            {
                "number": row.get("number"),
                "head_ref": row.get("headRefName") or row.get("head_ref") or row.get("head"),
                "base_ref": row.get("baseRefName"),
                "labels": row.get("labels") or [],
                "body": row.get("body") or "",
            }
        )
    return rows


def _head_project_key(head: str) -> str | None:
    """The project key a head branch names (`project/<KEY>` or `wp/<KEY>-…`), else None."""
    wp_head = WP_HEAD_RE.match(head or "")
    if wp_head is not None:
        return wp_head.group("project")
    project_head = PROJECT_HEAD_RE.match(head or "")
    if project_head is not None:
        return project_head.group("key")
    return None


def _row_labels(row: dict) -> set[str]:
    names: set[str] = set()
    for label in row.get("labels") or []:
        name = label.get("name") if isinstance(label, dict) else label
        if isinstance(name, str) and name.strip():
            names.add(name.strip().lower())
    return names


def _is_tranche_label(name: str) -> bool:
    """Whether a label looks like a tranche label `T<n>` (also a possible project key)."""
    return bool(re.fullmatch(r"T\d+", name, re.IGNORECASE))


def _row_matches_project(row: dict, key: str) -> bool:
    """Whether an open PR row belongs to project `key` (head shape, labels or anchor issue).

    A bare `T<n>` label is the tranche label on a unit issue (not a project key); it matches a
    project key only on a work-package anchor (`work-package` + `wp:` labels) or explicit
    `project:<KEY>` label.
    """
    other_head = str(row.get("head_ref") or row.get("headRefName") or row.get("head") or "")
    other_key = _head_project_key(other_head)
    if other_key is not None:
        return other_key.lower() == key.lower()
    names = _row_labels(row)
    if f"project:{key}".lower() in names:
        return True
    if key.lower() in names and not (_is_tranche_label(key) and "work-package" not in names):
        return True
    legacy = re.match(r"^issue/([0-9]+)-", other_head)
    if legacy is not None:
        info = _issue_labels(int(legacy.group(1)))
        if info is not None:
            issue_names = {name.lower() for name in info["labels"]}
            if f"project:{key}".lower() in issue_names:
                return True
            if key.lower() in issue_names:
                if _is_tranche_label(key) and not _is_anchor_labels(issue_names):
                    return False
                return True
    return False


GENERIC_ISSUE_LABELS = frozenset(
    {
        "work-package",
        "task",
        "unit",
        "bug",
        "enhancement",
        "documentation",
        "question",
        "blocked",
        "ready",
        "not-ready",
    }
)


def _is_anchor_labels(names: set[str]) -> bool:
    """Whether a lowercased issue label set is a work-package anchor (`work-package` + `wp:…`)."""
    return "work-package" in names and any(name.startswith("wp:") for name in names)


def _shared_project_labels(own: set[str], other: set[str]) -> list[str]:
    """Project keys two issue label sets share: `project:<KEY>` pairs or a bare shared key."""
    keys: list[str] = []
    own_prefixed = {name.split(":", 1)[1] for name in own if name.startswith("project:")}
    other_prefixed = {name.split(":", 1)[1] for name in other if name.startswith("project:")}
    for key in sorted(own_prefixed & other_prefixed):
        if key and key not in keys:
            keys.append(key)
    for name in sorted(own & other):
        if ":" in name or name in GENERIC_ISSUE_LABELS or _is_tranche_label(name):
            continue
        if name not in keys:
            keys.append(name)
    return keys


def _duplicate_project_denial(head: str, key: str, row: dict, other_head: str) -> str:
    return (
        f"PR denied: project `{key}` already has an open PR (#{row.get('number')}, head "
        f"`{other_head}`) — a project has one PR (ADR 0044) "
        "(`duplicate_work_package_pr`).\n"
        "Put this work on `project/<KEY>`, as commits or from a `wp/...` branch merged into it "
        "without a PR. An old PR of one work package that is still open finishes first, or its "
        "branch is merged into `project/<KEY>` and that PR closed.\n"
        "Protocol: docs/plans/03-DELIVERY.md § The PR — exactly one.\n"
        "Full catalog: the `conveyor-refusals` skill."
    )


def _route():
    """The rule of the urgent repair, from the script that CI runs; None when it cannot be loaded."""
    folder = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "scripts", "ci")
    sys.path.insert(0, folder)
    try:
        import pr_route
    except Exception:  # noqa: BLE001 — without the rule there is no exception, and the refusal stands
        return None
    finally:
        sys.path.remove(folder)
    return pr_route


def _repaired_issue(head: str, base: str, body: str) -> int | None:
    """The issue that a pull request repairs urgently, or None."""
    legacy = re.match(r"^issue/([0-9]+)-", head or "")
    if legacy is None or "Urgent-fix:" not in (body or ""):
        return None
    route, info = _route(), _issue_labels(int(legacy.group(1)))
    return None if route is None or info is None else route.urgent_repair(head, base, body, info["body"])


def _list_entry(head: str, base: str, body: str) -> dict | None:
    """The entry of the one-time list for this pull request, by the rule that CI uses, or None."""
    route = _route()
    try:
        return None if route is None else route.on_list(head, base, body)
    except Exception:  # noqa: BLE001 — a list that cannot be read admits nothing
        return None


def _listed_denial(entry: dict) -> str | None:
    """A second open pull request for the same entry of the one-time list."""
    for row in _open_prs() or []:
        if _list_entry(row.get("head_ref"), row.get("base_ref") or DEFAULT_BASE, row.get("body")) == entry:
            return (f"PR denied: PR #{row.get('number')} already brings this work of the one-time list "
                    "(`duplicate_work_package_pr`); put this work on its branch.")
    return None


def _log_urgent(head: str, number: int, body: str) -> None:
    """One line per admitted repair, beside the logs of the overrides."""
    path = os.path.expanduser(os.environ.get("URGENT_FIX_AUDIT_LOG", "~/.claude/urgent-fix-audit.log"))
    reason = _route().urgent_reason(body)
    try:
        with open(path, "a", encoding="utf-8") as log:
            log.write(f"{dt.datetime.now(dt.timezone.utc).isoformat()} {head} repairs #{number}: {reason}; not yet checked: "
                      "the reviewer's comment and the head commit (CI does that); never checked: whether the reviewer is independent\n")
    except OSError:
        pass


def _urgent_denial(head: str, number: int, body: str) -> str | None:
    """What still refuses an urgent repair here: its own text, or a second pull request for its issue."""
    gaps = _route().urgent_text_gaps(body)
    if gaps:
        return ("PR denied: `Urgent-fix:` is stated, but " + "; ".join(gaps) + ".\n"
                "Protocol: docs/plans/03-DELIVERY.md § Urgent repair.")
    for row in _open_prs() or []:
        if str(row.get("head_ref") or "").startswith(f"issue/{number}-"):
            return (f"PR denied: PR #{row.get('number')} already repairs issue #{number} (`duplicate_work_package_pr`); "
                    "put this work on its branch.")
    _log_urgent(head, number, body)
    return None


def _project_multiplicity_denial(head: str) -> str | None:
    """Refuse a second open PR for the same project (`duplicate_work_package_pr`), or None.

    A project has one PR (ADR 0044). A `project/<KEY>` or `wp/<KEY>-…` head
    names its project through the branch; a transitional `issue/<anchor>-<slug>` head names it
    through the anchor issue's project-key label (`<KEY>` or `project:<KEY>`). The open-PR list
    is read once; an unreadable list fails open (the required `checks` context owns the verdict).
    """
    key = _head_project_key(head)
    legacy = re.match(r"^issue/([0-9]+)-", head or "")
    if key is None and legacy is None:
        return None
    rows = [row for row in _open_prs() or []
            if _repaired_issue(row.get("head_ref") or "", row.get("base_ref") or "", row.get("body") or "") is None
            and _list_entry(row.get("head_ref"), row.get("base_ref") or DEFAULT_BASE, row.get("body")) is None]
    if not rows:
        return None
    if key is not None:
        for row in rows:
            if _row_matches_project(row, key):
                other_head = str(
                    row.get("head_ref") or row.get("headRefName") or row.get("head") or ""
                )
                return _duplicate_project_denial(head, key, row, other_head)
        return None
    info = _issue_labels(int(legacy.group(1)))
    if info is None:
        return None
    names = {name.lower() for name in info["labels"]}
    own_anchor = _is_anchor_labels(names)
    for row in rows:
        other_head = str(row.get("head_ref") or row.get("headRefName") or row.get("head") or "")
        other_key = _head_project_key(other_head)
        if other_key:
            match = other_key.lower() in names or f"project:{other_key}".lower() in names
            if match and _is_tranche_label(other_key) and not own_anchor:
                match = False  # T<n> on a non-anchor issue is the tranche label
            if match:
                return _duplicate_project_denial(head, other_key, row, other_head)
        other_legacy = re.match(r"^issue/([0-9]+)-", other_head)
        if other_legacy is not None:
            other_info = _issue_labels(int(other_legacy.group(1)))
            if other_info is not None:
                other_names = {name.lower() for name in other_info["labels"]}
                # Transitional anchor lanes are accepted side by side until the project PR
                # path is wired (03-DELIVERY § hierarchy).
                if own_anchor and _is_anchor_labels(other_names):
                    continue
                shared = _shared_project_labels(names, other_names)
                if shared:
                    return _duplicate_project_denial(head, shared[0], row, other_head)
        prefixed = {
            name.split(":", 1)[1] for name in _row_labels(row) if name.startswith("project:")
        }
        for key in sorted(prefixed):
            if key and (key in names or f"project:{key}" in names):
                return _duplicate_project_denial(head, key, row, other_head)
    return None


def _task_pr_denial(number: int) -> str:
    return (
        f"PR denied: issue #{number} is a task; a task never owns a PR "
        "(`task_pr_forbidden`).\n"
        "Commit the task on its work package's branch, or nest it under the anchor as a sub-issue "
        "and close it with `Closes #<task>` in the project PR body.\n"
        "Protocol: docs/plans/03-DELIVERY.md § The PR — exactly one.\n"
        "Full catalog: the `conveyor-refusals` skill."
    )


def _issue_identity_denial(head: str) -> str | None:
    """The refusal of an `issue/<n>-*` head whose issue is a task, or None (also when unreadable)."""
    legacy = re.match(r"^issue/([0-9]+)-", head or "")
    if legacy is not None:
        number = int(legacy.group(1))
        labels = _issue_labels(number)
        if labels is not None and "task" in labels["labels"]:
            return _task_pr_denial(number)
    return None


def own_commits(cwd: str | None, head: str) -> list[str] | None:
    """`<sha> <subject>` of the commits `head` adds to `origin/main`, or None when the range is unbounded.

    The basis is `origin/main..<head>`, which excludes every commit reachable from main. That is
    what keeps a lane that legitimately merged main from firing: measured, a lane that merges a
    main carrying `claim: conveyor#700 …` shows only its OWN claim, because #700's commits are
    reachable from main and so leave the range. A lane *behind* main is judged on the commits it
    is ahead by — the #3357 shape was ahead 4 / behind 4, and the range returned exactly those 4.

    None means the hook cannot bound the branch's own work, and the caller must allow.
    """
    if not cwd:
        return None
    if _git(["rev-parse", "--verify", "--quiet", "origin/main"], cwd) is None:
        return None
    return _git(["log", "--format=%H %s", f"origin/main..{head}"], cwd)


def _merged_by_pr(sha: str) -> bool:
    """Whether GitHub says that exactly this commit belongs to a pull request that was merged into main.

    A squash leaves the claim commit of delivered work outside main. No answer means no.
    `CONVEYOR_COMMIT_PRS_JSON` (sha to rows) is the test pin.
    """
    pin = os.environ.get("CONVEYOR_COMMIT_PRS_JSON", "").strip()
    try:
        if pin:
            with open(pin, encoding="utf-8") as fh:
                rows = json.load(fh)[sha]
        else:
            out = subprocess.run(["gh", "api", f"repos/{REPO}/commits/{sha}/pulls"],
                                 capture_output=True, text=True, timeout=10, check=True)
            rows = json.loads(out.stdout)
        return any(row["merged_at"] and row["base"]["ref"] == DEFAULT_BASE for row in rows)
    except (OSError, subprocess.SubprocessError, ValueError, KeyError, TypeError):
        return False


def foreign_claims(cwd: str | None, head: str, body: str, allowed=()) -> list[tuple[str, str]]:
    """(issue, subject) for each claim the branch carries that its body does not close.

    Empty when the range cannot be resolved, when the branch carries no claim, or when every claim
    it carries is one the body closes — a single-unit lane and a multi-issue consolidation lane are
    both clean under this rule, and only a claim for an issue the PR does not declare is foreign.
    Not foreign either: the exact commits in `allowed` (the PR's entry on the one-time list), and a
    claim commit of a pull request that was merged.
    """
    commits = own_commits(cwd, head)
    if commits is None:
        return []
    declared = declared_issues(body)
    found: list[tuple[str, str]] = []
    for row in commits:
        sha, _, subject = row.partition(" ")
        match = CLAIM_RE.match(subject.strip())
        if match and match.group(1) not in declared and sha not in allowed and not _merged_by_pr(sha):
            found.append((match.group(1), subject.strip()))
    return found


def _foreign_claim_denial(foreign: list[tuple[str, str]], head: str, declared) -> str:
    numbers = ", ".join(f"#{number}" for number, _ in foreign)
    closes = ", ".join(f"#{number}" for number in sorted(declared)) or "no issue"
    subject = foreign[0][1]
    return (
        f"PR denied: branch `{head}` closes {closes} but its own commits carry a claim commit "
        f"for {numbers}.\n"
        f"The branch is carrying another unit's work — `{subject}` — so merging it lands that "
        "unit's commits under this PR and turns that unit's own open PR into a duplicate.\n"
        "Rebuild the branch off `origin/main` and carry only this unit's commits. If the lane "
        "legitimately closes several issues, declare every one of them with its own "
        "`Closes #<n>` line — that is what makes a consolidation lane's claims legitimate.\n"
        "Protocol: docs/plans/03-DELIVERY.md § The PR — exactly one.\n"
        "Full catalog: the `conveyor-refusals` skill."
    )


def decide(command: str, cwd: str, _depth: int = 0) -> tuple[bool, str]:
    """(allow, reason). Pure enough to test; no stdin, no process exit."""
    if os.environ.get("CONVEYOR_PR_GATE", "").strip().lower() == "off":
        return True, "CONVEYOR_PR_GATE=off — the explicit human override"
    here = os.path.dirname(os.path.abspath(__file__))
    repo_root = _repo_common_root(here)
    if not repo_root:
        return True, "cannot resolve this hook's repo"

    try:
        parts = split_simple(strip_heredocs(command))
    except ValueError:
        return True, "unparseable command"

    current = cwd
    for part in parts:
        toks = tokens_of(part)
        if toks is None:
            return True, "unparseable simple command"
        toks = strip_wrappers(toks)
        if not toks:
            continue
        if toks[0] in ("cd", "pushd"):
            if len(toks) < 2 or toks[1] == "-" or "$" in toks[1]:
                current = None
            else:
                nxt = os.path.expanduser(toks[1])
                current = nxt if os.path.isabs(nxt) else os.path.join(current or cwd, nxt)
                if not os.path.isdir(current):
                    current = None
            continue
        # `bash -c '<script>'` / `eval <script>` run the inner command; a guard that stops at the
        # wrapper is a bypass, so the inner script is decided with the same cwd (two levels max).
        if toks[0] in ("bash", "sh", "zsh") and _depth < 2:
            idx = _shell_command_flag(toks)
            if idx is not None and idx + 1 < len(toks):
                ok, reason = decide(toks[idx + 1], current or cwd, _depth + 1)
                if not ok:
                    return ok, reason
            continue
        if toks[0] == "eval" and _depth < 2:
            ok, reason = decide(" ".join(toks[1:]), current or cwd, _depth + 1)
            if not ok:
                return ok, reason
            continue
        editing = _pr_edit(toks)
        if not (_pr_create(toks) or _pr_create_rest(toks) or editing):
            continue

        repo_arg = _flag(toks, "-R", "--repo")
        if repo_arg is not None:
            if repo_arg.lower() != REPO:
                continue  # another repo: out of scope
        else:
            if current is None:
                return True, "cwd cannot be resolved"
            lines = _git(["rev-parse", "--show-toplevel", "--git-common-dir"], current)
            if not lines or len(lines) < 2:
                continue  # not a repo we can resolve: fail open
            common = lines[1].strip()
            if not os.path.isabs(common):
                common = os.path.join(current, common)
            if os.path.realpath(os.path.dirname(common)) != os.path.realpath(repo_root):
                continue  # a different repository

        if editing:
            supplied, body, unreadable = _body_from_flags(
                toks, part, current, cwd, create=False
            )
            if unreadable is not None:
                return True, unreadable
            if not supplied:
                continue  # a label or title edit supplies no body to judge
            if _rollup_marker(body or "") is not None:
                return True, "the edited body carries a Rolls-up marker"
            denial = _section_denial(body or "")
            if denial is not None:
                return False, denial
            return True, "the edited body carries the four delivery sections"

        head = _flag(toks, "-H", "--head")
        if head is None:
            if current is None:
                return True, "cwd cannot be resolved"
            lines = _git(["rev-parse", "--abbrev-ref", "HEAD"], current)
            if not lines or lines[0].strip() == "HEAD":
                return True, "detached HEAD cannot open a PR"
            head = lines[0].strip()

        supplied, body, unreadable = _body_from_flags(toks, part, current, cwd, create=True)
        if unreadable is not None:
            return True, unreadable

        base = _base_of(toks)
        hierarchy = _hierarchy_denial(head, base, body or "")
        if hierarchy is not None:
            return False, hierarchy

        if SYNC_HEAD_RE.match(head):
            return True, "a sync of main into its tranche"

        # A project has one PR (ADR 0044). A second open PR for a project
        # (another project/<KEY>, a wp/<KEY>-… sibling, or a transitional issue/<anchor> lane
        # of the same project) is refused before the roll-up early return so a project PR is
        # covered too.
        # An urgent repair straight to main waits for no project PR, and neither does work that the
        # one-time list names (`scripts/ci/route_once.json`).
        repaired = _repaired_issue(head, base, body or "")
        entry = None if repaired is not None else _list_entry(head, base, body or "")
        duplicate_project = (_urgent_denial(head, repaired, body or "") if repaired is not None
                             else _listed_denial(entry) if entry else _project_multiplicity_denial(head))
        if duplicate_project is not None:
            return False, duplicate_project

        if PROJECT_HEAD_RE.match(head) or TRANCHE_HEAD_RE.match(head):
            # A roll-up PR is not a unit PR: it carries its Rolls-up marker and no Closes.
            return True, "roll-up PR with its Rolls-up marker and its parent base"

        if not CLOSES_RE.search(body or ""):
            return False, (
                "PR denied: the body carries no `Closes #<n>` (or `Fixes`/`Resolves`).\n"
                "Every PR closes exactly one issue; the issue is the claim and the PR is the "
                "finish line.\n"
                "Protocol: docs/plans/03-DELIVERY.md § The PR — exactly one.\n"
                "Full catalog: the `conveyor-refusals` skill."
            )

        denial = _section_denial(body or "")
        if denial is not None:
            return False, denial

        # A task issue never owns a PR (ADR 0043).
        denial = _issue_identity_denial(head)
        if denial is not None:
            return False, denial

        # The commits, not the declaration: a branch may name the right issue and still carry
        # another unit's work. Measured 2026-12-22 on PR #3357.
        foreign = foreign_claims(current or cwd, head, body or "", (entry or {}).get("claims", ()))
        if foreign:
            return False, _foreign_claim_denial(foreign, head, declared_issues(body or ""))

        return True, "issue PR with a closing reference and the four delivery sections"
    return True, "no gh pr create found"


def main() -> None:
    try:
        payload = json.load(sys.stdin)
    except (json.JSONDecodeError, ValueError):
        allow()
    if not isinstance(payload, dict) or payload.get("tool_name") != "Bash":
        allow()
    command = (payload.get("tool_input") or {}).get("command") or ""
    if not isinstance(command, str):
        allow()
    cwd = payload.get("cwd") or os.getcwd()
    try:
        ok, reason = decide(command, cwd)
    except Exception:
        allow()
    if ok:
        allow()
    deny(reason)


if __name__ == "__main__":
    main()
