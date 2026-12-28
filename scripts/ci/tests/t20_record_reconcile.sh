#!/usr/bin/env bash
# conveyor#3192 — T20 record reconciliation: the plan's migration line and §8/§12, the stale
# model-manifest wording in the pack, the seed T20 issue list and T20→B7 benefit link, and the
# live read-back.
#
#   @verify=T20REC.1 — the plan header records 0119/0121/0122 applied (ledger rows present) and
#                      §8 reads all seven units delivered with their issue, PR, merged commit and
#                      date, agreeing with evidence.md and the WBS registers; no claimed/sequenced
#                      wording remains.
#   @verify=T20REC.2 — the plan §12 and the pack records cite the existing docs/architecture/t20/
#                      manifest and the seven live approved rows; no stale no-live-row/to-create/
#                      absent manifest wording remains; t20_model_source.sh asserts the manifest
#                      and exits 0.
#   @verify=T20REC.3 — the seed T20 meta.issues names #1070 and the seven delivered unit issues
#                      (all resolving in the snapshot issue_registry); seed/programme-definition
#                      carries the T20→B7 benefit link once with the msp-profile §3 fields;
#                      msp-profile §2/§3 state the link is recorded; t20_delivery.sh exits 0.
#   @verify=T20REC.4 — the live read-back shows the T20 row's meta.issues names the seven unit
#                      issues and the T20→B7 benefit_link exists once; no snapshot is hand-edited
#                      to record the result.
#
# Offline: reads the committed plan, pack, seed, manifest and live read-back receipts. No network,
# database, browser or cargo runs here. T20REC.4 reads the live record through
# `scripts/programme-record.py` when CONVEYOR_SSH_KEY and CONVEYOR_HOST are set, and otherwise
# verifies the committed captures under docs/evidence/t20/record-reconcile/live/.
#
# Usage: bash scripts/ci/tests/t20_record_reconcile.sh [T20REC.1|T20REC.2|T20REC.3|T20REC.4]
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

only="${1:-}"
fail=0
ok() { echo "ok: $*"; }
bad() { echo "FAIL: $*"; fail=1; }

# ── T20REC.1 — the plan header and §8 read delivered ────────────────────────────────────────
rec1() {
  local out
  if out="$(python3 -I - <<'PY' 2>&1
import pathlib
import re

plan = pathlib.Path("docs/plans/T20-org-charts-and-chain-of-command.md").read_text(encoding="utf-8")
header = plan.split("\n## 1.", 1)[0]

assert "Migrations applied:" in header, "plan header has no migration line"
mig = header[header.index("Migrations applied:"):]
for token in ("`0119`", "`0121`", "`0122`"):
    assert token in mig, f"plan header migration line lacks {token}"
assert "reserved" not in mig.lower(), "plan header still calls a migration reserved"

assert "## 8. Build order" in plan, "plan has no §8"
sec8 = plan.split("## 8. Build order", 1)[1].split("\n## 9.", 1)[0]
units = [
    ("U1", "1130", "1133", "83651b379", "2026-12-01"),
    ("U2", "1136", "1164", "793e7c9e4", "2026-12-01"),
    ("U3", "1141", "1150", "20262412a", "2026-12-01"),
    ("U4", "1169", "1294", "04bb6f531", "2026-12-02"),
    ("U5", "1182", "1323", "577580027", "2026-12-03"),
    ("U6", "1183", "1353", "c9f052929", "2026-12-03"),
    ("U7", "1194", "1309", "86adde91bf", "2026-12-02"),
]
lines = sec8.splitlines()
for unit, issue, pr, sha, date in units:
    line = next((l for l in lines if f"**{unit}**" in l), None)
    assert line is not None, f"plan §8 has no {unit} line"
    for token in (f"#{issue}", f"PR #{pr}", f"`{sha}`", date):
        assert token in line, f"plan §8 {unit} line lacks {token}: {line!r}"
assert "claimed and in progress" not in sec8.lower(), "plan §8 still says claimed and in progress"
assert "claimed" not in sec8.lower(), "plan §8 still says claimed"
assert "sequenc" not in sec8.lower(), "plan §8 still carries the old sequencing wording"

evidence = pathlib.Path("docs/plans/T20/evidence.md").read_text(encoding="utf-8")
unit_evidence = evidence.split("## Unit evidence", 1)[1].split("## Migration evidence", 1)[0]
for unit, issue, pr, sha, _date in units:
    row = next((l for l in unit_evidence.splitlines() if f"| **{unit}** |" in l), None)
    assert row is not None, f"evidence.md Unit evidence has no {unit} row"
    for token in (f"#{issue}", f"PR #{pr}", f"`{sha}`"):
        assert token in row, f"evidence.md {unit} row lacks {token}"

wbs = pathlib.Path("docs/plans/T20/project-wbs-baseline-registers.md").read_text(encoding="utf-8")
assert "Unit state (measured)." in wbs, "WBS registers have no unit-state entry"
wbs_block = wbs.split("Unit state (measured).", 1)[1][:1200]
for unit, issue, pr, _sha, date in units:
    assert f"#{issue}" in wbs_block, f"WBS registers lack {unit} issue #{issue}"
    assert f"PR #{pr}" in wbs_block, f"WBS registers lack {unit} PR #{pr}"
    assert date in wbs_block, f"WBS registers lack {unit} date {date}"

migrate = pathlib.Path("crates/store/src/migrate.rs").read_text(encoding="utf-8")
for row in ('(119, "organisation position"', '(121, "organisation raci"', '(122, "collaboration"'):
    assert row in migrate, f"crates/store/src/migrate.rs lacks ledger row {row}"
for rel in (
    "migrations/0119_organisation_position.sql",
    "migrations/0121_organisation_raci.sql",
    "migrations/0122_collaboration.sql",
):
    assert pathlib.Path(rel).is_file(), f"{rel} is missing"
PY
)"; then
    ok "T20REC.1 plan header records 0119/0121/0122 applied and §8 reads all seven units delivered (issue, PR, commit, date) in agreement with evidence.md, the WBS registers and the migration ledger"
  else
    printf '%s\n' "$out"
    bad "T20REC.1 plan header/§8 reconciliation"
  fi
}

# ── T20REC.2 — stale model-manifest wording corrected ───────────────────────────────────────
rec2() {
  local out
  if out="$(python3 -I - <<'PY' 2>&1
import json
import pathlib
import subprocess

manifest_rel = "docs/architecture/t20/manifest.json"
manifest_path = pathlib.Path(manifest_rel)
assert manifest_path.is_file(), f"{manifest_rel} is missing"
manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
assert manifest.get("schema") == "model-artefacts/v1", manifest.get("schema")
assert manifest.get("project_key") == "T20", manifest.get("project_key")
assert manifest.get("project_id") == "01a249bc-6380-7de8-bf09-8367397aa880", manifest.get("project_id")
for rel in (
    "models/a_psa.archimate.json",
    "models/b_hld.archimate.json",
    "artefacts/solution_concept.json",
    "artefacts/business_capability_map.json",
):
    assert (pathlib.Path("docs/architecture/t20") / rel).is_file(), f"docs/architecture/t20/{rel} is missing"

plan = pathlib.Path("docs/plans/T20-org-charts-and-chain-of-command.md").read_text(encoding="utf-8")
assert "## 12. Model source" in plan, "plan has no §12"
sec12 = plan.split("## 12. Model source", 1)[1].split("\n## 13.", 1)[0]
for token in (manifest_rel, "01a249bc-6380-7de8-bf09-8367397aa880", "76 projects", "seven live approved rows"):
    assert token in sec12, f"plan §12 lacks {token}"
for phrase in ("does not exist", "52 projects and none is T20", "no `docs/architecture/t20/` manifest", "to create"):
    assert phrase not in sec12.lower(), f"plan §12 still carries stale wording: {phrase}"

evidence = pathlib.Path("docs/plans/T20/evidence.md").read_text(encoding="utf-8")
assert "## Model-manifest evidence" in evidence, "evidence.md has no Model-manifest evidence section"
manifest_ev = evidence.split("## Model-manifest evidence", 1)[1].split("\n## Gate evidence", 1)[0]
for token in (
    "docs/architecture/t20/",
    "manifest.json",
    "model-artefacts/v1",
    "project_key",
    "01a249bc-6380-7de8-bf09-8367397aa880",
    "seven approved",
    "01a25c4c-6bc8-726a-97b5-b61a04d6fee3",
    "01a25c4f-b1ca-7c89-9b89-19137b4afb59",
):
    assert token in manifest_ev, f"evidence.md Model-manifest evidence lacks {token}"
for phrase in ("no typed `architecture_artifact` rows exist for T20", "there is no `docs/architecture/t20/` manifest",
               "`docs/architecture/t20/` is absent", "**to create**", "to create"):
    assert phrase not in manifest_ev, f"evidence.md Model-manifest evidence still carries: {phrase}"

register = pathlib.Path("docs/plans/T20/artifact-register.md").read_text(encoding="utf-8")
a5 = next((l for l in register.splitlines() if l.startswith("| T20-A5 |")), None)
assert a5 is not None, "artifact-register has no T20-A5 row"
assert manifest_rel in a5 and "01a249bc-6380-7de8-bf09-8367397aa880" in a5, "artifact-register T20-A5 does not cite the manifest"
assert "to create" not in a5.lower(), "artifact-register T20-A5 still says to create"
coverage = next((l for l in register.splitlines() if l.startswith("| architecture-artifact |")), None)
assert coverage is not None, "artifact-register has no architecture-artifact coverage row"
for token in (manifest_rel, "01a249bc-6380-7de8-bf09-8367397aa880", "seven approved"):
    assert token in coverage, f"artifact-register coverage row lacks {token}"
for phrase in ("to create", "no typed `architecture_artifact` rows exist for", "no `docs/architecture/t20/` manifest",
               "live project row does not exist"):
    assert phrase not in coverage.lower(), f"artifact-register coverage row still carries: {phrase}"

closure = pathlib.Path("docs/plans/T20/closure-review.md").read_text(encoding="utf-8")
closure_a5 = next((l for l in closure.splitlines() if l.startswith("| T20-A5 |")), None)
assert closure_a5 is not None, "closure-review has no T20-A5 row"
assert manifest_rel in closure_a5 and "seven live approved" in closure_a5, "closure-review T20-A5 does not cite the manifest and live rows"
for phrase in ("no manifest asserted", "until plan §12's inventory names T20"):
    assert phrase not in closure_a5.lower(), f"closure-review T20-A5 still carries: {phrase}"

compliance = pathlib.Path("docs/plans/T20/compliance-review.md").read_text(encoding="utf-8")
assert manifest_rel in compliance, "compliance-review does not cite the manifest"
compliance_flat = " ".join(compliance.split())
for token in ("seven live approved rows", "01a249bc-6380-7de8-bf09-8367397aa880"):
    assert token in compliance_flat, f"compliance-review lacks {token}"
for phrase in ("stays deferred", "until `scripts/model-artefacts.py --inventory`"):
    assert phrase not in compliance_flat, f"compliance-review still carries: {phrase}"

brief = pathlib.Path("docs/plans/T20/project-brief.md").read_text(encoding="utf-8")
brief_flat = " ".join(brief.split())
assert manifest_rel in brief_flat, "project-brief does not cite the manifest"
assert "01a249bc-6380-7de8-bf09-8367397aa880" in brief_flat, "project-brief lacks the live project id"
for phrase in ("manifest are to record", "manifest is to record", "`docs/architecture/t20/` manifest are to"):
    assert phrase not in brief_flat.lower(), f"project-brief still carries: {phrase}"

bdd = pathlib.Path("docs/plans/T20/bdd-pack.md").read_text(encoding="utf-8")
u64 = bdd.split("@verify=T20-U6.4", 1)[1].split("```", 1)[0]
for token in (manifest_rel, "01a249bc-6380-7de8-bf09-8367397aa880", "seven live approved rows"):
    assert token in u64, f"bdd-pack U6.4 scenario lacks {token}"
assert "no manifest is asserted" not in u64.lower(), "bdd-pack U6.4 still says no manifest is asserted"
u64_verify = next((l for l in bdd.splitlines() if l.startswith("| T20-U6.4 |")), None)
assert u64_verify is not None, "bdd-pack has no T20-U6.4 verify row"
assert manifest_rel in u64_verify and "seven live approved rows" in u64_verify, "bdd-pack T20-U6.4 verify row does not cite the manifest"
u64_dod = next((l for l in bdd.splitlines() if l.startswith("| Model-source check (`T20-U6.4`) |")), None)
assert u64_dod is not None, "bdd-pack has no T20-U6.4 DoD row"
assert manifest_rel in u64_dod and "seven live approved rows" in u64_dod, "bdd-pack T20-U6.4 DoD row does not cite the manifest"
for phrase in ("typed rows and manifest to create", "manifest to create"):
    assert phrase not in bdd.lower(), f"bdd-pack still carries: {phrase}"

pack_files = [
    "docs/plans/T20-org-charts-and-chain-of-command.md",
    "docs/plans/T20/evidence.md",
    "docs/plans/T20/artifact-register.md",
    "docs/plans/T20/closure-review.md",
    "docs/plans/T20/compliance-review.md",
    "docs/plans/T20/project-brief.md",
    "docs/plans/T20/bdd-pack.md",
]
for rel in pack_files:
    flat = " ".join(pathlib.Path(rel).read_text(encoding="utf-8").split()).lower()
    for phrase in ("live project row does not exist", "52 projects and none is t20",
                   "no `docs/architecture/t20/` manifest"):
        assert phrase not in flat, f"{rel} still carries stale wording: {phrase}"

script = pathlib.Path("scripts/ci/tests/t20_model_source.sh").read_text(encoding="utf-8")
for token in (manifest_rel, "project_key", "project_id", "01a249bc-6380-7de8-bf09-8367397aa880"):
    assert token in script, f"t20_model_source.sh does not assert {token}"
if "the live programme carries no T20 row" in script or "absent at HEAD" in script:
    raise AssertionError("t20_model_source.sh still carries the stale header wording")
proc = subprocess.run(["bash", "scripts/ci/tests/t20_model_source.sh"], capture_output=True, text=True)
assert proc.returncode == 0, f"t20_model_source.sh exited {proc.returncode}: {proc.stderr.strip()}"
PY
)"; then
    ok "T20REC.2 the plan §12 and pack record the existing docs/architecture/t20/ manifest (project_key T20, project_id 01a249bc-6380-7de8-bf09-8367397aa880) and seven live approved rows; no stale to-create/absent wording; t20_model_source.sh exits 0"
  else
    printf '%s\n' "$out"
    bad "T20REC.2 model-manifest wording"
  fi
}

# ── T20REC.3 — seed issue list and the T20→B7 benefit link recorded ─────────────────────────
rec3() {
  local out
  if out="$(python3 -I - <<'PY' 2>&1
import json
import pathlib
import re
import subprocess

seed = json.loads(pathlib.Path("seed/programme.json").read_text(encoding="utf-8"))
t20 = next((p for p in seed.get("projects", []) if p.get("key") == "T20"), None)
assert t20 is not None, "seed/programme.json has no T20 project"
issues = t20.get("meta", {}).get("issues")
want = [1070, 1130, 1136, 1141, 1169, 1182, 1183, 1194]
assert isinstance(issues, list), f"T20 meta.issues is not a list: {issues!r}"
assert sorted(issues) == sorted(want), f"T20 meta.issues is {issues!r}, expected {want!r}"
assert len(issues) == len(set(issues)), "T20 meta.issues carries a duplicate"

programme_path = pathlib.Path("docs/design/data/programme.json")
if programme_path.is_file():
    programme_doc = json.loads(programme_path.read_text(encoding="utf-8"))
    embedded = programme_doc.get("issue_registry") if isinstance(programme_doc, dict) else {}
    known = {i.get("number") for i in (embedded.get("issues") or []) if isinstance(i, dict)}
    missing = [n for n in want if n not in known]
    assert not missing, f"issues not resolving in the snapshot issue_registry: {missing}"

definition = json.loads(pathlib.Path("seed/programme-definition.json").read_text(encoding="utf-8"))
links = definition.get("links", [])
msp = pathlib.Path("docs/plans/T20/msp-profile.md").read_text(encoding="utf-8")
assert "## 3. Benefits map" in msp, "msp-profile has no §3"
sec3 = msp.split("## 3. Benefits map", 1)[1].split("\n## 4.", 1)[0]
sec2 = msp.split("## 2. Benefit profile B7", 1)[1].split("\n## 3.", 1)[0]
fields = dict(re.findall(r"^\| ([a-z_]+) \| (.+?) \|$", sec3, re.M))
for key in ("output_ref", "capability_ref", "operational_outcome", "benefit", "strategic_objective"):
    assert key in fields, f"msp-profile §3 lacks the {key} row"


def norm(value: str) -> str:
    return value.strip().replace("`", "").replace("→", "->")


expected = {key: norm(fields[key]) for key in fields}
assert expected["benefit"] == "B7", expected["benefit"]

matches = [l for l in links if norm(str(l.get("output_ref", ""))) == expected["output_ref"]]
assert len(matches) == 1, f"seed carries {len(matches)} links with output_ref {expected['output_ref']!r}"
row = matches[0]
assert row.get("benefit") == "B7", row
assert row.get("kind") == "benefit", row
for key in ("capability_ref", "operational_outcome", "strategic_objective"):
    assert norm(str(row.get(key, ""))) == expected[key], f"seed link {key} is {row.get(key)!r}, expected {expected[key]!r}"

b7_links = [l for l in links if l.get("benefit") == "B7"]
assert len(b7_links) == 3, f"expected three B7 links (T19, T19F, T20), found {len(b7_links)}"
outputs = {l.get("output_ref") for l in b7_links}
assert "T19 decision forums" in outputs and "T19F forum governance" in outputs, outputs

assert "to record" not in sec2.lower(), "msp-profile §2 still says the T20→B7 link is to record"
assert "to record" not in sec3.lower(), "msp-profile §3 still says the T20→B7 link is to record"
assert "recorded" in sec2.lower() and "recorded" in sec3.lower(), "msp-profile §2/§3 do not state the link is recorded"

proc = subprocess.run(["bash", "scripts/ci/tests/t20_delivery.sh"], capture_output=True, text=True)
assert proc.returncode == 0, f"t20_delivery.sh exited {proc.returncode}: {proc.stderr.strip() or proc.stdout[-400:]}"
PY
)"; then
    ok "T20REC.3 seed T20 meta.issues names #1070 and #1130/#1136/#1141/#1169/#1182/#1183/#1194 (all resolving); seed/programme-definition carries the T20→B7 link once with the msp-profile §3 fields; msp-profile states recorded; t20_delivery.sh exits 0"
  else
    printf '%s\n' "$out"
    bad "T20REC.3 seed issue list and T20→B7 link"
  fi
}

# ── T20REC.4 — the live record reads back the reconciled issues and link ───────────────────
rec4() {
  local out
  IFS= read -r -d '' PY_SCRIPT <<'PY' || true
import json
import os
import pathlib
import re
import subprocess

PROJECT_ID = "01a249bc-6380-7de8-bf09-8367397aa880"
PROGRAMME_ID = "01a1d039-0d24-7d16-ae52-4841e96ccfac"
B7_ID = "01a20c80-c0c3-7788-9cc2-bb18a102a2f7"
WBS_ID = "01a26f28-ed8e-7c0e-a1d3-5f958eeecd58"
LINK_ID = "01a297a1-0b10-7bd8-8fc6-832ec75682c4"
UNIT_ISSUES = {1130, 1136, 1141, 1169, 1182, 1183, 1194}
EV = pathlib.Path("docs/evidence/t20/record-reconcile/live")


def live(action: str, payload: dict):
    proc = subprocess.run(
        ["python3", "scripts/programme-record.py", "--check", "--quiet",
         "--action", action, "--input", json.dumps(payload)],
        capture_output=True, text=True,
    )
    if proc.returncode != 0:
        raise AssertionError(f"live {action} exited {proc.returncode}: {proc.stderr.strip() or proc.stdout[:200]}")
    return json.loads(proc.stdout)


if os.environ.get("CONVEYOR_SSH_KEY") and os.environ.get("CONVEYOR_HOST"):
    project = live("projects.get", {"id": PROJECT_ID})
    links = live("benefits.link_list", {"programme_id": PROGRAMME_ID})
    wbs = live("wbs.list", {"project_id": PROJECT_ID})
else:
    for name in (
        "journal.md", "deployed-git-sha.txt",
        "before-projects-get.json", "before-benefit-links.json",
        "after-projects-get.json", "after-benefit-links.json", "wbs-list.json",
        "01-projects-update-input.json", "01-projects-update.txt",
        "02-benefits-link-input.json", "02-benefits-link.txt",
    ):
        path = EV / name
        assert path.is_file() and path.stat().st_size > 0, f"missing live evidence receipt {path}"
    project = json.loads((EV / "after-projects-get.json").read_text(encoding="utf-8"))
    links = json.loads((EV / "after-benefit-links.json").read_text(encoding="utf-8"))
    wbs = json.loads((EV / "wbs-list.json").read_text(encoding="utf-8"))

    deployed = (EV / "deployed-git-sha.txt").read_text(encoding="utf-8").strip()
    assert deployed == "ae6c9ae6f5c7578a2adb97c3ff9ebd357b03ff42", deployed
    update_txt = (EV / "01-projects-update.txt").read_text(encoding="utf-8")
    assert "== write: projects.update ==" in update_txt and "== read-back: projects.get ==" in update_txt
    link_txt = (EV / "02-benefits-link.txt").read_text(encoding="utf-8")
    assert "== write: benefits.link ==" in link_txt and "== read-back: benefits.link_list ==" in link_txt

row = project.get("project") if isinstance(project, dict) and "project" in project else project
assert row.get("id") == PROJECT_ID, row.get("id")
assert row.get("key") == "T20", row.get("key")
meta = row.get("meta") or {}
issues = meta.get("issues")
assert isinstance(issues, list), f"live T20 meta.issues is not a list: {issues!r}"
assert len(issues) == len(set(issues)), "live T20 meta.issues has a duplicate"
assert UNIT_ISSUES <= set(issues), f"live T20 meta.issues lacks unit issues: {sorted(UNIT_ISSUES - set(issues))}"
assert 1070 in issues, "live T20 meta.issues no longer names #1070"
assert meta.get("plan") == "docs/plans/T20-org-charts-and-chain-of-command.md"
assert meta.get("tranche") == 10 and meta.get("adm_phase") == "G"
assert int(row.get("version") or 0) >= 4, f"live T20 row version is {row.get('version')!r}, expected >= 4"

nodes = wbs.get("items") or wbs.get("nodes") or []
node = next((n for n in nodes if isinstance(n, dict) and n.get("id") == WBS_ID), None)
assert node is not None, f"live T20 WBS list has no node {WBS_ID}"
assert node.get("project_id") == PROJECT_ID, node

items = links.get("items") or []
b7_links = [l for l in items if isinstance(l, dict) and l.get("benefit_id") == B7_ID]
t20_b7 = [l for l in b7_links if l.get("output_ref") == WBS_ID]
assert len(t20_b7) == 1, f"expected exactly one T20→B7 benefit_link, found {len(t20_b7)}"
edge = t20_b7[0]
assert edge.get("id") == LINK_ID, edge.get("id")
assert edge.get("kind") == "benefit", edge.get("kind")
assert edge.get("programme_id") == PROGRAMME_ID

msp = pathlib.Path("docs/plans/T20/msp-profile.md").read_text(encoding="utf-8")
sec3 = msp.split("## 3. Benefits map", 1)[1].split("\n## 4.", 1)[0]
fields = dict(re.findall(r"^\| ([a-z_]+) \| (.+?) \|$", sec3, re.M))


def norm(value: str) -> str:
    return value.strip().replace("`", "").replace("→", "->")


for key in ("capability_ref", "operational_outcome", "strategic_objective"):
    assert norm(str(edge.get(key, ""))) == norm(fields[key]), f"live link {key} disagrees with msp-profile §3"
assert LINK_ID in sec3 and WBS_ID in sec3, "msp-profile §3 does not record the live edge id and output_ref"

assert any(l.get("output_ref") == "T19 decision forums" for l in b7_links), "T19→B7 link missing"
assert any(l.get("output_ref") == "T19F forum governance" for l in b7_links), "T19F→B7 link missing"

seed = json.loads(pathlib.Path("seed/programme.json").read_text(encoding="utf-8"))
seed_t20 = next(p for p in seed.get("projects", []) if p.get("key") == "T20")
assert sorted(seed_t20["meta"]["issues"]) == [1070, 1130, 1136, 1141, 1169, 1182, 1183, 1194]
definition = json.loads(pathlib.Path("seed/programme-definition.json").read_text(encoding="utf-8"))
assert any(
    l.get("benefit") == "B7" and "T20 position graph" in str(l.get("output_ref", ""))
    for l in definition.get("links", [])
), "seed lacks the T20→B7 link"

# No snapshot under docs/design/data is hand-edited or committed to record the result.
tracked = subprocess.run(
    ["git", "ls-files", "--", "docs/design/data/programme.json", "docs/design/data/msp.json"],
    capture_output=True, text=True,
)
assert tracked.returncode == 0, tracked.stderr
assert tracked.stdout.strip() == "", f"snapshot file committed under docs/design/data: {tracked.stdout.strip()}"

journal = (EV / "journal.md").read_text(encoding="utf-8")
for token in ("projects.update", "benefits.link", "ae6c9ae6f5", LINK_ID, WBS_ID, PROJECT_ID, PROGRAMME_ID):
    assert token in journal, f"live journal lacks {token}"
PY
  if out="$(printf '%s' "$PY_SCRIPT" | python3 -I - 2>&1)"; then
    ok "T20REC.4 live read-back shows T20 meta.issues names the seven unit issues and one T20→B7 benefit_link (edge 01a297a1-0b10-7bd8-8fc6-832ec75682c4, output_ref 01a26f28-ed8e-7c0e-a1d3-5f958eeecd58) matching msp-profile §3; no snapshot hand-edited"
  else
    printf '%s\n' "$out"
    bad "T20REC.4 live read-back"
  fi
}

if [ -z "$only" ] || [ "$only" = "T20REC.1" ]; then rec1; fi
if [ -z "$only" ] || [ "$only" = "T20REC.2" ]; then rec2; fi
if [ -z "$only" ] || [ "$only" = "T20REC.3" ]; then rec3; fi
if [ -z "$only" ] || [ "$only" = "T20REC.4" ]; then rec4; fi
if [ -n "$only" ] && [ "$only" != "T20REC.1" ] && [ "$only" != "T20REC.2" ] && [ "$only" != "T20REC.3" ] && [ "$only" != "T20REC.4" ]; then
  bad "unknown scenario $only (expected T20REC.1-T20REC.4)"
fi
exit "$fail"
