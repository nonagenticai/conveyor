#!/usr/bin/env python3
"""Drive the two repo guards through their `decide()` functions with the harness's real shapes.

Run: python3 .claude/hooks/tests/test-guards.py   (exit 0 = every case behaved)

⛔ The PR cases below are Python string data. Never move one into a shell command that runs this
file — a shell argument containing the literal command is read by the global hooks as a command,
which is the lexer trap `block-duplicate-pr.py` documents.
"""

from __future__ import annotations

import importlib.util
import json
import os
import subprocess
import sys
import tempfile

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


def load(name: str, filename: str):
    path = os.path.join(HOOKS, filename)
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec and spec.loader, f"cannot load {path}"
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


commit_guard = load("block_shared_root_commit", "block-shared-root-commit.py")
pr_guard = load("block_unissued_pr", "block-unissued-pr.py")

# The admission cap (#1111) reads GitHub at create time. The suite proves the decision against a
# stubbed read; every pre-existing case runs with zero open PRs. The live reads themselves fail
# open (the hook's contract), so an unreadable GitHub never blocks a create.
pr_guard.open_issue_pr_heads = lambda: []
pr_guard.programme_issue = lambda number: False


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


def main() -> int:
    wt, created = linked_worktree()
    cases: list[tuple[str, object, str, str, bool]] = []

    def add(name, mod, command, cwd, expect_allow):
        cases.append((name, mod, command, cwd, expect_allow))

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

    # ---- unissued-PR guard --------------------------------------------------------------
    add("pr-nonissue-deny", pr_guard, "gh pr create --head lane/x --body 'Closes #1'", SHARED_ROOT,False)
    add("pr-no-closes-deny", pr_guard, "gh pr create --head issue/39-x --body 'nothing'", SHARED_ROOT,False)
    add("pr-ok-body-allow", pr_guard, "gh pr create --head issue/39-x --body 'Closes #39'", SHARED_ROOT,True)
    add("pr-ok-fixes-allow", pr_guard, "gh pr create --head issue/39-x --body 'Fixes #39'", SHARED_ROOT,True)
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

    # ---- admission cap (#1111) ------------------------------------------------------------
    # The stubbed GitHub reads are applied per case in the loop below, keyed by case name.
    admission = {
        "admission-4-open-deny": (["issue/1-a", "issue/2-b", "issue/3-c", "issue/4-d"], False),
        "admission-3-open-allow": (["issue/1-a", "issue/2-b", "issue/3-c"], False),
        "admission-programme-exempt-allow": ([f"issue/{n}-x" for n in range(1, 6)], True),
        "admission-unreadable-allow": (None, False),
    }
    create = "gh pr create --head issue/50-x --body 'Closes #50'"
    add("admission-4-open-deny", pr_guard, create, SHARED_ROOT, False)
    add("admission-3-open-allow", pr_guard, create, SHARED_ROOT, True)
    add("admission-programme-exempt-allow", pr_guard, create, SHARED_ROOT, True)
    add("admission-unreadable-allow", pr_guard, create, SHARED_ROOT, True)

    with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False) as fh:
        fh.write("Closes #39\n")
        body_file = fh.name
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

        failures = 0
        for name, mod, command, cwd, expect_allow in cases:
            if name in admission:
                heads, prog = admission[name]
                pr_guard.open_issue_pr_heads = (lambda h: (lambda: h))(heads)
                pr_guard.programme_issue = (lambda p: (lambda number: p))(prog)
            else:
                pr_guard.open_issue_pr_heads = lambda: []
                pr_guard.programme_issue = lambda number: False
            ok, reason = mod.decide(command, cwd)
            verdict = "PASS" if ok == expect_allow else "FAIL"
            if verdict == "FAIL":
                failures += 1
            print(f"{verdict:4} {name:34} expected={'allow' if expect_allow else 'deny ':5} "
                  f"got={'allow' if ok else 'deny ':5} {reason}")

        # The plan's terminal: the denial names the count and the open heads, not just "denied".
        pr_guard.open_issue_pr_heads = lambda: ["issue/1-a", "issue/2-b", "issue/3-c", "issue/4-d"]
        pr_guard.programme_issue = lambda number: False
        ok, reason = pr_guard.decide(create, SHARED_ROOT)
        named = not ok and "4 open issue PRs" in reason and "issue/1-a" in reason
        print(f"{'PASS' if named else 'FAIL':4} {'admission-names-count':34} "
              f"reason carries the count and the heads")
        if not named:
            failures += 1
        pr_guard.open_issue_pr_heads = lambda: []
    finally:
        os.unlink(body_file)
        if created:
            subprocess.run(
                ["git", "-C", SHARED_ROOT,"worktree", "remove", "--force", wt],
                check=False,
                capture_output=True,
            )

    # ---- registration -------------------------------------------------------------------
    with open(os.path.join(ROOT, ".claude", "settings.json"), encoding="utf-8") as fh:
        settings = json.load(fh)
    hooks = settings["hooks"]["PreToolUse"][0]["hooks"]
    lane_hook = any("block-lane-cap.py" in (hook.get("command") or "") for hook in hooks)
    registered = len(hooks) == 2 and not lane_hook
    print(f"{'PASS' if registered else 'FAIL':4} {'settings-registration':34} "
          f"PreToolUse Bash hooks = {len(hooks)} lane-cap={lane_hook}")
    if not registered:
        failures += 1

    total = len(cases) + 2  # the settings-registration check and the admission-names-count check
    print(f"\n{total - failures}/{total} cases passed")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
