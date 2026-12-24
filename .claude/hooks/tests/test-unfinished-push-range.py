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
  * the remote the push NAMES decides the base, so a branch based on a second remote is
    not measured against a stale `origin`;
  * a remote with NO recorded ref at all — a first push — is CHECKED against its whole
    history, not refused: the ordinary `git remote add origin <empty bare>` + `git push -u
    origin main` workflow must not be blocked, and the repairs the previous verdict named
    (`git fetch`, `git remote set-head -a`) both fail in that state;
  * a push whose range genuinely cannot be determined is refused with a distinct
    "cannot verify" verdict that says the gate checked nothing and names a repair that
    exists (never `git fetch origin main` in a repo with no origin);
  * the cannot-verify verdict is not a misleading refusal: it never claims the push
    "carries unfinished commits", because the gate never looked;
  * PUSH_OVERRIDE still admits.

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
# @verify=pushrange.7 a never-fetched remote carrying wip is CHECKED, not refused as unknown
# @verify=pushrange.8 a never-fetched remote with clean commits is allowed on the assumed set
# @verify=pushrange.9 PUSH_OVERRIDE still admits a refused no-remote push and logs the reason
# @verify=pushrange.10 an empty remote plus clean commits is a first push and is ALLOWED
# @verify=pushrange.11 an empty remote carrying wip is denied on the assumed set and says so
# @verify=pushrange.12 a clone of an empty repo is the same first-push state and is allowed
# @verify=pushrange.13 a remote with refs but no resolvable default refuses and its fetch repair works
# @verify=pushrange.14 a branch based on a second remote is not measured against a stale origin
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


def _write_config(repo: str) -> None:
    """Write the throwaway identity config directly — one write, not three git processes."""
    with open(os.path.join(repo, ".git", "config"), "a", encoding="utf-8") as fh:
        fh.write(
            "[user]\n\temail = pushrange@example.com\n\tname = Pushrange Test\n"
            "[commit]\n\tgpgsign = false\n"
            # The template repo is directory-copied per fixture; background auto-maintenance
            # holds maintenance.lock briefly and races shutil.copytree. Disable it.
            "[gc]\n\tauto = 0\n"
            "[maintenance]\n\tauto = false\n"
        )


def _head_sha(repo: str) -> str:
    """Read HEAD's commit without spawning `git rev-parse` on every fixture commit."""
    gitdir = os.path.join(repo, ".git")
    try:
        with open(os.path.join(gitdir, "HEAD"), encoding="utf-8") as fh:
            head = fh.read().strip()
        if head.startswith("ref: "):
            with open(os.path.join(gitdir, head[5:].strip()), encoding="utf-8") as fh:
                sha = fh.read().strip()
            if sha:
                return sha
    except OSError:
        pass
    return _git(repo, "rev-parse", "HEAD")


def _init(repo: str, branch: str = "main") -> None:
    _git(repo, "init", "-q", "-b", branch)
    _write_config(repo)


def _commit(repo: str, subject: str, fname: str = "f.txt") -> str:
    with open(os.path.join(repo, fname), "w", encoding="utf-8") as fh:
        fh.write(subject)
    _git(repo, "add", "-A")
    _git(repo, "commit", "-q", "-m", subject)
    return _head_sha(repo)


def _seed(branch: str, tag: str) -> str:
    """A committed repo on `branch` — a clone source."""
    repo = tempfile.mkdtemp(prefix=f"pushrange-seed-{tag}-")
    _init(repo, branch)
    _commit(repo, "base: seed")
    return repo


def _copy_repo(src: str, prefix: str) -> str:
    """Copy a prepared repository; identical git state at a fraction of `git clone`'s cost."""
    dest = tempfile.mkdtemp(prefix=prefix)
    os.rmdir(dest)
    shutil.copytree(src, dest, symlinks=True)
    return dest


def _clone_once(seed: str, prefix: str, origin: str = "origin") -> str:
    """A real `git clone` fixture, used once as a reusable template."""
    dest = tempfile.mkdtemp(prefix=prefix)
    os.rmdir(dest)  # clone wants an absent target
    args = ["git", "clone", "-q"]
    if origin != "origin":
        args += ["--origin", origin]
    args += [seed, dest]
    subprocess.run(args, check=True, capture_output=True, text=True)
    _write_config(dest)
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
        # Every "fresh main repo with the base commit" fixture starts from this same prepared
        # repository; copying its directory is equivalent to re-running init + commit per case.
        base_main_template = tempfile.mkdtemp(prefix="pushrange-base-main-")
        repos.append(base_main_template)
        _init(base_main_template, "main")
        _commit(base_main_template, "base: first")

        def fresh_main(prefix: str) -> str:
            dest = _copy_repo(base_main_template, prefix)
            repos.append(dest)
            return dest

        # ---- pushrange.1/.2: no remote at all -------------------------------------------
        # The state the validator built: no remote, no upstream, no origin/main, a wip
        # commit. origin/main's hook ALLOWED it ("no upstream or origin/main bounds the
        # push"). The verdict must be a refusal that says plainly the gate checked nothing.
        noremote = fresh_main("pushrange-noremote-")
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
        noremote_clean = fresh_main("pushrange-noremote-clean-")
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
        master_clone_template = _clone_once(seed_master, "pushrange-clone-template-master-")
        repos.append(master_clone_template)
        clone_master = _copy_repo(master_clone_template, "pushrange-clone-master-")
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

        clone_master_clean = _copy_repo(master_clone_template, "pushrange-clone-master-clean-")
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
        upstream_clone_template = _clone_once(
            seed_main, "pushrange-clone-template-upstream-", origin="upstream")
        repos.append(upstream_clone_template)
        clone_upstream = _copy_repo(upstream_clone_template, "pushrange-clone-upstream-")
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

        clone_upstream_clean = _copy_repo(
            upstream_clone_template, "pushrange-clone-upstream-clean-")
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
        # Nothing is fetched, so no remote-tracking ref exists for the remote. That is the
        # same offline state as an empty remote, so it is CHECKED against the whole history
        # rather than refused as unknown: a wip commit is a real verdict here, and clean
        # commits are allowed. (The previous verdict refused this state as "cannot verify"
        # and named `git remote set-head -a`, which exits 1 on any remote whose HEAD does
        # not name an existing branch.)
        unfetched = fresh_main("pushrange-unfetched-")
        wip2_sha = _commit(unfetched, "wip: half done", fname="wip.txt")
        _git(unfetched, "remote", "add", "origin", seed_master)
        ok, reason = push_guard.decide("git push -u origin main", unfetched)
        check(
            "pushrange.7-never-fetched-wip-is-checked-not-refused",
            (
                not ok
                and "Refused: git push carries unfinished commits" in reason
                and "wip: half done" in reason
                and wip2_sha in reason
                and "assumed, not measured" in reason
            ),
            f"denied={not ok} named-sha={wip2_sha in reason}",
        )
        # The same state with clean commits: the assumed set carries nothing offending, so
        # the first push is allowed instead of blocked.
        unfetched_clean = fresh_main("pushrange-unfetched-clean-")
        _commit(unfetched_clean, "feat: add the thing", fname="f.txt")
        _git(unfetched_clean, "remote", "add", "origin", seed_master)
        ok, reason = push_guard.decide("git push -u origin main", unfetched_clean)
        check(
            "pushrange.8-never-fetched-clean-is-allowed",
            ok and "cannot verify" not in reason,
            f"allowed={ok} reason={reason}",
        )

        # ---- pushrange.9: the override escape still works where the verdict is refusal ----
        override_repo = fresh_main("pushrange-override-")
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

        # ---- pushrange.10/.11: the empty-remote first push --------------------------------
        # The state that broke the previous verdict: local commits, a remote added, an
        # empty bare remote, never pushed. `git fetch origin` fetches nothing and
        # `git remote set-head -a origin` exits 1 ("Cannot determine remote HEAD"), so
        # both repairs the refusal named were unsatisfiable and the ordinary first push of
        # a new project was blocked. Measured 2026-12-21.
        def _empty_remote(tag: str) -> str:
            bare = tempfile.mkdtemp(prefix=f"pushrange-empty-{tag}-")
            repos.append(bare)
            os.rmdir(bare)
            _git(os.path.dirname(bare), "init", "-q", "--bare", bare)
            return bare

        first_push = fresh_main("pushrange-firstpush-")
        _commit(first_push, "feat: add the thing", fname="f.txt")
        _git(first_push, "remote", "add", "origin", _empty_remote("clean"))
        ok, reason = push_guard.decide("git push -u origin main", first_push)
        check(
            "pushrange.10-empty-remote-clean-first-push-allowed",
            ok and "cannot verify" not in reason,
            f"allowed={ok} reason={reason}",
        )

        first_push_wip = fresh_main("pushrange-firstpush-wip-")
        fp_sha = _commit(first_push_wip, "wip: half done", fname="wip.txt")
        _git(first_push_wip, "remote", "add", "origin", _empty_remote("wip"))
        ok, reason = push_guard.decide("git push -u origin main", first_push_wip)
        check(
            "pushrange.11-empty-remote-wip-denied-and-says-assumed",
            (
                not ok
                and "Refused: git push carries unfinished commits" in reason
                and fp_sha in reason
                and "assumed, not measured" in reason
            ),
            f"denied={not ok} named-sha={fp_sha in reason}",
        )

        # ---- pushrange.12: cloning an empty repo lands in the same state ------------------
        # `git clone` of an empty repository records no remote-tracking ref at all, so the
        # very next push is the same first push — not a "cannot verify" dead end.
        cloned_empty_seed = _empty_remote("clone")
        cloned_empty = _clone_once(cloned_empty_seed, "pushrange-cloned-empty-")
        repos.append(cloned_empty)
        _commit(cloned_empty, "feat: first commit in an empty repo", fname="f.txt")
        ok, reason = push_guard.decide("git push -u origin main", cloned_empty)
        check(
            "pushrange.12-clone-of-empty-repo-first-push-allowed",
            ok and "cannot verify" not in reason,
            f"allowed={ok} reason={reason}",
        )

        # ---- pushrange.13: refs recorded, but no default resolvable -----------------------
        # Genuinely unverifiable: the remote HAS refs, so `git fetch <remote>` is the repair
        # that works — and it is proven here, not assumed. `git remote set-head -a` is
        # deliberately NOT recommended by the verdict: it exits 1 whenever the remote's HEAD
        # does not name an existing branch.
        nodbase = _copy_repo(master_clone_template, "pushrange-clone-nodbase-")
        repos.append(nodbase)
        _branch(nodbase, "feature")
        only_feature = _commit(nodbase, "feat: add the thing", fname="f.txt")
        _git(nodbase, "update-ref", "-d", "refs/remotes/origin/HEAD")
        _git(nodbase, "update-ref", "-d", "refs/remotes/origin/master")
        _git(nodbase, "update-ref", "refs/remotes/origin/feature", only_feature)
        ok, reason = push_guard.decide("git push -u origin feature", nodbase)
        check(
            "pushrange.13-refs-but-no-default-cannot-verify",
            (
                not ok
                and "cannot verify" in reason
                and "git fetch origin" in reason
                and "carries unfinished commits" not in reason
            ),
            f"denied={not ok} reason={reason.splitlines()[0] if reason else ''}",
        )
        # The named repair really resolves the default, and the push becomes a real check
        # rather than a "cannot verify" refusal.
        _git(nodbase, "fetch", "-q", "origin")
        ok, reason = push_guard.decide("git push -u origin feature", nodbase)
        check(
            "pushrange.13b-fetch-repair-resolves-the-default",
            ok and "cannot verify" not in reason,
            f"allowed={ok} reason={reason.splitlines()[0] if reason else ''}",
        )

        # ---- pushrange.14: a second remote must not be measured against a stale origin ----
        # `origin` is stale; `upstream` holds a `checkpoint:` commit that is ALREADY
        # published there. Preferring origin measured the branch against old history and
        # denied a push to upstream carrying a commit upstream already has.
        stale_origin = _seed("main", "stale-origin")
        repos.append(stale_origin)
        stale_clone_template = _clone_once(stale_origin, "pushrange-clone-template-stale-")
        repos.append(stale_clone_template)
        upstream_seed = _copy_repo(stale_clone_template, "pushrange-upstream-seed-")
        repos.append(upstream_seed)
        _commit(upstream_seed, "checkpoint: published on upstream", fname="up.txt")
        two_remotes = _copy_repo(stale_clone_template, "pushrange-clone-two-remotes-")
        repos.append(two_remotes)
        _git(two_remotes, "remote", "add", "upstream", upstream_seed)
        _git(two_remotes, "fetch", "-q", "upstream")
        # Branch from the second remote, then drop the upstream it inherits: the state the
        # resolver must handle is "no @{u}, two remotes, the push names the fresh one".
        _git(two_remotes, "checkout", "-q", "-b", "mywork", "upstream/main")
        _git(two_remotes, "branch", "--unset-upstream")
        ok, reason = push_guard.decide("git push -u upstream mywork", two_remotes)
        check(
            "pushrange.14-second-remote-not-measured-against-stale-origin",
            ok,
            f"allowed={ok} reason={reason.splitlines()[0] if reason else ''}",
        )
    finally:
        for path in repos:
            shutil.rmtree(path, ignore_errors=True)

    print(f"\n{total - failures}/{total} cases passed")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())