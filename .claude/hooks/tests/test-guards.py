#!/usr/bin/env python3
"""Drive the four repo guards through their `decide()` functions with the harness's real shapes.

Run: python3 .claude/hooks/tests/test-guards.py   (exit 0 = every case behaved)

⛔ The PR cases below are Python string data. Never move one into a shell command that runs this
file — a shell argument containing the literal command is read by the global hooks as a command,
which is the lexer trap `block-duplicate-pr.py` documents.
"""

# @verify=wipcap.1 the count matches the claim gate
# @verify=wipcap.2 a resolved branch is residue, not a claim
# @verify=wipcap.3 at the cap a new lane is refused
# @verify=wipcap.4 below the cap a new lane is admitted
# @verify=wipcap.5 a non-issue branch is untouched
# @verify=wipcap.6 an unreadable count fails open
# @verify=wipcap.7 a reasoned override is admitted and logged
# @verify=wipcap.8 an empty override does not admit
# @verify=wipcap.9 the guard suite passes
# @verify=WIPCAPFIX.1 the fallback and the documents carry the gate's number

from __future__ import annotations

import contextlib
import importlib.util
import io
import json
import os
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
HOOKS = os.path.dirname(HERE)
ROOT = os.path.dirname(os.path.dirname(HOOKS))


def _common_root(path: str) -> str:
    out = subprocess.run(
        ["git", "-C", path, "rev-parse", "--git-common-dir"],
        capture_output=True,
        text=True,
        check=True,
    )
    common = out.stdout.strip()
    if not os.path.isabs(common):
        common = os.path.join(path, common)
    return os.path.dirname(os.path.realpath(common))


SHARED_ROOT = _common_root(ROOT)

# ---- hermeticity: the suite owns the environment the guards read --------------------------
# The nine guards honour these from the ambient process environment: CONVEYOR_PR_GATE and
# DOR_VERDICT_JSON at decide() time, the audit and state paths at import or decide time. A
# value inherited from the developer's shell flips a deny-pinning verdict (measured 2026-12-21:
# 11 of 132 cases flip under CONVEYOR_PR_GATE=off — the suite went green without the guards
# pinning anything) or redirects an audit write into ~/.claude. The suite removes them before
# any guard is loaded and owns every path it needs itself. TMPDIR is deliberately kept:
# tempfile honours it, and the thrash guard reads it only when no state_dir is passed — which
# this suite never does.
GUARD_OVERRIDE_ENV = (
    "CONVEYOR_PR_GATE",
    "CONVEYOR_PR_BASE_JSON",
    "DOR_VERDICT_JSON",
    "ROLLUP_RECORD_JSON",
    "ROLLUP_RECORD_PATH",
    "WIP_LANE_COUNT",
    "CLAUDE_PROJECT_DIR",
    "GATE_OVERRIDE_AUDIT_LOG",
    "THRASH_AUDIT_LOG",
    "WIP_OVERRIDE_LOG",
    "DOR_OVERRIDE_LOG",
    "CLOSE_OVERRIDE_LOG",
    "THRASH_STATE_DIR",
    "CONVEYOR_PR_ISSUES_JSON",
    "WP_CLAIM_JSON",
)


def scrub_guard_env() -> None:
    """Pop every inherited guard override so the suite's verdicts cannot depend on the shell."""
    for var in GUARD_OVERRIDE_ENV:
        os.environ.pop(var, None)


scrub_guard_env()
# The PR guard's issue-label lookup pin: the suite never calls `gh`. Issue #39 doubles as the
# work-package anchor fixture for the ADR 0044 wp->project cases (wp/T1-11111111-smoke closes
# it: `work-package` + project T1 + wp:11111111-...); it is not a `task` issue, so the legacy
# issue/39 cases still pass. Issue 40 is a legacy unit issue; the 4166 wp/ cases below pass
# their own pin. The legacy PR cases close #39/#40.
os.environ["CONVEYOR_PR_ISSUES_JSON"] = json.dumps(
    {
        "39": {
            "labels": ["work-package", "T1", "wp:11111111-0000-0000-0000-000000000000"],
            "state": "OPEN",
        },
        "40": {"labels": ["unit"], "state": "OPEN"},
    }
)
# Default the PR-base pin to "no PR known": a squash merge then keeps the main rule and the
# suite never shells out to `gh pr view`. A case that wants a non-main base pins it via `env`.
os.environ["CONVEYOR_PR_BASE_JSON"] = "{}"
# Audit writes land in the suite's own temp dir, never ~/.claude, whatever the shell held. The
# ungated and thrash guards read their audit path at import, so the assignment precedes the loads.
AUDIT_TMP = tempfile.mkdtemp(prefix="guard-audit-")
os.environ["GATE_OVERRIDE_AUDIT_LOG"] = os.path.join(AUDIT_TMP, "gate-override-audit.log")
os.environ["THRASH_AUDIT_LOG"] = os.path.join(AUDIT_TMP, "thrash-override-audit.log")


def load(name: str, filename: str):
    path = os.path.join(HOOKS, filename)
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec and spec.loader, f"cannot load {path}"
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


commit_guard = load("block_shared_root_commit", "block-shared-root-commit.py")
pr_guard = load("block_unissued_pr", "block-unissued-pr.py")
pr_flags_guard = load("block_pr_flags", "block-pr-flags.py")

# The four headings `scripts/ci/pr_contract.py` reads; a body with them satisfies the hook's
# section rule. No apostrophes: these strings are embedded in single-quoted shell commands.
COMPLETE_BODY = (
    "Closes #39\n\n"
    "## User story\n"
    "As a delivery session, I want the gate to refuse, so that the queue stays green.\n\n"
    "## Acceptance criteria\n"
    "```gherkin\nFeature: a judged body\n```\n\n"
    "## Definition of ready\n"
    "- [ ] **Independent** - one file\n\n"
    "## Definition of done\n"
    "| Scenario | Evidence |\n|---|---|\n"
)
PARTIAL_BODY = (
    "Closes #39\n\n"
    "## User story\n"
    "As a delivery session, I want the gate to refuse, so that the queue stays green.\n\n"
    "## Acceptance criteria\n"
    "```gherkin\nFeature: a judged body\n```\n\n"
    "## Definition of ready\n"
    "- [ ] **Independent** - one file\n"
)
SECTION_LABELS = ("User story", "Acceptance criteria", "Definition of ready", "Definition of done")


def body_closing(number: int) -> str:
    """COMPLETE_BODY with its `Closes #39` replaced by `Closes #<number>`."""
    return COMPLETE_BODY.replace("Closes #39", f"Closes #{number}", 1)


# The issue-label pin for the work-package (ADR 0043) PR cases: anchor 4000 (work-package +
# wp:b9e20b7d), task 4001, a foreign anchor 4002, and the legacy unit 39.
WP_ANCHOR_ISSUES = json.dumps(
    {
        "39": {"labels": ["unit"], "state": "OPEN"},
        "40": {"labels": ["unit"], "state": "OPEN"},
        "4000": {
            "labels": ["work-package", "ARCH-BIZ", "wp:b9e20b7d-9223-5649-b4a8-8c8900d7ae4c"],
            "state": "OPEN",
        },
        "4001": {"labels": ["task", "wp:b9e20b7d-9223-5649-b4a8-8c8900d7ae4c"], "state": "OPEN"},
        "4002": {
            "labels": ["work-package", "OTHER", "wp:11111111-2222-3333-4444-555555555555"],
            "state": "OPEN",
        },
    }
)
WP_FULL_ID = "b9e20b7d-9223-5649-b4a8-8c8900d7ae4c"
WP_ANCHOR_BODY = body_closing(4000) + f"\n## Programme\n\n| Work package | wp:{WP_FULL_ID} |\n"
WP_SMOKE_BODY = (
    COMPLETE_BODY
    + "\n## Programme\n\n| Work package | wp:11111111-0000-0000-0000-000000000000 |\n"
)
WP_ANCHOR_TASK_BODY = WP_ANCHOR_BODY + "Closes #4001\n"
WP_TASK_BODY = body_closing(4001)
lane_guard = load("block_over_cap_lane", "block-over-cap-lane.py")
unsigned_guard = load("block_unsigned_commit", "block-unsigned-commit.py")
thrash_guard = load("block_session_thrash", "block-session-thrash.py")
push_guard = load("block_unfinished_push", "block-unfinished-push.py")

# AUDIT_TMP owns GATE_OVERRIDE_AUDIT_LOG (set above, before any guard loads); the ungated guard
# reads the path at import, so its load follows the assignment.
gate_pr_guard = load("block_ungated_pr", "block-ungated-pr.py")
docs_only_guard = load("block_docs_only_pr", "block-docs-only-pr.py")

def linked_worktree() -> tuple[str, bool]:
    """(path, created_by_us). Prefer an existing linked worktree; create one only if absent."""
    out = subprocess.run(
        ["git", "-C", SHARED_ROOT,"worktree", "list", "--porcelain"],
        capture_output=True,
        text=True,
        check=False,
    )
    if out.returncode == 0:
        for line in out.stdout.splitlines():
            if line.startswith("worktree "):
                path = line.split(" ", 1)[1].strip()
                if os.path.realpath(path) != os.path.realpath(SHARED_ROOT) and os.path.isfile(
                    os.path.join(path, ".git")
                ):
                    return path, False
    tmp = tempfile.mkdtemp(prefix="guard-wt-")
    # The temp dir must be empty for `worktree add`.
    os.rmdir(tmp)
    subprocess.run(
        ["git", "-C", SHARED_ROOT, "worktree", "add", "--detach", tmp, "HEAD"],
        check=True,
        capture_output=True,
    )
    return tmp, True


def make_push_repo(commits: list[tuple[str, bool]]) -> str:
    """A temp repo on `main` tracking `origin/main`, plus one commit per (subject, empty)."""
    root = tempfile.mkdtemp(prefix="push-guard-")

    def git(*args: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            ["git", "-C", root, *args], check=True, capture_output=True, text=True
        )

    git("init", "-q", "-b", "main")
    git("config", "user.email", "guard@example.com")
    git("config", "user.name", "Guard Test")
    git("config", "commit.gpgsign", "false")
    git("commit", "--allow-empty", "-q", "-m", "base")
    base = git("rev-parse", "HEAD").stdout.strip()
    git("remote", "add", "origin", root)
    git("update-ref", "refs/remotes/origin/main", base)
    git("config", "branch.main.remote", "origin")
    git("config", "branch.main.merge", "refs/heads/main")
    for i, (subject, empty) in enumerate(commits):
        if empty:
            git("commit", "--allow-empty", "-q", "-m", subject)
        else:
            with open(os.path.join(root, f"f{i}.txt"), "w", encoding="utf-8") as fh:
                fh.write(subject)
            git("add", "-A")
            git("commit", "-q", "-m", subject)
    return root


def main() -> int:
    wt, created = linked_worktree()
    cases: list[tuple[str, object, str, str, bool, dict[str, str]]] = []
    extras = 0

    def add(name, mod, command, cwd, expect_allow, env=None):
        cases.append((name, mod, command, cwd, expect_allow, env or {}))

    # ---- shared-root commit guard -------------------------------------------------------
    add("root-commit-deny", commit_guard, "git commit -m x", SHARED_ROOT,False)
    add("worktree-commit-allow", commit_guard, "git commit --allow-empty -m x", wt, True)
    add("root-commit-via-C-deny", commit_guard, f"git -C {SHARED_ROOT} commit -m x", wt, False)
    add("worktree-commit-via-C-allow", commit_guard, f"git -C {wt} commit -m x", SHARED_ROOT,True)
    add("retry-script-root-deny", commit_guard, "~/.claude/scripts/commit-with-retry.sh msg", SHARED_ROOT,False)
    add("retry-script-worktree-allow", commit_guard, "~/.claude/scripts/commit-with-retry.sh msg", wt, True)
    add("commit-mention-allow", commit_guard, "echo git commit", SHARED_ROOT, True)
    add(
        "commit-heredoc-mention-allow",
        commit_guard,
        "cat > /tmp/doc.md <<'EOF'\ngit commit -m x\nEOF",
        SHARED_ROOT,
        True,
    )
    add(
        "commit-heredoc-then-real-deny",
        commit_guard,
        "cat > /tmp/doc.md <<'EOF'\nx\nEOF\ngit commit -m x",
        SHARED_ROOT,
        False,
    )
    add("commit-abs-git-deny", commit_guard, "/usr/bin/git commit -m x", SHARED_ROOT, False)
    add("commit-unparseable-allow", commit_guard, "git commit 'unterminated", SHARED_ROOT,True)
    add("commit-after-cd-allow", commit_guard, f"cd {wt} && git commit -m x", SHARED_ROOT,True)

    # ---- unsigned-commit guard (DCO) ----------------------------------------------------
    # @verify=signoff.1 the guard refuses an unsigned commit and admits every signing route
    add("sob-bare-deny", unsigned_guard, "git commit -m x", wt, False)
    add("sob-short-allow", unsigned_guard, "git commit -s -m x", wt, True)
    add("sob-long-allow", unsigned_guard, "git commit --signoff -m x", wt, True)
    add("sob-cluster-allow", unsigned_guard, 'git commit -sm "x"', wt, True)
    add("sob-in-message-allow", unsigned_guard, 'git commit -m "x\n\nSigned-off-by: a <a@b.c>"', wt, True)
    add("sob-amend-no-message-allow", unsigned_guard, "git commit --amend --no-edit", wt, True)
    add("sob-amend-new-message-deny", unsigned_guard, "git commit --amend -m y", wt, False)
    add("sob-gpg-sign-deny", unsigned_guard, "git commit -S -m x", wt, False)
    add("sob-writer-allow", unsigned_guard, "~/.claude/scripts/commit-with-retry.sh msg", wt, True)
    add("sob-via-C-deny", unsigned_guard, f"git -C {SHARED_ROOT} commit -m x", wt, False)
    add("sob-other-repo-allow", unsigned_guard, "git commit -m x", "/tmp", True)
    add("sob-mention-allow", unsigned_guard, "echo git commit -m x", wt, True)
    add(
        "sob-heredoc-mention-allow",
        unsigned_guard,
        "cat > /tmp/doc.md <<'EOF'\ngit commit -m x\nEOF",
        wt,
        True,
    )
    add("sob-bash-c-deny", unsigned_guard, 'bash -c "git commit -m x"', wt, False)
    add("sob-merge-allow", unsigned_guard, "git merge origin/main", wt, True)

    # ---- unissued-PR guard --------------------------------------------------------------
    # @verify=CIGUARD.1 a body without the four delivery headings is refused.
    # @verify=CIGUARD.2 a complete body passes; the branch, closing and bypass rules still hold.
    add("pr-nonissue-deny", pr_guard, "gh pr create --head lane/x --body 'Closes #1'", SHARED_ROOT,False)
    add("pr-no-closes-deny", pr_guard, "gh pr create --head issue/39-x --body 'nothing'", SHARED_ROOT,False)
    add(
        "pr-ok-body-allow",
        pr_guard,
        f"gh pr create --head issue/39-x --body '{COMPLETE_BODY}'",
        SHARED_ROOT,
        True,
    )
    add(
        "pr-ok-fixes-allow",
        pr_guard,
        f"gh pr create --head issue/39-x --body '{COMPLETE_BODY.replace('Closes #39', 'Fixes #39', 1)}'",
        SHARED_ROOT,
        True,
    )
    add(
        "pr-multi-closes-inline-allow",
        pr_guard,
        f"gh pr create --head issue/39-x --body '{COMPLETE_BODY}\nCloses #40\n'",
        SHARED_ROOT,
        True,
    )
    add("pr-missing-sections-deny", pr_guard, "gh pr create --head issue/39-x --body 'Closes #39'", SHARED_ROOT, False)
    # ---- ADR 0044 hierarchy targets (HBM.1..HBM.3) ----
    add(
        "pr-wp-project-deny",
        pr_guard,
        f"gh pr create --head wp/T1-11111111-smoke --base project/T1 --body '{WP_SMOKE_BODY}'",
        SHARED_ROOT,
        False,
    )
    add(
        "pr-wp-main-deny",
        pr_guard,
        f"gh pr create --head wp/T1-11111111-smoke --base main --body '{WP_SMOKE_BODY}'",
        SHARED_ROOT,
        False,
    )
    add(
        "pr-wp-default-main-deny",
        pr_guard,
        f"gh pr create --head wp/T1-11111111-smoke --body '{WP_SMOKE_BODY}'",
        SHARED_ROOT,
        False,
    )
    add(
        "pr-wp-other-project-deny",
        pr_guard,
        f"gh pr create --head wp/T1-11111111-smoke --base project/T2 --body '{WP_SMOKE_BODY}'",
        SHARED_ROOT,
        False,
    )
    add(
        "pr-project-tranche-allow",
        pr_guard,
        "gh pr create --head project/T1 --base tranche/2-tranche-2 --body 'Rolls-up: project T1'",
        SHARED_ROOT,
        True,
    )
    add(
        "pr-project-marker-missing-deny",
        pr_guard,
        "gh pr create --head project/T1 --base tranche/2-tranche-2 --body 'Closes #1'",
        SHARED_ROOT,
        False,
    )
    add(
        "pr-project-marker-mismatch-deny",
        pr_guard,
        "gh pr create --head project/T1 --base tranche/2-tranche-2 --body 'Rolls-up: project T2'",
        SHARED_ROOT,
        False,
    )
    add(
        "pr-project-main-deny",
        pr_guard,
        "gh pr create --head project/T1 --base main --body 'Rolls-up: project T1'",
        SHARED_ROOT,
        False,
    )
    add(
        "pr-tranche-main-allow",
        pr_guard,
        "gh pr create --head tranche/2-tranche-2 --base main --body 'Rolls-up: tranche 2'",
        SHARED_ROOT,
        True,
    )
    add(
        "pr-tranche-marker-missing-deny",
        pr_guard,
        "gh pr create --head tranche/2-tranche-2 --base main --body 'Closes #1'",
        SHARED_ROOT,
        False,
    )
    add(
        "pr-tranche-marker-mismatch-deny",
        pr_guard,
        "gh pr create --head tranche/2-tranche-2 --base main --body 'Rolls-up: tranche 3'",
        SHARED_ROOT,
        False,
    )
    add(
        "pr-tranche-project-deny",
        pr_guard,
        "gh pr create --head tranche/2-tranche-2 --base project/T1 --body 'Rolls-up: tranche 2'",
        SHARED_ROOT,
        False,
    )
    add(
        "pr-task-branch-deny",
        pr_guard,
        f"gh pr create --head task/do-a-thing --base project/T1 --body '{COMPLETE_BODY}'",
        SHARED_ROOT,
        False,
    )
    add(
        "pr-legacy-project-base-deny",
        pr_guard,
        f"gh pr create --head issue/39-x --base project/T1 --body '{COMPLETE_BODY}'",
        SHARED_ROOT,
        False,
    )
    add(
        "pr-partial-sections-deny",
        pr_guard,
        f"gh pr create --head issue/39-x --body '{PARTIAL_BODY}'",
        SHARED_ROOT,
        False,
    )
    add(
        "pr-bypass-env-allow",
        pr_guard,
        "gh pr create --head lane/x --body 'Closes #1'",
        SHARED_ROOT,
        True,
        {"CONVEYOR_PR_GATE": "off"},
    )
    add("pr-edit-body-deny", pr_guard, "gh pr edit 39 --body 'Closes #39'", SHARED_ROOT, False)
    add(
        "pr-edit-complete-allow",
        pr_guard,
        f"gh pr edit 39 --body '{COMPLETE_BODY}'",
        SHARED_ROOT,
        True,
    )
    add("pr-edit-label-allow", pr_guard, "gh pr edit 39 --add-label bug", SHARED_ROOT, True)
    add(
        "pr-edit-other-repo-allow",
        pr_guard,
        "gh pr edit 39 -R other/repo --body 'x'",
        SHARED_ROOT,
        True,
    )
    add("pr-body-stdin-allow", pr_guard, "gh pr create --head issue/39-x --body-file -", SHARED_ROOT,True)
    add("pr-other-repo-allow", pr_guard, "gh pr create -R other/repo --head lane/x --body 'x'", SHARED_ROOT,True)
    add("pr-mention-allow", pr_guard, "echo gh pr create", SHARED_ROOT, True)
    add("pr-body-expansion-allow", pr_guard, 'gh pr create --head issue/39-x -b "$(cat body.md)"', SHARED_ROOT, True)
    add("pr-body-var-allow", pr_guard, 'gh pr create --head issue/39-x -b "$BODY"', SHARED_ROOT, True)
    add("pr-bash-c-deny", pr_guard, "bash -c \"gh pr create --head lane/x --body 'Closes #1'\"", SHARED_ROOT, False)
    add("commit-bash-c-deny", commit_guard, 'bash -c "git commit -m x"', SHARED_ROOT, False)
    add("commit-bash-lc-deny", commit_guard, 'bash -lc "git commit -m x"', SHARED_ROOT, False)
    add("pr-bash-lc-deny", pr_guard, "bash -lc \"gh pr create --head lane/x --body 'Closes #1'\"", SHARED_ROOT, False)
    add("pr-fill-allow", pr_guard, "gh pr create --head issue/39-x --fill", SHARED_ROOT, True)
    add(
        "pr-heredoc-mention-allow",
        pr_guard,
        "cat > /tmp/doc.md <<'EOF'\ngh pr create --head lane/x --body 'x'\nEOF",
        SHARED_ROOT,
        True,
    )
    add(
        "pr-heredoc-then-real-deny",
        pr_guard,
        "cat > /tmp/doc.md <<'EOF'\nx\nEOF\ngh pr create --head lane/x --body 'Closes #1'",
        SHARED_ROOT,
        False,
    )
    add("pr-abs-gh-deny", pr_guard, "/opt/homebrew/bin/gh pr create --head lane/x --body 'Closes #1'", SHARED_ROOT, False)
    add("pr-unparseable-allow", pr_guard, "gh pr create --head \"unterminated", SHARED_ROOT,True)

    # ---- work-package (ADR 0043) PR cases ------------------------------------------------
    # (WPC.3 is tagged in scripts/ci/tests/work_package_claim.sh, the one binding for the id.)
    # A work package has no PR of its own (owner decision of 2026-12-31): every wp/ head is refused,
    # whatever its body closes, and the legacy issue/ rules still hold.
    add(
        "pr-wp-anchor-deny",
        pr_guard,
        f"gh pr create --head wp/ARCH-BIZ-b9e20b7d-example --base project/ARCH-BIZ --body '{WP_ANCHOR_BODY}'",
        SHARED_ROOT,
        False,
        {"CONVEYOR_PR_ISSUES_JSON": WP_ANCHOR_ISSUES},
    )
    add(
        "pr-wp-anchor-and-task-deny",
        pr_guard,
        f"gh pr create --head wp/ARCH-BIZ-b9e20b7d-example --base project/ARCH-BIZ --body '{WP_ANCHOR_TASK_BODY}'",
        SHARED_ROOT,
        False,
        {"CONVEYOR_PR_ISSUES_JSON": WP_ANCHOR_ISSUES},
    )
    for name, tail in (
        ("pr-wp-full-id-missing-deny", ""),
        ("pr-wp-full-id-mentioned-deny", f"This builds on wp:{WP_FULL_ID}."),
    ):
        add(
            name,
            pr_guard,
            "gh pr create --head wp/ARCH-BIZ-b9e20b7d-example --base project/ARCH-BIZ "
            f"--body '{body_closing(4000)}{tail}'",
            SHARED_ROOT,
            False,
            {"CONVEYOR_PR_ISSUES_JSON": WP_ANCHOR_ISSUES},
        )
    add(
        "pr-wp-task-only-deny",
        pr_guard,
        f"gh pr create --head wp/ARCH-BIZ-b9e20b7d-example --base project/ARCH-BIZ --body '{WP_TASK_BODY}'",
        SHARED_ROOT,
        False,
        {"CONVEYOR_PR_ISSUES_JSON": WP_ANCHOR_ISSUES},
    )
    add(
        "pr-wp-nonanchor-deny",
        pr_guard,
        f"gh pr create --head wp/ARCH-BIZ-b9e20b7d-example --base project/ARCH-BIZ --body '{body_closing(39)}'",
        SHARED_ROOT,
        False,
        {"CONVEYOR_PR_ISSUES_JSON": WP_ANCHOR_ISSUES},
    )
    add(
        "pr-wp-wp8-mismatch-deny",
        pr_guard,
        f"gh pr create --head wp/ARCH-BIZ-deadbeef-example --base project/ARCH-BIZ --body '{WP_ANCHOR_BODY}'",
        SHARED_ROOT,
        False,
        {"CONVEYOR_PR_ISSUES_JSON": WP_ANCHOR_ISSUES},
    )
    add(
        "pr-wp-project-mismatch-deny",
        pr_guard,
        f"gh pr create --head wp/OTHER-b9e20b7d-example --base project/OTHER --body '{WP_ANCHOR_BODY}'",
        SHARED_ROOT,
        False,
        {"CONVEYOR_PR_ISSUES_JSON": WP_ANCHOR_ISSUES},
    )
    add(
        "pr-wp-foreign-anchor-deny",
        pr_guard,
        f"gh pr create --head wp/ARCH-BIZ-b9e20b7d-example --base project/ARCH-BIZ --body '{body_closing(4002)}'",
        SHARED_ROOT,
        False,
        {"CONVEYOR_PR_ISSUES_JSON": WP_ANCHOR_ISSUES},
    )
    add(
        "pr-legacy-task-head-deny",
        pr_guard,
        f"gh pr create --head issue/4001-x --body '{WP_TASK_BODY}'",
        SHARED_ROOT,
        False,
        {"CONVEYOR_PR_ISSUES_JSON": WP_ANCHOR_ISSUES},
    )
    add(
        "pr-wp-unreadable-deny",
        pr_guard,
        f"gh pr create --head wp/ARCH-BIZ-b9e20b7d-example --base project/ARCH-BIZ --body '{WP_ANCHOR_BODY}'",
        SHARED_ROOT,
        False,
        {"CONVEYOR_PR_ISSUES_JSON": "not-json"},
    )

    # ---- a project has one PR (ADR 0044) ------------------------------
    # The open-PR list is pinned via CONVEYOR_PR_OPEN_PRS_JSON (offline, no gh).
    add(
        "pr-project-duplicate-deny",
        pr_guard,
        "gh pr create --head project/T1 --base tranche/2-tranche-2 --body 'Rolls-up: project T1'",
        SHARED_ROOT,
        False,
        {"CONVEYOR_PR_OPEN_PRS_JSON": json.dumps([{"number": 77, "head_ref": "project/T1"}])},
    )
    add(
        "pr-project-other-project-allow",
        pr_guard,
        "gh pr create --head project/T1 --base tranche/2-tranche-2 --body 'Rolls-up: project T1'",
        SHARED_ROOT,
        True,
        {"CONVEYOR_PR_OPEN_PRS_JSON": json.dumps([{"number": 78, "head_ref": "project/T0"}])},
    )
    add(
        "pr-wp-after-project-pr-deny",
        pr_guard,
        f"gh pr create --head wp/T1-11111111-smoke --base project/T1 --body '{WP_SMOKE_BODY}'",
        SHARED_ROOT,
        False,
        {"CONVEYOR_PR_OPEN_PRS_JSON": json.dumps([{"number": 79, "head_ref": "project/T1"}])},
    )
    add(
        "pr-wp-second-in-project-deny",
        pr_guard,
        f"gh pr create --head wp/T1-11111111-smoke --base project/T1 --body '{WP_SMOKE_BODY}'",
        SHARED_ROOT,
        False,
        {"CONVEYOR_PR_OPEN_PRS_JSON": json.dumps([{"number": 80, "head_ref": "wp/T1-22222222-other"}])},
    )
    add(
        "pr-issue-anchor-project-open-deny",
        pr_guard,
        f"gh pr create --head issue/39-x --body '{COMPLETE_BODY}'",
        SHARED_ROOT,
        False,
        {"CONVEYOR_PR_OPEN_PRS_JSON": json.dumps([{"number": 81, "head_ref": "project/T1"}])},
    )
    add(
        "pr-wp-other-project-open-deny",
        pr_guard,
        f"gh pr create --head wp/T1-11111111-smoke --base project/T1 --body '{WP_SMOKE_BODY}'",
        SHARED_ROOT,
        False,
        {"CONVEYOR_PR_OPEN_PRS_JSON": json.dumps([{"number": 82, "head_ref": "project/T0"}])},
    )
    add(
        "pr-issue-anchor-sibling-open-allow",
        pr_guard,
        f"gh pr create --head issue/39-x --body '{COMPLETE_BODY}'",
        SHARED_ROOT,
        True,
        {
            "CONVEYOR_PR_ISSUES_JSON": json.dumps(
                {
                    "39": {
                        "labels": ["work-package", "T1", "wp:11111111-0000-0000-0000-000000000000"],
                        "state": "OPEN",
                    },
                    "41": {
                        "labels": ["work-package", "T1", "wp:22222222-0000-0000-0000-000000000000"],
                        "state": "OPEN",
                    },
                }
            ),
            "CONVEYOR_PR_OPEN_PRS_JSON": json.dumps([{"number": 83, "head_ref": "issue/41-other"}]),
        },
    )
    add(
        "pr-issue-anchor-wp-sibling-deny",
        pr_guard,
        f"gh pr create --head issue/39-x --body '{COMPLETE_BODY}'",
        SHARED_ROOT,
        False,
        {
            "CONVEYOR_PR_ISSUES_JSON": json.dumps(
                {
                    "39": {
                        "labels": ["work-package", "T1", "wp:11111111-0000-0000-0000-000000000000"],
                        "state": "OPEN",
                    },
                }
            ),
            "CONVEYOR_PR_OPEN_PRS_JSON": json.dumps([{"number": 84, "head_ref": "wp/T1-22222222-dep"}]),
        },
    )
    # T0 is both a project key and the tranche-0 label: on a unit issue the bare T0 label is
    # the tranche label, not the project key, and does not collide with project T0.
    add(
        "pr-unit-tranche-t0-shared-allow",
        pr_guard,
        f"gh pr create --head issue/39-x --body '{COMPLETE_BODY}'",
        SHARED_ROOT,
        True,
        {
            "CONVEYOR_PR_ISSUES_JSON": json.dumps(
                {
                    "39": {"labels": ["unit", "T0", "REMED"], "state": "OPEN"},
                    "41": {"labels": ["unit", "T0", "GEMBA-WALK"], "state": "OPEN"},
                }
            ),
            "CONVEYOR_PR_OPEN_PRS_JSON": json.dumps([{"number": 85, "head_ref": "issue/41-other"}]),
        },
    )
    add(
        "pr-unit-tranche-t0-vs-project-t0-allow",
        pr_guard,
        f"gh pr create --head issue/39-x --body '{COMPLETE_BODY}'",
        SHARED_ROOT,
        True,
        {
            "CONVEYOR_PR_ISSUES_JSON": json.dumps(
                {"39": {"labels": ["unit", "T0"], "state": "OPEN"}}
            ),
            "CONVEYOR_PR_OPEN_PRS_JSON": json.dumps([{"number": 86, "head_ref": "project/T0"}]),
        },
    )
    add(
        "pr-anchor-t0-vs-project-t0-deny",
        pr_guard,
        f"gh pr create --head issue/39-x --body '{COMPLETE_BODY}'",
        SHARED_ROOT,
        False,
        {
            "CONVEYOR_PR_ISSUES_JSON": json.dumps(
                {
                    "39": {
                        "labels": ["work-package", "T0", "wp:11111111-0000-0000-0000-000000000000"],
                        "state": "OPEN",
                    }
                }
            ),
            "CONVEYOR_PR_OPEN_PRS_JSON": json.dumps([{"number": 87, "head_ref": "project/T0"}]),
        },
    )
    add(
        "pr-project-t0-vs-unit-tranche-allow",
        pr_guard,
        "gh pr create --head project/T0 --base tranche/0-tranche-0 --body 'Rolls-up: project T0'",
        SHARED_ROOT,
        True,
        {
            "CONVEYOR_PR_ISSUES_JSON": json.dumps(
                {"39": {"labels": ["unit", "T0"], "state": "OPEN"}}
            ),
            "CONVEYOR_PR_OPEN_PRS_JSON": json.dumps([{"number": 88, "head_ref": "issue/39-x"}]),
        },
    )
    # Work on the one-time list is not its project's one PR (PRROUTE.8); the hook skips it like CI.
    listed_issues = {"4742": {"labels": ["unit", "ALPHA"], "state": "OPEN"},
                     "33": {"labels": ["unit", "ALPHA"], "state": "OPEN"}}
    listed_row = {"number": 89, "head_ref": "issue/4742-x", "base_ref": "main", "body": "Closes #4742"}
    other_row = {"number": 90, "head_ref": "issue/33-x", "base_ref": "main", "body": "Closes #33"}
    add(
        "pr-project-beside-listed-pr-allow",
        pr_guard,
        "gh pr create --head project/ALPHA --base tranche/2-tranche-2 --body 'Rolls-up: project ALPHA'",
        SHARED_ROOT,
        True,
        {"CONVEYOR_PR_ISSUES_JSON": json.dumps(listed_issues), "CONVEYOR_PR_OPEN_PRS_JSON": json.dumps([listed_row])},
    )
    add(
        "pr-project-beside-unlisted-pr-deny",
        pr_guard,
        "gh pr create --head project/ALPHA --base tranche/2-tranche-2 --body 'Rolls-up: project ALPHA'",
        SHARED_ROOT,
        False,
        {"CONVEYOR_PR_ISSUES_JSON": json.dumps(listed_issues), "CONVEYOR_PR_OPEN_PRS_JSON": json.dumps([other_row])},
    )
    add(
        "pr-project-beside-listed-and-ordinary-deny",
        pr_guard,
        "gh pr create --head project/ALPHA --base tranche/2-tranche-2 --body 'Rolls-up: project ALPHA'",
        SHARED_ROOT,
        False,
        {"CONVEYOR_PR_ISSUES_JSON": json.dumps(listed_issues), "CONVEYOR_PR_OPEN_PRS_JSON": json.dumps([listed_row, other_row])},
    )

    # ---- PR-flag guard (draft create, squash/delete-branch merge) -----------------------
    # @verify=claude-flow.hooks.2 draft create and squash/delete-branch merge are denied;
    #   gh pr merge <n> --auto is allowed
    add("pr-flag-draft-deny", pr_flags_guard, "gh pr create --head issue/39-x --draft --body 'x'", ROOT, False)
    add("pr-flag-draft-short-deny", pr_flags_guard, "gh pr create -d", ROOT, False)
    add("pr-flag-squash-deny", pr_flags_guard, "gh pr merge 123 --squash", ROOT, False)
    add("pr-flag-squash-short-deny", pr_flags_guard, "gh pr merge 123 -s", ROOT, False)
    add("pr-flag-delete-branch-deny", pr_flags_guard, "gh pr merge 123 --delete-branch", ROOT, False)
    add("pr-flag-delete-branch-short-deny", pr_flags_guard, "gh pr merge 123 -d", ROOT, False)
    add("pr-flag-auto-allow", pr_flags_guard, "gh pr merge 123 --auto", ROOT, True)
    add("pr-flag-auto-plus-delete-deny", pr_flags_guard, "gh pr merge 123 --auto --delete-branch", ROOT, False)
    add("pr-flag-plain-merge-allow", pr_flags_guard, "gh pr merge 123", ROOT, True)
    add("pr-flag-create-no-draft-allow", pr_flags_guard, "gh pr create --head issue/39-x --body 'x'", ROOT, True)
    add("pr-flag-global-repo-squash-deny", pr_flags_guard, "gh -R nonagenticai/conveyor pr merge 123 --squash", ROOT, False)
    add("pr-flag-other-repo-allow", pr_flags_guard, "gh pr merge 123 -R other/repo --squash", ROOT, True)
    add("pr-flag-bash-c-deny", pr_flags_guard, 'bash -c "gh pr merge 1 --squash"', ROOT, False)
    add("pr-flag-mention-allow", pr_flags_guard, "echo gh pr create --draft", ROOT, True)
    add("pr-flag-heredoc-allow", pr_flags_guard, "cat > /tmp/doc.md <<'EOF'\ngh pr merge 1 --squash\nEOF", ROOT, True)
    add("pr-flag-unparseable-allow", pr_flags_guard, "gh pr merge 'unterminated", ROOT, True)
    # ---- ADR 0044 base-aware squash (HBM.4, HBM.5) ----
    project_base = {"CONVEYOR_PR_BASE_JSON": json.dumps({"123": "project/T1"})}
    tranche_base = {"CONVEYOR_PR_BASE_JSON": json.dumps({"123": "tranche/2-tranche-2"})}
    main_base = {"CONVEYOR_PR_BASE_JSON": json.dumps({"123": "main"})}
    add("pr-flag-squash-project-allow", pr_flags_guard, "gh pr merge 123 --squash", ROOT, True, project_base)
    add("pr-flag-squash-tranche-allow", pr_flags_guard, "gh pr merge 123 -s", ROOT, True, tranche_base)
    add("pr-flag-squash-main-pin-deny", pr_flags_guard, "gh pr merge 123 --squash", ROOT, False, main_base)
    add("pr-flag-squash-unknown-base-deny", pr_flags_guard, "gh pr merge 123 --squash", ROOT, False)
    add(
        "pr-flag-squash-project-delete-deny",
        pr_flags_guard,
        "gh pr merge 123 --squash --delete-branch",
        ROOT,
        False,
        project_base,
    )
    add(
        "pr-flag-delete-main-pin-deny",
        pr_flags_guard,
        "gh pr merge 123 --delete-branch",
        ROOT,
        False,
        main_base,
    )

    # The queue-arming guard shells out to queue_latency.py (which calls `gh`). Stub it for the
    # matrix: PR 4242 is the red-preflight shape; every other merge reaches the flag checks.
    # The real guard's refusal and fail-closed paths are exercised by MQLAT.8.
    real_queue_guard = pr_flags_guard._QUEUE_GUARD

    def queue_guard_stub(command, cwd, repo_root):
        if "4242" in command:
            return False, "PR merge denied: queue arming refused for PR #4242 (stub)"
        return True, "queue arming guard allowed (stub)"

    pr_flags_guard._QUEUE_GUARD = queue_guard_stub
    add("pr-flag-arming-guard-deny", pr_flags_guard, "gh pr merge 4242 --auto", ROOT, False)
    add("pr-flag-arming-guard-allow", pr_flags_guard, "gh pr merge 123 --auto", ROOT, True)

    with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False) as fh:
        fh.write(COMPLETE_BODY)
        body_file = fh.name
    # A delivery work package closes its parent and every absorbed unit (2026-12-01).
    with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False) as fh:
        fh.write(COMPLETE_BODY + "\nCloses #40\n")
        package_body_file = fh.name
    try:
        add(
            "pr-body-file-allow",
            pr_guard,
            f"gh pr create --head issue/39-x --body-file {body_file}",
            ROOT,
            True,
        )
        add(
            "pr-body-file-missing-allow",
            pr_guard,
            f"gh pr create --head issue/39-x --body-file {body_file}.missing",
            ROOT,
            True,  # unreadable body file = fail open
        )
        add(
            "pr-package-multi-closes-allow",
            pr_guard,
            f"gh pr create --head issue/39-x --body-file {package_body_file}",
            ROOT,
            True,
        )

        failures = 0
        for name, mod, command, cwd, expect_allow, env in cases:
            saved = {key: os.environ.get(key) for key in env}
            os.environ.update(env)
            try:
                ok, reason = mod.decide(command, cwd)
            finally:
                for key, value in saved.items():
                    if value is None:
                        os.environ.pop(key, None)
                    else:
                        os.environ[key] = value
            verdict = "PASS" if ok == expect_allow else "FAIL"
            if verdict == "FAIL":
                failures += 1
            print(f"{verdict:4} {name:34} expected={'allow' if expect_allow else 'deny ':5} "
                  f"got={'allow' if ok else 'deny ':5} {reason}")

        # @verify=CIGUARD.1 the refusal names every heading the body lacks
        ok, reason = pr_guard.decide(
            "gh pr create --head issue/39-x --body 'Closes #39'", SHARED_ROOT
        )
        named = (not ok) and all(f"`{label}`" in reason for label in SECTION_LABELS)
        print(f"{'PASS' if named else 'FAIL':4} {'pr-refusal-names-all-gaps':34} "
              f"named={named}")
        extras += 1
        if not named:
            failures += 1

        # @verify=CIGUARD.1 a partial body names only the heading it lacks
        ok, reason = pr_guard.decide(
            f"gh pr create --head issue/39-x --body '{PARTIAL_BODY}'", SHARED_ROOT
        )
        exact = (
            not ok
            and "`Definition of done`" in reason
            and "`User story`" not in reason
            and "`Acceptance criteria`" not in reason
            and "`Definition of ready`" not in reason
        )
        print(f"{'PASS' if exact else 'FAIL':4} {'pr-refusal-names-only-gap':34} "
              f"exact={exact}")
        extras += 1
        if not exact:
            failures += 1

        # No admission cap (owner decision 2026-12-01, #1168, supersedes #1111/#1113). The
        # guard's surface must not carry the count read at all, so a later edit cannot quietly
        # restore a rule the delivery authority says does not exist.
        cap_surface = [
            name
            for name in ("ADMISSION_CAP", "open_issue_pr_heads", "programme_issue")
            if hasattr(pr_guard, name)
        ]
        print(f"{'PASS' if not cap_surface else 'FAIL':4} {'cap-surface-absent':34} "
              f"removed={'none' if not cap_surface else cap_surface}")
        if cap_surface:
            failures += 1
    finally:
        pr_flags_guard._QUEUE_GUARD = real_queue_guard
        os.unlink(body_file)
        if created:
            subprocess.run(
                ["git", "-C", SHARED_ROOT,"worktree", "remove", "--force", wt],
                check=False,
                capture_output=True,
            )

    # ---- over-cap lane guard ---------------------------------------------------------------
    # The WIP cap at branch creation (#1926; owner direction 2026-12-07, set at eight lanes on
    # 2026-12-08; twenty-four on 2026-12-10; thirty on 2026-12-13; fifty on 2026-12-15;
    # one hundred on 2026-12-30, #2008/#2066). The count is pinned through
    # WIP_LANE_COUNT -- the hook's documented test/emergency path -- so no case touches GitHub,
    # and the override log is a temp file.
    # @verify=WIPCAP.1 the cap admits the live queue: cap-1 lanes admitted, cap refused
    # @verify=CAP8.1 the module boundary: the fixtures derive from `scripts/ci/wip.py` LANE_CAP
    # @verify=CAP8.2 the contract states the decided cap: docs/plans/03-DELIVERY.md names it
    #   (bound here; proven by the doc greps in the PR)
    # @verify=CAP8.3 the hook boundary: cap-1 lanes admitted, cap refused, override admitted
    # @verify=CAP8.4 a lane on a closed issue is residue, named in the deny, never counted
    # @verify=CAP30.1 the module boundary derives from LANE_CAP: 29 below, 30 at, 31 over
    # @verify=CAP30.2 the hook fallback equals the gate constant (cap-fallback-matches below)
    # @verify=CAP30.3 cap-1 lanes are admitted and cap lanes are refused (lane_cases + override)
    # @verify=CAP30.4 the documents state the gate's thirty (cap-documents-match below)
    # @verify=CAP30.5 a served over-cap value names cap 30 (control_snapshot reads wip.LANE_CAP)
    def lane_decide(command, count, log=None):
        saved = {key: os.environ.get(key) for key in ("WIP_LANE_COUNT", "WIP_OVERRIDE_LOG")}
        os.environ["WIP_LANE_COUNT"] = str(count)
        os.environ.pop("WIP_OVERRIDE_LOG", None)
        if log is not None:
            os.environ["WIP_OVERRIDE_LOG"] = log
        try:
            return lane_guard.decide(command, ROOT)
        finally:
            for key, value in saved.items():
                if value is None:
                    os.environ.pop(key, None)
                else:
                    os.environ[key] = value

    cap = lane_guard.LANE_CAP
    sys.path.insert(0, os.path.join(ROOT, "scripts", "ci"))
    import wip as project_wip

    # #2461 P1: the boundary derives from the constant — cap-1 below, cap at it, cap+1 over.
    boundary_ok = (
        not project_wip.cap_state(project_wip.LANE_CAP - 1)["at_cap"]
        and not project_wip.cap_state(project_wip.LANE_CAP - 1)["over"]
        and project_wip.cap_state(project_wip.LANE_CAP)["at_cap"]
        and not project_wip.cap_state(project_wip.LANE_CAP)["over"]
        and project_wip.cap_state(project_wip.LANE_CAP + 1)["over"]
    )
    print(
        f"{'PASS' if boundary_ok else 'FAIL':4} {'cap-module-boundary':34} "
        f"cap={project_wip.LANE_CAP}"
    )
    if not boundary_ok:
        failures += 1

    # The hook's `except Exception` fallback is what a tree without `scripts/ci/wip.py` reads, so
    # it is load-bearing: it must equal the constant the gate reads (#2103). The fixture parses
    # the source because the fallback only executes when the import fails.
    hook_source = open(
        os.path.join(HOOKS, "block-over-cap-lane.py"), encoding="utf-8"
    ).read()
    fallback = int(
        hook_source.split("except Exception:", 1)[1].split("LANE_CAP =", 1)[1].split()[0]
    )
    fallback_ok = fallback == project_wip.LANE_CAP == lane_guard.LANE_CAP
    print(
        f"{'PASS' if fallback_ok else 'FAIL':4} {'cap-fallback-matches':34} "
        f"fallback={fallback} gate={project_wip.LANE_CAP}"
    )
    if not fallback_ok:
        failures += 1

    # No document may state a number the gate does not enforce.
    stale = []
    for path in (
        "docs/plans/03-DELIVERY.md",
        ".claude/skills/issue-pickup/SKILL.md",
        ".claude/skills/conveyor-refusals/SKILL.md",
        "CLAUDE.md",
        "docs/plans/work-package-pr-lineage.md",
    ):
        text = open(os.path.join(ROOT, path), encoding="utf-8").read()
        for phrase in (
            "cap of eight",
            "eight active lanes",
            "currently eight",
            "cap of twenty-four",
            "twenty-four active lanes",
            "currently twenty-four",
            "cap of thirty",
            "thirty active lanes",
            "currently thirty",
            "cap of fifty",
            "cap fifty,",
            "`LANE_CAP`, fifty",
            "`scripts/ci/wip.py`, fifty",
            "fifty active lanes",
            "fifty or more lanes",
            "below fifty",
            "currently fifty",
            "cap 50",
        ):
            if phrase in text:
                stale.append(f"{path}: {phrase}")
        if path == "docs/plans/03-DELIVERY.md" and "one hundred active lanes" not in text:
            stale.append(f"{path}: does not name one hundred")
    stale_ok = not stale
    print(f"{'PASS' if stale_ok else 'FAIL':4} {'cap-documents-match':34} stale={stale or 'none'}")
    if not stale_ok:
        failures += 1

    lane_cases = [
        (f"lane-{cap - 1}-switch-allow", "git switch -c issue/1927-next", cap - 1, True),
        (f"lane-{cap - 1}-checkout-allow", "git checkout -b issue/1927-next", cap - 1, True),
        (f"lane-{cap - 1}-attached-allow", "git switch -cissue/1927-next", cap - 1, True),
        (f"lane-{cap}-switch-deny", "git switch -c issue/1927-next", cap, False),
        (f"lane-{cap}-checkout-deny", "git checkout -b issue/1927-next", cap, False),
        (
            f"lane-{cap}-worktree-deny",
            "git worktree add -b issue/1927-next .worktrees/issue-1927",
            cap,
            False,
        ),
        (f"lane-{cap}-bash-c-deny", "bash -c 'git switch -c issue/1927-next'", cap, False),
        (f"lane-{cap}-rescue-allow", "git switch -c rescue/dead-lane", cap, True),
        (f"lane-{cap}-automation-allow", "git checkout -b automation/refresh", cap, True),
        (f"lane-{cap}-project-allow", "git switch -c project/T1", cap, True),
        (f"lane-{cap}-tranche-allow", "git switch -c tranche/0-tranche-0", cap, True),
        (
            f"lane-{cap}-heredoc-allow",
            "cat > /tmp/doc.md <<'EOF'\ngit switch -c issue/1927-next\nEOF",
            cap,
            True,
        ),
        # Work-package branches (ADR 0043) are lanes at the cap too.
        (f"wp-lane-{cap - 1}-allow", "git switch -c wp/ARCH-BIZ-b9e20b7d-example", cap - 1, True),
        (f"wp-lane-{cap}-switch-deny", "git switch -c wp/ARCH-BIZ-b9e20b7d-example", cap, False),
        (
            f"wp-lane-{cap}-worktree-deny",
            "git worktree add -b wp/ARCH-BIZ-b9e20b7d-example .worktrees/wp-b9e20b7d",
            cap,
            False,
        ),
        (f"wp-lane-{cap}-rescue-allow", "git switch -c rescue/dead-lane", cap, True),
    ]
    for name, command, count, expect_allow in lane_cases:
        ok, reason = lane_decide(command, count)
        verdict = "PASS" if ok == expect_allow else "FAIL"
        if verdict == "FAIL":
            failures += 1
        print(f"{verdict:4} {name:34} expected={'allow' if expect_allow else 'deny ':5} "
              f"got={'allow' if ok else 'deny ':5} {reason}")

    # The deny names the count, the cap, the lanes, the override syntax, the dead-claim audit
    # and -- when the board reports it -- the closed-issue residue the reaper may remove.
    saved_count = lane_guard.lane_count
    lane_guard.lane_count = lambda: {
        "count": 9,
        "cap": 8,
        "lanes": ["#950", "#951"],
        "residue": ["issue/12-old"],
        "source": "board",
    }
    try:
        ok, reason = lane_guard.decide("git switch -c issue/1927-next", ROOT)
    finally:
        lane_guard.lane_count = saved_count
    deny_ok = not ok and all(
        needle in reason
        for needle in (
            "9 active lane(s)",
            "cap of 8",
            "#950",
            "WIP_OVERRIDE=",
            "Residue",
            "issue/12-old",
            "aa-board-janitor",
        )
    )
    print(f"{'PASS' if deny_ok else 'FAIL':4} {'lane-deny-message':34} "
          f"needles={'present' if deny_ok else 'missing'}")
    if not deny_ok:
        failures += 1

    # At the cap an audited reason admits the lane and appends one JSON line to the log.
    with tempfile.NamedTemporaryFile("w", suffix=".log", delete=False) as fh:
        override_log = fh.name
    try:
        ok, reason = lane_decide(
            'WIP_OVERRIDE="drain to the cap by 2026-12-10" git switch -c issue/1927-next',
            cap,
            log=override_log,
        )
        try:
            with open(override_log, encoding="utf-8") as fh:
                entries = [json.loads(line) for line in fh if line.strip()]
        except (OSError, json.JSONDecodeError):
            entries = []
        override_ok = (
            ok
            and len(entries) == 1
            and entries[0].get("lane") == "issue/1927-next"
            and entries[0].get("count") == cap
            and "drain to the cap" in entries[0].get("reason", "")
            and bool(entries[0].get("cwd"))
        )
        print(f"{'PASS' if override_ok else 'FAIL':4} {f'lane-{cap}-override-allow':34} "
              f"allowed={ok} log_lines={len(entries)}")
        if not override_ok:
            failures += 1
    finally:
        os.unlink(override_log)

    # An unreadable count allows the lane and says so, with the cause. The board is a stand-in
    # that hangs, fails or prints junk, so the real `lane_count` runs and nothing touches GitHub.
    def lane_uncounted(board_source, timeout):
        """(allowed, reason, the hook's stdout, its audit lines) over a stand-in board."""
        with tempfile.TemporaryDirectory() as fake_root:
            os.makedirs(os.path.join(fake_root, "scripts", "ci"))
            with open(
                os.path.join(fake_root, "scripts", "ci", "board.py"), "w", encoding="utf-8"
            ) as fh:
                fh.write(board_source)
            saved = (
                lane_guard.REPO_ROOT,
                lane_guard.COUNT_TIMEOUT_SECONDS,
                sys.stdin,
                os.environ.pop("WIP_LANE_COUNT", None),
                os.environ.get("WIP_OVERRIDE_LOG"),
            )
            log = os.path.join(fake_root, "audit.log")
            os.environ["WIP_OVERRIDE_LOG"] = log
            lane_guard.REPO_ROOT, lane_guard.COUNT_TIMEOUT_SECONDS = fake_root, timeout
            command = "git switch -c issue/1927-next"
            payload = {"tool_name": "Bash", "tool_input": {"command": command}, "cwd": ROOT}
            out = io.StringIO()
            try:
                ok, reason = lane_guard.decide(command, ROOT)
                sys.stdin = io.StringIO(json.dumps(payload))
                with contextlib.redirect_stdout(out), contextlib.redirect_stderr(io.StringIO()):
                    try:
                        lane_guard.main()
                    except SystemExit:
                        pass
            finally:
                lane_guard.REPO_ROOT, lane_guard.COUNT_TIMEOUT_SECONDS, sys.stdin = saved[:3]
                for key, value in (
                    ("WIP_LANE_COUNT", saved[3]),
                    ("WIP_OVERRIDE_LOG", saved[4]),
                ):
                    if value is None:
                        os.environ.pop(key, None)
                    else:
                        os.environ[key] = value
            logged = []
            if os.path.exists(log):
                with open(log, encoding="utf-8") as fh:
                    logged = [json.loads(line) for line in fh if line.strip()]
        return ok, reason, out.getvalue(), logged

    for name, source, timeout, cause in (
        ("lane-count-timeout-visible", "import time\ntime.sleep(5)\n", 0.5, "took longer than"),
        (
            "lane-count-unknown-allow",
            "import sys\nprint('board: gh failed', file=sys.stderr)\nsys.exit(2)\n",
            20,
            "exited 2: board: gh failed",
        ),
        ("lane-count-junk-allow", "print('[]')\n", 20, "no JSON object"),
    ):
        ok, reason, stdout, logged = lane_uncounted(source, timeout)
        try:
            shown = json.loads(stdout)
        except json.JSONDecodeError:
            shown = {}
        specific = shown.get("hookSpecificOutput") or {}
        unknown_ok = (
            ok
            and "unknown" in reason
            and "allowed (fail open)" in reason
            and cause in reason
            and cause in shown.get("systemMessage", "")
            and "NOT enforced" in shown.get("systemMessage", "")
            and cause in specific.get("additionalContext", "")
            and "permissionDecision" not in specific
            # One line per decision: `decide` ran once directly and once through `main`.
            and len(logged) == 2
            and all(
                entry.get("tag") == "lane-count-unknown"
                and entry.get("repo") == "nonagenticai/conveyor"
                and entry.get("lane") == "issue/1927-next"
                and cause in entry.get("cause", "")
                and bool(entry.get("timestamp"))
                for entry in logged
            )
        )
        print(f"{'PASS' if unknown_ok else 'FAIL':4} {name:34} allowed={ok} reason={reason}")
        if not unknown_ok:
            failures += 1

    # ---- session-thrash guard ---------------------------------------------------------------
    # Measured over 72 conveyor transcripts: 52/72 sessions ran a `for … $(seq) … gh … sleep`
    # loop (1,572 occurrences), 36 used a filler sleep (274), and 22 ran one command >=8 times.
    # @verify=thrash.1 a shell CI-poll loop is refused and names Monitor + run_in_background
    # @verify=thrash.2 a filler sleep is refused; a condition wait and a real chain are allowed
    # @verify=thrash.3 the seventh identical call runs, the eighth is refused, a reason admits it
    thrash_state = tempfile.mkdtemp(prefix="thrash-state-")
    try:
        def thrash_decide(command, key="fixture"):
            return thrash_guard.decide(command, key, state_dir=thrash_state)

        loop = "for i in $(seq 1 50); do gh pr view 1 --json state; sleep 30; done"
        ok, reason = thrash_decide(loop)
        loop_ok = not ok and "Monitor" in reason and "run_in_background" in reason
        print(f"{'PASS' if loop_ok else 'FAIL':4} {'thrash-loop-deny':34} "
              f"allowed={ok} names-routes={loop_ok}")
        if not loop_ok:
            failures += 1

        filler_deny, _ = thrash_decide("sleep 45; echo waited")
        until_allow, _ = thrash_decide(
            "until gh pr view 1 --json state >/dev/null; do sleep 5; done"
        )
        chain_allow, _ = thrash_decide(
            "sleep 2 && curl -sS -o /dev/null -w '%{http_code}' http://127.0.0.1:3000/health"
        )
        heredoc_allow, _ = thrash_decide(
            "cat > /tmp/doc.md <<'EOF'\nfor i in $(seq 1 3); do gh pr view 1; sleep 1; done\nEOF"
        )
        filler_ok = (not filler_deny) and until_allow and chain_allow and heredoc_allow
        print(f"{'PASS' if filler_ok else 'FAIL':4} {'thrash-filler-until-heredoc':34} "
              f"filler={filler_deny} until={until_allow} chain={chain_allow} heredoc={heredoc_allow}")
        if not filler_ok:
            failures += 1

        same = "grep -n open_params src/destinations/state.rs"
        admitted = [thrash_decide(same)[0] for _ in range(7)]
        eighth, eighth_reason = thrash_decide(same)
        repeat_ok = all(admitted) and not eighth and "its 8 time" in eighth_reason
        print(f"{'PASS' if repeat_ok else 'FAIL':4} {'thrash-repeat-8-deny':34} "
              f"first7={all(admitted)} eighth={eighth}")
        if not repeat_ok:
            failures += 1

        thrash_guard.AUDIT_LOG = os.path.join(thrash_state, "audit.log")
        override_ok, _ = thrash_decide(
            'THRASH_OVERRIDE="the fixture proves the audited path" ls'
        )
        try:
            with open(thrash_guard.AUDIT_LOG, encoding="utf-8") as fh:
                audited = [json.loads(line) for line in fh if line.strip()]
        except (OSError, json.JSONDecodeError):
            audited = []
        override_ok = override_ok and len(audited) == 1 and "audited path" in audited[0].get("reason", "")
        print(f"{'PASS' if override_ok else 'FAIL':4} {'thrash-override-allow':34} "
              f"allowed={override_ok} log_lines={len(audited)}")
        if not override_ok:
            failures += 1
    finally:
        import shutil

        shutil.rmtree(thrash_state, ignore_errors=True)

    # ---- unfinished-push guard (#2242) ------------------------------------------------------
    # A push is not a checkpoint. The denial strings and the subject regex mirror
    # `scripts/ci/push-check.sh`. Fixtures are throwaway repos; the guard reads local refs only.
    # A clean outgoing range is allowed; push.1 binds in scripts/ci/tests/push_check.sh so the id
    # has exactly one tagged test among this PR's changed files.
    # @verify=push.2 a wip/fixup subject denies and the message names the sha and subject
    # @verify=push.3 an all-marker (or empty) range is exempt
    # push.4 a non-empty PUSH_OVERRIDE admits and writes one log line
    # push.5 an unresolved cwd or an unparseable command fails open
    push_repos: list[str] = []
    try:
        clean = make_push_repo([("feat: add the thing", False)])
        push_repos.append(clean)
        ok, reason = push_guard.decide("git push", clean)
        clean_ok = ok
        print(f"{'PASS' if clean_ok else 'FAIL':4} {'push-clean-allow':34} "
              f"allowed={ok} reason={reason}")
        if not clean_ok:
            failures += 1

        wip = make_push_repo([("wip: half done", False)])
        push_repos.append(wip)
        wip_sha = subprocess.run(
            ["git", "-C", wip, "rev-parse", "HEAD"],
            capture_output=True,
            text=True,
            check=True,
        ).stdout.strip()
        ok, reason = push_guard.decide("git push", wip)
        wip_ok = (
            not ok
            and wip_sha in reason
            and "wip: half done" in reason
            and "Refused: git push carries unfinished commits" in reason
            and "bash scripts/ci/push-check.sh" in reason
            and 'PUSH_OVERRIDE="why"' in reason
        )
        print(f"{'PASS' if wip_ok else 'FAIL':4} {'push-wip-deny-names':34} "
              f"denied={not ok} names-sha={wip_sha in reason}")
        if not wip_ok:
            failures += 1

        fixup = make_push_repo([("fixup! feat: add the thing", False)])
        push_repos.append(fixup)
        ok, reason = push_guard.decide("git push", fixup)
        fixup_ok = not ok
        print(f"{'PASS' if fixup_ok else 'FAIL':4} {'push-fixup-deny':34} denied={not ok}")
        if not fixup_ok:
            failures += 1

        marker = make_push_repo([("claim: issue/2242 pickup", False), ("lane: start", True)])
        push_repos.append(marker)
        ok, reason = push_guard.decide("git push", marker)
        marker_ok = ok
        print(f"{'PASS' if marker_ok else 'FAIL':4} {'push-marker-allow':34} "
              f"allowed={ok} reason={reason}")
        if not marker_ok:
            failures += 1

        override = make_push_repo([("wip: parked", False)])
        push_repos.append(override)
        ok, reason = push_guard.decide('PUSH_OVERRIDE="test reason" git push', override)
        common = subprocess.run(
            ["git", "-C", override, "rev-parse", "--git-common-dir"],
            capture_output=True,
            text=True,
            check=True,
        ).stdout.strip()
        if not os.path.isabs(common):
            common = os.path.join(override, common)
        try:
            with open(
                os.path.join(common, "conveyor-push-override.log"), encoding="utf-8"
            ) as fh:
                log_lines = [line for line in fh if line.strip()]
        except OSError:
            log_lines = []
        override_ok = (
            ok
            and len(log_lines) == 1
            and log_lines[0].split("\t", 1)[-1].strip() == "test reason"
        )
        print(f"{'PASS' if override_ok else 'FAIL':4} {'push-override-allow-log':34} "
              f"allowed={ok} log_lines={len(log_lines)}")
        if not override_ok:
            failures += 1

        unresolved, _ = push_guard.decide("git push", "/nonexistent/push-guard-dir")
        garbage, _ = push_guard.decide("git push 'unterminated", clean)
        fail_open_ok = unresolved and garbage
        print(f"{'PASS' if fail_open_ok else 'FAIL':4} {'push-unresolved-garbage-allow':34} "
              f"unresolved={unresolved} garbage={garbage}")
        if not fail_open_ok:
            failures += 1
    finally:
        import shutil

        for path in push_repos:
            shutil.rmtree(path, ignore_errors=True)

    # ---- ungated-PR gate guard --------------------------------------------------------------
    # The stamp is `<full HEAD sha> <epoch>` in the worktree's git dir; `gate-affected.sh` writes
    # it on a pass. The guard owns only a checkout whose common git dir is THIS repo's, so a
    # temp repo elsewhere is not owned (it fails open) and the fixture must be a linked worktree
    # of this repo. We always create a fresh one: `linked_worktree()` may lend another session's
    # live worktree, and writing a stamp into its git dir would corrupt that session's gate.
    # The stamp fixture uses the repo's own HEAD; the "older commit" is a synthetic SHA, so the
    # fixture needs no history and adds no commit object (CI checks out shallow).
    # @verify=gatepr.1 no stamp denies and names the sanctioned gate script
    # @verify=gatepr.2 a stamp naming HEAD with a fresh epoch is admitted
    # @verify=gatepr.3 a stamp naming another commit denies and names both SHAs
    # @verify=gatepr.4 a stamp older than the TTL denies and states the bound the code enforces
    # @verify=gatepr.5 a reasoned GATE_OVERRIDE is admitted and one audit line names it
    # @verify=gatepr.7 merge, another repo, an unbalanced quote and a plain echo all fail open
    # @verify=gatepr.8 a separate clone of this repository is governed by its remote; another
    # repository's clone is out of scope
    def fresh_worktree() -> str:
        path = tempfile.mkdtemp(prefix="gate-pr-")
        os.rmdir(path)  # `worktree add` wants an absent target
        subprocess.run(
            ["git", "-C", SHARED_ROOT, "worktree", "add", "--detach", "--no-checkout", path, "HEAD"],
            check=True,
            capture_output=True,
        )
        return path

    def worktree_git_dir(path: str) -> str:
        return subprocess.run(
            ["git", "-C", path, "rev-parse", "--absolute-git-dir"],
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()

    def stamp(git_dir: str, sha: str, epoch: int) -> None:
        with open(os.path.join(git_dir, "conveyor-gate-ok"), "w", encoding="utf-8") as fh:
            fh.write(f"{sha} {epoch}\n")

    def gate_check(tag: str, ok: bool, detail: str = "") -> None:
        nonlocal failures
        verdict = "PASS" if ok else "FAIL"
        if not ok:
            failures += 1
        print(f"{verdict:4} {tag:34} {detail}")

    pr_create = "gh pr create --fill"
    now = int(time.time())
    gate_wt = fresh_worktree()
    try:
        git_dir = worktree_git_dir(gate_wt)

        def rev_parse(rev: str) -> str:
            return subprocess.run(
                ["git", "-C", gate_wt, "rev-parse", rev],
                check=True,
                capture_output=True,
                text=True,
            ).stdout.strip()

        head = rev_parse("HEAD")
        # A synthetic different SHA, never `HEAD~1`: CI checks out shallow, the hook compares
        # strings only, and a missing parent would crash the fixture there while passing locally.
        older = "0" * 40 if head != "0" * 40 else "1" * 40

        ok, reason = gate_pr_guard.decide(pr_create, gate_wt)
        gate_check(
            "gatepr.1-no-stamp-deny",
            not ok and "bash scripts/ci/gate-affected.sh" in reason,
            f"allowed={ok} {reason.splitlines()[0]}",
        )

        stamp(git_dir, head, now)
        ok, reason = gate_pr_guard.decide(pr_create, gate_wt)
        # decide() reports success with a generic reason; the allow is the evidence, since the
        # same fixture denied in gatepr.1 with no stamp.
        gate_check("gatepr.2-fresh-head-allow", ok, f"allowed={ok}")

        stamp(git_dir, older, now)
        ok, reason = gate_pr_guard.decide(pr_create, gate_wt)
        gate_check(
            "gatepr.3-other-commit-deny",
            not ok and older[:12] in reason and head[:12] in reason,
            f"allowed={ok} stamped={older[:12]} head={head[:12]}",
        )

        stamp(git_dir, head, now - 3600)
        ok, reason = gate_pr_guard.decide(pr_create, gate_wt)
        # The bound is pinned as a LITERAL (`TTL_SECONDS` is 1800 -> 30 minutes), not formatted
        # from the constant under test. An assertion that reads `TTL_SECONDS` back out of the
        # module passes for every value of it — the same vacuity this case used to have: it
        # asserted `"60 minutes" in reason`, and the fixture's age is 60 minutes, so the
        # substring came from the AGE and the case held for TTL_SECONDS of 1800, 3600, 900 and
        # 7200 alike. The literal is anchored by the words "the bound is", which only the bound
        # clause produces, and the fixture's age stays 60 — never equal to the bound — so the
        # two numbers cannot be confused again. Varying `TTL_SECONDS` fails this case, which is
        # what forces `conveyor-refusals/SKILL.md` to be re-checked alongside the constant.
        gate_check(
            "gatepr.4-stale-stamp-deny",
            not ok
            and "stale" in reason
            and "the bound is 30 minutes" in reason
            and "minutes ago (the bound is" in reason,
            f"allowed={ok} {reason.splitlines()[0]}",
        )

        # GATE_OVERRIDE is matched before any parsing or repo lookup; the audit line names it.
        try:
            with open(gate_pr_guard.AUDIT_LOG, encoding="utf-8") as fh:
                before = sum(1 for line in fh if line.strip())
        except OSError:
            before = 0
        ok, reason = gate_pr_guard.decide(
            'GATE_OVERRIDE="a deliberate reason" ' + pr_create, gate_wt
        )
        try:
            with open(gate_pr_guard.AUDIT_LOG, encoding="utf-8") as fh:
                lines = [line for line in fh if line.strip()]
        except OSError:
            lines = []
        gate_check(
            "gatepr.5-override-allow",
            ok and len(lines) == before + 1 and "a deliberate reason" in lines[-1],
            f"allowed={ok} log_lines={len(lines)}",
        )

        merge_ok, _ = gate_pr_guard.decide("gh pr merge 1", gate_wt)
        other_ok, _ = gate_pr_guard.decide("gh pr create -R other/repo --fill", gate_wt)
        quote_ok, _ = gate_pr_guard.decide('gh pr create --body "unterminated', gate_wt)
        echo_ok, _ = gate_pr_guard.decide("echo hi", gate_wt)
        gate_check("gatepr.7a-merge-allow", merge_ok, f"allowed={merge_ok}")
        gate_check("gatepr.7b-other-repo-allow", other_ok, f"allowed={other_ok}")
        gate_check("gatepr.7c-unbalanced-quote-allow", quote_ok, f"allowed={quote_ok}")
        gate_check("gatepr.7d-plain-echo-allow", echo_ok, f"allowed={echo_ok}")

        # gatepr.7e — the measured bypass shapes: a global flag before the subcommand, a command
        # substitution, wrapper flags, and a `-R` create from outside a repo. With no stamp each
        # must deny; the help form must still fail open.
        os.remove(os.path.join(git_dir, "conveyor-gate-ok"))
        for command in (
            "gh -R nonagenticai/conveyor pr create --fill",
            "url=$(gh pr create --fill)",
            "env -i gh pr create --fill",
            "timeout 10 gh pr create --fill",
            "nice -n 5 gh pr create --fill",
            "sudo -E gh pr create --fill",
            "xargs gh pr create --fill",
            "cd /tmp && gh pr create -R nonagenticai/conveyor --fill",
        ):
            ok, _ = gate_pr_guard.decide(command, gate_wt)
            gate_check("gatepr.7e-bypass-deny", not ok, f"allowed={ok} {command[:48]}")
        help_ok, _ = gate_pr_guard.decide("echo '$(gh pr create --help)'", gate_wt)
        gate_check("gatepr.7f-help-allow", help_ok, f"allowed={help_ok}")

        # gatepr.8 — a separate clone of this repository is governed by its remote (the common
        # git dir does not match); a clone of another repository stays out of scope. Neither has
        # a stamp, so the first must deny and the second must allow.
        import shutil as _shutil

        for name, remote, want in (
            ("gatepr.8a-clone-denies", "https://github.com/nonagenticai/conveyor.git", False),
            ("gatepr.8b-other-repo-allows", "https://github.com/nonagenticai/other.git", True),
        ):
            clone = tempfile.mkdtemp(prefix="gate-clone-")
            try:
                subprocess.run(["git", "-C", clone, "init", "-q"], check=True)
                subprocess.run(
                    ["git", "-C", clone, "-c", "user.email=t@e", "-c", "user.name=t",
                     "commit", "--allow-empty", "-q", "-m", "x"],
                    check=True,
                )
                subprocess.run(["git", "-C", clone, "remote", "add", "origin", remote], check=True)
                ok, _ = gate_pr_guard.decide("gh pr create --fill", clone)
                gate_check(name, ok == want, f"allowed={ok}")
            finally:
                _shutil.rmtree(clone, ignore_errors=True)
    finally:
        import shutil

        subprocess.run(
            ["git", "-C", SHARED_ROOT, "worktree", "remove", "--force", gate_wt],
            check=False,
            capture_output=True,
        )
        shutil.rmtree(gate_wt, ignore_errors=True)
        shutil.rmtree(AUDIT_TMP, ignore_errors=True)

    # ---- docs-only PR guard (owner directive 2026-12-28) -------------------------------------
    # A docs-only PR is refused before CI runner time is spent; its docs fold into the PR of the
    # project's code change or an open batch PR. The guard computes the branch diff against
    # origin/main in a real git repository, so each fixture is a throwaway repo with a pinned
    # origin/main.
    # @verify=docsonly.1 a docs-only branch is denied and names the batch route and the ci-manager
    # @verify=docsonly.2 a diff touching a code path is allowed
    # @verify=docsonly.3 a batch branch is exempt
    # @verify=docsonly.4 a project/ or tranche/ roll-up branch is exempt
    # @verify=docsonly.5 another repo's -R is out of scope
    # @verify=docsonly.6 a non-pr-create command is allowed
    # @verify=docsonly.7 an unreadable repo fails open
    # @verify=docsonly.9 --head judges the named branch, not the cwd HEAD
    # @verify=docsonly.10 missing origin/main fails open instead of judging HEAD~1..HEAD
    # @verify=docsonly.11 a shell-dynamic --head is judged on the cwd worktree
    docs_total = 0

    def docs_check(tag: str, ok: bool, detail: str = "") -> None:
        nonlocal failures, docs_total
        docs_total += 1
        if not ok:
            failures += 1
        print(f"{'PASS' if ok else 'FAIL':4} {tag:34} {detail}")

    def docs_repo(branch: str, files: list[tuple[str, str]]) -> str:
        """A throwaway repo on `branch`, its `origin/main` pinned at the base commit."""
        root = tempfile.mkdtemp(prefix="docs-only-")
        subprocess.run(["git", "-C", root, "init", "-q", "-b", "main"], check=True,
                       capture_output=True)
        subprocess.run(["git", "-C", root, "config", "user.email", "guard@example.com"],
                       check=True, capture_output=True)
        subprocess.run(["git", "-C", root, "config", "user.name", "Guard Test"], check=True,
                       capture_output=True)
        subprocess.run(["git", "-C", root, "config", "commit.gpgsign", "false"], check=True,
                       capture_output=True)
        subprocess.run(["git", "-C", root, "commit", "--allow-empty", "-q", "-m", "base"],
                       check=True, capture_output=True)
        base = subprocess.run(["git", "-C", root, "rev-parse", "HEAD"], check=True,
                              capture_output=True, text=True).stdout.strip()
        subprocess.run(["git", "-C", root, "update-ref", "refs/remotes/origin/main", base],
                       check=True, capture_output=True)
        subprocess.run(
            ["git", "-C", root, "remote", "add", "origin",
             "https://github.com/nonagenticai/conveyor.git"],
            check=True,
            capture_output=True,
        )
        subprocess.run(["git", "-C", root, "checkout", "-q", "-b", branch], check=True,
                       capture_output=True)
        for path, text in files:
            full = os.path.join(root, path)
            os.makedirs(os.path.dirname(full), exist_ok=True)
            with open(full, "w", encoding="utf-8") as fh:
                fh.write(text)
        subprocess.run(["git", "-C", root, "add", "-A"], check=True, capture_output=True)
        subprocess.run(["git", "-C", root, "commit", "-qm", "change"], check=True,
                       capture_output=True)
        return root

    docs_repos: list[str] = []
    try:
        # docsonly.1 — a docs-only branch is refused, naming the fold route and the ci-manager.
        repo = docs_repo("issue/4333-docs-update", [("docs/plans/note.md", "# note\n")])
        docs_repos.append(repo)
        ok, reason = docs_only_guard.decide("gh pr create --fill", repo)
        docs_check(
            "docsonly.1-docs-only-deny",
            (not ok)
            and "docs-only PRs are refused" in reason
            and "batch" in reason
            and "ci-manager" in reason,
            f"allowed={ok} {reason.splitlines()[0] if reason else ''}",
        )

        # docsonly.2 — a diff that also touches a code path is a code PR, not a docs-only PR.
        repo = docs_repo(
            "issue/4333-fix",
            [("docs/plans/note.md", "# note\n"), ("scripts/ci/x.py", "x = 1\n")],
        )
        docs_repos.append(repo)
        ok, _ = docs_only_guard.decide("gh pr create --fill", repo)
        docs_check("docsonly.2-code-and-docs-allow", ok, f"allowed={ok}")

        # A `.claude/` markdown file is a code path, not documentation.
        repo = docs_repo(
            "issue/4333-skill",
            [(".claude/skills/x/SKILL.md", "---\nname: x\n---\n")],
        )
        docs_repos.append(repo)
        ok, _ = docs_only_guard.decide("gh pr create --fill", repo)
        docs_check("docsonly.2b-claude-path-allow", ok, f"allowed={ok}")

        # docsonly.3 — a batch branch is exempt.
        repo = docs_repo("issue/4209-mega-batch-9", [("docs/plans/note.md", "# note\n")])
        docs_repos.append(repo)
        ok, _ = docs_only_guard.decide("gh pr create --fill", repo)
        docs_check("docsonly.3-batch-branch-allow", ok, f"allowed={ok}")

        # docsonly.4 — a project/ or tranche/ roll-up branch is exempt.
        for label, branch in (("project", "project/A1"), ("tranche", "tranche/1-x")):
            repo = docs_repo(branch, [("docs/plans/note.md", "# note\n")])
            docs_repos.append(repo)
            ok, _ = docs_only_guard.decide("gh pr create --fill", repo)
            docs_check(f"docsonly.4-rollup-{label}-allow", ok, f"allowed={ok}")

        # docsonly.5 — another repository's `-R` is out of scope.
        repo = docs_repos[0]
        ok, _ = docs_only_guard.decide("gh pr create -R other/repo --fill", repo)
        docs_check("docsonly.5-other-repo-allow", ok, f"allowed={ok}")

        # docsonly.6 — a command that does not create a PR is untouched.
        ok, _ = docs_only_guard.decide("gh pr view 4333", repo)
        docs_check("docsonly.6a-non-pr-create-allow", ok, f"allowed={ok}")
        ok, _ = docs_only_guard.decide("echo gh pr create", repo)
        docs_check("docsonly.6b-mention-allow", ok, f"allowed={ok}")
        ok, _ = docs_only_guard.decide("gh pr create --help", repo)
        docs_check("docsonly.6c-help-allow", ok, f"allowed={ok}")

        # docsonly.7 — an unreadable repo fails open: a cwd that is not a repo, and a repo with
        # no origin/main and a single commit (every diff form errors).
        missing = os.path.join(tempfile.gettempdir(), "docs-only-no-such-repo-xyz")
        ok, _ = docs_only_guard.decide("gh pr create --fill", missing)
        docs_check("docsonly.7a-unreadable-cwd-allow", ok, f"allowed={ok}")
        empty = tempfile.mkdtemp(prefix="docs-only-empty-")
        docs_repos.append(empty)
        subprocess.run(["git", "-C", empty, "init", "-q", "-b", "issue/1-x"], check=True,
                       capture_output=True)
        subprocess.run(
            ["git", "-C", empty, "remote", "add", "origin",
             "https://github.com/nonagenticai/conveyor.git"],
            check=True,
            capture_output=True,
        )
        subprocess.run(
            ["git", "-C", empty, "-c", "user.email=g@e", "-c", "user.name=g",
             "commit", "--allow-empty", "-q", "-m", "only"],
            check=True,
            capture_output=True,
        )
        ok, _ = docs_only_guard.decide("gh pr create --fill", empty)
        docs_check("docsonly.7b-no-base-allow", ok, f"allowed={ok}")

        # docsonly.10 — a repo with commits but no origin/main is unreadable and fails open; it
        # is never narrowed to HEAD~1..HEAD, which would judge only the docs tail and deny.
        nobase = tempfile.mkdtemp(prefix="docs-only-nobase-")
        docs_repos.append(nobase)
        subprocess.run(["git", "-C", nobase, "init", "-q", "-b", "issue/4333-nobase"],
                       check=True, capture_output=True)
        subprocess.run(["git", "-C", nobase, "config", "user.email", "g@e"], check=True,
                       capture_output=True)
        subprocess.run(["git", "-C", nobase, "config", "user.name", "g"], check=True,
                       capture_output=True)
        subprocess.run(["git", "-C", nobase, "config", "commit.gpgsign", "false"], check=True,
                       capture_output=True)
        subprocess.run(
            ["git", "-C", nobase, "remote", "add", "origin",
             "https://github.com/nonagenticai/conveyor.git"],
            check=True,
            capture_output=True,
        )
        code_path = os.path.join(nobase, "scripts", "ci", "base.py")
        os.makedirs(os.path.dirname(code_path), exist_ok=True)
        with open(code_path, "w", encoding="utf-8") as fh:
            fh.write("x = 1\n")
        subprocess.run(["git", "-C", nobase, "add", "-A"], check=True, capture_output=True)
        subprocess.run(["git", "-C", nobase, "commit", "-qm", "code base"], check=True,
                       capture_output=True)
        doc_path = os.path.join(nobase, "docs", "plans", "tail.md")
        os.makedirs(os.path.dirname(doc_path), exist_ok=True)
        with open(doc_path, "w", encoding="utf-8") as fh:
            fh.write("# tail\n")
        subprocess.run(["git", "-C", nobase, "add", "-A"], check=True, capture_output=True)
        subprocess.run(["git", "-C", nobase, "commit", "-qm", "docs tail"], check=True,
                       capture_output=True)
        ok, reason = docs_only_guard.decide("gh pr create --fill", nobase)
        docs_check(
            "docsonly.10-no-base-tail-docs-allow",
            ok and "origin/main" in reason,
            f"allowed={ok} {reason.splitlines()[0] if reason else ''}",
        )

        # docsonly.9 — `--head <branch>` judges that branch (resolved by git rev-parse), not the
        # cwd's checked-out HEAD; an unresolvable head fails open with the reason recorded.
        repo = docs_repo("issue/4333-code", [("scripts/ci/z.py", "z = 1\n")])
        docs_repos.append(repo)
        subprocess.run(
            ["git", "-C", repo, "checkout", "-q", "-b", "issue/4333-head-docs",
             "origin/main"],
            check=True,
            capture_output=True,
        )
        head_doc = os.path.join(repo, "docs", "plans", "head-note.md")
        os.makedirs(os.path.dirname(head_doc), exist_ok=True)
        with open(head_doc, "w", encoding="utf-8") as fh:
            fh.write("# head note\n")
        subprocess.run(["git", "-C", repo, "add", "-A"], check=True, capture_output=True)
        subprocess.run(["git", "-C", repo, "commit", "-qm", "docs head branch"], check=True,
                       capture_output=True)
        subprocess.run(["git", "-C", repo, "checkout", "-q", "issue/4333-code"], check=True,
                       capture_output=True)
        ok, reason = docs_only_guard.decide(
            "gh pr create --head issue/4333-head-docs --fill", repo
        )
        docs_check(
            "docsonly.9a-head-docs-branch-deny",
            (not ok) and "issue/4333-head-docs" in reason,
            f"allowed={ok} {reason.splitlines()[0] if reason else ''}",
        )
        subprocess.run(["git", "-C", repo, "checkout", "-q", "issue/4333-head-docs"],
                       check=True, capture_output=True)
        ok, reason = docs_only_guard.decide("gh pr create --head issue/4333-code --fill", repo)
        docs_check(
            "docsonly.9b-head-code-branch-allow",
            ok and "code path" in reason,
            f"allowed={ok} {reason.splitlines()[0] if reason else ''}",
        )
        ok, reason = docs_only_guard.decide(
            "gh pr create --head no-such-branch-xyz --fill", repo
        )
        docs_check(
            "docsonly.9c-unresolvable-head-allow",
            ok and "no-such-branch-xyz" in reason,
            f"allowed={ok} {reason.splitlines()[0] if reason else ''}",
        )

        # docsonly.11 — a shell-dynamic --head cannot be resolved here: the cwd worktree (now the
        # docs-only branch) is judged, so `--head "$BRANCH"` is not a way around the guard.
        for tag, head in (("a-var", '"$BRANCH"'), ("b-subst", '"$(git branch --show-current)"')):
            ok, reason = docs_only_guard.decide(f"gh pr create --head {head} --fill", repo)
            docs_check(
                f"docsonly.11{tag}-dynamic-head-deny",
                not ok,
                f"allowed={ok} {reason.splitlines()[0] if reason else ''}",
            )

        # Bypass shapes: a wrapper or `bash -c` does not evade the check; a heredoc mention and
        # a `--head` naming a batch branch are not a docs-only PR create.
        repo = docs_repos[0]
        for label, command in (
            ("env", "env -i gh pr create --fill"),
            ("bash-c", 'bash -c "gh pr create --fill"'),
            ("subst", "url=$(gh pr create --fill)"),
        ):
            ok, _ = docs_only_guard.decide(command, repo)
            docs_check(f"docsonly.8-bypass-{label}-deny", not ok, f"allowed={ok}")
        ok, _ = docs_only_guard.decide(
            "cat > /tmp/doc.md <<'EOF'\ngh pr create --fill\nEOF", repo
        )
        docs_check("docsonly.8b-heredoc-mention-allow", ok, f"allowed={ok}")
        subprocess.run(["git", "-C", repo, "branch", "batch-9"], check=True,
                       capture_output=True)
        ok, _ = docs_only_guard.decide("gh pr create --head batch-9 --fill", repo)
        docs_check("docsonly.8c-head-batch-allow", ok, f"allowed={ok}")
    finally:
        import shutil

        for path in docs_repos:
            shutil.rmtree(path, ignore_errors=True)

    # ---- unbalanced quote: a PIN on the fail-open gap -------------------------------------
    # KNOWN GAP, pinned deliberately. `split_simple` raises ValueError on an unbalanced quote
    # and every guard built on it returns (True, "unparseable command") — it ALLOWS. So one
    # stray double quote inside a long `gh pr create --body "..."` switches off
    # block-ungated-pr, block-unissued-pr AND block-pr-flags for that one command at once.
    # Measured 2026-12-20 against all three guards.
    #
    # These cases assert what happens TODAY so that any future change to the fail-open
    # semantics surfaces here first. They are a pin, not an endorsement: the gap is real and
    # is left unfixed, because re-engineering nine guards to fail closed is a different unit.
    # If a guard is ever made to fail closed, the assertions below flip and this file says so.
    #
    # The parity control is what makes the pin meaningful: the same command with an EVEN
    # number of quotes parses and is still refused by the two PR guards. What defeats them is
    # the unbalanced quote, not PR commands being exempt.
    # @verify=quotebypass.1 an unbalanced quote fails open in all three PR guards
    # @verify=quotebypass.2 quote parity is the mechanism, so a balanced body is still enforced
    quote_total = 0

    def quote_check(tag: str, ok: bool, detail: str = "") -> None:
        nonlocal failures, quote_total
        quote_total += 1
        if not ok:
            failures += 1
        print(f"{'PASS' if ok else 'FAIL':4} {tag:34} {detail}")

    # Odd quote count (5): a stray `"` around a quoted word inside the body.
    stray_quote = 'gh pr create --title "t" --body "Closes #1 He said "hey" and left'
    # Same shape, quotes balanced (4): the control. `--head` is explicit so the guard does not
    # depend on the checkout's branch: CI checks out a detached merge ref, where block-unissued-pr
    # fails open by design (detached HEAD cannot open a PR) and this control would misread it.
    balanced_body = 'gh pr create --head issue/1-x --title "t" --body "Closes #1\n\n## Summary\n- x"'
    # The shortest shape that reaches the same path.
    unterminated = 'gh pr create --body "unterminated'

    bypass_guards = (
        ("block-unissued-pr", pr_guard),
        ("block-pr-flags", pr_flags_guard),
        ("block-ungated-pr", gate_pr_guard),
    )
    for label, command in (("stray-quote", stray_quote), ("unterminated", unterminated)):
        for gname, mod in bypass_guards:
            allowed, reason = mod.decide(command, ROOT)
            quote_check(
                f"quotebypass.1-{label}-{gname.replace('block-', '')}",
                allowed and "unparseable" in reason,
                f"allowed={allowed} reason={reason.splitlines()[0][:40]!r}" if reason else "",
            )

    # The mechanism: the odd-count strings do not parse, the even-count one does.
    for label, command, wants_parse in (
        ("stray-quote", stray_quote, False),
        ("unterminated", unterminated, False),
        ("balanced-control", balanced_body, True),
    ):
        try:
            gate_pr_guard.split_simple(command)
            parsed = True
        except ValueError:
            parsed = False
        quote_check(
            f"quotebypass.2-{label}",
            parsed is wants_parse,
            f"parsed={parsed} expected={wants_parse}",
        )

    # A balanced PR body is still refused by the gate guards — the bypass is the quote, not
    # the command. (block-pr-flags is excluded: it allows a clean body by design.)
    for gname, mod in (("block-unissued-pr", pr_guard), ("block-ungated-pr", gate_pr_guard)):
        allowed, _ = mod.decide(balanced_body, ROOT)
        quote_check(
            f"quotebypass.2-control-{gname.replace('block-', '')}",
            not allowed,
            f"allowed={allowed} (a balanced body must still be refused)",
        )

    # ---- guard bypass shapes (conveyor#3318) ------------------------------------------------
    # Four shapes that let a pull request past the PR-creation guards unrecognised, measured
    # open at main@15557e2f08 and closed by this unit: a lone `&`, parentheses, a `GATE_OVERRIDE`
    # that only appears inside a heredoc body, and the REST PR-creating shape. Each is asserted
    # here so a regression surfaces in the guard suite rather than in a session.
    #
    # @verify=sepsplit.1 a lone ampersand no longer presents a harmless command word
    # @verify=sepsplit.2 parentheses no longer hide the command word
    # @verify=sepsplit.3 the split_simple copies (the original seven plus block-docs-only-pr) stay behaviourally identical
    # @verify=gateoverride.1 a heredoc body that mentions the override does not admit a PR
    # @verify=gateoverride.2 an override on the command itself still admits and is audited
    # @verify=apipr.1 an explicit POST to the pulls endpoint is recognised as PR creation
    # @verify=apipr.2 the scope stops at PR creation: a read or another repo is not caught

    seven_split = (
        ("block-shared-root-commit", commit_guard),
        ("block-over-cap-lane", lane_guard),
        ("block-pr-flags", pr_flags_guard),
        ("block-unfinished-push", push_guard),
        ("block-ungated-pr", gate_pr_guard),
        ("block-unissued-pr", pr_guard),
        ("block-unsigned-commit", unsigned_guard),
        ("block-docs-only-pr", docs_only_guard),
    )
    split_corpus = (
        "a && b",
        "a || b",
        "a; b",
        "a | b",
        "a\nb",
        "true & gh pr create --title t",
        "(gh pr create --title t)",
        "echo '$(gh pr create --help)'",
        "url=$(gh pr create --fill)",
        'echo "a & b"',
        "gh pr create 2>&1 | tail",
    )

    def command_words(mod, command: str) -> list:
        words = []
        for part in mod.split_simple(command):
            toks = mod.tokens_of(part)
            words.append(toks[0] if toks else part)
        return words

    for tag, command, want in (
        ("sepsplit.1-lone-amp", "true & gh pr create --title t", ["true", "gh"]),
        ("sepsplit.2-parens", "(gh pr create --title t)", ["gh"]),
    ):
        got = command_words(gate_pr_guard, command)
        gate_check(tag, got == want, f"got={got} want={want}")

    # The copies are near-identical code, so the pin is behavioural: every copy must
    # return the same parts for every shape in the corpus, or the copies have drifted.
    drift = []
    for command in split_corpus:
        baseline = None
        for gname, mod in seven_split:
            try:
                got = mod.split_simple(command)
            except ValueError:
                got = "ValueError"
            if baseline is None:
                baseline = got
            elif got != baseline:
                drift.append(f"{gname} {command!r} -> {got!r} != {baseline!r}")
    gate_check("sepsplit.3-seven-copies-agree", not drift, "; ".join(drift)[:200])

    bypass_wt = fresh_worktree()
    try:
        try:
            with open(gate_pr_guard.AUDIT_LOG, encoding="utf-8") as fh:
                audit_before = sum(1 for line in fh if line.strip())
        except OSError:
            audit_before = 0

        # A heredoc BODY is data: the override mention inside it is not an audit record.
        heredoc_command = (
            "cat <<EOF\n"
            'GATE_OVERRIDE="a reason long enough to count"\n'
            "EOF\n"
            "gh pr create --head issue/1-x --title t"
        )
        allowed, reason = gate_pr_guard.decide(heredoc_command, bypass_wt)
        gate_check(
            "gateoverride.1-heredoc-mention-denied",
            not allowed,
            f"allowed={allowed} {reason.splitlines()[0][:60]}",
        )

        # The parity control: the same override as a leading assignment on the command itself
        # still admits, and still writes exactly one audit line naming it.
        allowed, _ = gate_pr_guard.decide(
            'GATE_OVERRIDE="a deliberate reason" gh pr create --head issue/1-x --title t',
            bypass_wt,
        )
        try:
            with open(gate_pr_guard.AUDIT_LOG, encoding="utf-8") as fh:
                audit_lines = [line for line in fh if line.strip()]
        except OSError:
            audit_lines = []
        gate_check(
            "gateoverride.2-prefix-admits-and-audits",
            allowed
            and len(audit_lines) == audit_before + 1
            and "a deliberate reason" in audit_lines[-1],
            f"allowed={allowed} new_audit_lines={len(audit_lines) - audit_before}",
        )

        # A GATE_OVERRIDE mention in a comment or an echo is not an audit record either
        # (conveyor#3258): only a leading assignment counts.
        for tag, mention_command in (
            (
                "gateoverride.3-comment-mention-denied",
                'gh pr create --head issue/1-x --title t '
                '# GATE_OVERRIDE="a reason long enough to count"',
            ),
            (
                "gateoverride.4-echo-mention-denied",
                'echo \'GATE_OVERRIDE="a reason long enough to count"\' && '
                "gh pr create --head issue/1-x --title t",
            ),
        ):
            allowed, reason = gate_pr_guard.decide(mention_command, bypass_wt)
            gate_check(
                tag,
                not allowed,
                f"allowed={allowed} {reason.splitlines()[0][:60]}",
            )

        # The REST PR-creating shape. With no stamp at HEAD a recognised create must deny; a
        # read, another repository's pulls, or another endpoint must still be allowed.
        for tag, command, recognised in (
            (
                "apipr.1-gh-api-post",
                "gh api -X POST repos/nonagenticai/conveyor/pulls -f title=x",
                True,
            ),
            (
                "apipr.1-curl-post",
                "curl -X POST https://api.github.com/repos/nonagenticai/conveyor/pulls -d x=1",
                True,
            ),
            ("apipr.2-get-reads", "gh api repos/nonagenticai/conveyor/pulls", False),
            (
                "apipr.2-other-repo",
                "gh api -X POST repos/someone/else/pulls -f title=x",
                False,
            ),
            (
                "apipr.2-other-endpoint",
                "gh api -X POST repos/nonagenticai/conveyor/issues -f title=x",
                False,
            ),
        ):
            allowed, _ = gate_pr_guard.decide(command, bypass_wt)
            gate_check(tag, allowed is (not recognised), f"allowed={allowed} want_recognised={recognised}")
    finally:
        import shutil

        subprocess.run(
            ["git", "-C", SHARED_ROOT, "worktree", "remove", "--force", bypass_wt],
            check=False,
            capture_output=True,
        )
        shutil.rmtree(bypass_wt, ignore_errors=True)

    # ---- unready-claim guard (#2472) ------------------------------------------------------
    # @verify=DORGATE.3 the claim hook denies an unready unit, allows a ready one, admits and
    #   logs an audited override, names the repair, and fails open on an unreadable verdict.
    unready_guard = load("block_unready_claim", "block-unready-claim.py")
    dor_total = 0
    dor_log = os.path.join(tempfile.mkdtemp(prefix="dor-override-"), "overrides.log")

    # The fake rebinds the hook module's OWN `subprocess` name — not the shared module object —
    # so the cap parser's git calls (cap.subprocess) are untouched and only verdict()'s board.py
    # call is faked. It carries the real exception types so `except (OSError, subprocess.-
    # SubprocessError)` inside verdict() binds correctly. Defined before the DoR matrix so the
    # unreadable case and the F1 regressions share one seam and the suite never runs the real
    # board.py (no network, no generated docs/design/data/msp.json dependency).
    class _FakeCP:
        def __init__(self, returncode, stdout=""):
            self.returncode = returncode
            self.stdout = stdout
            self.stderr = ""

    class _FakeSubprocess:
        SubprocessError = subprocess.SubprocessError
        TimeoutExpired = subprocess.TimeoutExpired

        def __init__(self, run_impl):
            self._run_impl = run_impl

        def run(self, *args, **kwargs):
            return self._run_impl(*args, **kwargs)

    def dor_decide(command, record):
        saved = {key: os.environ.get(key) for key in ("DOR_VERDICT_JSON", "DOR_OVERRIDE_LOG")}
        os.environ.pop("DOR_VERDICT_JSON", None)
        if record is not None:
            os.environ["DOR_VERDICT_JSON"] = json.dumps(record)
        os.environ["DOR_OVERRIDE_LOG"] = dor_log
        try:
            return unready_guard.decide(command, ROOT)
        finally:
            for key, value in saved.items():
                if value is None:
                    os.environ.pop(key, None)
                else:
                    os.environ[key] = value

    not_ready = {
        "schema": "unit-contract/v1",
        "issue": 1927,
        "ready": False,
        "gaps": ["`Dependencies` section"],
    }
    dor_cases = [
        ("dor-unready-switch-deny", "git switch -c issue/1927-x", not_ready, False),
        (
            "dor-unready-worktree-deny",
            "git worktree add -b issue/1927-x .worktrees/issue-1927",
            not_ready,
            False,
        ),
        ("dor-ready-allow", "git switch -c issue/1927-x", {"ready": True, "gaps": []}, True),
        ("dor-other-branch-allow", "git switch -c fix/thing", not_ready, True),
        (
            "dor-heredoc-allow",
            "cat > /tmp/x.md <<'EOF'\ngit switch -c issue/1927-x\nEOF",
            not_ready,
            True,
        ),
        (
            "dor-override-allow",
            'DOR_OVERRIDE="owner said so" git switch -c issue/1927-x',
            not_ready,
            True,
        ),
    ]
    dor_unexpected_calls = []
    saved_dor_subprocess = unready_guard.subprocess
    unready_guard.subprocess = _FakeSubprocess(
        lambda *a, **k: (dor_unexpected_calls.append(a), _FakeCP(2))[1]
    )
    try:
        for name, command, record, expect_allow in dor_cases:
            ok, _ = dor_decide(command, record)
            verdict = "PASS" if ok == expect_allow else "FAIL"
            if verdict == "FAIL":
                failures += 1
            dor_total += 1
            print(f"{verdict:4} {name:34} allow={ok}")
    finally:
        unready_guard.subprocess = saved_dor_subprocess
    if dor_unexpected_calls:
        failures += 1
        print(f"FAIL {'dor-matrix-no-real-board':34} calls={len(dor_unexpected_calls)}")

    # The unreadable verdict case is hermetic: DOR_VERDICT_JSON is unset and the hook's own
    # subprocess seam returns the broken-instrument exit 2. Pre-fix this case drove the real
    # board.py against live issue #1927 and a generated msp.json, so it failed on a checkout
    # without the built design snapshot and passed for the wrong reason when one existed.
    def dor_unreadable_decide():
        calls = []
        os.environ.pop("DOR_VERDICT_JSON", None)
        os.environ["DOR_OVERRIDE_LOG"] = dor_log
        unready_guard.subprocess = _FakeSubprocess(
            lambda *a, **k: (calls.append(a), _FakeCP(2))[1]
        )
        try:
            return unready_guard.decide("git switch -c issue/1927-x", ROOT), calls
        finally:
            unready_guard.subprocess = saved_dor_subprocess

    (unreadable_ok, unreadable_reason), unreadable_calls = dor_unreadable_decide()
    unreadable_audit = [
        line
        for line in (
            [json.loads(row) for row in open(dor_log, encoding="utf-8") if row.strip()]
            if os.path.exists(dor_log)
            else []
        )
        if line.get("source") == "DOR_UNREADABLE"
    ]
    hermetic_unreadable = (
        unreadable_ok
        and "unreadable" in unreadable_reason
        and "fail open" in unreadable_reason
        and len(unreadable_calls) == 1
        and len(unreadable_audit) == 1
    )
    dor_total += 1
    print(f"{'PASS' if hermetic_unreadable else 'FAIL':4} {'dor-unreadable-allow':34} allow={unreadable_ok}")
    if not hermetic_unreadable:
        failures += 1
        print(
            f"     reason={unreadable_reason.splitlines()[0][:80]!r} "
            f"calls={len(unreadable_calls)} audit={len(unreadable_audit)}"
        )
    _, reason = dor_decide("git switch -c issue/1927-x", not_ready)
    repair_named = "ready_repair.py --repo nonagenticai/conveyor --issue 1927" in reason
    dor_total += 1
    print(f"{'PASS' if repair_named else 'FAIL':4} {'dor-deny-names-repair':34}")
    if not repair_named:
        failures += 1
    logged = os.path.exists(dor_log) and "owner said so" in open(dor_log, encoding="utf-8").read()
    dor_total += 1
    print(f"{'PASS' if logged else 'FAIL':4} {'dor-override-audited':34}")
    if not logged:
        failures += 1

    # ---- roll-up branch creation (ADR 0044, HBM.6) ---------------------------------------
    # A project/<KEY> or tranche/<n>-<slug> branch is a roll-up action, not a unit claim:
    # admitted when the record says the project/tranche is active or the branch exists.
    rollup_record = {
        "tranches": [
            {"number": 0, "state": "planned", "depends_on_tranches": []},
            {"number": 1, "state": "planned", "depends_on_tranches": [0]},
            {"number": 2, "state": "planned", "depends_on_tranches": [0, 1]},
        ],
        "projects": [
            {"id": "p0", "key": "ZZT0", "status": "active", "tranche": 0},
        ],
        "wbs_nodes": [],
        "wbs_dependencies": [],
        "dependencies": {"edges": []},
    }

    def rollup_decide(command, record, cwd=ROOT):
        saved = {
            key: os.environ.get(key)
            for key in (
                "ROLLUP_RECORD_JSON",
                "ROLLUP_RECORD_PATH",
                "DOR_VERDICT_JSON",
                "DOR_OVERRIDE_LOG",
            )
        }
        os.environ.pop("ROLLUP_RECORD_PATH", None)
        os.environ.pop("DOR_VERDICT_JSON", None)
        os.environ["ROLLUP_RECORD_JSON"] = json.dumps(record)
        os.environ["DOR_OVERRIDE_LOG"] = dor_log
        try:
            return unready_guard.decide(command, cwd)
        finally:
            for key, value in saved.items():
                if value is None:
                    os.environ.pop(key, None)
                else:
                    os.environ[key] = value

    rollup_cases = [
        ("rollup-project-admitted", "git switch -c project/ZZT0", rollup_record, True, "admits"),
        ("rollup-tranche-admitted", "git switch -c tranche/0-zzfixture", rollup_record, True, "admits"),
        ("rollup-tranche-dep-deny", "git switch -c tranche/2-zzfixture", rollup_record, False, "tranche_dependency_open"),
        ("rollup-unknown-project-deny", "git switch -c project/UNKNOWN", rollup_record, False, "unknown_project"),
    ]
    for name, command, record, expect_allow, token in rollup_cases:
        ok, why = rollup_decide(command, record)
        verdict = ok == expect_allow and token in why
        if not verdict:
            failures += 1
        extras += 1
        print(f"{'PASS' if verdict else 'FAIL':4} {name:34} allow={ok}")

    # A branch that already exists is admitted even when the record does not admit it.
    existing_lane = "project/HBMTEST4194"
    subprocess.run(
        ["git", "-C", SHARED_ROOT, "branch", existing_lane],
        capture_output=True, text=True, check=False,
    )
    try:
        ok, why = rollup_decide(
            f"git switch -c {existing_lane}",
            {"tranches": [], "projects": [], "wbs_nodes": [], "wbs_dependencies": [],
             "dependencies": {"edges": []}},
        )
        verdict = ok and "already exists" in why
        if not verdict:
            failures += 1
        extras += 1
        print(f"{'PASS' if verdict else 'FAIL':4} {'rollup-existing-branch-allow':34} allow={ok}")
    finally:
        subprocess.run(
            ["git", "-C", SHARED_ROOT, "branch", "-D", existing_lane],
            capture_output=True, text=True, check=False,
        )

    # @verify=DORPIN.1 a verdict supplied by DOR_VERDICT_JSON leaves one audit line, tagged.
    # Without it the bypass is invisible: an exported env var replaces board.py for the rest of
    # the session and records nothing. The tag is what lets an auditor tell the two bypasses
    # apart, so this asserts the tag and not merely that a line appeared.
    if os.path.exists(dor_log):
        os.remove(dor_log)
    dor_decide("git switch -c issue/1927-x", not_ready)
    pinned = []
    if os.path.exists(dor_log):
        with open(dor_log, encoding="utf-8") as fh:
            pinned = [json.loads(line) for line in fh if line.strip()]
    pin_audited = len(pinned) == 1 and pinned[0].get("source") == "DOR_VERDICT_JSON"
    dor_total += 1
    print(f"{'PASS' if pin_audited else 'FAIL':4} {'dor-pin-audited':34} lines={len(pinned)}")
    if not pin_audited:
        failures += 1

    # ---- DoR guard: regressions for the silent-bypass defects (F1/F2/F3/F5 + the non-dict pin) --
    # These cases fail on the pre-fix hook and pass on the fixed one; each pins one defect the
    # suite above did not catch (reverting any fix turns the matching case red):
    #  - F1: verdict() returned a bare None on the broken-instrument and timeout paths, so
    #    `record, pinned = verdict(...)` raised TypeError and main()'s catch allowed silently.
    #  - F2: a non-list `gaps` made deny_reason raise, turning a not-ready refusal into an allow.
    #  - F3: a type-confused `ready` ("false", 0, absent) was admitted as "is ready".
    #  - F5: an oversized DOR_VERDICT_JSON broke every subprocess and failed open with the wrong
    #    reason; it is now bounded and the discard is audited.
    #  - the non-dict pin (dfcd1407e2): a DOR_VERDICT_JSON that parses to a non-object was returned
    #    unfiltered, so log_override raised before writing the audit line and the bypass was silent.
    # @verify=DORF1.1 the broken-instrument and timeout paths keep the (record, pinned) contract
    # @verify=DORF1.2 an unreadable verdict admits visibly and writes one DOR_UNREADABLE audit line
    # @verify=DORF2.1 a non-list `gaps` still refuses instead of crashing into an allow
    # @verify=DORF3.1 a type-confused or missing `ready` is never admitted as "is ready"
    # @verify=DORF5.1 an oversized pin is discarded, audited, and board.py stays the authority
    # @verify=DORPIN.2 a non-dict pin is logged with the DOR_VERDICT_JSON tag and fails open visibly

    dor_fail_log = os.path.join(tempfile.mkdtemp(prefix="dor-fail-"), "audit.log")
    saved_env = {key: os.environ.get(key) for key in ("DOR_VERDICT_JSON", "DOR_OVERRIDE_LOG")}
    saved_subprocess = unready_guard.subprocess

    def dor_fail_lines():
        if not os.path.exists(dor_fail_log):
            return []
        with open(dor_fail_log, encoding="utf-8") as fh:
            return [json.loads(line) for line in fh if line.strip()]

    def dor_f1_verdict(run_impl):
        """verdict() on a forced subprocess path, with the hook's subprocess replaced."""
        os.environ.pop("DOR_VERDICT_JSON", None)
        unready_guard.subprocess = _FakeSubprocess(run_impl)
        try:
            return unready_guard.verdict(1927)
        finally:
            unready_guard.subprocess = saved_subprocess

    def dor_pin_decide(record):
        """decide() on a pinned verdict, auditing to this block's own log."""
        if record is None:
            os.environ.pop("DOR_VERDICT_JSON", None)
        else:
            os.environ["DOR_VERDICT_JSON"] = json.dumps(record)
        os.environ["DOR_OVERRIDE_LOG"] = dor_fail_log
        return unready_guard.decide("git switch -c issue/1927-x", ROOT)

    try:
        # F1 — the exit-2 (instrument broken) path keeps the tuple contract. Pre-fix: bare None.
        rec = dor_f1_verdict(lambda *a, **k: _FakeCP(2))
        f1_exit2 = isinstance(rec, tuple) and rec == (None, False)
        dor_total += 1
        print(f"{'PASS' if f1_exit2 else 'FAIL':4} {'dor-F1-exit2-tuple':34} verdict={rec!r}")
        if not f1_exit2:
            failures += 1

        # F1 — the timeout path keeps the tuple contract. Pre-fix: bare None.
        def _timeout(*a, **k):
            raise subprocess.TimeoutExpired(cmd="board.py", timeout=20)

        rec = dor_f1_verdict(_timeout)
        f1_timeout = isinstance(rec, tuple) and rec == (None, False)
        dor_total += 1
        print(f"{'PASS' if f1_timeout else 'FAIL':4} {'dor-F1-timeout-tuple':34} verdict={rec!r}")
        if not f1_timeout:
            failures += 1

        # F1 — end to end: an unreadable verdict admits the claim, prints a reason, and writes
        # one DOR_UNREADABLE audit line. Pre-fix, decide() raised TypeError (a silent allow).
        if os.path.exists(dor_fail_log):
            os.remove(dor_fail_log)
        os.environ.pop("DOR_VERDICT_JSON", None)
        os.environ["DOR_OVERRIDE_LOG"] = dor_fail_log
        unready_guard.subprocess = _FakeSubprocess(lambda *a, **k: _FakeCP(2))
        try:
            try:
                ok, reason = unready_guard.decide("git switch -c issue/1927-x", ROOT)
                f1_e2e = ok and "unreadable" in reason and "fail open" in reason
            except Exception:
                f1_e2e = False
        finally:
            unready_guard.subprocess = saved_subprocess
        f1_audited = any(line.get("source") == "DOR_UNREADABLE" for line in dor_fail_lines())
        dor_total += 1
        print(
            f"{'PASS' if (f1_e2e and f1_audited) else 'FAIL':4} "
            f"{'dor-F1-unreadable-visible+audited':34} allow={f1_e2e} audited={f1_audited}"
        )
        if not (f1_e2e and f1_audited):
            failures += 1

        # F2 — a non-list `gaps` still refuses. Pre-fix deny_reason raised TypeError, which
        # main()'s catch swallowed into an allow: a not-ready pin admitting the claim.
        try:
            ok, _ = dor_pin_decide({"ready": False, "gaps": 5})
            f2 = not ok
        except Exception:
            f2 = False
        dor_total += 1
        print(f"{'PASS' if f2 else 'FAIL':4} {'dor-F2-scalar-gaps-deny':34} denied={f2}")
        if not f2:
            failures += 1

        # F3 — a type-confused or missing `ready` is never admitted as "is ready"; it fails open
        # visibly as unreadable. Pre-fix: allow + "is ready — allowed".
        f3_ok = f3_shapes = 0
        for record in ({"ready": "false"}, {"ready": 0}, {"gaps": []}):
            try:
                allow, reason = dor_pin_decide(record)
                good = allow and "unreadable" in reason and "is ready" not in reason
            except Exception:
                good = False
            f3_shapes += 1
            f3_ok += 1 if good else 0
        dor_total += f3_shapes
        f3 = f3_ok == f3_shapes
        print(f"{'PASS' if f3 else 'FAIL':4} {'dor-F3-ready-typeconfusion':34} "
              f"{f3_ok}/{f3_shapes} shapes fail open visibly")
        if not f3:
            failures += 1

        # F5 — an oversized pin is discarded and audited; board.py stays the authority, so the
        # wrong "cannot resolve this hook's repo" fail-open never appears. Pre-fix at this size
        # the pin is used as the verdict and the audit says "pinned the verdict", not "discarded".
        if os.path.exists(dor_fail_log):
            os.remove(dor_fail_log)
        big = {"ready": False, "gaps": ["g" * 60] * 1500}  # serialises well past the bound
        _, reason = dor_pin_decide(big)
        discarded = any(
            line.get("source") == "DOR_VERDICT_JSON" and "discarded" in line.get("reason", "")
            for line in dor_fail_lines()
        )
        f5 = discarded and "cannot resolve this hook's repo" not in reason
        dor_total += 1
        print(
            f"{'PASS' if f5 else 'FAIL':4} {'dor-F5-oversized-pin-discarded':34} "
            f"audited={discarded}"
        )
        if not f5:
            failures += 1

        # The non-dict pin (dfcd1407e2): a DOR_VERDICT_JSON that parses but is not a JSON object
        # is logged with the DOR_VERDICT_JSON tag and fails open visibly. Pre-fix, verdict()
        # returned the list unfiltered and log_override's `(record or {}).get(...)` raised
        # AttributeError before the write, so the bypass left no record and no message — a silent
        # fail-open, the one outcome this module exists to eliminate. This is the reddening case
        # for that fix: reverting either half (the dict filter in verdict() or the
        # isinstance/broad catch in log_override) turns this red.
        if os.path.exists(dor_fail_log):
            os.remove(dor_fail_log)
        os.environ["DOR_VERDICT_JSON"] = "[1,2,3]"  # valid JSON, but not an object
        os.environ["DOR_OVERRIDE_LOG"] = dor_fail_log
        try:
            ok, reason = unready_guard.decide("git switch -c issue/1927-x", ROOT)
            nondict_ok = ok and "unreadable" in reason and "fail open" in reason
        except Exception:
            nondict_ok = False
        nondict_lines = dor_fail_lines()
        nondict_audited = (
            len(nondict_lines) == 1 and nondict_lines[0].get("source") == "DOR_VERDICT_JSON"
        )
        dor_total += 1
        print(
            f"{'PASS' if (nondict_ok and nondict_audited) else 'FAIL':4} "
            f"{'dor-pin-nondict-visible+audited':34} allow={nondict_ok} "
            f"audited={nondict_audited} lines={len(nondict_lines)}"
        )
        if not (nondict_ok and nondict_audited):
            failures += 1
    finally:
        unready_guard.subprocess = saved_subprocess
        for key, value in saved_env.items():
            if value is None:
                os.environ.pop(key, None)
            else:
                os.environ[key] = value
        import shutil as _dor_shutil

        _dor_shutil.rmtree(os.path.dirname(dor_fail_log), ignore_errors=True)

    # ---- work-package claim guard (ADR 0043) -----------------------------------------------
    # (WPC.4 is tagged in scripts/ci/tests/work_package_claim.sh, the one binding for the id.)
    # A wp/<project-key>-<wp8>-<slug> branch creation is judged by the work-package claim
    # verdict: not-ready is denied naming the gaps, ready is allowed, an audited DOR_OVERRIDE
    # is admitted and logged, and an unreadable verdict fails open.
    wp_total = 0
    wp_log = os.path.join(tempfile.mkdtemp(prefix="wp-override-"), "overrides.log")
    wp_not_ready = {
        "schema": "work-package-claim/v1",
        "ref": "wp/ARCH-BIZ-b9e20b7d-example",
        "ready": False,
        "gaps": [
            "no work-package anchor issue (label `work-package` + `wp:b9e20b7d…`) exists for "
            "project ARCH-BIZ wp8 b9e20b7d"
        ],
    }
    wp_ready = {
        "schema": "work-package-claim/v1",
        "ref": "wp/ARCH-BIZ-b9e20b7d-example",
        "ready": True,
        "gaps": [],
        "anchor": 4000,
        "wp_id": "b9e20b7d-9223-5649-b4a8-8c8900d7ae4c",
    }

    def wp_decide(command, record):
        saved = {key: os.environ.get(key) for key in ("WP_CLAIM_JSON", "DOR_OVERRIDE_LOG")}
        os.environ.pop("WP_CLAIM_JSON", None)
        if record is not None:
            os.environ["WP_CLAIM_JSON"] = json.dumps(record)
        os.environ["DOR_OVERRIDE_LOG"] = wp_log
        try:
            return unready_guard.decide(command, ROOT)
        finally:
            for key, value in saved.items():
                if value is None:
                    os.environ.pop(key, None)
                else:
                    os.environ[key] = value

    wp_cases = [
        (
            "wp-unready-switch-deny",
            "git switch -c wp/ARCH-BIZ-b9e20b7d-example",
            wp_not_ready,
            False,
        ),
        (
            "wp-unready-worktree-deny",
            "git worktree add -b wp/ARCH-BIZ-b9e20b7d-example .worktrees/wp-b9e20b7d",
            wp_not_ready,
            False,
        ),
        ("wp-ready-allow", "git switch -c wp/ARCH-BIZ-b9e20b7d-example", wp_ready, True),
        ("wp-other-branch-allow", "git switch -c fix/thing", wp_not_ready, True),
        (
            "wp-override-allow",
            'DOR_OVERRIDE="owner said so" git switch -c wp/ARCH-BIZ-b9e20b7d-example',
            wp_not_ready,
            True,
        ),
    ]
    saved_wp_subprocess = unready_guard.subprocess
    unready_guard.subprocess = _FakeSubprocess(
        lambda *a, **k: (dor_unexpected_calls.append(a), _FakeCP(2))[1]
    )
    try:
        for name, command, record, expect_allow in wp_cases:
            ok, _ = wp_decide(command, record)
            verdict = "PASS" if ok == expect_allow else "FAIL"
            if verdict == "FAIL":
                failures += 1
            wp_total += 1
            print(f"{verdict:4} {name:34} allow={ok}")
    finally:
        unready_guard.subprocess = saved_wp_subprocess
    if dor_unexpected_calls:
        failures += 1
        print(f"FAIL {'wp-matrix-no-real-claim':34} calls={len(dor_unexpected_calls)}")
    # A `WP_ID=<uuid>` prefix reaches the claim instrument; without one nothing is passed.
    for name, prefix, record, expect_arg in (
        ("wp-full-id-passed-allow", f"WP_ID={WP_FULL_ID} ", wp_ready, True),
        ("wp-full-id-refused-deny", f"WP_ID={WP_FULL_ID} ", wp_not_ready, True),
        ("wp-full-id-absent-deny", "", wp_not_ready, False),
    ):
        wp_calls = []
        answer = _FakeCP(0 if record["ready"] else 1)
        answer.stdout = json.dumps(record)
        os.environ.pop("WP_CLAIM_JSON", None)
        unready_guard.subprocess = _FakeSubprocess(
            lambda *a, **k: (wp_calls.append(a[0]), answer)[1]
        )
        try:
            ok, _ = unready_guard.decide(
                f"{prefix}git switch -c wp/ARCH-BIZ-b9e20b7d-example", ROOT
            )
        finally:
            unready_guard.subprocess = saved_wp_subprocess
        passed = (
            ok == record["ready"]
            and len(wp_calls) == 1
            and (f"--wp={WP_FULL_ID}" in wp_calls[0]) == expect_arg
        )
        wp_total += 1
        print(f"{'PASS' if passed else 'FAIL':4} {name:34} allow={ok}")
        if not passed:
            failures += 1
    # An unreadable work-package verdict (no pin; the instrument exits 2) fails open visibly.
    wp_unreadable_calls = []
    os.environ.pop("WP_CLAIM_JSON", None)
    os.environ["DOR_OVERRIDE_LOG"] = wp_log
    unready_guard.subprocess = _FakeSubprocess(
        lambda *a, **k: (wp_unreadable_calls.append(a), _FakeCP(2))[1]
    )
    try:
        unreadable_ok, unreadable_reason = unready_guard.decide(
            "git switch -c wp/ARCH-BIZ-b9e20b7d-example", ROOT
        )
    finally:
        unready_guard.subprocess = saved_wp_subprocess
    unreadable_wp_ok = (
        unreadable_ok and "unreadable" in unreadable_reason and len(wp_unreadable_calls) == 1
    )
    wp_total += 1
    print(f"{'PASS' if unreadable_wp_ok else 'FAIL':4} {'wp-unreadable-allow':34} allow={unreadable_ok}")
    if not unreadable_wp_ok:
        failures += 1
    _, wp_deny = wp_decide("git switch -c wp/ARCH-BIZ-b9e20b7d-example", wp_not_ready)
    wp_gap_named = "no work-package anchor issue" in wp_deny and "DOR_OVERRIDE" in wp_deny
    wp_total += 1
    print(f"{'PASS' if wp_gap_named else 'FAIL':4} {'wp-deny-names-gaps':34}")
    if not wp_gap_named:
        failures += 1

    # ---- block-unmerged-close (#3548): closing a unit needs a merged delivering PR ----------
    # Scenarios CLOSE.1–CLOSE.4 are tagged in `scripts/ci/tests/unmerged_close_guard.sh` (the
    # single tagged binding); this suite mirrors the same cases as the CI guard run.
    close_guard = load("block_unmerged_close", "block-unmerged-close.py")
    close_audit = os.path.join(AUDIT_TMP, "close-overrides.log")
    saved_close_env = os.environ.get("CLOSE_OVERRIDE_LOG")
    os.environ["CLOSE_OVERRIDE_LOG"] = close_audit
    try:
        if os.path.exists(close_audit):
            os.remove(close_audit)

        def no_pr_record(_n):
            return {"is_unit": True, "merged_prs": []}

        def merged_record(_n):
            return {"is_unit": True, "merged_prs": [456]}

        def non_unit_record(_n):
            return {"is_unit": False, "merged_prs": []}

        def unreadable_record(_n):
            return None

        close_cases = [
            ("close-unrelated-allow", "echo hello", unreadable_record, True),
            ("close-no-merged-deny", "gh issue close 123", no_pr_record, False),
            ("close-merged-allow", "gh issue close 123", merged_record, True),
            ("close-edit-state-closed-deny", "gh issue edit 123 --state closed", no_pr_record, False),
            ("close-edit-state-open-allow", "gh issue edit 123 --state open", no_pr_record, True),
            ("close-non-unit-allow", "gh issue close 123", non_unit_record, True),
            ("close-unreadable-fail-open", "gh issue close 123", unreadable_record, True),
            ("close-other-repo-allow", "gh issue close 123 -R other/repo", no_pr_record, True),
            ("close-bash-c-deny", "bash -c 'gh issue close 123'", no_pr_record, False),
        ]
        for name, command, lookup, expect_allow in close_cases:
            ok, _reason = close_guard.decide(command, ROOT, lookup=lookup)
            verdict = "PASS" if ok == expect_allow else "FAIL"
            if verdict == "FAIL":
                failures += 1
            print(f"{verdict:4} {name:34} allow={ok}")
        _, deny_text = close_guard.decide("gh issue close 123", ROOT, lookup=no_pr_record)
        denied_names = "CLOSE_OVERRIDE" in deny_text and "MERGED" in deny_text
        print(f"{'PASS' if denied_names else 'FAIL':4} {'close-deny-names-override':34}")
        if not denied_names:
            failures += 1
        ok, why = close_guard.decide("gh issue close 123", ROOT, lookup=unreadable_record)
        fail_open_visible = ok and "fail open" in why
        print(f"{'PASS' if fail_open_visible else 'FAIL':4} {'close-fail-open-visible':34}")
        if not fail_open_visible:
            failures += 1
        ok, _ = close_guard.decide(
            'CLOSE_OVERRIDE="DoD cmd exit 0 at main@abc" gh issue close 123',
            ROOT,
            lookup=no_pr_record,
        )
        lines = []
        if os.path.exists(close_audit):
            with open(close_audit, encoding="utf-8") as handle:
                lines = [json.loads(line) for line in handle if line.strip()]
        audited = (
            ok
            and len(lines) == 1
            and lines[0].get("issue") == 123
            and "DoD cmd" in lines[0].get("reason", "")
        )
        print(f"{'PASS' if audited else 'FAIL':4} {'close-override-audited':34} "
              f"allow={ok} lines={len(lines)}")
        if not audited:
            failures += 1
    finally:
        if saved_close_env is None:
            os.environ.pop("CLOSE_OVERRIDE_LOG", None)
        else:
            os.environ["CLOSE_OVERRIDE_LOG"] = saved_close_env

    # ---- registration -------------------------------------------------------------------
    with open(os.path.join(ROOT, ".claude", "settings.json"), encoding="utf-8") as fh:
        settings = json.load(fh)
    hooks = settings["hooks"]["PreToolUse"][0]["hooks"]
    lane_cap_hook = any("block-lane-cap.py" in (hook.get("command") or "") for hook in hooks)
    wip_hook = any("block-over-cap-lane.py" in (hook.get("command") or "") for hook in hooks)
    sob_hook = any("block-unsigned-commit.py" in (hook.get("command") or "") for hook in hooks)
    pr_hook = any("block-unissued-pr.py" in (hook.get("command") or "") for hook in hooks)
    root_hook = any("block-shared-root-commit.py" in (hook.get("command") or "") for hook in hooks)
    thrash_hook = any("block-session-thrash.py" in (hook.get("command") or "") for hook in hooks)
    push_hook = any("block-unfinished-push.py" in (hook.get("command") or "") for hook in hooks)
    ungated_hook = any("block-ungated-pr.py" in (hook.get("command") or "") for hook in hooks)
    unmerged_close_hook = any(
        "block-unmerged-close.py" in (hook.get("command") or "") for hook in hooks
    )
    # Membership, not a count: a new guard must be registered, and the retired lane-cap must not
    # be, without the next hook having to edit a magic number here.
    registered = (
        root_hook
        and pr_hook
        and wip_hook
        and sob_hook
        and thrash_hook
        and push_hook
        and ungated_hook
        and unmerged_close_hook
        and not lane_cap_hook
    )
    pr_flags_hook = any("block-pr-flags.py" in (hook.get("command") or "") for hook in hooks)
    pr_flags_registered = registered and pr_flags_hook
    print(f"{'PASS' if pr_flags_registered else 'FAIL':4} {'settings-registration':34} "
          f"root={root_hook} pr={pr_hook} wip-lane={wip_hook} signoff={sob_hook} "
          f"thrash={thrash_hook} push={push_hook} ungated={ungated_hook} pr-flags={pr_flags_hook} "
          f"lane-cap={lane_cap_hook}")
    if not pr_flags_registered:
        failures += 1

    # Every shipped block-*.py except the retired block-lane-cap.py must be registered.
    registered_names = [
        os.path.basename(part)
        for hook in hooks
        for part in (hook.get("command") or "").replace('"', " ").split()
        if part.endswith(".py")
    ]
    hook_files = sorted(
        os.path.basename(path)
        for path in os.listdir(HOOKS)
        if path.startswith("block-") and path.endswith(".py")
    )
    missing_hooks = [
        name for name in hook_files if name != "block-lane-cap.py" and name not in registered_names
    ]
    all_registered = not missing_hooks
    print(f"{'PASS' if all_registered else 'FAIL':4} {'all-block-hooks-registered':34} "
          f"missing={missing_hooks or 'none'}")
    if not all_registered:
        failures += 1

    # DCO wording: step `id: dco` in `policy`, required through `checks`, not a standalone context.
    unsigned_source = open(
        os.path.join(HOOKS, "block-unsigned-commit.py"), encoding="utf-8"
    ).read()
    wording_ok = (
        "id: dco" in unsigned_source
        and "policy" in unsigned_source
        and "checks" in unsigned_source
        and "`dco` is a required" not in unsigned_source
    )
    print(f"{'PASS' if wording_ok else 'FAIL':4} {'unsigned-wording':34} "
          f"dco-in-policy={wording_ok}")
    if not wording_ok:
        failures += 1

    # ---- hermeticity regression: inherited override env must not flip a verdict -----------
    # The defect this pins (measured 2026-12-21, suite blob 224a0037e1): a developer shell
    # exporting CONVEYOR_PR_GATE=off — and the sibling override variables — turned 11 of 132
    # deny-pinning cases vacuous; the suite went green without the guards pinning anything.
    # The suite's start scrubs GUARD_OVERRIDE_ENV before any guard loads (above); these cases
    # prove the scrub itself, so removing it or the start call reddens the suite. The acceptance
    # harness scripts/ci/tests/guard_env_hermetic.sh runs this suite under the same polluted env.
    # @verify=HERMENV.1 under CONVEYOR_PR_GATE=off and the sibling vars every deny pin holds
    # @verify=HERMENV.2 the guards' audit paths are suite-owned temp paths, never ~/.claude
    # @verify=HERMENV.3 the scrub empties every override variable the guards honour
    # @verify=HERMENV.4 the pollution is real: an unscrubbed guard flips its deny
    pollution = {
        "CONVEYOR_PR_GATE": "off",
        "DOR_VERDICT_JSON": json.dumps(
            {"schema": "unit-contract/v1", "issue": 1927, "ready": True, "gaps": []}
        ),
        "WIP_LANE_COUNT": "0",
        "CLAUDE_PROJECT_DIR": "/tmp",
        "GATE_OVERRIDE_AUDIT_LOG": os.path.join(tempfile.gettempdir(), "herm-gate-audit.log"),
        "THRASH_AUDIT_LOG": os.path.join(tempfile.gettempdir(), "herm-thrash-audit.log"),
        "WIP_OVERRIDE_LOG": os.path.join(tempfile.gettempdir(), "herm-wip-audit.log"),
        "DOR_OVERRIDE_LOG": os.path.join(tempfile.gettempdir(), "herm-dor-audit.log"),
        "THRASH_STATE_DIR": os.path.join(tempfile.gettempdir(), "herm-thrash-state"),
    }
    saved_herm = {key: os.environ.get(key) for key in pollution}
    os.environ.update(pollution)
    try:
        # HERMENV.4 — the pollution is real: with CONVEYOR_PR_GATE=off honoured, the PR-gate
        # deny flips to allow. Without this the pin below could pass on an env that never
        # arrived, and a guard that stopped honouring the override would go unnoticed.
        flipped, _ = pr_guard.decide(
            "gh pr create --head lane/x --body 'Closes #1'", SHARED_ROOT
        )
        scrub_guard_env()
        leaked = [var for var in GUARD_OVERRIDE_ENV if var in os.environ]
        # HERMENV.1 — the same command denies again after the scrub: the verdict is the
        # suite's own, not the shell's.
        restored, _ = pr_guard.decide(
            "gh pr create --head lane/x --body 'Closes #1'", SHARED_ROOT
        )
        # HERMENV.2 — the guards' audit paths are the suite's temp paths, never ~/.claude.
        # The thrash section reassigns AUDIT_LOG to its own temp state dir; both are suite-
        # created mkdtemp roots, so the assertion is "outside ~/.claude, inside the temp root".
        claude_home = os.path.expanduser("~/.claude")
        temp_root = os.path.realpath(tempfile.gettempdir())
        audit_owned = all(
            not path.startswith(claude_home)
            and os.path.realpath(path).startswith(temp_root)
            for path in (gate_pr_guard.AUDIT_LOG, thrash_guard.AUDIT_LOG)
        )
    finally:
        for key, value in saved_herm.items():
            if value is None:
                os.environ.pop(key, None)
            else:
                os.environ[key] = value

    gate_check("HERMENV.4-pollution-is-real", flipped, f"flipped={flipped}")
    gate_check("HERMENV.1-deny-pins-hold-under-pollution", not restored, f"denied={not restored}")
    gate_check("HERMENV.3-scrub-empties-all-vars", not leaked, f"leaked={leaked or 'none'}")
    gate_check("HERMENV.2-audit-paths-suite-owned", audit_owned, "paths outside ~/.claude")

    total = (
        len(cases)
        + extras
        + len(lane_cases)
        + 35
        + 6
        + dor_total
        + wp_total
        + quote_total
        + 4
        + 12
        + docs_total
    )
    # pings above: deny, override, unknown (timeout, failed, junk), cap-surface, settings, all-block-hooks-registered,
    # unsigned-wording, cap-fallback,
    # cap-documents, +4 thrash, +20 ungated-PR, +6 push guard, + the unready-claim cases,
    # + the unbalanced-quote fail-open pins, +4 hermeticity pins (HERMENV.1-4),
    # +12 guard bypass shapes (conveyor#3318: sepsplit.1-3, gateoverride.1-2, apipr.1-2;
    # conveyor#3258: gateoverride.3-4)
    print(f"\n{total - failures}/{total} cases passed")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
