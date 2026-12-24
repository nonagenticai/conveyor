#!/usr/bin/env bash
# gate-remote-prune.sh — prune stale cargo build-hash directories on a remote gate host.
#
# Usage: gate-remote-prune.sh <target-dir>   (e.g. ~/gate/<repo>/target/claude)
#
# Under <target-dir>/debug/build, for each crate directory keep the newest two hash
# subdirectories (by mtime) and delete the rest recursively. Non-directories and symlinks are
# ignored; a delete error is ignored (best effort) and not counted. Prints one summary line and
# exits 0. If <target-dir> or its debug/build is absent, exits 0 silently. A symlinked
# debug or debug/build is refused (unsafe: it may point outside the target) and exits 0 silently;
# a symlinked <target-dir> itself is legitimate.
#
# Offline, bash 3.2 compatible; uses python3 for the directory logic.
set -uo pipefail

TARGET="${1:-}"
if [ -z "$TARGET" ]; then
  echo "usage: gate-remote-prune.sh <target-dir>" >&2
  exit 2
fi

if [ ! -d "$TARGET" ] || [ ! -d "$TARGET/debug/build" ]; then
  exit 0
fi
if [ -L "$TARGET/debug" ] || [ -L "$TARGET/debug/build" ]; then
  exit 0
fi

exec python3 -I - "$TARGET" <<'PY'
import os
import shutil
import sys

target = sys.argv[1]
debug = os.path.join(target, "debug")
build = os.path.join(debug, "build")
removed = 0

if os.path.islink(debug) or os.path.islink(build):
    sys.exit(0)

try:
    crates = sorted(os.listdir(build))
except OSError:
    crates = []

for crate in crates:
    crate_dir = os.path.join(build, crate)
    if os.path.islink(crate_dir) or not os.path.isdir(crate_dir):
        continue
    try:
        entries = os.listdir(crate_dir)
    except OSError:
        continue
    hashes = []
    for entry in entries:
        p = os.path.join(crate_dir, entry)
        if os.path.islink(p) or not os.path.isdir(p):
            continue
        try:
            mtime = os.stat(p).st_mtime
        except OSError:
            continue
        hashes.append((mtime, entry))
    if len(hashes) <= 2:
        continue
    hashes.sort(key=lambda t: (t[0], t[1]))
    for _mtime, entry in hashes[:-2]:
        p = os.path.join(crate_dir, entry)
        try:
            shutil.rmtree(p)
            removed += 1
        except OSError:
            pass

sys.stdout.write(
    "gate-remote-prune: removed %d stale build-hash dir(s) under %s\n" % (removed, target)
)
sys.stdout.flush()
PY
