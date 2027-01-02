#!/usr/bin/env bash
# Regenerate the design-site data and mirror the pack into the homepage repo.
#
# This is the publish path, not a build: it assumes a `conveyor` binary built from this tree
# (`CONVEYOR_BIN`, default `conveyor`), a read-only database URL (`SNAPSHOT_DATABASE_URL`, or
# `DATABASE_URL`; the query transaction is READ ONLY) and a checkout of `nonagentic_homepage`
# (`HOMEPAGE`, default ~/Movies/nonagentic_homepage). It never commits or pushes; it leaves the
# homepage tree staged for `make verify` and a human review.
#
# Usage:
#   CONVEYOR_BIN=/path/to/conveyor SNAPSHOT_DATABASE_URL=postgres://… docs/design/scripts/publish-data.sh
#   TENANT=nonagentic GENERATED_AT=2026-11-12T00:00:00Z docs/design/scripts/publish-data.sh
#   CONVEYOR_BIN=/path/to/conveyor SNAPSHOT_DATABASE_URL=postgres://… docs/design/scripts/publish-data.sh --data-only
#
# --data-only writes the database-derived halves as a bundle directory (BUNDLE_DIR, default a
# fresh temp dir): the snapshot's data files, its generated docs/ pages, and their manifest.json
# (the pages are named `../docs/…`). Both halves come from the same snapshot, so the publisher
# installs them together. It never reads or writes the homepage checkout. It prints the one command
# that makes the bundle public, docs/design/scripts/push-pack-data.sh, which checks the bundle,
# pushes it and prints the publisher dispatch and the snapshot-refresh pin block
# (docs/evidence/design-pack-snapshot-pin.json, schema design-pack-snapshot-pin/v1: the immutable
# bundle commit, its manifest sha256, the staging bundle_ref, generated_at, the output count and
# the issue); the live ref is still written only by that one leased writer, never by this script.
#
# When the check stops `--data-only`, the bundle stays in a private directory beside the report. A
# verdict on main names the checksum of one manifest, and a new snapshot of a record that goes on
# changing has another one. So, when the verdict is merged, go on with exactly that bundle:
#   docs/design/scripts/publish-data.sh --resume <directory>   # the check runs again, in full
#
# Every mode compares the new pack with the published one (scripts/ci/check-pack-publication.py,
# #4737) before it writes outside its temporary directory, and stops when that check stops.
#
# Snapshot-refresh flow: build the bundle here (`--data-only`) -> push-pack-data.sh checks it and
# pushes it to the staging ref refs/heads/design-pack-data -> commit the printed pin block at
# docs/evidence/design-pack-snapshot-pin.json in the refresh PR -> the PR's gates resolve that
# immutable pin commit and validate the branch's regenerated records against the exact bundle
# they were built from -> after merge the publisher installs staging and tags the merge sha
# refs/tags/design-pack-data-at/<main-sha>.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
pack="$root/docs/design"
homepage="${HOMEPAGE:-$HOME/Movies/nonagentic_homepage}"
conveyor="${CONVEYOR_BIN:-conveyor}"
tenant="${TENANT:-nonagentic}"
data="$pack/data"

data_only=0
resume=""
while [ "$#" -gt 0 ]; do
  arg="$1"
  shift
  case "$arg" in
    --data-only) data_only=1 ;;
    --resume)
      data_only=1
      resume="${1:-}"
      if [ ! -f "$resume/data/manifest.json" ] || [ ! -d "$resume/docs" ]; then
        echo "publish-data: --resume needs the directory of a stopped bundle" >&2
        exit 2
      fi
      resume="$(cd "$resume" && pwd)"
      shift
      ;;
    -h | --help) sed -n '2,/^set -euo pipefail/p' "$0"; exit 0 ;;
    *) echo "publish-data: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

if ! command -v "$conveyor" >/dev/null 2>&1 && [ ! -x "$conveyor" ]; then
  echo "publish-data: no conveyor binary ($conveyor); set CONVEYOR_BIN" >&2
  exit 1
fi
if [ "$data_only" = 0 ] && [ ! -d "$homepage/design" ]; then
  echo "publish-data: no homepage design dir at $homepage/design; set HOMEPAGE" >&2
  exit 1
fi

# The snapshot's evidence index is relative to the repo root, so run from there.
cd "$root"

# The rolling ref has ONE leased writer: .github/workflows/publish-pack.yml on main
# (#1675). This script never reads or pushes that ref. Its data/ half is gitignored and a build
# output; the default path ships it through the homepage PR, and `--data-only` writes the bundle
# an owner dispatches into the publisher as data_ref — the sanctioned way the ref's
# database-derived half refreshes.

# The pack is assembled in a temp directory and copied in only after the conformance audit.
# A failed audit therefore leaves the published data and output pages untouched.
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/data" "$tmp/docs" "$tmp/conformance"

# 1. The committed issue registry was retired in conveyor#4369. Without `--issues` the snapshot
#    carries the issue list the service last stored for the tenant's repository.

# 2. The rows come from the live database, not from a fixture. The snapshot's git_sha names the
#    commit the record is published from and must be on main (#1494 P2): a publish staged from a
#    branch worktree must not stamp the record with that branch's claim commit.
head="$(git -C "$root" rev-parse HEAD)"
if git -C "$root" rev-parse --verify --quiet refs/remotes/origin/main >/dev/null; then
  if ! git -C "$root" merge-base --is-ancestor "$head" refs/remotes/origin/main; then
    echo "publish-data: HEAD $head is not on origin/main; publish from main so the record cites main" >&2
    exit 1
  fi
else
  echo "publish-data: warning: origin/main is not fetched; cannot prove HEAD $head is on main" >&2
fi
snapshot_args=(snapshot --tenant "$tenant" --out "$tmp/data")
# The platform output pages are the docs half. Both modes generate them: the full publish installs
# them into the pack and the homepage mirror; `--data-only` stages them beside data/ in the bundle
# the publisher installs, so the served pack's pages follow the same snapshot as its data.
snapshot_args+=(--outputs-dir "$tmp/docs")
snapshot_args+=(--git-sha "$head")
if [ -n "${SNAPSHOT_DATABASE_URL:-}" ]; then
  snapshot_args+=(--database-url "$SNAPSHOT_DATABASE_URL")
fi
if [ -n "${GENERATED_AT:-}" ]; then
  snapshot_args+=(--generated-at "$GENERATED_AT")
fi
if [ -n "$resume" ]; then
  cp -R "$resume/data/." "$tmp/data/"
  cp -R "$resume/docs/." "$tmp/docs/"
else
  "$conveyor" "${snapshot_args[@]}"
fi

# 1-register. The register of exactly these rows travels with them, so no consumer has to read
#     another snapshot's. Its rules only report: a failure gives "not calculated" with the reason.
derive_register() { # <register file> [<gap report file>]
  local stopped=""
  python3 "$root/scripts/derive_rework_register.py" \
    --snapshot "$tmp/data" --outputs-dir "$tmp/docs" --out "$1" ${2:+--gaps-out "$2"} ||
    stopped="the producer stopped (exit $?)"
  python3 "$root/scripts/rework_register.py" --snapshot "$tmp/data" --settle \
    --reason "$stopped" --at "$1" ${2:+--gaps-at "$2"}
}
names="${PUBLIC_PACK_NAMES_FILE:-$HOME/.config/nonagentic/public-pack-private-names.txt}"
if [ -z "$resume" ]; then
  derive_register "$tmp/data/rework.json"
fi
if [ "$data_only" = 1 ] && [ -z "$resume" ]; then
  # The tracked action registry is part of the index too (the installer keeps the branch's copy).
  if [ -f "$data/actions.json" ]; then
    cp "$data/actions.json" "$tmp/data/actions.json"
  fi
  # Hash the bundle's final bytes: the snapshot wrote its manifest before these files came in.
  "$conveyor" snapshot --manifest-only --out "$tmp/data"
  # push-pack-data.sh writes the same stamp, so the two checks see one manifest and one verdict is
  # for both. Without a list of names there is no stamp, and the check below stops and says why.
  python3 -I "$root/scripts/ci/check-pack-publication.py" --stamp "$tmp/data/manifest.json" \
    --names "$names" || true
fi

# 1-check. The new pack is compared with the published pack and scanned before anything is written
#     outside "$tmp" (#4737). The output has kinds and numbers; rows and matches are private.
#     The register is in it, because the check counts and scans it.
check_pack() {
  local report
  report="$(mktemp -d "${TMPDIR:-/tmp}/publish-data-check.XXXXXX")/private-report.txt"
  if ! python3 -I "$root/scripts/ci/check-pack-publication.py" --new "dir:$tmp" \
    --names "$names" \
    --private-report "$report"; then
    echo "publish-data: stopped; nothing was written. Private report, not for sharing: $report" >&2
    if [ "$data_only" = 1 ]; then
      if [ -z "$resume" ]; then
        resume="$(dirname "$report")/bundle"
        mkdir "$resume"
        cp -R "$tmp/data" "$tmp/docs" "$resume/"
      fi
      echo "publish-data: when a verdict for this bundle is on main: $0 --resume $resume" >&2
    fi
    exit 1
  fi
}
check_pack

# 1a. `--data-only`: the database-derived halves as a verified bundle, offline and homepage-free.
#     The live ref stays the one writer's (the publisher); this path writes a directory carrying
#     data/ and docs/ and the two operator commands that install it through that writer.
if [ "$data_only" = 1 ]; then
  # The bundle's own gate, the rules check-data.cjs enforces on a data directory: the manifest
  # parses, names every file with its sha256 and byte length, every listed file is present and
  # matches, and no file under the directory is unlisted.
  python3 -I - "$tmp/data" <<'PY'
import hashlib
import json
import os
import sys
from pathlib import Path

data = Path(sys.argv[1])
docs = data.parent / "docs"


def refuse(path: str, reason: str) -> None:
    print(f"publish-data: {path}: {reason}", file=sys.stderr)
    sys.exit(1)


try:
    manifest = json.loads((data / "manifest.json").read_text(encoding="utf-8"))
except (OSError, json.JSONDecodeError) as error:
    refuse("manifest.json", f"the snapshot's manifest does not parse: {error}")
if manifest.get("schema") != "design-snapshot/v1":
    refuse("manifest.json", f"schema is {manifest.get('schema')!r}")
entries = manifest.get("files")
if not isinstance(entries, list) or not entries:
    refuse("manifest.json", "files is empty")
listed = set()
docs_listed = set()
for entry in entries:
    path = entry.get("path") if isinstance(entry, dict) else None
    if not isinstance(path, str):
        refuse("manifest.json", "carries an entry with no path")
    if path.startswith("/"):
        refuse(path, "the bundle must not name an absolute path")
    parts = path.split("/")
    if ".." in parts:
        # The snapshot names its platform pages `../docs/<file>` relative to the data directory.
        if len(parts) < 3 or parts[0] != ".." or parts[1] != "docs" or ".." in parts[2:]:
            refuse(path, "the docs half must be named ../docs/<file>")
        rel = "/".join(parts[2:])
        target = docs / rel
        if not target.is_file():
            refuse(path, "is listed but absent from the bundle's docs half")
        raw = target.read_bytes()
        if hashlib.sha256(raw).hexdigest() != entry.get("sha256"):
            refuse(path, "sha256 does not match the manifest")
        if entry.get("bytes") != len(raw):
            refuse(path, "byte length does not match the manifest")
        docs_listed.add(rel)
        continue
    target = data / path
    if not target.is_file():
        refuse(path, "is listed but absent from the bundle")
    raw = target.read_bytes()
    if hashlib.sha256(raw).hexdigest() != entry.get("sha256"):
        refuse(path, "sha256 does not match the manifest")
    if entry.get("bytes") != len(raw):
        refuse(path, "byte length does not match the manifest")
    listed.add(path)
if not docs_listed:
    refuse(
        "manifest.json",
        "names no ../docs/... page; the snapshot generated no docs half",
    )
for path in sorted(data.rglob("*")):
    if path.is_file():
        rel = path.relative_to(data).as_posix()
        if rel != "manifest.json" and rel not in listed:
            refuse(rel, "is not listed in manifest.json")
for path in sorted(docs.rglob("*")):
    if path.is_file():
        rel = path.relative_to(docs).as_posix()
        if rel not in docs_listed:
            refuse("../docs/" + rel, "is not listed in manifest.json")
print(
    f"publish-data: the bundle manifest verifies over {len(listed)} data file(s) "
    f"and {len(docs_listed)} docs page(s)"
)
PY

  bundle="${BUNDLE_DIR:-$(mktemp -d "${TMPDIR:-/tmp}/design-pack-data-bundle.XXXXXX")}"
  mkdir -p "$bundle/docs/design/data" "$bundle/docs/design/docs"
  cp -a "$tmp/data/." "$bundle/docs/design/data/"
  cp -a "$tmp/docs/." "$bundle/docs/design/docs/"
  bundle="$(cd "$bundle" && pwd)"

  # A commit of exactly this directory. Creating the object updates no ref, and the push stays
  # the operator's explicit command below; the live ref is never touched by this script.
  index_file="$(mktemp "${TMPDIR:-/tmp}/design-pack-data-index.XXXXXX")"
  rm -f "$index_file"
  (
    cd "$bundle"
    find docs/design/data docs/design/docs -type f -print | sort | while IFS= read -r path; do
      blob="$(git -C "$root" hash-object -w -- "$bundle/$path")"
      printf '100644 %s\t%s\n' "$blob" "$path"
    done >"$tmp/bundle-index-lines"
  )
  GIT_INDEX_FILE="$index_file" git -C "$root" update-index --index-info <"$tmp/bundle-index-lines"
  tree="$(GIT_INDEX_FILE="$index_file" git -C "$root" write-tree)"
  rm -f "$index_file"
  commit="$(GIT_AUTHOR_NAME="${GIT_AUTHOR_NAME:-design pack data producer}" \
    GIT_AUTHOR_EMAIL="${GIT_AUTHOR_EMAIL:-record-publisher@nonagentic.ai}" \
    GIT_COMMITTER_NAME="${GIT_COMMITTER_NAME:-design pack data producer}" \
    GIT_COMMITTER_EMAIL="${GIT_COMMITTER_EMAIL:-record-publisher@nonagentic.ai}" \
    git -C "$root" commit-tree "$tree" \
    -m "design-pack-data: snapshot bundle ${STAMP:-$(date -u +%Y%m%dT%H%M%SZ)}")"

  echo "publish-data: design-pack bundle (data + docs) written to $bundle (the homepage was not read)"
  echo "publish-data: the staging ref below is PUBLISHER INPUT ONLY. PR gates never read it: they install the immutable refs/tags/design-pack-data-at/<main-sha> tag that publish-pack.yml writes after a green fence, so this push cannot change another PR's snapshot."
  echo "publish-data: that branch is public. One step checks the bundle and pushes it; it then prints the publisher dispatch and the snapshot-refresh pin:"
  echo "  $root/docs/design/scripts/push-pack-data.sh $commit"
  exit 0
fi

# The register that was checked is of the first snapshot; the final one below gets its own.
rm -f "$tmp/data/rework.json"

# 1b. The choice documents (the per-project dossiers and per-tranche summaries) are composed from
#     the record and are declared mandatory artefacts, so when the operator transport is present
#     the publish authors them here (#1982). The compositor writes into the live record, so it
#     needs CONVEYOR_LIVE_SSH_HOST and CONVEYOR_LIVE_SSH_KEY; without them the publish names the
#     step it could not run and continues.
if [ -n "${CONVEYOR_LIVE_SSH_HOST:-}" ] && [ -n "${CONVEYOR_LIVE_SSH_KEY:-}" ]; then
  python3 -I "$root/scripts/publish-choice-documents.py" \
    --apply --repo-root "$root" --snapshot "$tmp/data" \
    --stamp "${STAMP:-$(date -u +%Y%m%dT%H%M%SZ)}"
  # The documents just composed into the record are inputs to the snapshot: re-run the SAME
  # snapshot so `$tmp/data` and its manifest carry them.
  "$conveyor" "${snapshot_args[@]}"
else
  echo "publish-data: warning: the choice documents are not authored by this run; set CONVEYOR_LIVE_SSH_HOST and CONVEYOR_LIVE_SSH_KEY (the operator transport), or run publish-choice-documents.py --apply separately" >&2
fi

# 2a. The audit evaluates the coverage the pack ships. A temp snapshot carries no `coverage.json`,
#     so `status_source_drift` would never fire on the live record even though the committed pack,
#     which ships `data/coverage.json`, reports the same drift — the live register and the
#     committed-pack derivation then disagree and `publish-standards.sh` cannot write the record
#     (measured 2026-11-26: status_source_drift:T18, P2). Copy the installed coverage in so both
#     derivations read the same bytes; the install replaces it and `build-coverage.py` regenerates
#     it to the same fixpoint below. A pack that has never been published has none yet: the
#     snapshot's own coverage (or the generator below) is then the only input, which is correct.
if [ -f "$data/coverage.json" ]; then
  cp "$data/coverage.json" "$tmp/data/coverage.json"
fi
# The standards generator's computed sources (`blueprint / Action registry and data model`)
# read the action-registry dump from the snapshot directory. It is not a snapshot output, so
# without this copy pass 2 counts zero actions and publishes a false `absent` section that
# `generate-standards --check` (which reads the installed dump) then reports as stale.
if [ -f "$data/actions.json" ]; then
  cp "$data/actions.json" "$tmp/data/actions.json"
fi

# 3. The rework register and its gap report, derived from the snapshot just taken. The producer
#    runs pass 1 of the standards generator itself, on the same rows.
#    The rules only report: a failure publishes "not calculated" with the reason.
derive_register "$tmp/conformance/rework.json" "$tmp/conformance/conformance-gap-register.json"
gaps_args=(--gaps "$tmp/conformance/conformance-gap-register.json")

# 3b. The FINAL snapshot carries the register. It keeps the first snapshot's `generated_at`: the
#     register names that time, and a reader refuses a register whose time is not the snapshot's.
#     LIMIT: the two snapshots are two reads. A row written between them is in the final snapshot
#     and not in this register, and the shared time does not show it. The register records a
#     digest of the rows it was derived from, so the next pack build (`derive_rework_register.py
#     --ensure` in publish-standards.sh) sees the difference and derives it from the final rows.
if [ -z "${GENERATED_AT:-}" ]; then
  snapshot_args+=(--generated-at "$(python3 -c \
    'import json,sys; print(json.load(open(sys.argv[1]))["generated_at"])' "$tmp/data/manifest.json")")
fi
"$conveyor" "${snapshot_args[@]}" --conformance "$tmp/conformance/rework.json"
# The snapshot leaves out a register that is not its own; the pack then still says so.
python3 "$root/scripts/rework_register.py" --snapshot "$tmp/data" --settle \
  --gaps-at "$tmp/conformance/conformance-gap-register.json"

# 3b-2. The delivery record carries the unit corpus (#1579 P1.2).
python3 "$root/scripts/proof/merge-delivery-corpus.py" \
  --data "$tmp/data" --evidence "$root/docs/evidence/units"

# 3c. The final snapshot can have text that the first one had not (the choice documents, the
#     corpus), so it is checked again before the first write into the pack.
check_pack

# 3d. Pass 2 of the standards generator writes the published artefact record and one page per
#     artefact. It runs only after the strict gate, so the register it names is the one the gate
#     saw and a failed publish never writes a standards page.
python3 "$root/scripts/generate-standards.py" \
  --snapshot "$tmp/data" --outputs-dir "$tmp/docs" \
  "${gaps_args[@]}" \
  --register "$tmp/data/rework.json" \
  --data-out "$tmp/data" --html-out "$tmp/docs/standards" \
  --findings-out "$root/docs/evidence/standards-findings.json" >/dev/null
test -f "$tmp/data/standards.json" || {
  echo "publish-data: the standards generator produced no record" >&2
  exit 1
}
test -f "$tmp/docs/standards/index.html" || {
  echo "publish-data: the standards generator produced no index" >&2
  exit 1
}

# 3e. The derived data follows the bytes this publish installs. The order is load-bearing:
#     - the snapshot data goes in first, `conformance.md` included;
#     - the measured coverage is regenerated from the INSTALLED registry — the same input the
#       registry refresh reads — so the tree the publish leaves is self-consistent (without
#       this, a publish whose registry moved left `build-coverage --check` red until the next
#       refresh; measured on #545, repaired by hand there). The programme seed is FROZEN: it is
#       the bootstrap of record and this publish never rewrites it.
#     The studio's rendered document pages were removed with the mock UI; the data path keeps
#     the standards pages and the platform output pages produced into `$tmp/docs`.
#     The strict gate above has already passed; every step here is deterministic and re-runnable,
#     and a failure stops the publish before anything is mirrored to the homepage.
# 3f. The snapshot wrote its manifest before generate-standards wrote `standards.json` into
#     `$tmp/data`; rehash the pack as it now stands so the installed manifest covers every file.
#     Nothing is regenerated, and no database is read.
"$conveyor" snapshot --manifest-only --out "$tmp/data"
# `actions.json` is the installed action-registry dump (build-coverage's input), not a snapshot
# output: the snapshot never produces it, so `--delete` would destroy the registry the coverage
# check below reads. It is refreshed by `conveyor admin actions dump`, a separate step, exactly
rsync -a --delete --exclude 'actions.json' --exclude 'output-standard.js' "$tmp/data/" "$data/"
# The canonical register is an evidence ledger as well as a published row: the committed-pack
# publish (`publish-standards.sh`) compares its build against this copy. Copy the register the
# SNAPSHOT embedded (`$tmp/data/rework.json`), not the pre-snapshot file: the snapshot masks
# absolute home paths (`[redacted-path]`), and the committed ledger must be byte-identical to the
# document the pack publishes or check-data refuses the pack.
cp "$tmp/data/rework.json" "$root/docs/evidence/rework-register.json"
cp "$tmp/conformance/conformance-gap-register.json" "$root/docs/evidence/"
for _ in 1 2 3; do
  # The programme seed is frozen (#782 P4): build-programme-seed.py is retired, so the loop
  # re-derives only the measured coverage until it agrees with itself.
  python3 "$root/scripts/build-coverage.py"
  if python3 "$root/scripts/build-coverage.py" --check; then
    break
  fi
done
python3 "$root/scripts/build-coverage.py" --check
python3 "$root/scripts/build-v2-coverage.py"
python3 "$root/scripts/build-v2-coverage.py" --check
# The console reads the output standard as a data file (`window.CONVEYOR_OUTPUT_STANDARD`);
# it is not a snapshot output, so the rsync above preserves it and this step keeps it
# byte-identical to the seed the pack was generated from.
python3 - "$root" <<'PY'
import json, sys
from pathlib import Path

root = Path(sys.argv[1])
seed = json.loads((root / "seed/output-standard.json").read_text(encoding="utf-8"))
target = root / "docs/design/data/output-standard.js"
target.write_text(
    "window.CONVEYOR_OUTPUT_STANDARD = "
    + json.dumps(seed, indent=2, ensure_ascii=False)
    + ";\n",
    encoding="utf-8",
)
PY
# The asset-authoring register (#1451) is a build output of the pack installed above, never a
# branch artefact: seed the tracked template's prose, then generate the table.
mkdir -p "$root/docs/plans"
cp "$root/scripts/templates/asset-authoring-register.md" "$root/docs/plans/asset-authoring.md"
python3 -I "$root/scripts/model-artefacts.py" --coverage --report --format md \
  --out "$root/docs/plans/asset-authoring.md" >/dev/null
rsync -a --delete "$tmp/docs/standards/" "$pack/docs/standards/"
# The platform output pages are the snapshot's projection of the record: a page this record no
# longer produces is stale and must go. Installing them additively let 582 pages from a
# staging-derived record survive a live publish and `check-outputs` refused the pack (measured on
# #852, 2026-11-28). Mirror the output pages, then install this publish's.
for page in "$pack/docs"/output-*.html; do
  [ -e "$page" ] || continue
  [ -f "$tmp/docs/$(basename "$page")" ] || rm -f "$page"
done
rsync -a "$tmp/docs/" "$pack/docs/"
# 3g. The manifest must name every file the installed pack carries. The files written after 3f
#     (actions.json, coverage.*, output-standard.js, the rendered pages) are not snapshot outputs,
#     so the hash taken at 3f predates them; rehash the installed pack once the tree is final.
#     Nothing is regenerated, and no database is read. check-data refuses a data/ file the
#     manifest does not name, so this rehash is what makes the published pack pass its own gate.
"$conveyor" snapshot --manifest-only --out "$data"


# 4. Mirror the pack (including data/ and docs/) and let the homepage's own gate decide.
# `--delete` removes files that are no longer part of the pack (the retired v1 studies, stale
# generated pages); excluded paths are protected by rsync and survive the delete.
rsync -a --delete --exclude '*.md' --exclude 'scripts/' --exclude 'legacy/' "$pack/" "$homepage/design/"
echo "publish-data: mirrored $pack → $homepage/design (runtime files + data/)"
echo "publish-data: now run (cd $homepage && make verify), review the diff, and open the homepage PR"
# The pack is a build output (#1215): the repository keeps source only, and the app/CI read the
# rolling ref. The source-derived half on the ref is regenerated by the publisher; the data/ half
# here is gitignored and never reaches the ref from this working tree.
# The rolling ref has ONE leased writer: .github/workflows/publish-pack.yml on main. A hand
# push from a branch (measured 2026-12-06) force-updated the live ref and poisoned every open PR.
# Dispatch the publisher rather than pushing a working tree (#1675). This default path ships its
# snapshot through the homepage PR; the ref's database-derived half refreshes only through the
# sanctioned install: run this script with --data-only, push the bundle with
# push-pack-data.sh, then dispatch the publisher (with optional data_ref) — or let the
# next main push/schedule install that ref by default (#2964). Never hand-push the live ref.
echo "publish-data: the rolling ref is written only by the publisher; dispatch it after the source is on main:"
echo "  gh workflow run publish-pack.yml -R nonagenticai/conveyor --ref main"
echo "publish-data: this run's data/ ships via the homepage PR; to refresh the ref's database-derived half, rerun with --data-only, push the bundle with push-pack-data.sh, and let the publisher tag the published snapshot as design-pack-data-at/<main-sha>"
