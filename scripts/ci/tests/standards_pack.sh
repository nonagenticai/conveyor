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
#
#      bash scripts/ci/tests/standards_pack.sh --live   # also probe the served pack (network)
#
#   @verify=E5 the write guard passes on the rebuilt pack (#1950)
#   @verify=E6 the rebuilt record carries the full epic population (#1950)
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
export TZ=UTC
export PYTHONHASHSEED=0
cd "$repo"

live=0
case "${1:-}" in
  "") ;;
  --live) live=1 ;;
  *)
    echo "standards_pack: unknown argument: $1 (run with no argument, or --live)" >&2
    exit 2
    ;;
esac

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
# @verify=STD5B.P4.1 — the rebuilt record carries the evidence and epic populations, and each such row
# has a published page. The page-hash check above covers every row; this asserts the two
# categories the unit delivers are no longer zero (the exemptions they replace are gone).
counts = {}
for artefact in artefacts:
    category = artefact["category"]
    counts[category] = counts.get(category, 0) + 1
assert counts.get("evidence", 0) > 0, "the record carries no evidence artefact"
# The epic population follows the trigger's rule (#1950) — every in-flight project owes an epic,
# evidenced where a published document exists and absent otherwise — so it is derived from the
# pack, never pinned: a project closing or opening moves the check with the record.
with open("docs/design/data/programme.json", encoding="utf-8") as handle:
    programme = json.load(handle)
in_flight = {
    str(project.get("key"))
    for project in programme.get("projects") or []
    if str(project.get("status")) == "active"
    and str((project.get("meta") or {}).get("measured_status") or "") != "archived"
}
epic_rows = [artefact for artefact in artefacts if artefact["category"] == "epic"]
epic_keys = {str(artefact["subject"]["key"]) for artefact in epic_rows}
assert epic_keys == in_flight, (
    f"epic rows {sorted(epic_keys)} != the in-flight projects {sorted(in_flight)}")
for artefact in artefacts:
    if artefact["category"] not in {"evidence", "epic"}:
        continue
    path = str((artefact.get("document") or {}).get("path") or "")
    assert path.startswith("docs/standards/") and path.endswith(".html"), (
        f"{artefact['id']}: no published page")
print(
    f"evidence/epic population: {counts.get('evidence', 0)} evidence, "
    f"{counts.get('epic', 0)} epic rows, every page present"
)
# @verify=E6 — the record carries an epic for every in-flight project, and every absent epic row
# names the package it owes. The population equality is asserted above with the trigger's rule;
# this is the package half, and the count is stated here for the scenario.
assert len(epic_rows) == len(in_flight), (
    f"epic rows {len(epic_rows)} != in-flight projects {len(in_flight)}")
for row in epic_rows:
    if row.get("status") != "absent":
        continue
    assert str(row.get("package_key") or "").strip(), f"{row['id']}: absent without a package"
print(f"epic population: {len(epic_rows)} rows for {len(in_flight)} in-flight projects")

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

# @verify=SPACK.1  the two compared passes read identical, private inputs and agree run-to-run.
# Determinism self-test: the generators must be deterministic over the same inputs. This is the
# only derivation in this test; its output is compared run-to-run, never to the committed pack.
#
# The pack is a build output, and in a shared checkout another session may rebuild it while this
# test runs (`build-design-pack.sh` rewrites docs/design/{data,docs}). A pass that reads the live
# pack is therefore not a fixed input: run 2 can see bytes run 1 never saw and fail the self-test
# for a reason this branch did not cause. Take ONE immutable copy of the two input trees first,
# and let every pass read its own copy of it. The copy itself can lose a file the writer replaces
# mid-copy, so it retries a bounded number of times and fails loudly rather than measuring a torn
# tree.
inputs="$tmp/inputs"
mkdir -p "$inputs"
snapshot_inputs() {
  local attempt
  for attempt in 1 2 3 4 5; do
    rm -rf "$inputs/data" "$inputs/docs"
    if cp -a docs/design/data "$inputs/data" 2>/dev/null \
      && cp -a docs/design/docs "$inputs/docs" 2>/dev/null; then
      return 0
    fi
    sleep 1
  done
  echo "standards_pack: the pack changed under every snapshot attempt; rerun when the rebuild ends" >&2
  return 1
}
snapshot_inputs

build() {
  local run="$1"
  mkdir -p "$run/audit" "$run/snapshot" "$run/outputs" \
    "$run/pass1/data" "$run/pass1/docs" "$run/data" "$run/docs/standards"
  # A private snapshot and outputs dir for this run: both passes read identical bytes that no
  # other process can change underneath them.
  cp -a "$inputs/data/." "$run/snapshot/"
  cp -a "$inputs/docs/." "$run/outputs/"
  # --outputs names the registry explicitly: the audit otherwise guesses it from the snapshot's
  # sibling `docs` dir, which this run's private layout does not mirror.
  python3 scripts/audit-programme-conformance.py \
    --snapshot "$run/snapshot" --outputs "$run/outputs/outputs.js" \
    --out "$run/audit" --report >/dev/null
  # IDENTICAL flags to both passes, including the PUBLISHED register (the live publish's object,
  # never a second register derived from the snapshot). A pass without the register is not
  # like-for-like: the gap-analysis section reads the register, so the two findings sets may
  # legitimately differ. Only the output destinations differ, so `cmp` compares two derivations
  # of the same inputs.
  local args=(
    --snapshot "$run/snapshot" --outputs-dir "$run/outputs"
    --gaps "$run/audit/conformance-gap-register.json"
    --register "$run/snapshot/rework.json"
  )
  python3 scripts/generate-standards.py "${args[@]}" \
    --data-out "$run/pass1/data" --html-out "$run/pass1/docs" \
    --findings-out "$run/standards-pass1.json" >/dev/null
  python3 scripts/generate-standards.py "${args[@]}" \
    --data-out "$run/data" --html-out "$run/docs/standards" \
    --findings-out "$run/standards-findings.json" >/dev/null
  # Two passes over identical inputs must carry identical findings, record and pages.
  cmp "$run/standards-pass1.json" "$run/standards-findings.json"
  diff -r "$run/pass1/data" "$run/data"
  diff -r "$run/pass1/docs" "$run/docs/standards"
}

build "$tmp/run1"
build "$tmp/run2"

cmp "$tmp/run1/standards-findings.json" "$tmp/run2/standards-findings.json"
diff -r "$tmp/run1/data" "$tmp/run2/data"
diff -r "$tmp/run1/docs" "$tmp/run2/docs"

# @verify=DEC.4.1  the derived record's decision category is populated by the recorded approvals,
# and every decision artefact names a page the derived pack actually carries.
python3 -I - "$tmp/run1/data/standards.json" "$tmp/run1" <<'PY'
import json
import sys
from pathlib import Path

record = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
root = Path(sys.argv[2])
decisions = [row for row in record.get("artefacts") or [] if row.get("category") == "decision"]
assert decisions, "the derived record carries no decision artefact"
assert all(row.get("status") == "evidenced" for row in decisions), (
    sorted({str(row.get("status")) for row in decisions}))
for row in decisions:
    path = str((row.get("document") or {}).get("path") or "")
    assert path.startswith("docs/standards/") and (root / path).is_file(), (
        f"{row.get('id')}: decision page {path!r} is absent from the derived pack")
print(f"standards_pack: DEC.4.1 {len(decisions)} decision artefacts, each with its page")
PY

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

# @verify=record-tasks-section — the Tasks part renders the card's checklists in position order with their done
# state; a card with no checklists yields no rows (the optional section stays empty, never a
# fabricated task).
full["task_lists"] = [
    {"id": "l1", "name": "Checklist", "hide_completed": False, "show_on_front": True, "tasks": [
        {"id": "t1", "name": "First", "done": True, "position": 1},
        {"id": "t2", "name": "Second", "done": False, "position": 2},
    ]},
]
tasks = gen.work_package_spec_rows(full, {"part": "tasks"})
assert [row["name"] for row in tasks] == ["First", "Second"], tasks
assert [row["done"] for row in tasks] == [True, False], tasks
assert tasks[0]["title"].endswith("done") and tasks[1]["title"].endswith("open"), tasks
assert gen.work_package_spec_rows({"task_lists": []}, {"part": "tasks"}) == []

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
# Every REQUIRED section names the 422 refusal. The optional Tasks section (#1927) is empty when
# the card has no checklists and owes no refusal — it is an honest empty absence.
for section in absent["sections"]:
    if section.get("required", True):
        assert any(
            "422 work_package_dor_unmet" in str(item)
            for item in (section.get("missing") or [])
        ), section
    else:
        assert section.get("heading") == "Tasks", section
print("work_package_spec source: 5/5 parts (four spec + tasks); non-work-package cards excluded; a spec-less WP is absent with the 422")
PY

# #1479 ST.1-ST.3: an evidenced section needs its cited page in the pack AND a body under the
# heading. A document with no page makes the section partial and names the page; a heading with
# an empty body makes it partial and names the heading; only a page that covers the heading is
# evidence.
python3 - <<'PY'
import importlib.util
import tempfile
from pathlib import Path

path = Path("scripts/generate-standards.py")
spec = importlib.util.spec_from_file_location("generate_standards", path)
gen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gen)

with tempfile.TemporaryDirectory() as tmp:
    outputs = Path(tmp)
    snapshot = {
        "programme": {"projects": [{"id": "p1", "programme_id": "pg"}]},
        "artefacts": {"documents": [{
            "id": "doc-1", "category": "project-brief", "project_id": "p1",
            "publishable": True, "created_at": "2026-11-20T00:00:00Z", "title": "Brief",
        }]},
    }
    subject = {
        "kind": "project", "id": "p1", "key": "P1", "project_id": "p1",
        "project_key": "P1", "programme_id": "pg", "meta": {},
    }
    source = {
        "kind": "documents", "file": "artefacts.json", "pointer": "/documents",
        "match": {"category": "project-brief", "scope": "subject"},
    }
    template = {"document_category": "project-brief", "sources": {"Outcome": [source]}}

    def resolve():
        return gen.resolve_section(
            "Outcome", template, "project-brief", subject, snapshot, outputs, {"pg": {"p1"}}
        )

    # ST.1: the cited page is absent from the pack: not evidenced, and the page is named.
    section = resolve()
    assert section["status"] != "evidenced", section
    documents = next(item for item in section["sources"] if item["kind"] == "documents")
    assert documents["absent_pages"] == ["doc-1"], documents
    assert "doc-1" in " ".join(section["missing"]), section["missing"]

    # ST.2: the cited page ships and covers the heading: evidenced, no absent page.
    page = outputs / "output-doc-1.html"
    page.write_text("<main><h2>Outcome</h2><p>The outcome.</p></main>", encoding="utf-8")
    section = resolve()
    assert section["status"] == "evidenced", section
    documents = next(item for item in section["sources"] if item["kind"] == "documents")
    assert documents["absent_pages"] == [], documents

    # ST.3: the heading is there but its body is empty: partial, and the heading is named.
    page.write_text("<main><h2>Outcome</h2><p> </p><div></div></main>", encoding="utf-8")
    section = resolve()
    assert section["status"] == "partial", section
    assert "Outcome" in " ".join(section["missing"]), section["missing"]

    # ST.3b (#1479 audit): a nested heading's TEXT is never the parent's body, so a heading
    # followed only by an empty child heading carries no body and is not evidence. Content under
    # the child heading is still content under the parent, and the child stays citable alone.
    page.write_text("<main><h2>Outcome</h2><h3>Details</h3></main>", encoding="utf-8")
    section = resolve()
    assert section["status"] == "partial", section
    assert "Outcome" in " ".join(section["missing"]), section["missing"]
    assert not gen.body_covers(gen.document_headings(outputs, "doc-1"), "Outcome")
    page.write_text(
        "<main><h2>Outcome</h2><h3>Details</h3><p>Detail facts.</p></main>",
        encoding="utf-8",
    )
    section = resolve()
    assert section["status"] == "evidenced", section
    assert gen.body_covers(gen.document_headings(outputs, "doc-1"), "Details")
    page.write_text("<main><h3>Details</h3><p>Detail facts.</p></main>", encoding="utf-8")
    details_template = {"document_category": "project-brief", "sources": {"Details": [source]}}
    section = gen.resolve_section(
        "Details", details_template, "project-brief", subject, snapshot, outputs, {"pg": {"p1"}}
    )
    assert section["status"] == "evidenced", section
print("standards_pack: ST.1-ST.3 a citation needs its page and a body under the heading")
PY

# #1479 ST.4: the reconciliation names every dead citation it can see and is byte-identical at one
# pack. The real pack is audited twice; a fixture proves a dead page and an empty heading are each
# named, so a pack that happens to have no dead citation cannot pass this case vacuously.
python3 scripts/generate-standards.py --reconcile \
  --snapshot docs/design/data --outputs-dir docs/design/docs \
  --out "$tmp/reconcile1.json" >/dev/null
python3 scripts/generate-standards.py --reconcile \
  --snapshot docs/design/data --outputs-dir docs/design/docs \
  --out "$tmp/reconcile2.json" >/dev/null
cmp "$tmp/reconcile1.json" "$tmp/reconcile2.json"
python3 - "$tmp/reconcile-fixture" <<'PY'
import json
import subprocess
import sys
from pathlib import Path

root = Path(sys.argv[1])
data, docs = root / "data", root / "docs"
data.mkdir(parents=True)
docs.mkdir()
record = {
    "schema": "design-standards/v1",
    "git_sha": "a" * 40,
    "generated_at": "2026-12-04T00:00:00Z",
    "artefacts": [{
        "id": "std-x", "status": "evidenced",
        "sections": [
            {"heading": "Outcome", "status": "evidenced", "sources": [{
                "kind": "documents", "pointer": "/documents", "count": 1,
                "items": [{"id": "absent-doc"}],
            }]},
            {"heading": "Evidence", "status": "evidenced", "sources": [{
                "kind": "documents", "pointer": "/documents", "count": 1,
                "items": [{"id": "live-doc"}],
            }]},
        ],
    }],
}
(data / "standards.json").write_text(json.dumps(record), encoding="utf-8")
(data / "manifest.json").write_text(
    json.dumps({"git_sha": "a" * 40, "generated_at": "2026-12-04T00:00:00Z"}), encoding="utf-8"
)
# The live page ships but carries no body under its heading.
(docs / "output-live-doc.html").write_text(
    "<main><h2>Evidence</h2><p> </p></main>", encoding="utf-8"
)
outputs = [root / "one.json", root / "two.json"]
for out in outputs:
    subprocess.run(
        [sys.executable, "scripts/generate-standards.py", "--reconcile",
         "--snapshot", str(data), "--outputs-dir", str(docs), "--out", str(out)],
        check=True,
    )
assert outputs[0].read_bytes() == outputs[1].read_bytes(), "two runs at one pack must agree"
document = json.loads(outputs[0].read_text(encoding="utf-8"))
assert document["schema"] == "conveyor-standards-pack/v1", document
assert [row["document"] for row in document["absent_pages"]] == ["absent-doc"], document
assert [
    (row["artefact"], row["section"], row["heading"]) for row in document["missing_headings"]
] == [("std-x", "Evidence", "Evidence")], document
assert all(row["disposition"] for row in document["absent_pages"] + document["missing_headings"])
print("standards_pack: ST.4 the reconciliation names every dead citation and is byte-identical")
PY

echo "standards_pack: OK — the committed pack is a valid published record and register"

# @verify=DEC.4.2  the served record carries the decision artefacts after the design-pack
# publish. Deployment-gated: the default run is offline and the CI job never passes --live.
if [ "$live" = 1 ]; then
  base="${CONVEYOR_LIVE_BASE:-https://conveyor.nonagentic.ai}"
  curl -fsS --max-time 90 "$base/design/data/standards.json" >"$tmp/standards-live.json"
  python3 -I - "$tmp/standards-live.json" <<'PY'
import json
import sys
from pathlib import Path

record = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
decisions = [row for row in record.get("artefacts") or [] if row.get("category") == "decision"]
assert decisions, "the served record carries no decision artefact"
print(f"standards_pack: DEC.4.2 live record carries {len(decisions)} decision artefacts")
PY
else
  echo "standards_pack: DEC.4.2 live probe skipped (offline run; pass --live to probe)"
fi
