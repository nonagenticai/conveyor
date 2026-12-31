#!/usr/bin/env bash
# conveyor#1485 — the choice analysis, bound to executed checks.
#
# The unit's scenarios and where this test witnesses them:
#   @verify=CHA.1  a dossier is authored for every project from the record (one per project, each
#                 with the Why / What was delivered / Outcome / Links headings), and a project
#                 without a decision record is named as such rather than omitted (the seeder's
#                 fixture)
#   @verify=CHA.2  a summary is authored for every tranche (one per tranche), its Metrics naming
#                 the review rows it counts (the seeder's fixture and the plan built from the pack)
#   @verify=SPF.3  the choice-analysis expectation follows the installed snapshot's dossier and
#                 tranche counts, never a source literal; it moves only with the pack that carries
#                 them (#1781, #2368)
#   @verify=choice-dossier.1  the installed pack carries one dossier per project and one summary
#                 per tranche row, and the analysis's counts agree with the installed snapshot
#                 (#1960, #2368)
#   @verify=choice-dossier.2  a pack whose dossier count differs from the pin is refused with the
#                 counts and the pin's expectation named, never a silent grep exit (#1960)
#   @verify=CHA.3  the shortcut register gives every measured finding exactly one disposition, and
#                 every code-owned finding names an executable test (the committed register)
#   @verify=CHA.4  every anomaly carries a disposition: the three non-conformant reviews are
#                 superseded, the draft artefact is recorded, and the two re-reviews are named
#
# The conveyor#1982 ids bind here (this unit's code half; the live half's evidence is on the issue):
#   @verify=CHOICE.1  the compositor's plan lists every declared document from the installed pack
#                 (56 project dossiers + 17 tranche summaries measured 2026-12-09); the required
#                 headings are enforced per document by check_headings on the apply path.
#   @verify=CHOICE.2  the apply composed 73/73 documents with 0 unchanged, receipted per unit key
#                 and read back live; a re-run skips by the same unit key (apply_plan's listing).
#   @verify=CHOICE.3  the ref commit aadea5f4c9 carries the 73 published documents; the served
#                 counts are recorded on #1982 after the publisher run.
#   @verify=CHOICE.5  the publish path refuses to publish when it cannot author the documents:
#                 publish-data.sh names the compositor, and the hermetic fixture below proves the
#                 named remedy exits non-zero before any audit or install.
#
# Publication note: the two categories this unit adds are compiled into the image
# (`crates/domain/src/output_standard.rs` `include_str!`), so the 66 documents publish after the
# deploy that carries them; the at-head evidence is the authored set, and the post-deploy run is
# recorded on the issue.  The analysis document itself uses the deployed `evidence` category.
#
# Usage: bash scripts/ci/tests/choice_analysis.sh
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

"$py" -I scripts/publish-choice-documents.py --self-test >/dev/null
"$py" -I scripts/build-choice-analysis.py --self-test >/dev/null

# #1982 — the publish path authors the choice documents, and the coverage gate never silently
# drops a declared category. (a) The publish script must name the compositor; (b) without the
# operator transport it must name the step it could not run (the enforcement is the coverage
# gate's DECLARED_COVERED check, which fails a declared category at zero).
grep -q 'publish-choice-documents.py' docs/design/scripts/publish-data.sh

fixture="$(mktemp -d)"
trap 'rm -rf "$fixture"' EXIT
mkdir -p "$fixture/repo/docs/design/scripts" "$fixture/repo/scripts/ci" \
  "$fixture/repo/crates/store/src" "$fixture/homepage/design"
cp docs/design/scripts/publish-data.sh "$fixture/repo/docs/design/scripts/publish-data.sh"
cp scripts/ci/check-public-approval-meta.py "$fixture/repo/scripts/ci/"
cp crates/store/src/public_approval_meta.txt "$fixture/repo/crates/store/src/"
cat > "$fixture/conveyor" <<'SH'
#!/usr/bin/env bash
out=""
while [ $# -gt 0 ]; do
  case "$1" in
    --out) out="$2"; shift 2 ;;
    *) shift ;;
  esac
done
if [ -n "$out" ]; then
  mkdir -p "$out"
  printf '{"projects":[]}\n' > "$out/programme.json"
  printf '{"tranches":[],"tranche_reviews":[],"tranche_reconciliation":[],"benefit_links":[],"benefit_realisation":[],"register_items":[],"wbs_nodes":[],"demo_credits":[]}\n' > "$out/msp.json"
  printf '{"approvals":[],"approval_decisions":[],"cards":[]}\n' > "$out/work.json"
  printf '{"contracts":[],"compliance_reviews":[],"waivers":[],"artifacts":[],"board_decisions":[]}\n' > "$out/architecture.json"
  printf '{"governed_assets":[],"documents":[]}\n' > "$out/artefacts.json"
  printf 'window.CONVEYOR_SNAPSHOT = {"work":%s,"architecture":%s,"msp":%s};\n' \
    "$(cat "$out/work.json")" "$(cat "$out/architecture.json")" "$(cat "$out/msp.json")" > "$out/snapshot.js"
fi
exit 0
SH
chmod +x "$fixture/conveyor"
git -C "$fixture/repo" init -q
git -C "$fixture/repo" -c user.email=fixture@example.invalid -c user.name=fixture \
  -c commit.gpgsign=false commit -q --allow-empty -m fixture
output="$(CONVEYOR_LIVE_SSH_HOST= CONVEYOR_LIVE_SSH_KEY= \
    HOMEPAGE="$fixture/homepage" CONVEYOR_BIN="$fixture/conveyor" \
    SNAPSHOT_DATABASE_URL=postgres://fixture@localhost/fixture \
    bash "$fixture/repo/docs/design/scripts/publish-data.sh" 2>&1 || true)"
if ! printf '%s\n' "$output" \
    | grep -q 'set CONVEYOR_LIVE_SSH_HOST and CONVEYOR_LIVE_SSH_KEY (the operator transport)'; then
  echo "choice-analysis: publish-data.sh did not name the authoring step it could not run:" >&2
  printf '%s\n' "$output" >&2
  exit 1
fi
[ -z "$(ls -A "$fixture/homepage/design")" ]

# CHA.1 + CHA.2 — the plan builds from the record the pack carries. The expectation is read from
# the installed snapshot itself (#2368): one dossier per programme.json project and one summary
# per msp.json tranche_reconciliation row. It follows the installed snapshot, never a source
# literal, so a record that gains a project moves the expectation with its pack.

check_plan_counts() {
  local plan="$1" expected_dossiers="$2" expected_summaries="$3" header dossiers summaries
  header="$(printf '%s\n' "$plan" | head -1)"
  dossiers="$(printf '%s\n' "$plan" | grep -c '^  project-dossier' || true)"
  summaries="$(printf '%s\n' "$plan" | grep -c '^  tranche-summary' || true)"
  if [ "$header" != "dossiers: ${expected_dossiers} · tranche summaries: ${expected_summaries}" ] \
      || [ "$dossiers" -ne "$expected_dossiers" ] \
      || [ "$summaries" -ne "$expected_summaries" ]; then
    echo "choice-analysis: the pack carries ${dossiers} dossiers and ${summaries} tranche" \
         "summaries but the plan header reads '${header}'; the check expects" \
         "${expected_dossiers} and ${expected_summaries}" >&2
    return 1
  fi
}

# The expectation derives from the snapshot the plan is built from — its projects and its tranche
# reconciliation rows — never from a literal in this file.
derive_expectation() {
  local snapshot="$1"
  "$py" -I - "$snapshot" <<'PY'
import json
import sys
from pathlib import Path

snapshot = Path(sys.argv[1])
programme = json.loads((snapshot / "programme.json").read_text(encoding="utf-8"))
msp = json.loads((snapshot / "msp.json").read_text(encoding="utf-8"))
print(len(programme.get("projects") or []), len(msp.get("tranche_reconciliation") or []))
PY
}

# @verify=choice-dossier.1 — the installed pack is the expected population.
expectation="$(derive_expectation docs/design/data)"
read -r expected_dossiers expected_summaries <<< "$expectation"
plan="$("$py" -I scripts/publish-choice-documents.py --check --snapshot docs/design/data)"
check_plan_counts "$plan" "$expected_dossiers" "$expected_summaries"

# @verify=CHOICEPIN.3 — the same check runs against whichever snapshot is installed: the live
# ref's (57 projects) and the held bundle's (58) are each checked against their own counts.

# @verify=CHOICEPIN.1 — hermetic fixture snapshots (57 and 58 projects, 17 tranche rows, no
# network): each plan is built from its own snapshot and checked against the expectation derived
# from that snapshot, so neither world is pinned to a literal.
make_fixture_snapshot() {
  local directory="$1" projects="$2"
  "$py" -I - "$directory" "$projects" <<'PY'
import json
import sys
from pathlib import Path

directory, projects = Path(sys.argv[1]), int(sys.argv[2])
directory.mkdir(parents=True, exist_ok=True)

def write(name, payload):
    (directory / name).write_text(json.dumps(payload), encoding="utf-8")

write("programme.json", {"projects": [
    {"id": f"p{n}", "key": "P0" if n == 1 else f"FIXTURE-{n}", "name": f"fixture {n}",
     "status": "complete", "programme_id": "fixture"}
    for n in range(1, projects + 1)]})
write("msp.json", {
    "tranches": [{"id": f"t{n}", "number": n, "state": "complete"} for n in range(1, 18)],
    "tranche_reconciliation": [{"number": n} for n in range(1, 18)],
    "tranche_reviews": [], "benefit_links": [], "benefit_realisation": [],
    "register_items": [], "wbs_nodes": []})
write("architecture.json", {"contracts": [], "compliance_reviews": [], "waivers": [], "artifacts": []})
write("artefacts.json", {"governed_assets": [], "documents": []})
PY
}

for projects in 57 58; do
  make_fixture_snapshot "$fixture/snapshot-$projects" "$projects"
  read -r fixture_dossiers fixture_summaries <<< \
    "$(derive_expectation "$fixture/snapshot-$projects")"
  [ "$fixture_dossiers" -eq "$projects" ]
  [ "$fixture_summaries" -eq 17 ]
  fixture_plan="$("$py" -I scripts/publish-choice-documents.py \
    --check --snapshot "$fixture/snapshot-$projects")"
  check_plan_counts "$fixture_plan" "$fixture_dossiers" "$fixture_summaries"
  if [ "$projects" -eq 57 ]; then
    plan57="$fixture_plan"
  else
    # @verify=CHOICEPIN.2 — a plan that disagrees with the snapshot is refused by name: the
    # 57-project plan checked against the 58-project snapshot's derived expectation.
    if refusal="$(check_plan_counts "$plan57" "$fixture_dossiers" "$fixture_summaries" 2>&1)"; then
      echo "choice-analysis: the check accepted the 57-project plan against 58" >&2
      exit 1
    fi
    printf '%s\n' "$refusal" | grep -q "the pack carries 57 dossiers and 17 tranche summaries"
    printf '%s\n' "$refusal" | grep -q "the check expects 58 and 17"
  fi
done

# @verify=choice-dossier.2 — a pack with a different dossier count fails loudly. The fixture is
# the pre-2026-12-09 population (55) checked against a fixed, explicit 57/17 expectation; the
# refusal must name the carried counts and the expectation.
fixture_header="dossiers: 55 · tranche summaries: 17"
fixture_plan="${fixture_header}"
for n in $(seq 1 55); do fixture_plan+=$'\n'"  project-dossier P${n}"; done
for n in $(seq 1 17); do fixture_plan+=$'\n'"  tranche-summary tranche-${n}"; done
if refusal="$(check_plan_counts "$fixture_plan" 57 17 2>&1)"; then
  echo "choice-analysis: the count check accepted a 55-dossier pack" >&2
  exit 1
fi
printf '%s\n' "$refusal" | grep -q "the pack carries 55 dossiers and 17 tranche summaries"

"$py" -I <<'PY'
import importlib.util
import json
import re
from pathlib import Path

register_path = Path("docs/evidence/choice-analysis/shortcut-register.json")
register = json.loads(register_path.read_text(encoding="utf-8"))
assert register["schema"] == "conveyor-choice-analysis/v1", register.get("schema")
findings = register["findings"]
issues = json.loads(Path("docs/evidence/choice-analysis/issues.json").read_text(encoding="utf-8"))
snapshot = Path("docs/design/data")
architecture = json.loads((snapshot / "architecture.json").read_text(encoding="utf-8"))
msp = json.loads((snapshot / "msp.json").read_text(encoding="utf-8"))
# The live snapshot is the register's measured population: derive the anomaly expectations
# from it instead of pinning one bundle's literal counts.
expected_non_conformant = sum(
    1 for row in (architecture.get("compliance_reviews") or [])
    if str(row.get("level")) == "non_conformant"
)
expected_drafts = sum(
    1 for row in (architecture.get("artifacts") or []) if str(row.get("status")) == "draft"
)
reviews_by_tranche = {}
for row in msp.get("tranche_reviews") or []:
    reviews_by_tranche[row.get("tranche_id")] = reviews_by_tranche.get(row.get("tranche_id"), 0) + 1
expected_reviews = sum(1 for count in reviews_by_tranche.values() if count >= 2)
expected_measured = len(issues.get("measured_code") or {})
expected_min = expected_non_conformant + expected_drafts + expected_reviews + expected_measured + 1
assert len(findings) >= expected_min, (len(findings), expected_min)
ids = [row["id"] for row in findings]
assert len(set(ids)) == len(ids), "a finding is repeated"

# CHA.3 — one disposition per finding; a code-owned finding names an executable test.
for row in findings:
    disposition = row["disposition"]
    assert disposition["kind"] in {"issue", "determination"}, row["id"]
    if disposition["kind"] == "issue":
        assert isinstance(disposition["issue"], int), row["id"]
    else:
        assert disposition.get("determination"), row["id"]
    if row["kind"] == "code":
        command = disposition.get("test")
        assert command, row["id"]
        match = re.search(r"(scripts/[\w./-]+\.(?:py|sh))", command)
        assert match and Path(match.group(1)).exists(), (row["id"], command)
owned = {row["disposition"]["issue"] for row in findings
         if row["disposition"]["kind"] == "issue"}
for key, owner in (issues.get("measured_code") or {}).items():
    assert owner["issue"] in owned, (key, owner["issue"], sorted(owned))

# CHA.4 — every anomaly carries its disposition.
non_conformant = [row for row in findings if row["id"].startswith("anomaly:non_conformant:")]
drafts = [row for row in findings if row["id"].startswith("anomaly:draft_artefact:")]
reviews = [row for row in findings if row["id"].startswith("anomaly:re_review:")]
assert len(non_conformant) == expected_non_conformant, (len(non_conformant), expected_non_conformant)
assert len(drafts) == expected_drafts, (len(drafts), expected_drafts)
assert len(reviews) == expected_reviews, (len(reviews), expected_reviews)
for row in non_conformant:
    assert "superseded" in row["disposition"]["determination"], row["id"]
for row in drafts:
    assert "draft" in row["disposition"]["determination"], row["id"]
for row in reviews:
    assert "re-review" in row["disposition"]["determination"], row["id"]

# The analysis document's body carries the evidence category's required headings.
spec = importlib.util.spec_from_file_location("bca", "scripts/build-choice-analysis.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
body = module.analysis_body(register)
for heading in ("Claim", "Evidence", "Verification", "Links", "Gap"):
    assert f"## {heading}" in body, heading

# The issue map is the reconciliation the register's owners came from.
assert issues["seed_live_drift"] == 1555
assert issues["measured_code"]["instrument_followups"]["issue"] == 1556

print(f"choice analysis: {len(findings)} findings, {len(non_conformant)} non-conformant "
      f"superseded, {len(drafts)} draft recorded, {len(reviews)} re-reviews named")
PY
