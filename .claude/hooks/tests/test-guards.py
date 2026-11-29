#!/usr/bin/env python3
"""Drive the three repo guards through their `decide()` functions with the harness's real shapes.

Run: python3 .claude/hooks/tests/test-guards.py   (exit 0 = every case behaved)

⛔ The PR cases below are Python string data. Never move one into a shell command that runs this
file — a shell argument containing the literal command is read by the global hooks as a command,
which is the lexer trap `block-duplicate-pr.py` documents.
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
lane_guard = load("block_lane_cap", "block-lane-cap.py")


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
            ok, reason = mod.decide(command, cwd)
            verdict = "PASS" if ok == expect_allow else "FAIL"
            if verdict == "FAIL":
                failures += 1
            print(f"{verdict:4} {name:34} expected={'allow' if expect_allow else 'deny ':5} "
                  f"got={'allow' if ok else 'deny ':5} {reason}")
    finally:
        os.unlink(body_file)
        if created:
            subprocess.run(
                ["git", "-C", SHARED_ROOT,"worktree", "remove", "--force", wt],
                check=False,
                capture_output=True,
            )

    # ---- lane-cap guard (conveyor#950 P2) ----------------------------------------------
    # `gh`, `git ls-remote` and the current branch are monkeypatched: no case touches the network
    # or depends on which branch the shared root happens to have checked out.
    import contextlib

    @contextlib.contextmanager
    def patched(**attrs):
        old = {key: getattr(lane_guard, key) for key in attrs}
        try:
            for key, value in attrs.items():
                setattr(lane_guard, key, value)
            yield
        finally:
            for key, value in old.items():
                setattr(lane_guard, key, value)

    @contextlib.contextmanager
    def env(**values):
        old = {key: os.environ.get(key) for key in values}
        try:
            for key, value in values.items():
                if value is None:
                    os.environ.pop(key, None)
                else:
                    os.environ[key] = value
            yield
        finally:
            for key, value in old.items():
                if value is None:
                    os.environ.pop(key, None)
                else:
                    os.environ[key] = value

    LANE_CMD = "git worktree add -b issue/950-lane-cap .worktrees/issue-950 origin/main"

    def lane_fixture(
        remote,
        prs=(),
        current=None,
        remote_problem=None,
        pr_problem=None,
        released=(),
        release_problem=None,
    ):
        return patched(
            remote_issue_numbers=lambda cwd: (
                (None, remote_problem) if remote_problem else (set(remote), None)
            ),
            open_pr_issue_numbers=lambda cwd: (
                (None, pr_problem) if pr_problem else (set(prs), None)
            ),
            released_issue_numbers=lambda cwd, r, p: (
                (None, release_problem) if release_problem else (set(released), None)
            ),
            _current_issue=lambda cwd: current,
        )

    def lane_cap_denies_fifth():
        with env(CONVEYOR_LANE_CAP_OVERRIDE=None), lane_fixture({901, 902, 903}, {904}):
            ok, reason = lane_guard.decide(LANE_CMD, SHARED_ROOT)
        assert not ok, reason
        assert "cap is 4" in reason and "issue/950-lane-cap" in reason, reason
        for n in (901, 902, 903, 904):
            assert f"#{n}" in reason, reason
        return ok, reason

    def lane_cap_allows_fourth():
        with env(CONVEYOR_LANE_CAP_OVERRIDE=None), lane_fixture({901, 902}, {903}):
            ok, reason = lane_guard.decide(LANE_CMD, SHARED_ROOT)
        assert ok, reason
        assert "NOT CHECKED" not in reason, reason
        return ok, reason

    def lane_cap_fails_open():
        # git succeeds, gh fails: the lane set is incomplete, so the hook must not count.
        with env(CONVEYOR_LANE_CAP_OVERRIDE=None), lane_fixture(
            {901}, (), pr_problem="`gh pr list` exited 1"
        ):
            ok, reason = lane_guard.decide(LANE_CMD, SHARED_ROOT)
        assert ok and "NOT CHECKED" in reason, reason
        return ok, reason

    def lane_cap_fails_open_ls_remote():
        with env(CONVEYOR_LANE_CAP_OVERRIDE=None), lane_fixture(
            set(), (), remote_problem="`git ls-remote` timed out after 10s"
        ):
            ok, reason = lane_guard.decide(LANE_CMD, SHARED_ROOT)
        assert ok and "NOT CHECKED" in reason, reason
        return ok, reason

    override_reason = "owner-approved parallel release window for #950"

    def lane_cap_override_audited():
        directory = tempfile.mkdtemp(prefix="lane-cap-log-")
        log = os.path.join(directory, "lane-cap-overrides.log")
        try:
            with env(CONVEYOR_LANE_CAP_OVERRIDE=override_reason), patched(
                OVERRIDE_LOG=log
            ), lane_fixture({901, 902, 903, 904}):
                ok, reason = lane_guard.decide(LANE_CMD, SHARED_ROOT)
            assert ok, reason
            with open(log, encoding="utf-8") as fh:
                audit = fh.read()
            assert "issue/950-lane-cap" in audit, audit
            assert override_reason in audit, audit
            assert re.search(r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z", audit), audit
            return ok, reason
        finally:
            shutil.rmtree(directory, ignore_errors=True)

    def lane_cap_override_short_denied():
        directory = tempfile.mkdtemp(prefix="lane-cap-log-")
        log = os.path.join(directory, "lane-cap-overrides.log")
        try:
            with env(CONVEYOR_LANE_CAP_OVERRIDE="too short"), patched(
                OVERRIDE_LOG=log
            ), lane_fixture({901, 902, 903, 904}):
                ok, reason = lane_guard.decide(LANE_CMD, SHARED_ROOT)
            assert not ok, reason
            assert not os.path.exists(log), "a rejected override must not be audited"
            return ok, reason
        finally:
            shutil.rmtree(directory, ignore_errors=True)

    def lane_cap_override_wrong_issue_denied():
        directory = tempfile.mkdtemp(prefix="lane-cap-log-")
        log = os.path.join(directory, "lane-cap-overrides.log")
        try:
            with env(
                CONVEYOR_LANE_CAP_OVERRIDE=(
                    "owner-directed tranches 0-2 record rework #996; remove once pushed"
                )
            ), patched(OVERRIDE_LOG=log), lane_fixture({901, 902, 903, 904}):
                ok, reason = lane_guard.decide(LANE_CMD, SHARED_ROOT)
            assert not ok, reason
            assert "names this issue" in reason, reason
            assert not os.path.exists(log), "a reason for another issue must not be audited"
            return ok, reason
        finally:
            shutil.rmtree(directory, ignore_errors=True)

    def lane_cap_override_names_issue_allowed():
        directory = tempfile.mkdtemp(prefix="lane-cap-log-")
        log = os.path.join(directory, "lane-cap-overrides.log")
        try:
            with env(
                CONVEYOR_LANE_CAP_OVERRIDE="owner-approved parallel release window for #950"
            ), patched(OVERRIDE_LOG=log), lane_fixture({901, 902, 903, 904}):
                ok, reason = lane_guard.decide(LANE_CMD, SHARED_ROOT)
            assert ok, reason
            with open(log, encoding="utf-8") as fh:
                audit = fh.read()
            assert "issue/950-lane-cap" in audit and "#950" in audit, audit
            return ok, reason
        finally:
            shutil.rmtree(directory, ignore_errors=True)

    def lane_cap_allows_same_issue():
        with env(CONVEYOR_LANE_CAP_OVERRIDE=None), lane_fixture(
            {901, 902, 903, 904}, current=950
        ):
            ok, reason = lane_guard.decide(
                "git worktree add -b issue/950-second .worktrees/issue-950b origin/main",
                SHARED_ROOT,
            )
        assert ok, reason
        return ok, reason

    def lane_cap_non_issue_allowed():
        with env(CONVEYOR_LANE_CAP_OVERRIDE=None), patched(
            remote_issue_numbers=lambda cwd: (_ for _ in ()).throw(
                AssertionError("must not query lanes")
            ),
            open_pr_issue_numbers=lambda cwd: (_ for _ in ()).throw(
                AssertionError("must not query lanes")
            ),
            _current_issue=lambda cwd: None,
        ):
            ok, reason = lane_guard.decide("git switch -c lane/free-form", SHARED_ROOT)
        assert ok, reason
        return ok, reason

    def lane_cap_checkout_denied():
        with env(CONVEYOR_LANE_CAP_OVERRIDE=None), lane_fixture({901, 902, 903, 904}):
            ok, reason = lane_guard.decide("git checkout -b issue/951-x", SHARED_ROOT)
        assert not ok, reason
        return ok, reason

    def lane_cap_switch_denied():
        with env(CONVEYOR_LANE_CAP_OVERRIDE=None), lane_fixture({901, 902, 903, 904}):
            ok, reason = lane_guard.decide("git switch -c issue/952-x", SHARED_ROOT)
        assert not ok, reason
        return ok, reason

    def lane_cap_git_C_denied():
        with env(CONVEYOR_LANE_CAP_OVERRIDE=None), lane_fixture({901, 902, 903, 904}):
            ok, reason = lane_guard.decide(
                f"git -C {SHARED_ROOT} worktree add -b issue/953-x p", ROOT
            )
        assert not ok, reason
        return ok, reason

    def lane_cap_heredoc_allowed():
        with env(CONVEYOR_LANE_CAP_OVERRIDE=None), lane_fixture({901, 902, 903}, {904}):
            ok, reason = lane_guard.decide(
                "cat > /tmp/doc.md <<'EOF'\ngit worktree add -b issue/950-x p\nEOF",
                SHARED_ROOT,
            )
        assert ok, reason
        return ok, reason

    # ---- the handoff release (conveyor#993) --------------------------------------------
    import datetime as _dt

    def _ts(value: str):
        return _dt.datetime.fromisoformat(value.replace("Z", "+00:00"))

    def handed_off_branch_not_counted():
        labels = []
        comments = [
            {
                "body": "<!-- handoff -->\n**State:** HEAD a\n**Blocked:** none",
                "createdAt": "2026-11-28T12:00:00Z",
            }
        ]
        released = lane_guard.lane_is_released(
            labels, comments, _ts("2026-11-28T11:00:00Z")
        )
        assert released, "a handoff at/after the head must release the lane"
        return True, "handoff at/after the head releases the lane"

    def head_after_handoff_counted():
        labels = []
        comments = [
            {
                "body": "<!-- handoff -->\n**Blocked:** none",
                "createdAt": "2026-11-28T10:00:00Z",
            }
        ]
        released = lane_guard.lane_is_released(
            labels, comments, _ts("2026-11-29T10:00:00Z")
        )
        assert not released, "work after the handoff keeps the lane active"
        return True, "head newer than the handoff stays active"

    def blocked_lane_not_counted():
        released = lane_guard.lane_is_released(["status:blocked"], [], None)
        assert released, "status:blocked must release the lane"
        return True, "status:blocked releases the lane"

    def ready_with_branch_not_counted():
        released = lane_guard.lane_is_released(["status:ready"], [], None)
        assert released, "status:ready with a stray branch is drift, not a lane"
        return True, "status:ready releases the lane"

    def blocked_line_none_is_not_a_blocker():
        labels = []
        comments = [
            {
                "body": "<!-- handoff -->\n**Blocked:** none — #938 is ready",
                "createdAt": "2026-11-28T12:00:00Z",
            }
        ]
        released = lane_guard.lane_is_released(
            labels, comments, _ts("2026-11-29T10:00:00Z")
        )
        assert not released, "`none — …` must not read as a blocker"
        return True, "`none — …` is not a blocker"

    def blocked_line_names_a_blocker():
        comments = [
            {
                "body": "<!-- handoff -->\n**Blocked:** #755 (it authorises tranche 8)",
                "createdAt": "2026-11-29T10:00:00Z",
            }
        ]
        released = lane_guard.lane_is_released([], comments, _ts("2026-11-29T11:00:00Z"))
        assert released, "a named blocker must release the lane"
        return True, "a named blocker releases the lane"

    def lane_cap_released_branch_allowed():
        with env(CONVEYOR_LANE_CAP_OVERRIDE=None), lane_fixture(
            {901, 902, 903, 904, 905}, released={901, 902, 903, 904}
        ):
            ok, reason = lane_guard.decide(LANE_CMD, SHARED_ROOT)
        assert ok, reason
        assert "NOT CHECKED" not in reason, reason
        return ok, reason

    def lane_cap_release_fails_open():
        with env(CONVEYOR_LANE_CAP_OVERRIDE=None), lane_fixture(
            {901, 902, 903, 904}, release_problem="`gh issue view 901` exited 1"
        ):
            ok, reason = lane_guard.decide(LANE_CMD, SHARED_ROOT)
        assert ok and "NOT CHECKED" in reason, reason
        return ok, reason

    lane_cases = [
        ("lane_cap_denies_fifth", lane_cap_denies_fifth, False),
        ("lane_cap_allows_fourth", lane_cap_allows_fourth, True),
        ("lane_cap_fails_open", lane_cap_fails_open, True),
        ("lane_cap_fails_open_ls_remote", lane_cap_fails_open_ls_remote, True),
        ("lane_cap_override_audited", lane_cap_override_audited, True),
        ("lane_cap_override_short_denied", lane_cap_override_short_denied, False),
        ("lane_cap_override_wrong_issue_denied", lane_cap_override_wrong_issue_denied, False),
        ("lane_cap_override_names_issue_allowed", lane_cap_override_names_issue_allowed, True),
        ("lane_cap_allows_same_issue", lane_cap_allows_same_issue, True),
        ("lane_cap_non_issue_allowed", lane_cap_non_issue_allowed, True),
        ("lane_cap_checkout_denied", lane_cap_checkout_denied, False),
        ("lane_cap_switch_denied", lane_cap_switch_denied, False),
        ("lane_cap_git_C_denied", lane_cap_git_C_denied, False),
        ("lane_cap_heredoc_allowed", lane_cap_heredoc_allowed, True),
        ("handed_off_branch_not_counted", handed_off_branch_not_counted, True),
        ("head_after_handoff_counted", head_after_handoff_counted, True),
        ("blocked_lane_not_counted", blocked_lane_not_counted, True),
        ("ready_with_branch_not_counted", ready_with_branch_not_counted, True),
        ("blocked_line_none_is_not_a_blocker", blocked_line_none_is_not_a_blocker, True),
        ("blocked_line_names_a_blocker", blocked_line_names_a_blocker, True),
        ("lane_cap_released_branch_allowed", lane_cap_released_branch_allowed, True),
        ("lane_cap_release_fails_open", lane_cap_release_fails_open, True),
    ]

    for name, thunk, expect_allow in lane_cases:
        try:
            ok, reason = thunk()
        except Exception as exc:
            print(f"{'FAIL':4} {name:34} raised {exc!r}")
            failures += 1
            continue
        verdict = "PASS" if ok == expect_allow else "FAIL"
        if verdict == "FAIL":
            failures += 1
        print(f"{verdict:4} {name:34} expected={'allow' if expect_allow else 'deny ':5} "
              f"got={'allow' if ok else 'deny ':5} {reason}")

    # ---- registration -------------------------------------------------------------------
    with open(os.path.join(ROOT, ".claude", "settings.json"), encoding="utf-8") as fh:
        settings = json.load(fh)
    hooks = settings["hooks"]["PreToolUse"][0]["hooks"]
    lane_hook = any("block-lane-cap.py" in (hook.get("command") or "") for hook in hooks)
    registered = len(hooks) == 3 and lane_hook
    print(f"{'PASS' if registered else 'FAIL':4} {'settings-registration':34} "
          f"PreToolUse Bash hooks = {len(hooks)} lane-cap={lane_hook}")
    if not registered:
        failures += 1

    total = len(cases) + len(lane_cases) + 1
    print(f"\n{total - failures}/{total} cases passed")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
