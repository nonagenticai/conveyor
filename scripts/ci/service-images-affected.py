#!/usr/bin/env python3
"""Select the publish-service-images matrix for a push to main.

Reads a changed-path list (one path per line) on stdin and writes the GitHub
Actions matrix as one line of JSON: ``{"include": [...]}``.

A path that changes how every service binary is built — the workspace manifest,
the lockfile, the toolchain, the shared crates, or the service Dockerfile —
selects every row. A path inside one app tree selects that app's rows. Anything
else selects none.

``--all`` is the fail-safe: the workflow uses it when the diff is unreadable or
empty, and for a ``workflow_dispatch`` (a manual republish). ``--self-test
[case]`` replays the fixtures named by the unit issue's ``@verify`` ids.

This file is the single source of the row set; the workflow carries no second
copy. The row constraints are load-bearing:

- ``conveyor-licenses`` publishes to its OWN package. ``image`` must stay
  ``conveyor-licenses`` and never ``licenses``: the ``licenses`` package's
  ``latest`` is Flux-tracked by the Python service's Deployment and its four
  CronJobs, so pushing this binary there would auto-deploy the rewrite on the
  next reconcile (measured constraint, conveyor#95).
- The absorbed ``conveyor-scientific`` image must NOT be the legacy
  ``scientific-processor`` package: that package is Flux-tracked, so publishing
  into it would auto-deploy an untested image with no flag, window or rollback.
  Its row and smoke live in ``SCIENTIFIC_ROW`` and are exposed by ``--describe``,
  so the cutover check reads the same declaration instead of a second copy
  (conveyor#212, re-delivered by #1656 P3).
- A matrix row may only name a package that is on ``main``. Every absorbed
  service is merged before it is deployed, so its row lands with (or after) its
  absorption, never before.
"""

from __future__ import annotations

import argparse
import json
import sys

# The two media executor images (conveyor#190, ADR 0007 §1–3): one package, two
# binaries, one image each. This is the single declaration both the matrix rows
# and the affected mapping are derived from — never a second copy. ``tools`` is
# what the binary shells out to (the Dockerfile's TOOLS build arg), and an
# executor has no version flag, so every media row is smoked on its own ``--list``.
MEDIA_PACKAGE = "conveyor-media"
MEDIA_EXECUTORS = (("browser", "chromium"), ("ffmpeg", "ffmpeg"))
MEDIA_ROWS = tuple(
    {
        "package": MEDIA_PACKAGE,
        "bin": f"{MEDIA_PACKAGE}-{name}",
        "image": f"{MEDIA_PACKAGE}-{name}",
        "tools": tools,
        "smoke": "--list",
    }
    for name, tools in MEDIA_EXECUTORS
)

# The absorbed scientific service (conveyor#212, re-delivered by #1656 P3). ONE
# declaration: the matrix row below derives from it and ``--describe`` exposes it,
# so the cutover check reads the same values. The name must never be the legacy
# ``scientific-processor`` package, which Flux tracks; the smoke is pinned to
# ``--check-lock`` so the declaration, the publish job and the check agree.
SCIENTIFIC_IMAGE = "conveyor-scientific"
SCIENTIFIC_SMOKE = "--check-lock"
SCIENTIFIC_ROW = {
    "package": SCIENTIFIC_IMAGE,
    "bin": SCIENTIFIC_IMAGE,
    "image": SCIENTIFIC_IMAGE,
    "smoke": SCIENTIFIC_SMOKE,
}

# One row per service image, in the order the matrix has always published them.
# The two research rows share a package (one package, two binaries); the media
# executor and scientific rows come from the declarations above.
ROWS = (
    {
        "package": "conveyor-inference-router",
        "bin": "conveyor-inference-router",
        "image": "conveyor-inference-router",
    },
    {
        "package": "conveyor-licenses",
        "bin": "conveyor-licenses",
        "image": "conveyor-licenses",
        # The parity lock was retired (owner decision 2026-12-01, conveyor#1209): the Rust
        # service owns its contract, so the smoke proves the binary runs and its served
        # document builds, not equality with the absorbed Python capture.
        "smoke": "--print-openapi",
    },
    {
        "package": "conveyor-research",
        "bin": "conveyor-research",
        "image": "conveyor-research",
    },
    {
        "package": "conveyor-research",
        "bin": "conveyor-research-media",
        "image": "conveyor-research-media",
    },
    # #1743: the third binary of the research package. Smoked on `--check-lock`, which runs
    # before the environment is read, so the image is proved to start and serve its contract.
    {
        "package": "conveyor-research",
        "bin": "conveyor-research-discovery",
        "image": "conveyor-research-discovery",
        "smoke": "--check-lock",
    },
    SCIENTIFIC_ROW,
) + MEDIA_ROWS

ALL_BINS = tuple(row["bin"] for row in ROWS)

# Files whose change rebuilds every service binary.
SHARED_FILES = frozenset(
    {"Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".dockerignore"}
)
# Directories whose change rebuilds every service binary: the shared crates the
# services link, and the service build itself.
SHARED_PREFIXES = ("crates/", "docker/")

# App tree -> the rows that app's package ships.
APP_ROWS = {
    "apps/inference-router/": ("conveyor-inference-router",),
    "apps/licenses/": ("conveyor-licenses",),
    "apps/research/": (
        "conveyor-research",
        "conveyor-research-media",
        "conveyor-research-discovery",
    ),
    "apps/scientific/": ("conveyor-scientific",),
    # Derived from MEDIA_ROWS: the declaration above is the only copy.
    "apps/media/": tuple(row["bin"] for row in MEDIA_ROWS),
}


def select_bins(paths: list[str]) -> list[str]:
    """The bins the changed paths can affect, in ROWS order."""
    selected: set[str] = set()
    for raw in paths:
        path = raw.strip()
        if not path:
            continue
        if path in SHARED_FILES or path.startswith(SHARED_PREFIXES):
            return list(ALL_BINS)
        for prefix, bins in APP_ROWS.items():
            if path.startswith(prefix):
                selected.update(bins)
    return [row["bin"] for row in ROWS if row["bin"] in selected]


def matrix(bins: list[str] | tuple[str, ...]) -> dict:
    """The GitHub Actions matrix for the selected bins."""
    return {"include": [row for row in ROWS if row["bin"] in bins]}


def render(bins: list[str] | tuple[str, ...]) -> str:
    return json.dumps(matrix(bins), separators=(",", ":"))


# The fixtures named by issue #1201's @verify ids. ``None`` paths means "--all".
SELF_TESTS = {
    "svc-all-shared": {
        "paths": ["crates/store/src/lib.rs", "Cargo.lock"],
        "want": list(ALL_BINS),
    },
    "svc-shared-docker": {
        "paths": ["docker/Dockerfile.service"],
        "want": list(ALL_BINS),
    },
    "svc-per-app": {
        "paths": ["apps/media/src/browser/produce.rs"],
        "want": ["conveyor-media-browser", "conveyor-media-ffmpeg"],
    },
    "svc-per-app-research": {
        "paths": ["apps/research/src/media/routes/search.rs"],
        "want": [
            "conveyor-research",
            "conveyor-research-media",
            "conveyor-research-discovery",
        ],
    },
    "svc-per-app-scientific": {
        "paths": ["apps/scientific/src/router/stats.rs"],
        "want": ["conveyor-scientific"],
    },
    "svc-none": {
        "paths": ["docs/plans/00-INDEX.md"],
        "want": [],
    },
    "svc-failsafe": {
        "paths": None,
        "want": list(ALL_BINS),
    },
}


def run_self_test(case: str | None) -> int:
    if case is not None and case not in SELF_TESTS:
        sys.stderr.write(
            "unknown case %r; known: %s\n" % (case, ", ".join(sorted(SELF_TESTS)))
        )
        return 2
    cases = {case: SELF_TESTS[case]} if case else SELF_TESTS
    failures = 0
    for name, fixture in cases.items():
        paths = fixture["paths"]
        got = list(ALL_BINS) if paths is None else select_bins(paths)
        if got != fixture["want"]:
            print("FAIL %s: expected %r, got %r" % (name, fixture["want"], got))
            failures += 1
            continue
        # The rendered matrix must parse back to the same bins, and the empty selection must
        # render EXACTLY as the job guard matches it (`{"include":[]}`): a format change here
        # would otherwise turn a no-row main push into a matrix-expansion error.
        rendered = json.loads(render(got))
        back = [row["bin"] for row in rendered.get("include", [])]
        if back != fixture["want"]:
            print("FAIL %s: rendered matrix round-trips to %r" % (name, back))
            failures += 1
            continue
        if not fixture["want"] and render(got) != '{"include":[]}':
            print("FAIL %s: empty selection renders %r, not the guarded form" % (name, render(got)))
            failures += 1
            continue
        print("ok %s: %d row(s)" % (name, len(got)))
    if failures:
        print("%d case(s) failed" % failures, file=sys.stderr)
        return 1
    return 0


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(
        description="Select the publish-service-images matrix for a push to main."
    )
    parser.add_argument(
        "--all",
        action="store_true",
        help="select every row (the fail-safe: unreadable/empty diff, workflow_dispatch)",
    )
    parser.add_argument(
        "--self-test",
        nargs="?",
        const="",
        metavar="CASE",
        help="run the fixtures (optionally one named case) instead of reading stdin",
    )
    parser.add_argument(
        "--describe",
        metavar="BIN",
        help="print one row as JSON (the single declaration a cutover check reads)",
    )
    args = parser.parse_args(argv)

    if args.describe is not None:
        for row in ROWS:
            if row["bin"] == args.describe:
                print(json.dumps(row, sort_keys=True))
                return 0
        sys.stderr.write(
            "unknown bin %r; known: %s\n" % (args.describe, ", ".join(ALL_BINS))
        )
        return 2

    if args.self_test is not None:
        return run_self_test(args.self_test or None)

    bins = list(ALL_BINS) if args.all else select_bins(sys.stdin.read().splitlines())
    print(render(bins))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
