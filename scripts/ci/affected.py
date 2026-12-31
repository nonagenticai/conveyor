#!/usr/bin/env python3
"""Map changed paths to the workspace packages they can affect.

The reverse-dependency walk uses `cargo metadata --no-deps`, so a change to a shared crate
selects every member that depends on it, however deep.

The default mode preserves the local caller contract (empty diff prints nothing, an unrelated
unowned path is ignored). `--fail-closed` is the CI mode (#2805): an empty/unreadable diff, a
global/CI path, or an unowned changed path selects every package; only a readable diff whose
paths are owned and non-global returns the owning closure. `scripts/ci/` is not a build input
for any crate: its test harnesses and tooling select no package, so a new harness cannot widen
a small Rust diff to the whole workspace (#3488/#3495 — full closure timed preflight out, rc
124). It prints a JSON plan object:
{"mode": "full"|"affected", "packages": [...], "reasons": [...]}. If the workspace metadata
itself cannot be read it exits 2 without a plan, so classify keeps its full four-shard defaults.
"""

import argparse
import json
import os
import subprocess
import sys

# A change here can alter any package's build or behaviour.
GLOBAL_FILES = {
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "Dockerfile",
    ".dockerignore",
    "docker/Dockerfile.service",
}
GLOBAL_PREFIXES = (
    ".cargo/",
    "crates/platform/",
    ".github/",
    "docker/",
)
# Not build inputs for any workspace crate: shell/python harnesses under scripts/ci/tests/ and
# the other scripts/ci/ tooling select no package (never the full workspace, never "unowned").
IGNORED_PREFIXES = (
    "scripts/ci/",
)


def root() -> str:
    out = subprocess.run(
        ["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True
    ).stdout
    return os.path.abspath(out.strip())


def changed_files(args, repo: str) -> list[str]:
    if args.files is not None:
        return [p for p in args.files.split() if p]
    if args.range is not None:
        out = subprocess.run(
            ["git", "diff", "--name-only", "--no-renames", args.range],
            cwd=repo,
            capture_output=True,
            text=True,
            check=True,
        ).stdout
        return [p for p in out.splitlines() if p]
    base = args.base or "origin/main"
    head = args.head or "HEAD"
    out = subprocess.run(
        ["git", "diff", "--name-only", "--no-renames", f"{base}...{head}"],
        cwd=repo,
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    return [p for p in out.splitlines() if p]


def workspace(repo: str):
    out = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        cwd=repo,
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    meta = json.loads(out)
    packages = {}
    dirs = []
    for pkg in meta["packages"]:
        rel = os.path.relpath(os.path.dirname(pkg["manifest_path"]), repo).replace(os.sep, "/")
        packages[pkg["name"]] = {"dir": rel, "dependents": []}
        dirs.append((rel, pkg["name"]))
    for pkg in meta["packages"]:
        for dep in pkg["dependencies"]:
            # `path` is present only for a path dependency, i.e. a workspace member.
            if dep.get("path") and dep["name"] in packages:
                packages[dep["name"]]["dependents"].append(pkg["name"])
    return packages, dirs


def owner(path: str, dirs) -> str | None:
    best = None
    for rel, name in dirs:
        if path == rel or path.startswith(rel + "/"):
            if best is None or len(rel) > len(best[0]):
                best = (rel, name)
    return best[1] if best else None


def closure(initial, packages) -> set[str]:
    selected = {name for name in initial if name}
    changed = True
    while changed:
        changed = False
        for name in list(selected):
            for dependent in packages[name]["dependents"]:
                if dependent not in selected:
                    selected.add(dependent)
                    changed = True
    return selected


def is_global(path: str) -> bool:
    return path in GLOBAL_FILES or path.startswith(GLOBAL_PREFIXES)


def is_ignored(path: str) -> bool:
    """A package-less path that must not select packages or count as unowned in CI."""
    return path.startswith(IGNORED_PREFIXES)


def fail_closed(args) -> int:
    try:
        repo = root()
        packages, dirs = workspace(repo)
    except Exception as exc:  # fail closed: the caller uses the full four-shard defaults
        print(f"affected: cannot read the workspace: {exc}", file=sys.stderr)
        return 2
    try:
        files = changed_files(args, repo)
    except Exception as exc:
        files = []
        reasons = [f"unreadable diff: {exc}"]
    else:
        reasons = []
    if not files:
        selected = set(packages)
        mode = "full"
        if not reasons:
            reasons.append("empty diff")
    else:
        globals_ = sorted({path for path in files if is_global(path)})
        unowned = sorted(
            {path for path in files if owner(path, dirs) is None and not is_ignored(path)}
        )
        if globals_:
            selected = set(packages)
            mode = "full"
            reasons.append("global path: " + ", ".join(globals_[0:5]))
        elif unowned:
            selected = set(packages)
            mode = "full"
            reasons.append("unowned path: " + ", ".join(unowned[0:5]))
        else:
            selected = closure((owner(path, dirs) for path in files), packages)
            mode = "affected"
    if args.apps:
        selected = {name for name in selected if packages[name]["dir"].startswith("apps/")}
    print(
        json.dumps(
            {
                "mode": mode,
                "packages": sorted(selected),
                "reasons": reasons,
            }
        )
    )
    return 0


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--files", help="a space-separated file list (skips git)")
    parser.add_argument("--base", help="the diff base (default origin/main)")
    parser.add_argument("--head", help="the diff head (default HEAD)")
    parser.add_argument("--range", help="an explicit git diff range (skips --base/--head)")
    parser.add_argument("--apps", action="store_true", help="only packages under apps/")
    parser.add_argument("--json", action="store_true", help="print a JSON array")
    parser.add_argument(
        "--fail-closed",
        action="store_true",
        help="CI selection: empty/unreadable/global/unowned diffs select every package",
    )
    args = parser.parse_args()

    if args.fail_closed:
        return fail_closed(args)

    repo = root()
    files = changed_files(args, repo)
    packages, dirs = workspace(repo)

    if any(is_global(f) for f in files):
        selected = set(packages)
    else:
        selected = closure((owner(f, dirs) for f in files), packages)

    if args.apps:
        selected = {name for name in selected if packages[name]["dir"].startswith("apps/")}

    result = sorted(selected)
    print(json.dumps(result) if args.json else " ".join(result))
    return 0


if __name__ == "__main__":
    sys.exit(main())
