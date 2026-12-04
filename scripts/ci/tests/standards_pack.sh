#!/usr/bin/env bash
# The published MSP/TOGAF/SAFe/PMP record and the rework register are the LIVE PUBLISH's objects
# (`docs/design/scripts/publish-data.sh`). This test validates the COMMITTED pack those bytes
# describe: it never re-derives the register or the record from the snapshot and compares it to the
# pack, because the snapshot follows the issue-driven seed and a branch that closes one issue would
# redden the pack by construction (measured on the automated refresh #665 and on #670). The
# generators' determinism is checked as a self-test below: two runs over the same inputs must agree,
# and nothing compares that output to the committed pack.
#
# Run: bash scripts/ci/tests/standards_pack.sh
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
export TZ=UTC
export PYTHONHASHSEED=0
cd "$repo"

record="docs/design/data/standards.json"
register="docs/design/data/rework.json"
ledger="docs/evidence/rework-register.json"
findings="docs/evidence/standards-findings.json"

for path in "$record" "$register" "$ledger" "$findings" docs/design/docs/standards/index.html; do
  test -f "$path" || {
    echo "standards_pack: $path is missing; the pack must carry the published record and register" >&2
    exit 1
  }
done

# The record's schema, page hashes and package linkage are checked over the committed tree. The
# register keys are read from the committed register, so every unresolved mandatory artefact must
# name a package the published pack actually carries.
node docs/design/scripts/check-standards.cjs --data docs/design/data --documents docs/design

# The committed register must be consumable at head: a dry run plans cards against the committed
# snapshot, with no database and no write.
python3 scripts/materialise-rework.py \
  --register "$register" --data docs/design/data \
  --receipt "$tmp/receipt.json" --severity P0,P1,P2,P3 | tee "$tmp/materialise.log"
grep -Eq 'materialise-rework: [0-9]+ to create' "$tmp/materialise.log"

python3 - "$record" "$register" "$ledger" "$findings" <<'PY'
import json
import sys


def load(path):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


record = load(sys.argv[1])
register = load(sys.argv[2])
ledger = load(sys.argv[3])
findings = load(sys.argv[4])

# The published register travels in two committed carriers; they are the same object. Canonical
# JSON equality, not bytes: `data/rework.json` is the live snapshot's serialisation and the
# evidence ledger is the audit's (sorted keys, escaped non-ASCII); `check-data.cjs` compares them
# the same way.
assert register == ledger, (
    "docs/design/data/rework.json and docs/evidence/rework-register.json differ")

summary = record["summary"]
artefacts = record["artefacts"]
assert record["schema"] == "design-standards/v1", record.get("schema")
assert summary["artefacts"] == len(artefacts)
assert summary["artefacts"] == summary["evidenced"] + summary["partial"] + summary["absent"]
assert findings.get("schema") == "conveyor-v1-findings/v1", findings.get("schema")
assert summary["findings"] == len(findings["findings"]), (
    summary["findings"], len(findings["findings"]))

packages = register.get("packages") or []
keys = [str(package.get("key")) for package in packages]
assert register.get("schema") == "conveyor-rework/v1", register.get("schema")
assert len(keys) == len(set(keys)), "the register repeats a package key"
assert register["summary"]["packages"] == len(packages)
for package in packages:
    key = str(package.get("key"))
    for field in ("key", "rule", "title", "acceptance_command"):
        assert str(package.get(field) or "").strip(), f"{key}: empty {field}"
    assert package.get("severity") in {"P0", "P1", "P2", "P3"}, f"{key}: {package.get('severity')}"
    assert package.get("dod"), f"{key}: no Definition of Done"
    assert key in str(package["acceptance_command"]), f"{key}: acceptance does not name its package"
    assert package.get("evidence"), f"{key}: no evidence"

def missing_required(artefact):
    sections = artefact.get("sections") or []
    if not sections:
        return artefact.get("status") != "evidenced"
    return any(
        section.get("required", True) is not False and section.get("status") != "evidenced"
        for section in sections
    )


# A scheduled or excluded artefact is not work yet: it produces no finding, so it owes no
# package. The page still carries it and its status, so the future tranche stays visible.
unresolved = [
    a for a in artefacts
    if a.get("mandatory") and missing_required(a) and a.get("due_state", "due") == "due"
]
for artefact in unresolved:
    assert artefact.get("package_published") is True, f"{artefact['id']}: no published package"
    assert artefact.get("package_key") in set(keys), (
        f"{artefact['id']}: {artefact.get('package_key')} is not in the register")

# @verify=docs-standards-P1.3: the Documents library indexes this record directly, so every row it
# renders must carry the three fields it renders — title, category and the published document path.
# The library's count is therefore the record's own count (summary["artefacts"] == len(artefacts),
# asserted above), never a second hand-kept number.
for artefact in artefacts:
    assert str(artefact.get("title") or "").strip(), f"{artefact.get('id')}: no title"
    assert str(artefact.get("category") or "").strip(), f"{artefact.get('id')}: no category"
    path = str((artefact.get("document") or {}).get("path") or "")
    assert path.startswith("docs/standards/") and path.endswith(".html"), (
        f"{artefact.get('id')}: no published document path")
print(
    "docs library source: "
    f"{len(artefacts)} artefact rows with title, category and document.path "
    "— the Documents group indexes every one"
)

print(
    "standards_pack: "
    f"{summary['artefacts']} artefacts "
    f"({summary['evidenced']} evidenced, {summary['partial']} partial, {summary['absent']} absent), "
    f"{summary['findings']} findings, {len(packages)} packages "
    f"({register['summary']['open']} open); the committed record, register and findings agree"
)
PY

# Determinism self-test: the generators must be deterministic over the same inputs. This is the
# only derivation in this test; its output is compared run-to-run, never to the committed pack.
build() {
  local run="$1"
  mkdir -p "$run/audit" "$run/data" "$run/docs/standards"
  python3 scripts/audit-programme-conformance.py \
    --snapshot docs/design/data --out "$run/audit" --report >/dev/null
  python3 scripts/generate-standards.py \
    --snapshot docs/design/data --outputs-dir docs/design/docs \
    --gaps "$run/audit/conformance-gap-register.json" \
    --findings-out "$run/standards-pass1.json" >/dev/null
  # The record is derived with the PUBLISHED register (the live publish's object), never a
  # second register derived from the snapshot.
  python3 scripts/generate-standards.py \
    --snapshot docs/design/data --outputs-dir docs/design/docs \
    --gaps "$run/audit/conformance-gap-register.json" \
    --register "$register" \
    --data-out "$run/data" --html-out "$run/docs/standards" \
    --findings-out "$run/standards-findings.json" >/dev/null
  # The pass-2 record must carry the same findings pass 1 produced.
  cmp "$run/standards-pass1.json" "$run/standards-findings.json"
}

build "$tmp/run1"
build "$tmp/run2"

cmp "$tmp/run1/standards-findings.json" "$tmp/run2/standards-findings.json"
diff -r "$tmp/run1/data" "$tmp/run2/data"
diff -r "$tmp/run1/docs" "$tmp/run2/docs"

# #1232: the work-package-spec computed source is the card's published spec. A card with no spec
# yields no rows (the artefact is absent with the 422 refusal); a non-work-package card is not a
# subject, so it never receives the artefact.
python3 - <<'PY'
import importlib.util
import json
from pathlib import Path

path = Path("scripts/generate-standards.py")
spec = importlib.util.spec_from_file_location("generate_standards", path)
gen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gen)

for part in ("story", "scenarios", "dor", "dod"):
    assert gen.work_package_spec_rows({"spec": None}, {"part": part}) == [], part

full = {"spec": {
    "story": {"persona": "a programme owner", "action": "see the spec", "benefit": "the record shows it"},
    "scenarios": [{"key": "S.1", "name": "one", "given": ["g"], "when": ["w"], "then": ["t"], "verify": "S.1"}],    "dor": {"independent": {"met": True, "evidence": "no dependency"}},
    "dod": [{"scenario": "one", "verified": False, "evidence": []}],
}}
story = gen.work_package_spec_rows(full, {"part": "story"})
assert len(story) == 1 and story[0]["text"].startswith("As a programme owner, I want see the spec")
assert len(gen.work_package_spec_rows(full, {"part": "scenarios"})) == 1
assert len(gen.work_package_spec_rows(full, {"part": "dor"})) == 1
assert len(gen.work_package_spec_rows(full, {"part": "dod"})) == 1
assert gen.work_package_spec_rows(full, {"part": "scenarios"})[0]["title"].startswith("@verify=S.1")
assert gen.work_package_spec_rows(full, {"part": "dor"})[0]["title"].startswith("independent · met")
assert gen.work_package_spec_rows(full, {"part": "dod"})[0]["title"].startswith("one · open")

snapshot = {
    "programme": {
        "programme": [{"id": "p", "name": "P"}],
        "projects": [{"id": "pr", "key": "PR", "programme_id": "p"}],
    },
    "work": {
        "boards": [{"id": "b", "project_id": "pr"}],
        "card_types": [{"id": "d", "code": "delivery"}, {"id": "m", "code": "meeting"}],
        "cards": [
            {"id": "c1", "board_id": "b", "card_type_id": "d", "name": "WP"},
            {"id": "c2", "board_id": "b", "card_type_id": "m", "name": "Meeting"},
        ],
    },
}
subjects = gen.build_subjects(snapshot)
assert [row["id"] for row in subjects["work_package"]] == ["c1"], subjects["work_package"]

# A WBS-linked work package with no spec is absent, and every section names the 422 refusal.
pack = {path.stem: json.loads(path.read_text()) for path in Path("docs/design/data").glob("*.json")}
std = json.loads(Path("seed/output-standard.json").read_text())
work = pack["work"]
wp = next(row for row in work["cards"] if "spec" in row)
board = next(b for b in work["boards"] if b["id"] == wp["board_id"])
card_id = "11111111-1111-7111-8111-111111111111"
work["cards"].append({
    "id": card_id,
    "board_id": board["id"],
    "card_type_id": wp["card_type_id"],
    "name": "No spec WP",
})
pack["msp"].setdefault("wbs_nodes", []).append({
    "kind": "work_package",
    "card_id": card_id,
    "project_id": board["project_id"],
})
instances, _ = gen.build_instances(std, pack, Path("docs/design/docs"))
absent = next(
    row for row in instances
    if row["category"] == "work-package-spec" and row["subject"]["id"] == card_id
)
assert absent["status"] == "absent", absent["status"]
assert all(
    any("422 work_package_dor_unmet" in str(item) for item in (section.get("missing") or []))
    for section in absent["sections"]
), absent["sections"]
print("work_package_spec source: 4/4 parts; non-work-package cards excluded; a spec-less WP is absent with the 422")
PY

echo "standards_pack: OK — the committed pack is a valid published record and register"
