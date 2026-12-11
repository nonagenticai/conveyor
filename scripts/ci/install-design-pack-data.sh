#!/usr/bin/env bash
# install-design-pack-data.sh — install the design pack's database-derived data half from a
# bundle ref into docs/design/data, verified against the bundle's own manifest.
#
# The bundle is what `docs/design/scripts/publish-data.sh --data-only` writes: the snapshot's
# data files plus their `manifest.json` (schema `design-snapshot/v1`, one entry per file with its
# sha256 and byte length — the same index `docs/design/scripts/check-data.cjs` enforces and
# `docs/design/scripts/repin-manifest.py` re-pins).
#
# The design pack's live ref has ONE writer (#1675): the publish workflow. A dispatch names a
# bundle ref here (PACK_DATA_REF); the publisher fetches the previous live ref, runs this
# installer between the fetch and the source-derived build (`scripts/ci/design-pack.sh`), and
# pushes the result under its lease. A hand push of the live ref stays forbidden (2026-12-06).
#
# Refusals, each naming the file and changing nothing:
#   - the ref carries no docs/design/data/manifest.json;
#   - a manifest entry's file is absent from the bundle;
#   - a file's sha256 (or byte length) does not match its manifest entry;
#   - a file under docs/design/data is not listed in the manifest (check-data's unlisted rule).
#
# What is installed: every verified data file except the tracked inputs `actions.json` and
# `issues.json` (the branch's own), plus a manifest that keeps the carried tree's entries for
# every path this bundle does not replace. `repin-manifest.py` never adds an entry, so the index
# must already name the files the source-derived build writes; the merge preserves them.
#
# Usage: scripts/ci/install-design-pack-data.sh <ref-or-sha>
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

[ "$#" -eq 1 ] || { echo "usage: install-design-pack-data.sh <ref-or-sha>" >&2; exit 2; }
ref="$1"

# Fetch the bundle from origin: a branch moves, so the fetch is the read. A raw SHA the server
# will not serve (an unadvertised object) falls back to this checkout's object store, which is
# how the fixture test drives the script offline.
source_sha=""
if git fetch -q origin "$ref" 2>/dev/null; then
  source_sha="$(git rev-parse --verify --quiet 'FETCH_HEAD^{commit}' || true)"
fi
if [ -z "$source_sha" ]; then
  source_sha="$(git rev-parse --verify --quiet "${ref}^{commit}" || true)"
fi
if [ -z "$source_sha" ]; then
  echo "install-design-pack-data: cannot resolve $ref from origin or from this checkout" >&2
  exit 1
fi
if ! git cat-file -e "$source_sha:docs/design/data/manifest.json" 2>/dev/null; then
  echo "install-design-pack-data: $ref ($source_sha) carries no docs/design/data/manifest.json" >&2
  exit 1
fi

export_dir="$(mktemp -d "${TMPDIR:-/tmp}/design-pack-data.XXXXXX")"
trap 'rm -rf "$export_dir"' EXIT
git archive --format=tar "$source_sha" -- docs/design/data | tar -x -C "$export_dir"

# Verify the bundle and write the install plan (`install.nul`: NUL-separated paths) plus the
# merged manifest. Nothing in the work tree is touched until every check has passed.
python3 -I - "$export_dir/docs/design/data" "$root/docs/design/data" "$export_dir" <<'PY'
import hashlib
import json
import sys
from pathlib import Path

bundle = Path(sys.argv[1])
tree = Path(sys.argv[2])
out = Path(sys.argv[3])


def refuse(path: str, reason: str) -> None:
    print(f"install-design-pack-data: {path}: {reason}", file=sys.stderr)
    sys.exit(1)


try:
    manifest = json.loads((bundle / "manifest.json").read_text(encoding="utf-8"))
except (OSError, json.JSONDecodeError) as error:
    refuse("docs/design/data/manifest.json", f"does not parse: {error}")
if manifest.get("schema") != "design-snapshot/v1":
    refuse(
        "docs/design/data/manifest.json",
        f"schema is {manifest.get('schema')!r}, expected 'design-snapshot/v1'",
    )
entries = manifest.get("files")
if not isinstance(entries, list) or not entries:
    refuse("docs/design/data/manifest.json", "files is empty")

installed = {}
for entry in entries:
    if not isinstance(entry, dict):
        refuse("docs/design/data/manifest.json", "carries a non-object file entry")
    path = entry.get("path")
    sha = entry.get("sha256")
    if not isinstance(path, str) or not path or not isinstance(sha, str):
        refuse(str(path), "manifest entry has no path/sha256")
    if path.startswith("/") or ".." in path.split("/"):
        # The snapshot lists its platform pages as `../docs/…`; they are the docs half and are
        # never installed here (the source-derived build owns docs/).
        continue
    if path in installed:
        refuse(path, "is listed twice in manifest.json")
    target = bundle / path
    if not target.is_file():
        refuse(path, "is listed in manifest.json but absent from the bundle")
    raw = target.read_bytes()
    digest = hashlib.sha256(raw).hexdigest()
    if digest != sha:
        refuse(path, f"sha256 {digest} does not match manifest.json ({sha})")
    if "bytes" in entry and entry["bytes"] != len(raw):
        refuse(path, f"{len(raw)} bytes, manifest.json says {entry['bytes']}")
    installed[path] = entry

unlisted = [
    path.relative_to(bundle).as_posix()
    for path in sorted(bundle.rglob("*"))
    if path.is_file()
    and path.relative_to(bundle).as_posix() != "manifest.json"
    and path.relative_to(bundle).as_posix() not in installed
]
for path in unlisted:
    print(
        f"install-design-pack-data: {path}: is published under docs/design/data but not listed "
        "in manifest.json",
        file=sys.stderr,
    )
if unlisted:
    sys.exit(1)

# The installed index: the bundle's header and data entries, plus the carried tree's entries for
# every path the bundle does not replace (including `../docs/…`; those bytes are untouched).
carried = []
old_path = tree / "manifest.json"
if old_path.is_file():
    try:
        old = json.loads(old_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        old = {}
    if isinstance(old.get("files"), list):
        carried = old["files"]
merged = dict(manifest)
files = [
    entry
    for entry in carried
    if isinstance(entry, dict)
    and isinstance(entry.get("path"), str)
    and entry["path"] not in installed
]
files.extend(installed.values())
files.sort(key=lambda entry: entry["path"])
merged["files"] = files
(out / "manifest.merged.json").write_text(
    json.dumps(merged, indent=2, sort_keys=True, ensure_ascii=False) + "\n", encoding="utf-8"
)
(out / "install.nul").write_bytes(b"".join(path.encode() + b"\0" for path in installed))
print(f"install-design-pack-data: verified {len(installed)} bundle file(s) against manifest.json")
PY

# Install only the verified files. The tracked inputs stay the branch's own: their manifest
# entries travel with the bundle so the index is complete, and the build repins them.
while IFS= read -r -d '' path; do
  case "$path" in
    actions.json | issues.json) continue ;;
  esac
  mkdir -p "docs/design/data/$(dirname "$path")"
  cp "$export_dir/docs/design/data/$path" "docs/design/data/$path"
done <"$export_dir/install.nul"
cp "$export_dir/manifest.merged.json" docs/design/data/manifest.json

echo "install-design-pack-data: installed the data bundle from $ref ($source_sha)"
