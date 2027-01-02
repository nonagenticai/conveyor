#!/usr/bin/env python3
"""Point `latest` at the newest commit on main that has a built image (#4620, #4743).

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

A service image (`--service`, #4743) is built only when it changed, so its `latest` can be many
commits old and walking every commit in between would read hundreds of tags. Its rule compares
the two commits directly: `latest` moves to this build only when this build descends from the
commit `latest` records now, or when `latest` is absent or records no commit (the legacy image
of a service: it moves once to a build that records its commit, and the log says so). An older
build finishing later therefore never moves `latest` back, and an image without a recorded
commit never moves it.

Retries (#4743): an image upload is retried on a transient registry error by
`scripts/ci/docker_push_retry.sh`. Here a failed lookup is retried ATTEMPTS times, and so is an
absent (`manifest unknown` / `: not found`) answer on the tag this run just pushed (`--built`)
or just moved `latest` to, so a read-after-write lag no longer reds the step after the image was
pushed and `latest` moved. Candidate tags this run did not build still answer absent at once.
A tag that stays absent after the retry window, or records another commit, withholds with exit 1
and the honest reason.

Exit codes: 0 `latest` is the newest built commit; 1 withheld (a lookup failed, a tag stayed
missing, `latest` was not built from main, or its move did not settle); 2 usage. Exit 1 does not
undo a move made by an earlier pass. When a failure follows a move, the error line names the
commit and digest `latest` already moved to and the next step (the next main image job re-reads
main and repairs `latest`; re-run the promotion to verify). If a run is killed, or its lookup
fails, between a move and the re-check, `latest` can stay behind a newer build until the next
main image job runs.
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
    """`latest` must not move; the message is the reason, `moved` is a move already made."""

    def __init__(self, reason: str, moved: Image | None = None) -> None:
        super().__init__(reason)
        self.moved = moved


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


def is_ancestor(older: str, newer: str) -> bool:
    """Whether `older` is reachable from `newer` (0 ancestor, 1 not an ancestor, 128 unknown)."""
    return run(["git", "merge-base", "--is-ancestor", older, newer]).returncode == 0


def read_image(
    ref: str,
    delay: float,
    *,
    retry_absent: bool = False,
    allow_unrecorded: bool = False,
) -> Image | None:
    """An image's commit and digest; None only when the registry says the tag is absent.

    retry_absent retries an absent answer for the same bounded window as a failed lookup: use it
    only for a tag this run just pushed or just moved `latest` to. allow_unrecorded returns
    Image("", digest) for an image with no recorded commit (a legacy service `latest`).
    """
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
            if not commit and allow_unrecorded:
                return Image("", digest)
            if not SHA_RE.fullmatch(commit):
                remedy = REMEDY if ref.endswith(":latest") else ""
                raise Withheld(f"{ref} does not record the commit it was built from{remedy}")
            return Image(commit, digest)
        error = done.stderr.strip()
        if ABSENT_RE.search(error) and not retry_absent:
            return None
        if attempt < ATTEMPTS:
            time.sleep(delay)
    if ABSENT_RE.search(error):
        return None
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
        if not is_ancestor(commit, tip):
            raise Withheld(f"{name} ({commit}) is not on main{remedy}")
    # With no `latest` yet there is no lower bound: this build is the oldest one worth promoting.
    oldest = current or built
    listed = retried(
        ["git", "rev-list", "--first-parent", tip, f"^{oldest}"], "listing main", delay
    )
    return [*listed.split(), oldest]


def promote(ref: str, built: str, delay: float) -> str:
    """Move `latest` until it holds the newest built commit; return that commit."""
    moved: Image | None = None
    try:
        for _ in range(MAX_PASSES):
            latest = read_image(f"{ref}:latest", delay, retry_absent=moved is not None)
            current = latest.commit if latest else None
            for commit in candidates(current, built, delay):
                tag = f"{ref}:sha-{commit[:7]}"
                just_pushed = commit == built or (moved is not None and commit == moved.commit)
                image = read_image(tag, delay, retry_absent=just_pushed)
                if image is None:
                    if commit == built:
                        raise Withheld(
                            f"{tag} is still missing after the retry window although this run pushed it"
                        )
                    continue
                if image.commit != commit:
                    raise Withheld(
                        f"{tag} was built from the recorded commit {image.commit}, "
                        f"not the candidate {commit}"
                    )
                if latest is not None and image.digest == latest.digest:
                    return commit
                # --prefer-index=false copies the manifest unchanged, so the digest stays the same.
                retried(
                    ["docker", "buildx", "imagetools", "create", "--prefer-index=false",
                     "--tag", f"{ref}:latest", tag],
                    f"moving latest to {commit}",
                    delay,
                )
                moved = Image(commit, image.digest)
                print(f"latest moved: {current or 'none'} -> {commit} ({image.digest})", flush=True)
                break
            else:
                # Only the current commit was left and its sha- tag is gone: nothing newer exists.
                return current or built
        raise Withheld(f"latest did not settle after {MAX_PASSES} passes")
    except Withheld as exc:
        if moved is not None and exc.moved is None:
            raise Withheld(str(exc), moved) from exc
        raise


def promote_service(ref: str, built: str, delay: float) -> str:
    """Move a service image's `latest` forward to this build only; return the commit it holds."""
    moved: Image | None = None
    try:
        for _ in range(MAX_PASSES):
            retried(["git", "fetch", "--quiet", "origin", "main"], "fetching main", delay)
            tip = retried(["git", "rev-parse", "FETCH_HEAD"], "resolving main", delay).strip()
            if not is_ancestor(built, tip):
                raise Withheld(f"this build's commit ({built}) is not on main")
            latest = read_image(
                f"{ref}:latest", delay, retry_absent=moved is not None, allow_unrecorded=True
            )
            legacy = latest is not None and not latest.commit
            current = latest.commit if latest is not None and latest.commit else None
            if current is not None and not is_ancestor(current, tip):
                raise Withheld(f"the current latest ({current}) is not on main{REMEDY}")
            if current is not None and current != built and not is_ancestor(current, built):
                # This build is older than the commit `latest` holds (or not descended from it).
                return current
            tag = f"{ref}:sha-{built[:7]}"
            image = read_image(tag, delay, retry_absent=True)
            if image is None:
                raise Withheld(
                    f"{tag} is still missing after the retry window although this run pushed it"
                )
            if image.commit != built:
                raise Withheld(
                    f"{tag} was built from the recorded commit {image.commit}, "
                    f"not the candidate {built}"
                )
            if latest is not None and not legacy and image.digest == latest.digest:
                return built
            # Another run may have moved `latest` between our read and the write: re-read right
            # before writing so an older build does not overwrite a newer write.
            again = read_image(
                f"{ref}:latest", delay, retry_absent=moved is not None, allow_unrecorded=True
            )
            if (again.commit if again is not None and again.commit else None) != current:
                continue
            retried(
                ["docker", "buildx", "imagetools", "create", "--prefer-index=false",
                 "--tag", f"{ref}:latest", tag],
                f"moving latest to {built}",
                delay,
            )
            moved = Image(built, image.digest)
            old = "no recorded commit" if legacy else (current or "none")
            if legacy:
                print(
                    f"latest recorded no commit; moving once to {built} ({image.digest})",
                    flush=True,
                )
            print(f"latest moved: {old} -> {built} ({image.digest})", flush=True)
        raise Withheld(f"latest did not settle after {MAX_PASSES} passes")
    except Withheld as exc:
        if moved is not None and exc.moved is None:
            raise Withheld(str(exc), moved) from exc
        raise


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--image", required=True, help="registry/owner/name, without a tag")
    parser.add_argument("--built", required=True, help="the full commit this run built and pushed")
    parser.add_argument("--retry-delay", type=float, default=3.0)
    parser.add_argument(
        "--service",
        action="store_true",
        help="service image: move latest forward from the commit it records, comparing directly",
    )
    args = parser.parse_args(argv)
    if not SHA_RE.fullmatch(args.built):
        parser.error("--built must be a full 40-character commit")
    try:
        promote_fn = promote_service if args.service else promote
        final = promote_fn(args.image, args.built, args.retry_delay)
    except Withheld as reason:
        moved = reason.moved
        suffix = ""
        if moved is not None:
            suffix = (
                f"; latest already moved to {moved.commit} ({moved.digest}) before this failure — "
                "next step: the next main image job re-reads main and repairs latest, or re-run "
                "the promotion to verify"
            )
        print(f"::error::latest withheld: {reason}{suffix}", flush=True)
        return 1
    own = "this build" if final == args.built else f"newer than this build ({args.built})"
    print(f"latest is {final}, {own}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
