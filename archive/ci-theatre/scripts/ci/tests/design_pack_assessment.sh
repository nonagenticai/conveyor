#!/usr/bin/env bash
# design_pack_assessment.sh — the assessment producer's contract.
#
# @verify=DELIVTRUTH.1 tiers and flags come from the sources; a closed unit with no
#                        linked merged PR is merge-unproven, never inferred.
# @verify=DELIVTRUTH.2 an absent source is NOT MEASURED with its reason; the output is
#                        deterministic and carries no email.
# @verify=DELIVTRUTH.6 the served assessment and page are live (deployment-gated by the
#                        post-merge publish).
# @verify=RECSTATE.1 an index row with no page is counted and sampled, never hidden.
# @verify=RECSTATE.2 an absent index is NOT MEASURED with its reason, and the record output
#                        is deterministic.
# @verify=RECSTATE.7 the served output index names no page absent from the served manifest
#                        (deployment-gated by the post-merge publish).
set -euo pipefail

root="$(cd "$(dirname "$0")/../../.." && pwd)"
fixtures="$root/scripts/ci/tests/fixtures/design_pack_assessment"
tool="$root/scripts/ci/design-pack-assessment.py"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

python3 -I "$tool" --fixtures "$fixtures" --out "$tmp/a.json"
python3 -I "$tool" --fixtures "$fixtures" --out "$tmp/b.json"

if ! cmp -s "$tmp/a.json" "$tmp/b.json"; then
  echo "FAIL: two runs over the same fixtures are not byte-identical" >&2
  exit 1
fi
echo "ok   two fixture runs are byte-identical"

python3 -I - "$tmp/a.json" <<'PY'
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
failures = []


def check(condition, label):
    if condition:
        print(f"ok   {label}")
    else:
        failures.append(label)
        print(f"FAIL {label}")


check(data["schema"] == "design-pack-assessment/v1", "the schema is design-pack-assessment/v1")
check(data["generated_at"] == "2026-12-10T06:08:15Z", "the clock is the control snapshot clock")
check(data["tiers"]["merged"]["count"] == 1, "one closed unit links a merged PR")
check(data["tiers"]["merged"]["unproven"] == 1, "one closed unit is merge-unproven")
check(data["tiers"]["merged"]["sampled"] == 2, "the closed-unit sample is named")
check(data["tiers"]["merged"]["total"] == 10, "the closed-unit total is the API total")
check(data["tiers"]["active"]["count"] == 1, "one open unit is active")
check(data["tiers"]["claimed_only"]["count"] == 1, "one open unit is claimed-only")
check(data["tiers"]["blocked"]["count"] == 1, "one open unit is blocked")
check(
    data["tiers"]["verified"]["state"] == "not_measured"
    and "delivery.units" in (data["tiers"]["verified"]["reason"] or ""),
    "an empty delivery.units corpus is NOT MEASURED, never 0",
)
check(data["tiers"]["documented_only"]["count"] == 1, "one project has no observed evidence")
check(data["plan"]["baseline"] is False, "no schedule baseline is claimed")
check(data["plan"]["planned_rows"] == 0, "zero planned rows")
check(data["plan"]["schedule_baseline_rows"] == 1, "the schedule-baseline row count is named")
check(data["plan"]["dated_baselines"] == 0, "a baseline without dates is not a plan")
flag_ids = {flag["id"] for flag in data["flags"]}
for wanted in ("no_baseline", "closure_blind", "unit_disagreement"):
    check(wanted in flag_ids, f"the {wanted} flag is computed")
merged = next(unit for unit in data["units"] if unit["number"] == 4)
unproven = next(unit for unit in data["units"] if unit["number"] == 5)
check(merged["tier"] == "merged" and merged["prs"][0]["number"] == 40, "the merged unit cites its PR")
check(unproven["tier"] == "closed_unproven", "the unlinked closed unit is not called merged")
check(len(data["units"]) == 5, "every sampled open and closed unit is a row")
if failures:
    print(f"\ndesign_pack_assessment: FAILED ({len(failures)})")
    raise SystemExit(1)
print("ok   the fixture assessment carries every measured field")
PY

# @verify=KANBAN.1 the plan is the kanban model: every WBS node is counted, points sum the
# numeric job sizes, and the longest dependency chain and widest parallel layer are exact on
# a small project-key DAG.
kanbanpack="$tmp/kanbanpack"
mkdir -p "$kanbanpack/data"
cat > "$kanbanpack/data/msp.json" <<'JSON'
{
  "wbs_nodes": [
    {"id": "w1", "project_id": "p1", "status": "accepted", "job_size": 3},
    {"id": "w2", "project_id": "p1", "status": "in_progress", "job_size": 5},
    {"id": "w3", "project_id": "p2", "status": "accepted", "job_size": 2},
    {"id": "w4", "project_id": "p2", "status": "open", "job_size": 0},
    {"id": "w5", "project_id": "p3", "status": "open"}
  ],
  "dependencies": {
    "edges": [
      {"from": "S01", "to": "S00", "kind": "needs", "typed": true},
      {"from": "S02", "to": "S01", "kind": "needs", "typed": true},
      {"from": "S03", "to": "S01", "kind": "needs", "typed": true}
    ]
  }
}
JSON
python3 -I "$tool" --pack "$kanbanpack" --no-github --out "$tmp/kanban.json"
python3 -I - "$tmp/kanban.json" <<'PY'
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
kanban = data["plan"]["kanban"]
effort = kanban["effort"]
sequence = kanban["sequence"]
parallel = kanban["parallel"]
failures = []


def check(condition, label):
    if condition:
        print(f"ok   {label}")
    else:
        failures.append(label)
        print(f"FAIL {label}")


check(
    kanban["state"] == "measured"
    and effort["nodes"] == 5
    and effort["sized"] == 3
    and effort["unsized"] == 2,
    "KANBAN.1 five WBS nodes are counted, three carry a positive job size",
)
check(
    effort["points"] == 10 and effort["open_points"] == 5,
    "KANBAN.1 points sum every size; open points exclude accepted nodes",
)
check(
    sequence["edges"] == 3
    and sequence["chain_length"] == 2
    and sequence["chain"] == ["S02", "S01", "S00"]
    and sequence["projects"] == 4,
    "KANBAN.1 the longest dependency chain is exact over project keys",
)
check(
    parallel["width"] == 2 and parallel["depth"] == 3 and parallel["projects"] == 4,
    "KANBAN.1 the widest parallel layer and the layer count are exact",
)
plan_flag = next(flag["value"] for flag in data["flags"] if flag["id"] == "no_baseline")
check(
    plan_flag == "3 of 5 WBS nodes sized (10 pts) · longest chain 2 · widest layer 2",
    "KANBAN.1 the plan flag names the sized nodes, the points and the chain",
)
if failures:
    print(f"\ndesign_pack_assessment: FAILED ({len(failures)})")
    raise SystemExit(1)
print("ok   KANBAN.1 the kanban plan measures effort, sequence and parallel width")
PY

# @verify=KANBAN.1 one malformed edge is never dropped: sequence and parallel are NOT
# MEASURED with the malformed-edge count, never a fabricated zero.
malformededges="$tmp/malformededges"
mkdir -p "$malformededges/data"
cat > "$malformededges/data/msp.json" <<'JSON'
{
  "wbs_nodes": [{"id": "w1", "status": "accepted", "job_size": 2}],
  "dependencies": {
    "edges": [
      {"from": "S01", "to": "S00"},
      {"from": "S02"}
    ]
  }
}
JSON
python3 -I "$tool" --pack "$malformededges" --no-github --out "$tmp/malformed-edges.json"
python3 -I - "$tmp/malformed-edges.json" <<'PY'
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
sequence = data["plan"]["kanban"]["sequence"]
parallel = data["plan"]["kanban"]["parallel"]
if (
    sequence["state"] == "not_measured"
    and "1 malformed edge" in (sequence["reason"] or "")
    and "chain_length" not in sequence
    and parallel["state"] == "not_measured"
    and "1 malformed edge" in (parallel["reason"] or "")
    and "width" not in parallel
):
    print("ok   KANBAN.1 a malformed edge leaves chain and width NOT MEASURED with its count")
else:
    print(f"FAIL KANBAN.1 a malformed edge fabricates a measure: {sequence} {parallel}")
    raise SystemExit(1)
PY

# @verify=KANBAN.1 a non-dict WBS entry is counted as unreadable, never as a node or unsized.
malformednodes="$tmp/malformednodes"
mkdir -p "$malformednodes/data"
cat > "$malformednodes/data/msp.json" <<'JSON'
{
  "wbs_nodes": [
    {"id": "w1", "status": "accepted", "job_size": 3},
    {"id": "w2", "status": "open", "job_size": 5},
    "w3"
  ]
}
JSON
python3 -I "$tool" --pack "$malformednodes" --no-github --out "$tmp/malformed-nodes.json"
python3 -I - "$tmp/malformed-nodes.json" <<'PY'
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
effort = data["plan"]["kanban"]["effort"]
if (
    effort["state"] == "measured"
    and effort["nodes"] == 2
    and effort["sized"] == 2
    and effort["unsized"] == 0
    and effort["points"] == 8
    and effort["unreadable"] == 1
):
    print("ok   KANBAN.1 a non-dict WBS entry is unreadable and inflates no count")
else:
    print(f"FAIL KANBAN.1 a non-dict WBS entry is miscounted: {effort}")
    raise SystemExit(1)
PY

cyclepack="$tmp/cyclepack"
mkdir -p "$cyclepack/data"
cat > "$cyclepack/data/msp.json" <<'JSON'
{
  "wbs_nodes": [],
  "dependencies": {
    "edges": [
      {"from": "S01", "to": "S02", "kind": "needs", "typed": true},
      {"from": "S02", "to": "S01", "kind": "needs", "typed": true}
    ]
  }
}
JSON
python3 -I "$tool" --pack "$cyclepack" --no-github --out "$tmp/cycle.json"
python3 -I - "$tmp/cycle.json" <<'PY'
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
sequence = data["plan"]["kanban"]["sequence"]
parallel = data["plan"]["kanban"]["parallel"]
if (
    sequence["cycle"] is True
    and sequence["chain_length"] is None
    and parallel["cycle"] is True
    and parallel["width"] is None
):
    print("ok   KANBAN.1 a dependency cycle is recorded and no chain or width is invented")
else:
    print(f"FAIL KANBAN.1 a dependency cycle is not guarded: {sequence} {parallel}")
    raise SystemExit(1)
PY

mkdir -p "$tmp/empty"
python3 -I "$tool" --pack "$tmp/empty" --no-github --out "$tmp/skeleton.json"
python3 -I - "$tmp/skeleton.json" <<'PY'
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
failures = []


def check(condition, label):
    if condition:
        print(f"ok   {label}")
    else:
        failures.append(label)
        print(f"FAIL {label}")


check(data["schema"] == "design-pack-assessment/v1", "the skeleton carries the schema")
check(data["tiers"]["merged"]["state"] == "not_measured", "an absent GitHub read is NOT MEASURED")
check(data["tiers"]["verified"]["state"] == "not_measured", "an absent pack is NOT MEASURED")
check(
    data["tiers"]["merged"]["count"] is None,
    "a not-measured tier carries no invented 0",
)
# @verify=KANBAN.2 an absent msp is NOT MEASURED with its reason, and the plan flag is
# information, never bad.
check(
    data["plan"]["kanban"]["state"] == "not_measured"
    and "msp" in (data["plan"]["kanban"]["reason"] or ""),
    "KANBAN.2 an absent msp leaves the kanban plan NOT MEASURED with its reason",
)
check(
    any(
        flag["id"] == "no_baseline"
        and flag["tone"] == "info"
        and flag["label"] == "Plan model (kanban)"
        and flag["value"].startswith("NOT MEASURED")
        for flag in data["flags"]
    ),
    "KANBAN.2 the plan flag is info and says NOT MEASURED with the reason",
)
check(data["units"] == [], "the skeleton invents no unit rows")
if failures:
    print(f"\ndesign_pack_assessment: FAILED ({len(failures)})")
    raise SystemExit(1)
print("ok   the skeleton is honest about every absent source")
PY

python3 -I "$tool" --self-test

# #2372: the record's coverage is measured from the materialised pack. The fixture pack carries
# three indexes with one missing page each, so the dead count and its sample are exact.
recordpack="$tmp/recordpack"
mkdir -p "$recordpack/data" "$recordpack/docs/standards"
cat > "$recordpack/data/manifest.json" <<'JSON'
{"schema":"design-snapshot/v1","generated_at":"2026-12-11T21:03:38Z","files":[]}
JSON
cat > "$recordpack/data/standards.json" <<'JSON'
{"artefacts":[
 {"id":"std-a","status":"evidenced","subject":{"project_key":"p1"},"document":{"path":"docs/standards/a.html"}}
]}
JSON
printf '<html><body>alpha</body></html>\n' > "$recordpack/docs/standards/a.html"
cat > "$recordpack/docs/outputs.js" <<'JS'
window.CONVEYOR_OUTPUTS = {
  "generated_at": "2026-12-12T06:48:00Z",
  "outputs": [
    {"path": "docs/output-1.html", "title": "Waiver — S12"},
    {"path": "docs/output-2.html", "title": "Waiver — S12"},
    {"path": "docs/output-3.html", "title": "Statement — T5"}
  ]
};
JS
printf '<html><body>alpha</body></html>\n' > "$recordpack/docs/output-1.html"
cat > "$recordpack/docs/documents.js" <<'JS'
window.CONVEYOR_DOCUMENTS = {
  "schema": "design-docs/v1",
  "documents": [{"path": "docs/README.html", "title": "readme", "section": "Root"}]
};
JS
printf '<html><body>readme</body></html>\n' > "$recordpack/docs/README.html"
cat > "$recordpack/data/architecture.json" <<'JSON'
{"artifacts":[{"id":"a1"},{"id":"a2"}]}
JSON

python3 -I "$tool" --pack "$recordpack" --no-github --out "$tmp/record-a.json"
python3 -I "$tool" --pack "$recordpack" --no-github --out "$tmp/record-b.json"
if ! cmp -s "$tmp/record-a.json" "$tmp/record-b.json"; then
  echo "FAIL: RECSTATE.2 two record runs over the same pack are not byte-identical" >&2
  exit 1
fi
echo "ok   RECSTATE.2 two record runs are byte-identical"
python3 -I - "$tmp/record-a.json" <<'PY'
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
record = data.get("record") or {}
failures = []


def check(condition, label):
    if condition:
        print(f"ok   {label}")
    else:
        failures.append(label)
        print(f"FAIL {label}")


families = {family["id"]: family for family in record.get("families") or []}
check(record.get("schema") == "design-record/v1", "the record section carries its schema")
check(
    families.get("standards", {}).get("record") == 1
    and families.get("standards", {}).get("pages") == 1
    and families.get("standards", {}).get("dead") == 0,
    "RECSTATE.1 the standards family counts record 1, pages 1 and dead 0",
)
check(
    families.get("outputs", {}).get("record") == 3
    and families.get("outputs", {}).get("pages") == 1
    and families.get("outputs", {}).get("dead") == 2,
    "RECSTATE.1 the outputs family counts record 3, pages 1 and dead 2",
)
check(
    record.get("dead_links", {}).get("count") == 2,
    "RECSTATE.1 both dead rows are counted across the families",
)
check(
    any("docs/output-2.html" == path for path in record.get("dead_links", {}).get("sample") or []),
    "RECSTATE.1 the dead sample names the missing output page",
)
check(
    families.get("documents", {}).get("state") == "measured"
    and families.get("documents", {}).get("dead") == 0,
    "RECSTATE.1 a reachable tracked document is not reported dead",
)
totals = {total["id"]: total for total in record.get("totals") or []}
check(totals.get("architecture", {}).get("count") == 2, "a record-only total is measured from its data file")
flag_ids = {flag["id"] for flag in data.get("flags") or []}
check("record_dead_links" in flag_ids, "RECSTATE.1 the drift is a named flag")
if failures:
    print(f"\ndesign_pack_assessment: FAILED ({len(failures)})")
    raise SystemExit(1)
print("ok   RECSTATE.1 the record section counts every dead row and samples it")
PY

emptyrecord="$tmp/emptyrecord"
mkdir -p "$emptyrecord/data"
cat > "$emptyrecord/data/standards.json" <<'JSON'
{"artefacts":[{"id":"std-a","status":"evidenced","document":{"path":"docs/standards/a.html"}}]}
JSON
python3 -I "$tool" --pack "$emptyrecord" --no-github --out "$tmp/record-empty.json"
python3 -I - "$tmp/record-empty.json" <<'PY'
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
record = data.get("record") or {}
families = {family["id"]: family for family in record.get("families") or []}
failures = []


def check(condition, label):
    if condition:
        print(f"ok   {label}")
    else:
        failures.append(label)
        print(f"FAIL {label}")


documents = families.get("documents", {})
check(
    documents.get("state") == "not_measured" and "documents.js" in (documents.get("reason") or ""),
    "RECSTATE.2 an absent documents index is NOT MEASURED with its reason",
)
outputs = families.get("outputs", {})
check(
    outputs.get("state") == "not_measured" and outputs.get("record") is None,
    "RECSTATE.2 an absent outputs index carries no invented zero",
)
if failures:
    print(f"\ndesign_pack_assessment: FAILED ({len(failures)})")
    raise SystemExit(1)
print("ok   RECSTATE.2 absent indexes are NOT MEASURED with their reasons")
PY

if grep -Eq '[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}' "$tmp/a.json"; then
  echo "FAIL: the assessment carries an email address" >&2
  exit 1
fi
echo "ok   the assessment carries no email address"

# @verify=BUILDSTATE.5 the served assessment carries the record the landing band states, and the
# sampled output and standards pages resolve; the landing half is the browser check under the lease.
# The live half is deployment-gated: run it after the post-merge design-pack publish with
# CONVEYOR_LIVE_BASE=https://conveyor.nonagentic.ai. Unset, the tag is bound and the check
# states why it did not reach the live site — the same pattern as portfolio_membership.sh.
if [ -n "${CONVEYOR_LIVE_BASE:-}" ]; then
  python3 -I - "$CONVEYOR_LIVE_BASE" <<'PY'
import json
import sys
import urllib.parse
import urllib.request

base = sys.argv[1].rstrip("/")
# Cloudflare refuses the default Python-urllib agent (measured 2026-12-12: 403 on the data
# files); a named browser-scale agent is the same door the page itself uses.
HEADERS = {
    "User-Agent": (
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 "
        "(KHTML, like Gecko) Chrome/131.0 Safari/537.36 conveyor-live-check/1.0"
    )
}


def fetch(path, timeout=60):
    request = urllib.request.Request(base + path, headers=HEADERS)
    with urllib.request.urlopen(request, timeout=timeout) as response:
        return response.status, response.read()


status, body = fetch("/design/data/assessment.json", timeout=20)
data = json.loads(body)
assert data.get("schema") == "design-pack-assessment/v1", data.get("schema")
assert data.get("generated_at"), "the served assessment carries no generated_at"
assert isinstance(data.get("tiers"), dict) and data["tiers"], "the served assessment carries no tiers"
assert isinstance(data.get("plan"), dict), "the served assessment carries no plan block"
# @verify=KANBAN.4 the served assessment carries the kanban plan the landing states: effort,
# sequence and parallel measures present together (the served-landing half is the browser run).
kanban = data["plan"].get("kanban") or {}
assert isinstance(kanban.get("effort"), dict) and kanban["effort"].get("nodes") is not None, (
    "the served assessment carries no plan.kanban.effort: " + repr(sorted(kanban))
)
assert kanban.get("sequence") is not None and kanban.get("parallel") is not None, (
    "the served assessment carries no plan.kanban.sequence/parallel: " + repr(sorted(kanban))
)
record = data.get("record") or {}
served_families = {
    family.get("id") for family in record.get("families") or [] if isinstance(family, dict)
}
assert {"standards", "outputs", "documents"} <= served_families, (
    "the served assessment carries no record.families: " + repr(sorted(served_families))
)
status, _ = fetch("/design/data/programme.json", timeout=20)
assert status == 200, status


def served_assignment(path, marker):
    _, body = fetch(path)
    text = body.decode("utf-8")
    at = text.find(marker)
    assert at >= 0, f"{path} carries no {marker} assignment"
    equals = text.find("=", at)
    body = text[equals + 1 :].strip()
    end = body.rfind(";")
    if end >= 0:
        body = body[:end]
    return json.loads(body)


def norm(value):
    text = str(value or "").replace("\\", "/")
    changed = True
    while changed:
        changed = False
        for prefix in ("../", "./"):
            if text.startswith(prefix):
                text = text[len(prefix) :]
                changed = True
    return text


def probe(path):
    """The status one served page returns, through the same door the reader uses."""
    status, _ = fetch("/design/" + urllib.parse.quote(path), timeout=30)
    return status


outputs = served_assignment("/design/docs/outputs.js", "window.CONVEYOR_OUTPUTS")
rows = [
    norm(entry.get("path"))
    for entry in outputs.get("outputs") or []
    if (entry or {}).get("path")
]
assert rows, "the served outputs index carries no rows"
# #2372 review (2026-12-12): the package manifest is a snapshot BUNDLE index, not the served
# page set — output pages written outside the bundle are served without an entry. Measured that
# day: every one of the 49 rows the manifest did not list returned 200. So reachability is
# probed with HTTP, and the manifest is reported as coverage, never asserted as a page set.
stride = max(1, len(rows) // 10)
sample = rows[::stride][:10]
sampled_status = [(path, probe(path)) for path in sample]
unreachable = [item for item in sampled_status if item[1] != 200]
assert not unreachable, f"sampled served output rows that do not resolve: {unreachable[:5]}"
print(f"ok   RECSTATE.7 {len(sample)} sampled served output row(s) resolve")

# The owner's artefact question, measured the same way: a deterministic sample of the served
# standards record's pages must resolve.
_, standards_body = fetch("/design/data/standards.json")
standards = json.loads(standards_body)
artefact_paths = [
    norm((artefact.get("document") or {}).get("path"))
    for artefact in standards.get("artefacts") or []
    if isinstance(artefact, dict)
]
artefact_paths = [path for path in artefact_paths if path]
assert artefact_paths, "the served standards record names no artefact page"
s_stride = max(1, len(artefact_paths) // 3)
s_sample = artefact_paths[::s_stride][:3]
s_status = [(path, probe(path)) for path in s_sample]
s_unreachable = [item for item in s_status if item[1] != 200]
assert not s_unreachable, f"sampled standards pages that do not resolve: {s_unreachable[:5]}"
print(f"ok   RECSTATE.7 {len(s_sample)} sampled standards page(s) resolve")

_, manifest_body = fetch("/design/data/manifest.json")
manifest = json.loads(manifest_body)
listed = {
    norm(file if isinstance(file, str) else (file or {}).get("path"))
    for file in manifest.get("files") or []
}
covered = sum(1 for path in rows if path in listed)
print(
    f"ok   RECSTATE.7 the package manifest lists {covered} of {len(rows)} indexed output "
    "row(s) (coverage, not reachability)"
)
print(
    "ok   RECSTATE.7 the served assessment carries record.families: "
    + ", ".join(sorted(served_families))
)
print("ok   the served assessment, data path and sampled pages are live")
PY
else
  echo "deployment-gated: @verify=DELIVTRUTH.6 @verify=RECSTATE.7 — CONVEYOR_LIVE_BASE is unset; run after the publish"
fi

echo "design_pack_assessment: OK"
