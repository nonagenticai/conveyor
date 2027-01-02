#!/usr/bin/env python3
"""Drive `block-unissued-pr.py`'s foreign-claim rule over real git histories.

Run: python3 -I .claude/hooks/tests/test-foreign-claim.py   (exit 0 = every case behaved)

The rule under test: a PR whose own commits carry a `claim: conveyor#<m>` for an issue its body
does not close is refused. Measured 2026-12-22 — PR #3357 (head `issue/3352-bash32-test-fixes`,
body `Closes #3352`) carried unit #3318's commits, claim included, and every guard passed it on
declared form.

Every case builds a throwaway repository, because the rule's whole content is *which commits the
branch carries* relative to `origin/main`. A stub cannot show that: the false-positive cases here
(a lane that merged main, a lane behind main) are properties of a real history graph.

⛔ The PR commands below are Python string data. Never move one into a shell command that runs
this file — a shell argument containing the literal command is read by the global hooks as a
command, which is the lexer trap `block-duplicate-pr.py` documents.
"""

# @verify=foreignclaim.1 a PR carrying another unit's claim commit is refused
# @verify=foreignclaim.2 a single-unit lane passes
# @verify=foreignclaim.3 a lane that merged origin/main passes
# @verify=foreignclaim.4 a lane behind origin/main is judged on its own commits
# @verify=foreignclaim.5 a multi-issue consolidation lane passes
# @verify=foreignclaim.6 the guard is registered and named in CLAUDE.md
# @verify=foreignclaim.7 the refusal is catalogued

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

GUARD = os.path.join(HOOKS, "block-unissued-pr.py")

# A body carrying the four delivery-contract headings, so the section rule does not fire first and
# the case actually reaches the claim check. Every issue it closes is declared, because a
# consolidation lane legitimately closes several (measured: PR #3266 closes six).
def body_for(*numbers: str) -> str:
    closes = "".join(f"Closes #{number}\n" for number in numbers)
    return (
        f"{closes}\n"
        "## User story\n\nAs a maintainer, I want it, so that it lands.\n\n"
        "## Acceptance criteria\n\nScenario: a case\n  Given a\n  When b\n  Then c\n\n"
        "## Definition of ready\n\n- [x] **Independent** — this case.\n\n"
        "## Definition of done\n\n| Scenario | Evidence | Verify: |\n"
        "|---|---|---|\n| `@verify=x.1` | to fill | to fill |\n"
    )


def load(name: str, path: str):
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec and spec.loader, f"cannot load {path}"
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def git(repo: str, *args: str) -> str:
    out = subprocess.run(
        ["git", "-C", repo, *args], capture_output=True, text=True, check=True
    )
    return out.stdout.strip()


def new_repo(root: str) -> str:
    os.makedirs(root, exist_ok=True)
    git(root, "init", "-q", "-b", "main")
    git(root, "config", "user.email", "fixture@example.com")
    git(root, "config", "user.name", "fixture")
    git(root, "config", "commit.gpgsign", "false")
    return root


def commit(repo: str, filename: str, subject: str) -> str:
    with open(os.path.join(repo, filename), "w", encoding="utf-8") as fh:
        fh.write(subject + "\n")
    git(repo, "add", "-A")
    git(repo, "commit", "-qm", subject)
    return git(repo, "rev-parse", "HEAD")


def set_origin_main(repo: str) -> None:
    """Pin `origin/main` where HEAD is, the way a fetch would."""
    git(repo, "update-ref", "refs/remotes/origin/main", git(repo, "rev-parse", "HEAD"))


def command_for(repo: str, head: str, body: str) -> str:
    path = os.path.join(repo, "pr-body.md")
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(body)
    return f"gh pr create -R nonagenticai/conveyor --head {head} --body-file {path}"


def main() -> int:
    if not os.path.isfile(GUARD):
        print(f"FAIL: guard missing at {GUARD}")
        return 1
    guard = load("block_unissued_pr", GUARD)

    failures = 0
    tmp = tempfile.mkdtemp(prefix="foreign-claim-")

    def check(name: str, expect_allow: bool, ok: bool, reason: str) -> None:
        nonlocal failures
        verdict = "PASS" if ok == expect_allow else "FAIL"
        if verdict == "FAIL":
            failures += 1
        print(
            f"{verdict:4} {name:38} expected="
            f"{'allow' if expect_allow else 'deny ':5} got="
            f"{'allow' if ok else 'deny ':5}"
        )

    try:
        # ---- @verify=foreignclaim.1 the #3357 reconstruction: RED ------------------------
        # A lane for #3352 carrying #3318's claim and commits. This is the measured incident.
        repo = new_repo(os.path.join(tmp, "incident"))
        commit(repo, "base.txt", "chore: base")
        set_origin_main(repo)
        git(repo, "checkout", "-q", "-b", "issue/3352-bash32-test-fixes")
        commit(repo, "claim.txt", "claim: conveyor#3318 guard-bypass-fixes (nonce 6573E15A)")
        commit(repo, "a.txt", "#3318 fix: the PR-creation guards see the real command word")
        commit(repo, "b.txt", "fix(tests): make three test harnesses parse under bash 3.2")

        ok, reason = guard.decide(
            command_for(repo, "issue/3352-bash32-test-fixes", body_for("3352")), repo
        )
        check("foreignclaim.1 refused", False, ok, reason)
        denial_reason = reason
        names_both = (not ok) and "#3318" in reason and "#3352" in reason
        check("foreignclaim.1 names both issues", True, names_both, reason)
        catalog = (not ok) and "conveyor-refusals" in reason
        check("foreignclaim.1 names the catalog", True, catalog, reason)

        # ---- @verify=foreignclaim.2 a single-unit lane -----------------------------------
        repo = new_repo(os.path.join(tmp, "clean"))
        commit(repo, "base.txt", "chore: base")
        set_origin_main(repo)
        git(repo, "checkout", "-q", "-b", "issue/3352-clean")
        commit(repo, "claim.txt", "claim: conveyor#3352 bash32-clean (nonce 1111)")
        commit(repo, "a.txt", "fix(tests): parse under bash 3.2")

        ok, reason = guard.decide(
            command_for(repo, "issue/3352-clean", body_for("3352")), repo
        )
        check("foreignclaim.2 single-unit lane", True, ok, reason)

        # ---- @verify=foreignclaim.3 a lane that merged origin/main -----------------------
        # main itself gains a claim commit for #700 AFTER the lane branched; the lane then
        # merges main. `origin/main..<head>` must exclude #700's claim, or every lane that
        # keeps up with main would be refused.
        repo = new_repo(os.path.join(tmp, "merged-main"))
        commit(repo, "base.txt", "chore: base")
        fork = git(repo, "rev-parse", "HEAD")
        git(repo, "checkout", "-q", "-b", "issue/800-lane")
        commit(repo, "claim.txt", "claim: conveyor#800 lane (nonce 2222)")
        git(repo, "checkout", "-q", "main")
        commit(repo, "m1.txt", "claim: conveyor#700 onmain (nonce 3333)")
        commit(repo, "m2.txt", "#700 feat: main work")
        set_origin_main(repo)
        git(repo, "checkout", "-q", "issue/800-lane")
        git(repo, "merge", "-q", "--no-edit", "main")

        ok, reason = guard.decide(
            command_for(repo, "issue/800-lane", body_for("800")), repo
        )
        check("foreignclaim.3 merged-from-main lane", True, ok, reason)

        # ---- @verify=foreignclaim.4 a lane behind origin/main ----------------------------
        # The #3357 shape was ahead 4 / behind 4: the range must still return only the
        # branch's own commits.
        repo = new_repo(os.path.join(tmp, "behind"))
        commit(repo, "base.txt", "chore: base")
        fork = git(repo, "rev-parse", "HEAD")
        git(repo, "checkout", "-q", "-b", "issue/900-lane")
        commit(repo, "claim.txt", "claim: conveyor#900 lane (nonce 4444)")
        git(repo, "checkout", "-q", "main")
        commit(repo, "m1.txt", "#700 feat: main moves on")
        commit(repo, "m2.txt", "#701 feat: main moves on again")
        set_origin_main(repo)
        git(repo, "checkout", "-q", "issue/900-lane")

        ok, reason = guard.decide(
            command_for(repo, "issue/900-lane", body_for("900")), repo
        )
        check("foreignclaim.4 lane behind main", True, ok, reason)

        # ---- @verify=foreignclaim.5 a consolidation lane ---------------------------------
        # Measured on PR #3266: one lane closes six issues and carries a claim for each.
        body = body_for("3133", "3134", "3140")
        repo = new_repo(os.path.join(tmp, "consolidation"))
        commit(repo, "base.txt", "chore: base")
        set_origin_main(repo)
        git(repo, "checkout", "-q", "-b", "issue/3133-wave2-completion")
        for number in ("3133", "3134", "3140"):
            commit(repo, f"claim-{number}.txt", f"claim: conveyor#{number} wave2 (nonce 5)")
        ok, reason = guard.decide(
            command_for(repo, "issue/3133-wave2-completion", body), repo
        )
        check("foreignclaim.5 consolidation lane", True, ok, reason)

        # ---- a prose mention is not a claim ----------------------------------------------
        # The 83.8% measurement: merged subjects name a different #N than their own PR almost
        # always. Only the `claim:` subject is a claim.
        repo = new_repo(os.path.join(tmp, "prose"))
        commit(repo, "base.txt", "chore: base")
        set_origin_main(repo)
        git(repo, "checkout", "-q", "-b", "issue/3352-prose")
        commit(repo, "claim.txt", "claim: conveyor#3352 prose (nonce 6666)")
        commit(repo, "a.txt", "fix: follow-up to #9999, refs #3318, unblocks #4242")
        ok, reason = guard.decide(
            command_for(repo, "issue/3352-prose", body_for("3352")), repo
        )
        check("prose mention is not a claim", True, ok, reason)

        # ---- fail open when origin/main cannot be resolved -------------------------------
        repo = new_repo(os.path.join(tmp, "no-base"))
        commit(repo, "base.txt", "chore: base")
        git(repo, "checkout", "-q", "-b", "issue/3352-nobase")
        commit(repo, "claim.txt", "claim: conveyor#3318 foreign (nonce 7777)")
        ok, reason = guard.decide(
            command_for(repo, "issue/3352-nobase", body_for("3352")), repo
        )
        check("fail open without origin/main", True, ok, reason)

        # ---- @verify=foreignclaim.8 a claim commit that a merged pull request delivered -------
        repo = new_repo(os.path.join(tmp, "delivered"))
        commit(repo, "base.txt", "chore: base")
        set_origin_main(repo)
        git(repo, "checkout", "-q", "-b", "issue/3352-stacked")
        sha = commit(repo, "claim.txt", "claim: conveyor#3318 x (nonce 4444)")
        merged = {"merged_at": "2026-12-31T10:00:00Z", "base": {"ref": "main"}}
        pin = os.path.join(tmp, "pulls.json")
        for name, rows, allow in (
            ("merged into main", {sha: [merged]}, True),
            ("open", {sha: [{**merged, "merged_at": None}]}, False),
            ("closed without a merge", {sha: [{**merged, "merged_at": None, "state": "closed"}]}, False),
            ("merged into another branch", {sha: [{**merged, "base": {"ref": "project/ALPHA"}}]}, False),
            ("in no pull request", {sha: []}, False),
            ("no answer", {}, False),
            ("only another commit merged", {"b" * 40: [merged]}, False),
        ):
            with open(pin, "w", encoding="utf-8") as fh:
                json.dump(rows, fh)
            os.environ["CONVEYOR_COMMIT_PRS_JSON"] = pin
            ok, reason = guard.decide(command_for(repo, "issue/3352-stacked", body_for("3352")), repo)
            check(f"foreignclaim.8 {name}", allow, ok, reason)
        with open(pin, "w", encoding="utf-8") as fh:
            fh.write("{}")

        # ---- @verify=foreignclaim.9 the exact claim commit of an entry of the one-time list ----
        found = guard.foreign_claims(repo, "issue/3352-stacked", "Closes #3352", [sha])
        check("foreignclaim.9 the named commit", True, not found, str(found))
        commit(repo, "again.txt", "claim: conveyor#3318 y (nonce 5555)")
        found = guard.foreign_claims(repo, "issue/3352-stacked", "Closes #3352", [sha])
        check("foreignclaim.9 another claim of that issue", True, len(found) == 1, str(found))
        found = guard.foreign_claims(repo, "issue/3352-stacked", "Closes #3352")
        check("foreignclaim.9 without the entry", True, len(found) == 2, str(found))
        del os.environ["CONVEYOR_COMMIT_PRS_JSON"]

        # ---- @verify=foreignclaim.10 the entry's claims pass through decide() at the call site ----
        # #4616's entry names c803c49d… (claim: conveyor#4717); through decide() it is admitted only by
        # the entry, and the same commit on an unlisted branch is refused.
        repo = new_repo(os.path.join(tmp, "listed-claim"))
        objects = subprocess.run(["git", "-C", ROOT, "rev-parse", "--git-path", "objects"],
                                 capture_output=True, text=True, check=True).stdout.strip()
        if not os.path.isabs(objects):
            objects = os.path.join(ROOT, objects)
        os.makedirs(os.path.join(repo, ".git", "objects", "info"), exist_ok=True)
        with open(os.path.join(repo, ".git", "objects", "info", "alternates"), "w", encoding="utf-8") as fh:
            fh.write(objects + "\n")
        claim = "c803c49db0531a59f75655421338da080aa07269"
        parent = subprocess.run(["git", "-C", ROOT, "rev-parse", f"{claim}^"], capture_output=True, text=True,
                                check=True).stdout.strip()
        git(repo, "update-ref", "refs/remotes/origin/main", parent)
        git(repo, "update-ref", "refs/heads/issue/4616-x", claim)
        git(repo, "update-ref", "refs/heads/issue/4617-x", claim)
        saved = {key: os.environ.get(key) for key in ("CONVEYOR_PR_ISSUES_JSON", "CONVEYOR_PR_OPEN_PRS_JSON", "CONVEYOR_COMMIT_PRS_JSON")}
        os.environ["CONVEYOR_PR_ISSUES_JSON"] = json.dumps({
            "4616": {"labels": ["unit"], "state": "OPEN"},
            "4617": {"labels": ["unit"], "state": "OPEN"},
        })
        os.environ["CONVEYOR_PR_OPEN_PRS_JSON"] = "[]"
        # c803c49d was since merged into main (PR #4807); pin the unmerged context this entry
        # rule is about so the same commit on an unlisted branch stays refused offline.
        os.environ["CONVEYOR_COMMIT_PRS_JSON"] = json.dumps({claim: []})
        try:
            ok, reason = guard.decide(command_for(repo, "issue/4616-x", body_for("4616")), repo)
            check("foreignclaim.10 named sha admitted through decide", True, ok, reason)
            ok, reason = guard.decide(command_for(repo, "issue/4617-x", body_for("4617")), repo)
            check("foreignclaim.10 same sha refused without the entry", False, ok, reason)
        finally:
            for key, value in saved.items():
                if value is None:
                    os.environ.pop(key, None)
                else:
                    os.environ[key] = value

        # ---- @verify=foreignclaim.6 registered and named in CLAUDE.md --------------------
        settings = open(
            os.path.join(ROOT, ".claude", "settings.json"), encoding="utf-8"
        ).read()
        registered = "block-unissued-pr.py" in settings
        claude_md = open(os.path.join(ROOT, "CLAUDE.md"), encoding="utf-8").read()
        named = "block-unissued-pr.py" in claude_md
        check("foreignclaim.6 registered+named", True, registered and named, "")

        # ---- @verify=foreignclaim.7 the refusal is catalogued ----------------------------
        # Anchored to a substring of the denial the guard actually emitted, so the catalog row
        # cannot drift away from the message it documents.
        catalog_path = os.path.join(
            ROOT, ".claude", "skills", "conveyor-refusals", "SKILL.md"
        )
        if os.path.isfile(catalog_path) and denial_reason:
            text = open(catalog_path, encoding="utf-8").read()
            anchor = "but its own commits carry a claim commit for"
            catalogued = anchor in text and anchor in denial_reason
        else:
            catalogued = False
        check("foreignclaim.7 refusal catalogued", True, catalogued, "")

        # ---- the guard's own source names the catalog (check-skills.py rule) -------------
        source = open(GUARD, encoding="utf-8").read()
        check("guard names the catalog", True, "conveyor-refusals" in source, "")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)

    if failures:
        print(f"\nforeign-claim fixtures: {failures} FAILED")
        return 1
    print("\nforeign-claim fixtures: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())