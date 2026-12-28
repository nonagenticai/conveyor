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
# The REWORK REGISTER is the live publish's object, not this script's: this pack only re-serialises
# `docs/design/data/rework.json` into `rework.js`. Deriving it here from the snapshot would make the
# pack disagree with the published register the moment the issue-driven seed moves (measured on the
# automated refresh #665, 2026-11-24), which reds every refresh's design-pack until a live publish.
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
#    an ADR source this branch adds, nor the changed status/meta of a source the branch edits
#    (the row is seeded from docs/decisions; a publish tags the base's rows and ignores the
#    staging branch since #3463). `PACK_CARRY_REGISTER=1` is the builder's carry mode (#2000),
#    so in that mode derive the missing row — and refresh a present row whose source content
#    hash moved — from the source with the ADR register's own parser and write it into the
#    snapshot's artefacts half and the embedded copy in snapshot.js before the audit reads
#    them. A fixture without the parser or the decisions directory skips the carry.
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
    # A source the base snapshot already carries can still change on the branch (an ADR's
    # status and adoption record). The pinned snapshot cannot see that change — it is seeded
    # from the live store, which only a publish advances — so refresh the row from the same
    # parser the seed uses, exactly as `seed-adr-register.py --apply` would after a publish.
    current_meta = existing.get("meta") if isinstance(existing.get("meta"), dict) else {}
    if current_meta.get("content_sha256") == row.meta.get("content_sha256"):
        continue
    existing["title"] = row.title
    existing["status"] = row.status
    existing["meta"] = row.meta
    existing["updated_at"] = stamp
    refreshed.append(existing)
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
            str(row.get("key"))
            for row in embedded["governed_assets"]
            if row.get("kind") == "adr" and row.get("status") != "archived"
        }
        embedded["governed_assets"].extend(row for row in added if row["key"] not in have)
        changed = {str(row.get("key")): row for row in refreshed}
        for position, row in enumerate(embedded["governed_assets"]):
            key = str(row.get("key"))
            if key in changed:
                embedded["governed_assets"][position] = changed[key]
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

# 1. The conformance gap register on the committed snapshot.
python3 scripts/audit-programme-conformance.py \
  --snapshot "$snapshot" --out "$tmp/audit" --report >/dev/null
test -f "$tmp/audit/conformance-gap-register.json" || {
  echo "publish-standards: the audit produced no gap register" >&2
  exit 1
}

# 2. Pass 1: every unresolved mandatory artefact becomes one finding. The file is an input to the
#    register below, so the record and the register agree about every package.
python3 scripts/generate-standards.py \
  --snapshot "$snapshot" --outputs-dir "$outputs" \
  --gaps "$tmp/audit/conformance-gap-register.json" \
  --findings-out "$tmp/standards-findings.json" >/dev/null

# 3. The register is the LIVE publish's object. `publish-data.sh` writes
#    docs/design/data/rework.json only after its strict gate has audited the live rows; this
#    committed-pack publish re-serialises exactly that object and never derives it again. A derived
#    register would follow the issue-driven seed and disagree with the published one the moment a
#    unit closes.
register="$pack/data/rework.json"
test -f "$register" || {
  echo "publish-standards: no published register at $register; run publish-data.sh" >&2
  exit 1
}

# 3b. The register the pack carries. The audit derives it from the snapshot. The pack builder
#     (`build-design-pack.sh`, which sets PACK_CARRY_REGISTER=1) installs that derivation as the
#     pack's register and as the evidence ledger (#2000): the fetched ref can only carry the
#     PREVIOUS publish's register, so refusing here deadlocked the publisher on its own write
#     guard and no pack could advance. A direct write-mode invocation without the builder keeps
#     the guard: the record must not outrun the published register it is compared against.
#     `--check` derives nothing and writes nothing.
if [ "$mode" = "" ]; then
  python3 scripts/audit-programme-conformance.py \
    --snapshot "$snapshot" --out "$tmp/audit" \
    --findings docs/evidence/v1-conformance-findings.json \
    --findings "$tmp/standards-findings.json" \
    --deep-review docs/evidence/record-w3/deep-review-findings.json \
    --deep-review docs/evidence/record-w4/deep-review-findings.json \
    --deep-review docs/evidence/record-w5/deep-review-findings.json \
    --rework-out "$tmp/derived-rework.json" >/dev/null
  if [ "${PACK_CARRY_REGISTER:-}" = "1" ]; then
    # The carry: the record, the register and its evidence ledger are one derivation, so the pack
    # cannot ship a record that names a package its register lacks.
    cp "$tmp/derived-rework.json" "$register"
    cp "$tmp/derived-rework.json" "$root/docs/evidence/rework-register.json"
    # The snapshot embeds the register it was published with, and check-data refuses a pack whose
    # two copies disagree. The live publish rewrites snapshot.js through `snapshot --conformance`;
    # the build path has no compiled binary, so it rewrites the one field deterministically.
    python3 - "$snapshot/snapshot.js" "$tmp/derived-rework.json" <<'PY'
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
  else
    # The guard's contract is the one the message names: the record must not name a package the
    # published register lacks. Exact equality cannot hold — the live register embeds the temp
    # snapshot it was derived from and is taken before this publish's own seed/coverage fixpoint —
    # so the check is the subset that actually protects the record. Extra published packages are
    # the live object's, not this build's business.
    python3 - "$tmp/derived-rework.json" "$register" <<'PY'
import json
import sys

derived = json.load(open(sys.argv[1], encoding="utf-8"))
published = json.load(open(sys.argv[2], encoding="utf-8"))
derived_keys = {p.get("key") for p in derived.get("packages") or []}
published_keys = {p.get("key") for p in published.get("packages") or []}
missing = sorted(derived_keys - published_keys)
if missing:
    print(
        "publish-standards: the snapshot derives packages the published register lacks: "
        + ", ".join(missing),
        file=sys.stderr,
    )
    sys.exit(1)
PY
  fi
fi

# 4. Pass 2: the record, one page per artefact and the register global. The generator writes
#    `standards.json`, `standards.js` and `rework.js`; the canonical register stays JSON.
python3 scripts/generate-standards.py \
  --snapshot "$snapshot" --outputs-dir "$outputs" \
  --gaps "$tmp/audit/conformance-gap-register.json" \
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
# The conformance gap register the record's coverage was derived from (conveyor#3840): step 1
# derives it from the installed snapshot, and the standalone `generate-standards.py --check` and
# `check-v2-gap-ledger.py` read docs/evidence/conformance-gap-register.json. The fetched live ref
# can carry a previous publish's copy (measured 2026-12-27: a 2026-12-10 register with 63 gaps
# against the re-baseline snapshot's 392), so install the derived one beside the findings ledger.
cp "$tmp/audit/conformance-gap-register.json" "$root/docs/evidence/conformance-gap-register.json"
cp "$tmp/audit/conformance-gap-register.md" "$root/docs/evidence/conformance-gap-register.md"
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
