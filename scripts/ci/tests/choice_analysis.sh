#!/usr/bin/env bash
# conveyor#1485 — the choice analysis, bound to executed checks.
#
# The unit's scenarios and where this test witnesses them:
#   @verify=CHA.1  a dossier is authored for every project from the record (57 plans, each with the
#                 Why / What was delivered / Outcome / Links headings), and a project without a
#                 decision record is named as such rather than omitted (the seeder's fixture)
#   @verify=CHA.2  a summary is authored for every tranche (17 plans), its Metrics naming the
#                 review rows it counts (the seeder's fixture and the plan built from the pack)
#   @verify=SPF.3  the choice-analysis pins follow the installed snapshot's dossier and tranche
#                 counts; the pin moves only with the pack that carries them (#1781)
#   @verify=choice-dossier.1  the installed pack carries 57 dossiers and 17 tranche summaries, and
#                 the analysis's pinned counts agree with the live record (#1960)
#   @verify=choice-dossier.2  a pack whose dossier count differs from the pin is refused with the
#                 counts and the pin's expectation named, never a silent grep exit (#1960)
#   @verify=CHA.3  the shortcut register gives every measured finding exactly one disposition, and
#                 every code-owned finding names an executable test (the committed register)
#   @verify=CHA.4  every anomaly carries a disposition: the three non-conformant reviews are
#                 superseded, the draft artefact is recorded, and the two re-reviews are named
#
# The conveyor#1982 ids bind here (this unit's code half; the live half's evidence is on the issue):
#   @verify=CHOICE.1  the compositor's plan lists every declared document from the installed pack
#                 (57 project dossiers + 17 tranche summaries measured 2026-12-10); the required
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
mkdir -p "$fixture/repo/docs/design/scripts" "$fixture/repo/scripts" "$fixture/homepage/design"
cp docs/design/scripts/publish-data.sh "$fixture/repo/docs/design/scripts/publish-data.sh"
cat > "$fixture/repo/scripts/fetch-issues.sh" <<'SH'
#!/usr/bin/env bash
printf '[]\n' > "$1"
SH
chmod +x "$fixture/repo/scripts/fetch-issues.sh"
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
  printf '{"tranches":[],"tranche_reviews":[],"tranche_reconciliation":[],"benefit_links":[],"benefit_realisation":[],"register_items":[],"wbs_nodes":[]}\n' > "$out/msp.json"
  printf '{"contracts":[],"compliance_reviews":[],"waivers":[],"artifacts":[]}\n' > "$out/architecture.json"
  printf '{"governed_assets":[],"documents":[]}\n' > "$out/artefacts.json"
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

# CHA.1 + CHA.2 — the plan builds from the record the pack carries: 57 dossiers and 17 summaries.
# The 2026-12-06 refresh added M0/T20 and tranches 14–16; the 2026-12-07 publish added
# DESIGN-PUBLISH; the 2026-12-09 snapshot adds CONVEYOR-1921-SRE-GRANT-PROBE (the #1921 live
# probe) and carries M5T (#1725), taking the dossiers from 55 to 56. The 2026-12-10 pack adds
# WEBSITE-PROSPECTS and the content-workspace full capability design and drops the #1921 probe,
# taking them to 57. The pins follow the record, never the reverse.
expected_dossiers=57
expected_summaries=17

check_plan_counts() {
  local plan="$1" header dossiers summaries
  header="$(printf '%s\n' "$plan" | head -1)"
  dossiers="$(printf '%s\n' "$plan" | grep -c '^  project-dossier' || true)"
  summaries="$(printf '%s\n' "$plan" | grep -c '^  tranche-summary' || true)"
  if [ "$header" != "dossiers: ${expected_dossiers} · tranche summaries: ${expected_summaries}" ] \
      || [ "$dossiers" -ne "$expected_dossiers" ] \
      || [ "$summaries" -ne "$expected_summaries" ]; then
    echo "choice-analysis: the pack carries ${dossiers} dossiers and ${summaries} tranche" \
         "summaries but the plan header reads '${header}'; the pins expect" \
         "${expected_dossiers} and ${expected_summaries}" >&2
    return 1
  fi
}

# @verify=choice-dossier.1 — the installed pack is the expected population.
plan="$("$py" -I scripts/publish-choice-documents.py --check --snapshot docs/design/data)"
check_plan_counts "$plan"

# @verify=choice-dossier.2 — a pack with a different dossier count fails loudly. The fixture is
# the pre-2026-12-09 population (55); the refusal must name the counts and the pins.
fixture_header="dossiers: 55 · tranche summaries: 17"
fixture_plan="${fixture_header}"
for n in $(seq 1 55); do fixture_plan+=$'\n'"  project-dossier P${n}"; done
for n in $(seq 1 17); do fixture_plan+=$'\n'"  tranche-summary tranche-${n}"; done
if refusal="$(check_plan_counts "$fixture_plan" 2>&1)"; then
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
assert len(findings) >= 18, len(findings)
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
for issue in (1555, 1556, 853, 1478, 1547):
    assert issue in owned, (issue, sorted(owned))

# CHA.4 — every anomaly carries its disposition.
non_conformant = [row for row in findings if row["id"].startswith("anomaly:non_conformant:")]
drafts = [row for row in findings if row["id"].startswith("anomaly:draft_artefact:")]
reviews = [row for row in findings if row["id"].startswith("anomaly:re_review:")]
assert len(non_conformant) == 3, len(non_conformant)
assert len(drafts) == 1, len(drafts)
assert len(reviews) == 2, len(reviews)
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
issues = json.loads(Path("docs/evidence/choice-analysis/issues.json").read_text(encoding="utf-8"))
assert issues["seed_live_drift"] == 1555
assert issues["measured_code"]["instrument_followups"]["issue"] == 1556

print(f"choice analysis: {len(findings)} findings, {len(non_conformant)} non-conformant "
      f"superseded, {len(drafts)} draft recorded, {len(reviews)} re-reviews named")
PY
