#!/usr/bin/env bash
# Publish the MSP/TOGAF/SAFe/PMP artefact record and one page per artefact from the COMMITTED
# snapshot in docs/design/data. No database and no wall clock: the record's `generated_at` and
# `git_sha` come from the snapshot manifest, so two runs are byte-identical.
#
# Write mode rehashes the installed manifest after it installs the record (the manifest rehash
# reads no database and no clock; with CONVEYOR_BIN set it is the binary's `snapshot
# --manifest-only`, otherwise the pure-python `repin-manifest.py` attests the same bytes).
# `--check` needs no binary and writes nothing.
#
# This is the committed-pack half of the publish. The live publish (`publish-data.sh`) additionally
# refreshes the snapshot itself from the database and embeds the register in `snapshot.js`.
#
# The REWORK REGISTER belongs to one snapshot. A register that is valid for the installed snapshot is
# kept as published and only re-serialised into `rework.js`, so a branch cannot make the pack disagree
# with it (measured on the automated refresh #665, 2026-11-24). When the installed snapshot has none
# of its own, the builder's carry mode derives it (`scripts/derive_rework_register.py --ensure`).
# The rules only report: when they fail, the carry mode ships a register that says "not calculated"
# with the reason, and goes on. The hand-run modes derive nothing and refuse a broken register.
#
# Run:
#   docs/design/scripts/publish-standards.sh          # write the pack
#   docs/design/scripts/publish-standards.sh --check  # build in temp and compare; write nothing
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
pack="$root/docs/design"
mode="${1:-}"
case "$mode" in
  ""|"--check") ;;
  *)
    echo "publish-standards: unknown argument '$mode' (only --check is accepted)" >&2
    exit 2
    ;;
esac
export TZ=UTC
export PYTHONHASHSEED=0
cd "$root"

# The same relative arguments in every run: the register records the snapshot label it was built
# with, and an absolute temp path would make two identical builds differ.
snapshot="docs/design/data"
outputs="docs/design/docs"
findings_ledger="docs/evidence/standards-findings.json"

# The record's provenance comes from the snapshot manifest; without it the generator would fall
# back to an epoch timestamp and an empty commit and publish a record that names no snapshot.
test -f "$snapshot/manifest.json" || {
  echo "publish-standards: no snapshot manifest at $snapshot/manifest.json" >&2
  exit 1
}

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/audit" "$tmp/data" "$tmp/standards"

# 0. The ADR carry: the pinned base snapshot cannot carry the governed_asset(kind='adr') row of
#    an ADR source this branch adds (the row is seeded from docs/decisions; a publish tags the
#    base's rows and ignores the staging branch since #3463), nor the current content of an ADR
#    source this branch edits (the pinned row keeps the base file's hash). `PACK_CARRY_REGISTER=1`
#    is the builder's carry mode (#2000), so in that mode derive the missing row — and refresh an
#    existing row whose source content_sha256 changed — from the source with the ADR register's
#    own parser and write it into the snapshot's artefacts half and the embedded copy in
#    snapshot.js before the standards generator reads them. A fixture without the parser or the decisions
#    directory skips the carry. In a snapshot that names the publication rule a replaced decision has
#    no text and no key (#4720): the carry adds no row for it, and it takes the text from a row that
#    was replaced since the snapshot.
if [ "$mode" = "" ] && [ "${PACK_CARRY_REGISTER:-}" = "1" ]; then
  python3 - "$root" "$snapshot" <<'PY'
import importlib.util
import json
import re
import sys
import uuid
from pathlib import Path

root = Path(sys.argv[1])
snapshot = Path(sys.argv[2])
decisions = root / "docs" / "decisions"
seed = root / "scripts" / "seed-adr-register.py"
artefacts_path = snapshot / "artefacts.json"
snapshot_js = snapshot / "snapshot.js"
if not (decisions.is_dir() and seed.is_file() and artefacts_path.is_file() and snapshot_js.is_file()):
    raise SystemExit(0)

spec = importlib.util.spec_from_file_location("seed_adr_register_carry", seed)
module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = module
spec.loader.exec_module(module)

artefacts = json.loads(artefacts_path.read_text(encoding="utf-8"))
assets = artefacts.get("governed_assets")
if not isinstance(assets, list):
    raise SystemExit(0)
by_key = {
    str(row.get("key")): row
    for row in assets
    if row.get("kind") == "adr" and row.get("status") != "archived"
}
stamp = str(artefacts.get("generated_at") or "")
try:
    ruled = "publication_rule" in json.loads((snapshot / "manifest.json").read_text(encoding="utf-8"))
except (OSError, ValueError):
    ruled = False
kept = frozenset()
if ruled:
    sys.dont_write_bytecode = True
    sys.path.insert(0, str(root / "scripts" / "ci"))
    import public_replaced

    tables = public_replaced.read_tables(public_replaced.LIST.read_text(encoding="utf-8"))
    kept = next(table.keep for table in tables if table.name == "governed_asset")
added = []
refreshed = []
for path in sorted(decisions.glob("*.md")):
    match = re.fullmatch(r"(\d{4})-.*\.md", path.name)
    if not match:
        continue
    key = f"adr-{int(match.group(1)):04d}"
    row = module.parse_adr(path, root)
    if row.status == "archived":
        continue
    existing = by_key.get(key)
    if existing is None:
        if ruled and row.status == "superseded":
            continue
        added.append(
            {
                "confidence": None,
                "created_at": stamp,
                "effort": None,
                "id": str(uuid.uuid5(uuid.NAMESPACE_URL, f"conveyor:carry:{key}")),
                "impact": None,
                "key": key,
                "kind": "adr",
                "links": {},
                "meta": row.meta,
                "owner_user_id": None,
                "phase_code": None,
                "project_id": None,
                "reach": None,
                "status": row.status,
                "superseded_by_id": None,
                "supersedes_id": None,
                "title": row.title,
                "updated_at": stamp,
                "version": 1,
            }
        )
        continue
    meta = existing.get("meta")
    if isinstance(meta, dict) and meta.get("content_sha256") == row.meta.get("content_sha256"):
        continue
    existing["meta"] = row.meta
    existing["status"] = row.status
    existing["title"] = row.title
    existing["updated_at"] = stamp
    if ruled and row.status == "superseded":
        for field in set(existing) - kept:
            del existing[field]
    refreshed.append(key)
if not added and not refreshed:
    raise SystemExit(0)
assets.extend(added)
artefacts_path.write_text(
    json.dumps(artefacts, indent=2, ensure_ascii=False, sort_keys=True) + "\n",
    encoding="utf-8",
)
text = snapshot_js.read_text(encoding="utf-8")
prefix = "window.CONVEYOR_SNAPSHOT = "
if text.startswith(prefix) and text.rstrip().endswith(";"):
    payload = json.loads(text[len(prefix):].rstrip().rstrip(";"))
    embedded = payload.get("artefacts")
    if isinstance(embedded, dict) and isinstance(embedded.get("governed_assets"), list):
        have = {
            str(row.get("key")): row
            for row in embedded["governed_assets"]
            if row.get("kind") == "adr" and row.get("status") != "archived"
        }
        embedded["governed_assets"].extend(row for row in added if row["key"] not in have)
        for key in refreshed:
            target = have.get(key)
            source = by_key.get(key)
            if isinstance(target, dict) and isinstance(source, dict):
                for field in ("meta", "status", "title", "updated_at"):
                    if field in source:
                        target[field] = source[field]
                for field in set(target) - set(source):
                    del target[field]
        snapshot_js.write_text(
            prefix + json.dumps(payload, ensure_ascii=False, separators=(",", ":")) + ";\n",
            encoding="utf-8",
        )
print(
    f"publish-standards: carried {len(added)} ADR row(s) and refreshed {len(refreshed)} "
    "changed ADR row(s) from docs/decisions into the pinned snapshot"
)
PY
fi

# 0b. The register of the installed snapshot: kept when it is valid and its inputs are unchanged,
#     derived when it is missing, broken, another snapshot's or from other inputs. It runs after
#     the ADR carry, which changes a rule's input, and before the gap report is read, because a
#     derivation writes both. The publisher sets PACK_KEEP_REGISTER: it ships a bundle's own
#     register as it was checked, never a second one, and stops before a push without one.
if [ "$mode" = "" ] && [ "${PACK_CARRY_REGISTER:-}" = "1" ]; then
  stopped=""
  if [ "${PACK_KEEP_REGISTER:-}" = "1" ]; then
    python3 scripts/derive_rework_register.py --ensure --keep || exit 1
  else
    python3 scripts/derive_rework_register.py --ensure || stopped="the producer stopped (exit $?)"
  fi
  # Whatever the producer did, this build has a register it can ship.
  python3 scripts/rework_register.py --snapshot "$snapshot" --settle --reason "$stopped" \
    --gaps-at docs/evidence/conformance-gap-register.json
  mkdir -p docs/evidence
  cp "$snapshot/rework.json" docs/evidence/rework-register.json
fi

# 1. The installed pack's gap register, when it carries one: fetch-design-pack.sh carries docs/evidence/conformance-gap-register.json from
#    the pack ref and its rule:subject keys are what generate-standards suppresses covered
#    findings against. conformance.json is only a fixture fallback (it carries the live gap
#    summary, not the per-subject register the artefact coverage needs).
gaps_args=()
if [ -f "docs/evidence/conformance-gap-register.json" ]; then
  gaps_args=(--gaps "docs/evidence/conformance-gap-register.json")
elif [ -f "$pack/data/conformance.json" ]; then
  gaps_args=(--gaps "$pack/data/conformance.json")
fi

# 2. Pass 1: every unresolved mandatory artefact becomes one finding.
python3 scripts/generate-standards.py \
  --snapshot "$snapshot" --outputs-dir "$outputs" \
  "${gaps_args[@]}" \
  --findings-out "$tmp/standards-findings.json" >/dev/null

# 3. The register must be this snapshot's, or say that it is not calculated. The generator's
#    pass 2 refuses a missing, unreadable or empty one, and one that names another commit or time
#    than the snapshot manifest; after 0b a build never has such a register.
register="$pack/data/rework.json"
test -f "$register" || {
  echo "publish-standards: no register at $register; run scripts/ci/build-design-pack.sh" >&2
  exit 1
}

# 3b. The snapshot embeds the published register, and check-data refuses a pack whose two copies
#     disagree. The live publish writes snapshot.js through `snapshot --conformance`; the build
#     path has no compiled binary, so its carry mode rewrites the one field deterministically from
#     the pack's published rework.json.
if [ "$mode" = "" ] && [ "${PACK_CARRY_REGISTER:-}" = "1" ]; then
  python3 - "$snapshot/snapshot.js" "$register" <<'PY'
import json
import sys

path, register_path = sys.argv[1], sys.argv[2]
text = open(path, encoding="utf-8").read()
prefix = "window.CONVEYOR_SNAPSHOT = "
assert text.startswith(prefix) and text.rstrip().endswith(";"), "snapshot.js is not the expected assignment"
payload = json.loads(text[len(prefix):].rstrip().rstrip(";"))
payload["rework"] = json.load(open(register_path, encoding="utf-8"))
open(path, "w", encoding="utf-8").write(
    prefix + json.dumps(payload, ensure_ascii=False, separators=(",", ":")) + ";\n"
)
PY
fi

# 4. Pass 2: the record, one page per artefact and the register global. The generator writes
#    `standards.json`, `standards.js` and `rework.js`; the canonical register stays JSON.
python3 scripts/generate-standards.py \
  --snapshot "$snapshot" --outputs-dir "$outputs" \
  "${gaps_args[@]}" \
  --register "$register" \
  --data-out "$tmp/data" --html-out "$tmp/standards" \
  --findings-out "$tmp/standards-findings.json" >/dev/null
test -f "$tmp/data/standards.json" || {
  echo "publish-standards: the generator produced no record" >&2
  exit 1
}
test -f "$tmp/data/rework.js" || {
  echo "publish-standards: the generator produced no rework global" >&2
  exit 1
}
test -f "$tmp/standards/index.html" || {
  echo "publish-standards: the generator produced no artefact index" >&2
  exit 1
}

if [ "$mode" = "--check" ]; then
  stale() {
    echo "publish-standards: $1 is stale or missing; run docs/design/scripts/publish-standards.sh" >&2
    exit 1
  }
  cmp -s "$tmp/data/standards.json" "$pack/data/standards.json" || stale "$pack/data/standards.json"
  cmp -s "$tmp/data/standards.js" "$pack/data/standards.js" || stale "$pack/data/standards.js"
  cmp -s "$tmp/data/rework.js" "$pack/data/rework.js" || stale "$pack/data/rework.js"
  cmp -s "$tmp/standards-findings.json" "$findings_ledger" || stale "$findings_ledger"
  diff -r "$tmp/standards" "$pack/docs/standards" >/dev/null || stale "$pack/docs/standards"
  echo "publish-standards: the committed record, pages and register are current"
  exit 0
fi

# 5. Install only after every step passed. The record and the ledgers go first and the page tree
#    last: a failure while copying the small files leaves the old pages beside the old record (a
#    stale pack the gate refuses), never new pages beside an old register. The standards directory
#    is replaced wholesale: a page for a retired artefact must not survive. The published register
#    (`rework.json`) and its ledger are NOT written here — the live publish owns both.
mkdir -p "$pack/data" "$pack/docs/standards" "$(dirname "$findings_ledger")"
cp "$tmp/data/standards.json" "$tmp/data/standards.js" "$tmp/data/rework.js" "$pack/data/"
cp "$tmp/standards-findings.json" "$findings_ledger"
rsync -a --delete "$tmp/standards/" "$pack/docs/standards/"
# The files just installed change `data/standards.json`, `data/standards.js` and `data/rework.js`;
# the manifest the live publish hashed now names the old bytes, and check-data refuses a data file
# whose hash differs. Rehash the installed pack. Both rehashers read no database and no clock —
# they only walk the pack — so the write stays deterministic.
# The rehash reads no database and no clock. `conveyor snapshot --manifest-only` is the live
# publish's writer; a build must not require a compiled binary (the local gate never compiles),
# so `repin-manifest.py` attests the same bytes: it rewrites only sha256/bytes of the entries
# already in the index, never the provenance fields.
if [ -n "${CONVEYOR_BIN:-}" ]; then
  "$CONVEYOR_BIN" snapshot --manifest-only --out "$pack/data"
else
  python3 "$pack/scripts/repin-manifest.py" --data-dir "$pack/data"
fi
echo "publish-standards: record, pages and the register global published from $snapshot"
