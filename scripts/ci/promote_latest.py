#!/usr/bin/env python3
"""Point `latest` at the newest commit on main that has a built image (#4620).

The image job pushes immutable tags for every main build and then runs this. The old rule moved
`latest` only when the build's commit was still the tip of main, so merges landing faster than
one image build stopped every deploy. The rule here is "newer than what `latest` holds now":

1. read the commit recorded in the current `latest` image (its CONVEYOR_GIT_SHA);
2. walk main from its tip down to and including that commit, and take the first one whose image
   exists;
3. unless `latest` already is that image, copy its manifest to `latest` and start again from 1.

Including the current commit means a rebuild of it (a rerun or a dispatch) still deploys.

Every run promotes the newest built commit, not its own, and stops only when nothing newer is
left. Two runs may therefore interleave in any order: whichever writes last re-reads and repairs
an older write. A concurrency group is deliberately not used, because GitHub drops the older
WAITING run by arrival time, which can be the one that built the newer commit.

Exit codes: 0 `latest` is the newest built commit; 1 withheld (a lookup failed, or `latest` was
not built from main); 2 usage. Exit 1 does not undo a move made by an earlier pass. If a run is
killed, or its lookup fails, between a move and the re-check, `latest` can stay behind a newer
build until the next main image job runs.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import time
from typing import NamedTuple

ATTEMPTS = 3
MAX_PASSES = 10
SHA_RE = re.compile(r"[0-9a-f]{40}")
ENV_KEY = "CONVEYOR_GIT_SHA="
FORMAT = '{"digest":{{json .Manifest.Digest}},"image":{{json .Image}}}'
REMEDY = "; if `latest` itself is wrong, retag it by hand to the newest sha- image built from main"
# What the registry says for a tag that does not exist. Anything else is a failed lookup.
ABSENT_RE = re.compile(r"(manifest unknown|: not found\s*$)", re.IGNORECASE | re.MULTILINE)


class Image(NamedTuple):
    commit: str
    digest: str


class Withheld(Exception):
    """`latest` must not move; the message is the reason."""


def run(argv: list[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(argv, capture_output=True, text=True, check=False)


def retried(argv: list[str], what: str, delay: float) -> str:
    """The command's stdout, or Withheld after ATTEMPTS failures."""
    error = ""
    for attempt in range(1, ATTEMPTS + 1):
        done = run(argv)
        if done.returncode == 0:
            return done.stdout
        error = (done.stderr or done.stdout).strip()
        if attempt < ATTEMPTS:
            time.sleep(delay)
    raise Withheld(f"{what} failed after {ATTEMPTS} attempts: {error[-400:]}")


def read_image(ref: str, delay: float) -> Image | None:
    """An image's commit and digest; None only when the registry says the tag is absent."""
    argv = ["docker", "buildx", "imagetools", "inspect", ref, "--format", FORMAT]
    error = ""
    for attempt in range(1, ATTEMPTS + 1):
        done = run(argv)
        if done.returncode == 0:
            try:
                found = json.loads(done.stdout)
                env, digest = found["image"]["config"]["Env"], found["digest"]
            except (ValueError, KeyError, TypeError) as exc:
                raise Withheld(f"{ref} has no readable image config: {exc!r}") from exc
            commit = next((e[len(ENV_KEY):] for e in env if e.startswith(ENV_KEY)), "")
            if not SHA_RE.fullmatch(commit):
                remedy = REMEDY if ref.endswith(":latest") else ""
                raise Withheld(f"{ref} does not record the commit it was built from{remedy}")
            return Image(commit, digest)
        error = done.stderr.strip()
        if ABSENT_RE.search(error):
            return None
        if attempt < ATTEMPTS:
            time.sleep(delay)
    raise Withheld(f"reading {ref} failed after {ATTEMPTS} attempts: {error[-400:]}")


def candidates(current: str | None, built: str, delay: float) -> list[str]:
    """Commits on main from the tip down to `current` inclusive, newest first."""
    retried(["git", "fetch", "--quiet", "origin", "main"], "fetching main", delay)
    tip = retried(["git", "rev-parse", "FETCH_HEAD"], "resolving main", delay).strip()
    for commit, name, remedy in (
        (built, "this build's commit", ""), (current, "the current latest", REMEDY)
    ):
        if commit is None:
            continue
        # 0 ancestor, 1 not an ancestor, 128 unknown object: only 0 may continue.
        if run(["git", "merge-base", "--is-ancestor", commit, tip]).returncode != 0:
            raise Withheld(f"{name} ({commit}) is not on main{remedy}")
    # With no `latest` yet there is no lower bound: this build is the oldest one worth promoting.
    oldest = current or built
    listed = retried(
        ["git", "rev-list", "--first-parent", tip, f"^{oldest}"], "listing main", delay
    )
    return [*listed.split(), oldest]


def promote(ref: str, built: str, delay: float) -> str:
    """Move `latest` until it holds the newest built commit; return that commit."""
    for _ in range(MAX_PASSES):
        latest = read_image(f"{ref}:latest", delay)
        current = latest.commit if latest else None
        for commit in candidates(current, built, delay):
            tag = f"{ref}:sha-{commit[:7]}"
            image = read_image(tag, delay)
            if image is None:
                if commit == built:
                    raise Withheld(f"{tag} is missing although this run pushed it")
                continue
            if image.commit != commit:
                raise Withheld(f"{tag} was built from {image.commit}, not {commit}")
            if latest is not None and image.digest == latest.digest:
                return commit
            # --prefer-index=false copies the manifest unchanged, so the digest stays the same.
            retried(
                ["docker", "buildx", "imagetools", "create", "--prefer-index=false",
                 "--tag", f"{ref}:latest", tag],
                f"moving latest to {commit}",
                delay,
            )
            print(f"latest moved: {current or 'none'} -> {commit} ({image.digest})", flush=True)
            break
        else:
            # Only the current commit was left and its sha- tag is gone: nothing newer exists.
            return current or built
    raise Withheld(f"latest did not settle after {MAX_PASSES} passes")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--image", required=True, help="registry/owner/name, without a tag")
    parser.add_argument("--built", required=True, help="the full commit this run built and pushed")
    parser.add_argument("--retry-delay", type=float, default=3.0)
    args = parser.parse_args(argv)
    if not SHA_RE.fullmatch(args.built):
        parser.error("--built must be a full 40-character commit")
    try:
        final = promote(args.image, args.built, args.retry_delay)
    except Withheld as reason:
        print(f"::error::latest withheld: {reason}", flush=True)
        return 1
    own = "this build" if final == args.built else f"newer than this build ({args.built})"
    print(f"latest is {final}, {own}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
