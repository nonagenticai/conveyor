#!/usr/bin/env python3
"""Range-resolution tests for the `block-unfinished-push.py` PreToolUse hook.

Run: python3 .claude/hooks/tests/test-unfinished-push-range.py   (exit 0 = every case behaved)

`test-guards.py` pins the resolved-range behaviour (wip/fixup denial, marker exemption,
override, fail-open). This file pins the part that was defective on origin/main (validated
2026-12-20): the hook ALLOWED every push whose range it could not resolve — "no upstream or
origin/main bounds the push" — so a repo with no remote, a `master`-default repo on a new
branch, and a `git clone --origin upstream` checkout all waved a `wip:` commit through the
LIVE enforcement while the hardened `scripts/ci/push-check.sh` refused. The hook's header
claimed to mirror that script; the two disagreed exactly where it mattered.

The verdicts pinned here:
  * a base is discovered, never hard-coded — clone records the default branch in
    `refs/remotes/<remote>/HEAD`, a hand-added remote falls back to the fetched `main`/
    `master` refs — so `master`-default and `--origin upstream` repos are CHECKED, not
    refused and not waved through;
  * a push whose range genuinely cannot be determined is refused with a distinct
    "cannot verify" verdict that says the gate checked nothing and names a repair that
    exists (never `git fetch origin main` in a repo with no origin);
  * the cannot-verify verdict is not a misleading refusal: it never claims the push
    "carries unfinished commits", because the gate never looked;
  * PUSH_OVERRIDE still admits, and the named fetch repair really makes the push checkable.

⛔ The command strings below are Python string data (same rule as test-guards.py): never
move one into a shell command that runs this file.

Every fixture is a throwaway repository built with local git only — no network, no remote
outside the temp dir.

# @verify=pushrange.1 a no-remote repo refuses with a cannot-verify verdict, not a pass
# @verify=pushrange.2 a clean-looking no-remote repo still refuses: nothing was checked
# @verify=pushrange.3 a master-default clone on a new branch is checked against its default
# @verify=pushrange.4 a master-default clone with clean commits is allowed, not refused
# @verify=pushrange.5 an --origin upstream clone is checked against its own remote's default
# @verify=pushrange.6 the --origin upstream clone with clean commits is allowed
# @verify=pushrange.7 a hand-added never-fetched remote refuses and names a satisfiable repair
# @verify=pushrange.8 the named repair (git fetch) really makes the push checkable
# @verify=pushrange.9 PUSH_OVERRIDE still admits a refused no-remote push and logs the reason
"""

from __future__ import annotations

import importlib.util
import os
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
HOOKS = os.path.dirname(HERE)


def load(name: str, filename: str):
    path = os.path.join(HOOKS, filename)
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec and spec.loader, f"cannot load {path}"
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


push_guard = load("block_unfinished_push_range", "block-unfinished-push.py")


def _git(cwd: str, *args: str) -> str:
    out = subprocess.run(
        ["git", "-C", cwd, *args], check=True, capture_output=True, text=True
    )
    return out.stdout.strip()


def _init(repo: str, branch: str = "main") -> None:
    _git(repo, "init", "-q", "-b", branch)
    _git(repo, "config", "user.email", "pushrange@example.com")
    _git(repo, "config", "user.name", "Pushrange Test")
    _git(repo, "config", "commit.gpgsign", "false")


def _commit(repo: str, subject: str, fname: str = "f.txt") -> str:
    with open(os.path.join(repo, fname), "w", encoding="utf-8") as fh:
        fh.write(subject)
    _git(repo, "add", "-A")
    _git(repo, "commit", "-q", "-m", subject)
    return _git(repo, "rev-parse", "HEAD")


def _seed(branch: str, tag: str) -> str:
    """A committed repo on `branch` — a clone source."""
    repo = tempfile.mkdtemp(prefix=f"pushrange-seed-{tag}-")
    _init(repo, branch)
    _commit(repo, "base: seed")
    return repo


def _clone(seed: str, tag: str, origin: str = "origin") -> str:
    dest = tempfile.mkdtemp(prefix=f"pushrange-clone-{tag}-")
    os.rmdir(dest)  # clone wants an absent target
    args = ["git", "clone", "-q"]
    if origin != "origin":
        args += ["--origin", origin]
    args += [seed, dest]
    subprocess.run(args, check=True, capture_output=True, text=True)
    _git(dest, "config", "user.email", "pushrange@example.com")
    _git(dest, "config", "user.name", "Pushrange Test")
    _git(dest, "config", "commit.gpgsign", "false")
    return dest


def _branch(repo: str, name: str) -> None:
    _git(repo, "checkout", "-q", "-b", name)


def main() -> int:
    failures = 0
    total = 0
    repos: list[str] = []

    def check(name: str, cond: bool, detail: str = "") -> None:
        nonlocal failures, total
        total += 1
        print(f"{'PASS' if cond else 'FAIL':4} {name:52} {detail}")
        if not cond:
            failures += 1

    try:
        # ---- pushrange.1/.2: no remote at all -------------------------------------------
        # The state the validator built: no remote, no upstream, no origin/main, a wip
        # commit. origin/main's hook ALLOWED it ("no upstream or origin/main bounds the
        # push"). The verdict must be a refusal that says plainly the gate checked nothing.
        noremote = tempfile.mkdtemp(prefix="pushrange-noremote-")
        repos.append(noremote)
        _init(noremote, "main")
        _commit(noremote, "base: first")
        wip_sha = _commit(noremote, "wip: half done", fname="wip.txt")

        ok, reason = push_guard.decide("git push", noremote)
        check(
            "pushrange.1-no-remote-wip-cannot-verify",
            (
                not ok
                and "cannot verify" in reason
                and "no git remote" in reason
                and "checked nothing" in reason
                and 'PUSH_OVERRIDE="why"' in reason
            ),
            f"denied={not ok} sha_named={wip_sha in reason}",
        )
        check(
            "pushrange.1b-cannot-verify-is-not-a-misleading-refusal",
            "carries unfinished commits" not in reason,
            "the verdict must not claim wip commits it never looked at",
        )

        # A clean-looking commit does not make the state checkable: the gate still checked
        # nothing, and "allow because it looks fine" is the silent pass this fix removes.
        noremote_clean = tempfile.mkdtemp(prefix="pushrange-noremote-clean-")
        repos.append(noremote_clean)
        _init(noremote_clean, "main")
        _commit(noremote_clean, "base: first")
        _commit(noremote_clean, "feat: done", fname="f.txt")
        ok, reason = push_guard.decide("git push", noremote_clean)
        check(
            "pushrange.2-no-remote-clean-still-cannot-verify",
            not ok and "cannot verify" in reason,
            f"denied={not ok}",
        )

        # ---- pushrange.3/.4: master-default clone, new branch -----------------------------
        # `origin/main` never resolves here; the honest base is the clone-recorded default
        # (refs/remotes/origin/HEAD -> origin/master). The wip commit must be caught by the
        # REAL check — not refused as "no range", not allowed as "unbounded".
        seed_master = _seed("master", "master")
        repos.append(seed_master)
        clone_master = _clone(seed_master, "master")
        repos.append(clone_master)
        _branch(clone_master, "feature")
        feat_sha = _commit(clone_master, "wip: half done", fname="wip.txt")
        ok, reason = push_guard.decide("git push", clone_master)
        check(
            "pushrange.3-master-clone-new-branch-wip-is-checked",
            (
                not ok
                and "Refused: git push carries unfinished commits" in reason
                and "wip: half done" in reason
                and feat_sha in reason
            ),
            f"denied={not ok} named-sha={feat_sha in reason}",
        )

        clone_master_clean = _clone(seed_master, "master-clean")
        repos.append(clone_master_clean)
        _branch(clone_master_clean, "feature")
        _commit(clone_master_clean, "feat: add the thing", fname="f.txt")
        ok, reason = push_guard.decide("git push", clone_master_clean)
        check(
            "pushrange.4-master-clone-clean-allowed",
            ok and "cannot verify" not in reason,
            f"allowed={ok} reason={reason}",
        )

        # ---- pushrange.5/.6: git clone --origin upstream ----------------------------------
        # No remote named `origin` exists. The base is the upstream remote's own recorded
        # default; a hard-coded `origin/main` lookup is exactly the unsatisfiable hint.
        seed_main = _seed("main", "upstream")
        repos.append(seed_main)
        clone_upstream = _clone(seed_main, "upstream", origin="upstream")
        repos.append(clone_upstream)
        _branch(clone_upstream, "feature")
        up_sha = _commit(clone_upstream, "wip: half done", fname="wip.txt")
        ok, reason = push_guard.decide("git push", clone_upstream)
        check(
            "pushrange.5-upstream-clone-new-branch-wip-is-checked",
            (
                not ok
                and "Refused: git push carries unfinished commits" in reason
                and "wip: half done" in reason
                and up_sha in reason
            ),
            f"denied={not ok} named-sha={up_sha in reason}",
        )

        clone_upstream_clean = _clone(seed_main, "upstream-clean", origin="upstream")
        repos.append(clone_upstream_clean)
        _branch(clone_upstream_clean, "feature")
        _commit(clone_upstream_clean, "feat: add the thing", fname="f.txt")
        ok, reason = push_guard.decide("git push", clone_upstream_clean)
        check(
            "pushrange.6-upstream-clone-clean-allowed",
            ok and "cannot verify" not in reason,
            f"allowed={ok} reason={reason}",
        )

        # ---- pushrange.7/.8: remote added by hand, never fetched --------------------------
        # A remote exists, so the repair can name it — but nothing is fetched, so no base
        # resolves. Refuse with the satisfiable repair, then prove the repair works.
        unfetched = tempfile.mkdtemp(prefix="pushrange-unfetched-")
        repos.append(unfetched)
        _init(unfetched, "main")
        _commit(unfetched, "base: first")
        _commit(unfetched, "wip: half done", fname="wip.txt")
        _git(unfetched, "remote", "add", "origin", seed_master)
        ok, reason = push_guard.decide("git push", unfetched)
        check(
            "pushrange.7-never-fetched-refuses-with-named-remote",
            (
                not ok
                and "cannot verify" in reason
                and "git fetch" in reason
                and "origin" in reason
                and "carries unfinished commits" not in reason
            ),
            f"denied={not ok}",
        )
        # The named repair: fetch, and the same push becomes a real check — the wip commit
        # is now denied as unfinished, on the range refs/remotes/origin/master..HEAD.
        _git(unfetched, "fetch", "-q", "origin")
        ok, reason = push_guard.decide("git push", unfetched)
        check(
            "pushrange.8-fetch-repair-makes-it-checkable",
            (
                not ok
                and "Refused: git push carries unfinished commits" in reason
                and "wip: half done" in reason
            ),
            f"denied={not ok} reason={reason.splitlines()[0] if reason else ''}",
        )

        # ---- pushrange.9: the override escape still works where the verdict is refusal ----
        override_repo = tempfile.mkdtemp(prefix="pushrange-override-")
        repos.append(override_repo)
        _init(override_repo, "main")
        _commit(override_repo, "base: first")
        _commit(override_repo, "wip: parked", fname="wip.txt")
        ok, reason = push_guard.decide(
            'PUSH_OVERRIDE="pushrange: deliberate explicit-URL push" git push', override_repo
        )
        common = _git(override_repo, "rev-parse", "--git-common-dir")
        if not os.path.isabs(common):
            common = os.path.join(override_repo, common)
        try:
            with open(
                os.path.join(common, "conveyor-push-override.log"), encoding="utf-8"
            ) as fh:
                log_lines = [line for line in fh if line.strip()]
        except OSError:
            log_lines = []
        check(
            "pushrange.9-override-admits-no-remote-and-logs",
            ok
            and len(log_lines) == 1
            and log_lines[0].split("\t", 1)[-1].strip()
            == "pushrange: deliberate explicit-URL push",
            f"allowed={ok} log_lines={len(log_lines)}",
        )
    finally:
        for path in repos:
            shutil.rmtree(path, ignore_errors=True)

    print(f"\n{total - failures}/{total} cases passed")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())