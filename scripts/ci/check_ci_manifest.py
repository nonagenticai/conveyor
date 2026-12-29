#!/usr/bin/env python3
"""check_ci_manifest.py — refuse unreferenced CI test files and top-level scripts (#4353).

Every tracked file under `scripts/ci/tests/` and every tracked top-level `scripts/ci/` file
must either be named by an executable consumer in the corpus below, or be listed with a reason
in `scripts/ci/ci_manifest_allowlist.txt`. A new dead CI script therefore fails this check
instead of shipping as scaffolding that CI pays for on every PR.

Executable corpus (tracked files only):
  .github/workflows/**, .githooks/**, scripts/** (except scripts/claims/logs/**),
  .claude/**, crates/**, apps/**, acceptance/**, seed/**, docs/design/scripts/**, Makefile

A consumer "names" a candidate when the candidate's basename appears as a whole token in the
consumer's text (so `sample.sh` is not named by `my_sample.sh`). A file never counts as its
own consumer.

Modes:
  --check (default)  exit 0 when every candidate is referenced or allowlisted; otherwise print
                     each unreferenced path (one per line) and exit 1
  --orphans          print the unreferenced paths only (one per line) and exit 0
  --json             print a machine-readable result and exit 0 when clean, 1 otherwise
  --root DIR         run against another tree (default: this repository root)

Stdlib only; safe under `python3 -I`.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

CORPUS_PREFIXES = (
    ".github/workflows/",
    ".githooks/",
    "scripts/",
    ".claude/",
    "crates/",
    "apps/",
    "acceptance/",
    "seed/",
    "docs/design/scripts/",
)
CORPUS_EXACT = {"Makefile"}
# Captured CI logs under scripts/claims/logs are data, not executable consumers.
CORPUS_EXCLUDE_PREFIXES = ("scripts/claims/logs/",)
TEST_PREFIX = "scripts/ci/tests/"
CI_PREFIX = "scripts/ci/"
ALLOWLIST_REL = "scripts/ci/ci_manifest_allowlist.txt"
TOKEN_RE = re.compile(r"[A-Za-z0-9_][A-Za-z0-9_.\-]*[A-Za-z0-9_]|[A-Za-z0-9_]")
SKIP_DIRS = {".git", "target", "node_modules", "__pycache__"}


def tracked_files(root: Path) -> list[str]:
    """Tracked files relative to root, via git ls-files when root is a git checkout."""
    if (root / ".git").exists():
        try:
            done = subprocess.run(
                ["git", "-C", str(root), "ls-files", "-z"],
                check=True,
                stdout=subprocess.PIPE,
                stderr=subprocess.DEVNULL,
            )
            files = [p for p in done.stdout.decode("utf-8", "replace").split("\0") if p]
            if files or done.returncode == 0:
                return sorted(files)
        except (OSError, subprocess.CalledProcessError):
            pass
    # Non-git tree (e.g. the negative-test fixture): walk deterministically.
    found: list[str] = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS)
        for name in sorted(filenames):
            found.append((Path(dirpath) / name).relative_to(root).as_posix())
    return sorted(found)


def in_corpus(rel: str) -> bool:
    if rel in CORPUS_EXACT:
        return True
    if any(rel.startswith(prefix) for prefix in CORPUS_EXCLUDE_PREFIXES):
        return False
    return rel.startswith(CORPUS_PREFIXES)


def is_candidate(rel: str) -> bool:
    if rel.startswith(TEST_PREFIX):
        return True
    return rel.startswith(CI_PREFIX) and rel.count("/") == 2


def read_text(path: Path) -> str | None:
    try:
        raw = path.read_bytes()
    except OSError:
        return None
    if b"\0" in raw[:8000]:
        return None  # binary
    return raw.decode("utf-8", "replace")


def load_allowlist(root: Path) -> tuple[dict[str, str], list[str]]:
    """Parse `<path> # <reason>` lines; return (entries, errors)."""
    entries: dict[str, str] = {}
    errors: list[str] = []
    path = root / ALLOWLIST_REL
    if not path.is_file():
        return entries, errors
    for lineno, raw in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if "#" not in line:
            errors.append(f"{ALLOWLIST_REL}:{lineno}: missing '# reason' comment")
            continue
        rel, reason = line.split("#", 1)
        rel, reason = rel.strip(), reason.strip()
        if not rel or not reason:
            errors.append(f"{ALLOWLIST_REL}:{lineno}: path and reason are both required")
            continue
        entries[rel] = reason
    return entries, errors


def scan(root: Path) -> dict[str, object]:
    files = tracked_files(root)
    candidates = [rel for rel in files if is_candidate(rel)]
    corpus = [rel for rel in files if in_corpus(rel)]
    test_count = sum(1 for rel in candidates if rel.startswith(TEST_PREFIX))
    top_count = len(candidates) - test_count

    candidate_bases = {os.path.basename(rel) for rel in candidates}
    references: dict[str, set[str]] = {base: set() for base in candidate_bases}
    for rel in corpus:
        text = read_text(root / rel)
        if text is None:
            continue
        for token in set(TOKEN_RE.findall(text)) & candidate_bases:
            references[token].add(rel)

    allowlist, allowlist_errors = load_allowlist(root)
    unreferenced: list[str] = []
    for rel in sorted(candidates):
        if rel in allowlist:
            continue
        hits = references[os.path.basename(rel)] - {rel}
        if not hits:
            unreferenced.append(rel)

    return {
        "root": str(root),
        "ok": not unreferenced and not allowlist_errors,
        "candidates": {"tests": test_count, "top_level": top_count},
        "unreferenced": unreferenced,
        "allowlisted": sorted(allowlist),
        "allowlist_errors": allowlist_errors,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Refuse unreferenced CI test files and scripts.")
    parser.add_argument("--check", action="store_true", help="check mode (default)")
    parser.add_argument("--orphans", action="store_true", help="print unreferenced paths only")
    parser.add_argument("--json", action="store_true", help="print a machine-readable result")
    parser.add_argument("--root", default=None, help="repository root to scan")
    args = parser.parse_args(argv)

    root = Path(args.root).resolve() if args.root else Path(__file__).resolve().parents[2]
    if not root.is_dir():
        print(f"check_ci_manifest: root is not a directory: {root}", file=sys.stderr)
        return 2

    result = scan(root)
    unreferenced = result["unreferenced"]
    errors = result["allowlist_errors"]

    if args.orphans:
        for rel in unreferenced:
            print(rel)
        return 0

    if args.json:
        print(json.dumps(result, indent=2, sort_keys=True))
        return 0 if result["ok"] else 1

    if not result["ok"]:
        for rel in unreferenced:
            print(rel)
        for err in errors:
            print(f"check_ci_manifest: {err}", file=sys.stderr)
        return 1

    counts = result["candidates"]
    print(
        "ok: ci manifest "
        f"({counts['tests']} test files, {counts['top_level']} top-level scripts; "
        "all referenced or allowlisted)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
