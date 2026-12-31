#!/usr/bin/env bash
# install-design-pack-data.sh — install the design pack's database-derived halves (data and the
# generated docs/ pages) from a bundle ref into docs/design/, verified against the bundle's own
# manifest.
#
# The bundle is what `docs/design/scripts/publish-data.sh --data-only` writes — the snapshot's
# data files, its platform pages (named `../docs/<file>`), and their `manifest.json` (schema
# `design-snapshot/v1`, one entry per file with its sha256 and byte length — the same index
# `docs/design/scripts/check-data.cjs` enforces and `docs/design/scripts/repin-manifest.py`
# re-pins) — or a published live-pack commit (`design-pack-live` / the
# `design-pack-data-at/<main-sha>` tag), which carries the same data half and manifest-listed
# pages plus the source-rendered docs pages (`*.html`, `documents.*`, `control.json`) that are
# neither database-derived nor indexed. Those extra rendered docs pages are ignored: they are
# never installed, and only an unlisted database-derived page (`output-*.html`, `outputs.js`)
# is a refusal.
#
# The design pack's live ref has ONE writer (#1675): the publish workflow. A dispatch with
# `data_ref` names a bundle ref here (PACK_DATA_REF); push and schedule runs default PACK_DATA_REF
# to refs/heads/design-pack-data (#2964). The publisher fetches the previous live ref, runs this
# installer between the fetch and the source-derived build (`scripts/ci/design-pack.sh`), and
# pushes the result under its lease. A hand push of the live ref stays forbidden (2026-12-06).
#
# #3463/#3590: PR gates never pass refs/heads/design-pack-data here. They run in pin mode
# (PACK_DATA_PIN=1 via scripts/ci/install-design-pack-pin.sh): the immutable bundle commit named by
# docs/evidence/design-pack-snapshot-pin.json when the branch carries a refresh pin, else the
# immutable refs/tags/design-pack-data-at/<main-sha> tag resolved at their base, is installed
# instead, and a branch ref is refused in pin mode. The staging branch is publisher input only.
#
# Refusals, each naming the file and changing nothing:
#   - the ref carries no docs/design/data/manifest.json;
#   - the ref carries no docs/design/docs half (never a silent data-only mixed pack);
#   - a manifest entry's file is absent from the bundle (data or docs);
#   - a file's sha256 (or byte length) does not match its manifest entry;
#   - a file under docs/design/data is not listed in the manifest;
#   - a database-derived docs file (a top-level `output-*.html` page or `outputs.js`) is not
#     listed in the manifest.
# Unlisted source-derived files under docs/design/docs are carried by a full `design-pack-live`
# pin tag (#3569); they are ignored, never installed.
#
# Rendering source documents can also yield files named output-*.html (for example
# evidence/t19f/gov/output-evidence.html); they live in subdirectories and are not
# database-derived, so only the top-level pages and outputs.js count as database-derived.
#
# What is installed: every verified data file except the tracked input `actions.json` (the
# branch's own; a retired registry file from an older bundle is also skipped), every verified
# docs page the manifest names, and a manifest
# that keeps the carried tree's entries for every path this bundle does not replace. A
# database-derived `docs/design/docs/output-*.html` page the bundle no longer carries is removed
# (the full publish's #852 rule), so a retired review cannot survive on the served ref.
# `repin-manifest.py` never adds an entry, so the index must already name the files the
# source-derived build writes; the merge preserves them.
#
# Usage: scripts/ci/install-design-pack-data.sh <ref-or-sha>
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

[ "$#" -eq 1 ] || { echo "usage: install-design-pack-data.sh <ref-or-sha>" >&2; exit 2; }
ref="$1"

# #3463: PR gates install only an immutable commit/tag (PACK_DATA_PIN=1). A branch ref is the
# publisher's staging input (refs/heads/design-pack-data) and must never be a PR-gate input:
# another session can move it at any time and with it every concurrent PR's snapshot.
if [ "${PACK_DATA_PIN:-0}" = "1" ] && [ "${ref#refs/heads/}" != "$ref" ]; then
  echo "install-design-pack-data: $ref is a branch ref; pin mode installs only an immutable design-pack-data-at/<sha> commit" >&2
  exit 1
fi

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
if ! git cat-file -e "$source_sha:docs/design/docs" 2>/dev/null; then
  echo "install-design-pack-data: $ref ($source_sha) carries no docs/design/docs half; publish-data.sh --data-only stages both halves, and a data-only ref would publish a mixed pack" >&2
  exit 1
fi

export_dir="$(mktemp -d "${TMPDIR:-/tmp}/design-pack-data.XXXXXX")"
trap 'rm -rf "$export_dir"' EXIT
git archive --format=tar "$source_sha" -- docs/design/data docs/design/docs | tar -x -C "$export_dir"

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
docs = bundle.parent / "docs"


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
docs_installed = {}
for entry in entries:
    if not isinstance(entry, dict):
        refuse("docs/design/data/manifest.json", "carries a non-object file entry")
    path = entry.get("path")
    sha = entry.get("sha256")
    if not isinstance(path, str) or not path or not isinstance(sha, str):
        refuse(str(path), "manifest entry has no path/sha256")
    if path.startswith("/"):
        refuse(path, "manifest entry names an absolute path")
    parts = path.split("/")
    if ".." in parts:
        # The snapshot lists its platform pages as `../docs/<file>` relative to the data tree.
        # They are the docs half: installed from the same bundle, verified against the same index.
        if len(parts) < 3 or parts[0] != ".." or parts[1] != "docs" or ".." in parts[2:]:
            refuse(path, "the docs half must be named ../docs/<file>")
        rel = "/".join(parts[2:])
        if rel in docs_installed:
            refuse(path, "is listed twice in manifest.json")
        target = docs / rel
        if not target.is_file():
            refuse(path, "is listed in manifest.json but absent from the bundle's docs half")
        raw = target.read_bytes()
        digest = hashlib.sha256(raw).hexdigest()
        if digest != sha:
            refuse(path, f"sha256 {digest} does not match manifest.json ({sha})")
        if "bytes" in entry and entry["bytes"] != len(raw):
            refuse(path, f"{len(raw)} bytes, manifest.json says {entry['bytes']}")
        docs_installed[rel] = entry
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

if not docs_installed:
    refuse(
        "docs/design/docs",
        "the manifest names no ../docs/... page; publish-data.sh --data-only stages both halves",
    )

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

# #3569: the publisher tags a full `design-pack-live` commit as
# `design-pack-data-at/<main-sha>`, so its docs half also carries the source-derived pages. Only
# the manifest-listed database pages are installed here (and the build regenerates the rest); an
# unlisted source-derived docs page is ignored, never copied. Unlisted data files stay refused
# above, and so does an unlisted database-derived page (a top-level output-*.html or outputs.js).


def database_derived_docs(rel: str) -> bool:
    """The docs half's database-derived files: the top-level output pages and their index."""
    return rel == "outputs.js" or (
        "/" not in rel and rel.startswith("output-") and rel.endswith(".html")
    )


unlisted_docs = [
    rel
    for rel in (
        path.relative_to(docs).as_posix()
        for path in sorted(docs.rglob("*"))
        if path.is_file()
    )
    if rel not in docs_installed
]
unlisted_pages = [rel for rel in unlisted_docs if database_derived_docs(rel)]
for rel in unlisted_pages:
    print(
        f"install-design-pack-data: ../docs/{rel}: is published under docs/design/docs but not "
        "listed in manifest.json",
        file=sys.stderr,
    )
if unlisted_pages:
    sys.exit(1)
ignored_docs = [rel for rel in unlisted_docs if not database_derived_docs(rel)]
if ignored_docs:
    print(
        f"install-design-pack-data: ignoring {len(ignored_docs)} source-derived docs "
        "file(s) not listed in manifest.json",
        file=sys.stderr,
    )

# The installed index: the bundle's header and both halves' entries, plus the carried tree's
# entries for every path this bundle does not replace. A carried output page the bundle no longer
# carries is stale (the database-derived review was retired); it is removed below and its index
# entry is dropped here, so the manifest names no absent file. The standalone issue registry was
# retired in conveyor#4369: an older bundle's manifest may still name it, but it is never copied
# and its entry is dropped for the same reason. The delivery assessment was retired with its
# generator in conveyor#4578.
retired_paths = {"issues.json", "assessment.json"}
carried = []
old_path = tree / "manifest.json"
if old_path.is_file():
    try:
        old = json.loads(old_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        old = {}
    if isinstance(old.get("files"), list):
        carried = old["files"]
docs_tree = tree.parent / "docs"
stale = []
if docs_tree.is_dir():
    stale = sorted(
        path.name
        for path in docs_tree.glob("output-*.html")
        if path.is_file() and path.name not in docs_installed
    )
stale_paths = {"../docs/" + name for name in stale}
new_docs_paths = {"../docs/" + rel for rel in docs_installed}
merged = dict(manifest)
files = [
    entry
    for entry in carried
    if isinstance(entry, dict)
    and isinstance(entry.get("path"), str)
    and entry["path"] not in installed
    and entry["path"] not in new_docs_paths
    and entry["path"] not in stale_paths
    and entry["path"] not in retired_paths
]
files.extend(entry for path, entry in installed.items() if path not in retired_paths)
files.extend(docs_installed.values())
files.sort(key=lambda entry: entry["path"])
merged["files"] = files
(out / "manifest.merged.json").write_text(
    json.dumps(merged, indent=2, sort_keys=True, ensure_ascii=False) + "\n", encoding="utf-8"
)
dropped_retired = sorted(
    {
        entry.get("path")
        for entry in carried
        if isinstance(entry, dict) and entry.get("path") in retired_paths
    }
    | (set(installed) & retired_paths)
)
if dropped_retired:
    print(
        f"install-design-pack-data: dropped retired registry manifest entry ({len(dropped_retired)})"
    )
(out / "install.nul").write_bytes(b"".join(path.encode() + b"\0" for path in installed))
(out / "install-docs.nul").write_bytes(
    b"".join(path.encode() + b"\0" for path in docs_installed)
)
(out / "stale-docs.nul").write_bytes(b"".join(name.encode() + b"\0" for name in stale))
print(
    f"install-design-pack-data: verified {len(installed)} data file(s) and "
    f"{len(docs_installed)} docs page(s) against manifest.json"
)
PY

# Install only the verified files. The tracked input actions.json stays the branch's own: its
# manifest entry travels with the bundle so the index is complete, and the build repins it. The
# retired files are neither copied nor listed.
while IFS= read -r -d '' path; do
  case "$path" in
    actions.json | issues.json | assessment.json) continue ;;
  esac
  mkdir -p "docs/design/data/$(dirname "$path")"
  cp "$export_dir/docs/design/data/$path" "docs/design/data/$path"
done <"$export_dir/install.nul"
# Both halves come from the same snapshot: the pages are installed over the carried ref's docs/,
# and a retired database-derived page is removed so a stale review cannot survive the publish.
while IFS= read -r -d '' rel; do
  mkdir -p "docs/design/docs/$(dirname "$rel")"
  cp "$export_dir/docs/design/docs/$rel" "docs/design/docs/$rel"
done <"$export_dir/install-docs.nul"
while IFS= read -r -d '' name; do
  rm -f "docs/design/docs/$name"
done <"$export_dir/stale-docs.nul"
cp "$export_dir/manifest.merged.json" docs/design/data/manifest.json

echo "install-design-pack-data: installed the data and docs halves from $ref ($source_sha)"
