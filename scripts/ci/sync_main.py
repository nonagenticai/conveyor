#!/usr/bin/env python3
"""Prove that a `sync/<n>-main` pull request brings `main` into its tranche, and nothing else (#4626).

  sync_main.py --base REV --head REV --main REV

A tranche gets `main` through a small pull request that is merged with a merge commit. So the commits of
main stay known in the tranche, and a later sync or the way back to main does not meet them again. Such
a pull request closes no issue and lists no package. In exchange it may not carry any work of its own:

  sync_base_behind      the branch does not hold the newest commit of its tranche
  sync_nothing_of_main  it brings no commit of main that the tranche lacks
  sync_foreign_commit   a commit that is not a merge is neither on main nor in the tranche
  sync_unreviewed_change   a file is not what a clean merge of main into the tranche gives, though the
                        two sides did not conflict there
  sync_conflict_marker  a conflict was committed without being resolved

Where the two sides did conflict, a person had to choose. Those files are printed for the reviewer.

Exit 0 proven, 1 refused, 2 unreadable input.
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys

MARKER_RE = re.compile(rb"^(<{7}|>{7}) ", re.M)


class Unreadable(RuntimeError):
    pass


def git(*args: str, ok: tuple[int, ...] = (0,)) -> subprocess.CompletedProcess:
    done = subprocess.run(["git", *args], capture_output=True)
    if done.returncode not in ok:
        raise Unreadable(f"git {args[0]}: {done.stderr.decode(errors='replace').strip()[-300:]}")
    return done


def lines(*args: str) -> list[str]:
    return git(*args).stdout.decode().split()


def names(raw: bytes) -> list[str]:
    return [part.decode(errors="surrogateescape") for part in raw.split(b"\0") if part]


def judge(base: str, head: str, main: str) -> tuple[list[str], list[str]]:
    """The refusals, and the files a person merged by hand."""
    base, head, main = (lines("rev-parse", "--verify", f"{rev}^{{commit}}")[0] for rev in (base, head, main))
    if git("merge-base", "--is-ancestor", base, head, ok=(0, 1)).returncode:
        return ["`sync_base_behind`: the branch does not hold the newest commit of its tranche; merge the tranche into it"], []
    gaps = [f"`sync_foreign_commit`: {sha[:12]} is neither on main nor in the tranche"
            for sha in lines("rev-list", "--no-merges", head, f"^{base}", f"^{main}")]
    # What the branch holds of main. More than one answer means a history this check cannot judge.
    brought = lines("merge-base", "--all", head, main)
    if len(brought) != 1:
        raise Unreadable(f"{len(brought)} newest commits of main in the branch; expected one")
    if not git("merge-base", "--is-ancestor", brought[0], base, ok=(0, 1)).returncode:
        return gaps + ["`sync_nothing_of_main`: the tranche already holds every commit of main that is here"], []
    clean = names(git("merge-tree", "--write-tree", "--name-only", "--no-messages", "-z", base, brought[0], ok=(0, 1)).stdout)
    tree, conflicts = clean[0], set(clean[1:])
    changed = names(git("diff-tree", "-r", "-z", "--name-only", "--no-renames", tree, f"{head}^{{tree}}").stdout)
    gaps += [f"`sync_unreviewed_change`: {name!r} differs from a clean merge, and main and the tranche do not conflict there"
             for name in changed if name not in conflicts]
    for name in sorted(conflicts):
        blob = git("cat-file", "blob", f"{head}:{name}", ok=(0, 128))
        if blob.returncode == 0 and MARKER_RE.search(blob.stdout):
            gaps.append(f"`sync_conflict_marker`: {name!r} still holds a conflict marker")
    return gaps, sorted(conflicts)


def annotate(level: str, text: str, title: str = "sync-main") -> None:
    # A file name is untrusted text: escape it so that it cannot start a workflow command.
    safe = text.replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")
    print(f"::{level} title={title}::{safe}")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    for name, said in (("base", "the tranche"), ("head", "the sync branch"), ("main", "main")):
        parser.add_argument(f"--{name}", required=True, help=f"the newest commit of {said}")
    args = parser.parse_args(argv)
    try:
        gaps, by_hand = judge(args.base, args.head, args.main)
    except (Unreadable, OSError, ValueError, IndexError) as error:
        print(f"sync-main: unreadable: {error}", file=sys.stderr)
        return 2
    for name in by_hand:
        annotate("warning", f"merged by hand, review this file: {name!r}")
    for gap in gaps:
        annotate("error", gap)
    if gaps:
        return 1
    print(f"sync-main: only commits of main, and {len(by_hand)} file(s) merged by hand")
    return 0


if __name__ == "__main__":
    sys.exit(main())
