#!/usr/bin/env bash
# @verify=LNK.1 @verify=LNK.2 @verify=LNK.3 @verify=LNK.4 — the Links packages are evidenced by
# true relations, both halves are measured, and the re-issue removed the last stranded package.
#
# The live writes and the measurements are operator-only; CI asserts the committed receipt and
# measurement files, which carry the action row ids and both halves' counts.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

M="docs/evidence/architecture-links/2026-12-12-links.measure.json"
R="docs/evidence/architecture-links/2026-12-12-packages.md"
fail=0
pass() { echo "PASS $*"; }
bad() { echo "FAIL $*"; fail=1; }

[ -f "$M" ] && pass "measurement file present" || bad "measurement file missing"
[ -f "$R" ] && pass "receipt present" || bad "receipt missing"
grep -q '^## Live link rows' "$R" && pass "receipt carries the link rows" || bad "receipt lacks the link rows"
grep -q '^## Justification' "$R" && pass "receipt carries the justification record" || bad "receipt lacks the justification"

for row in 01a264f5-ab0a-7b80-9a80-9242dec71d79 \
           01a26565-cd10-7fa3-82dd-0f1125906e84 01a26565-d39b-7603-9c0f-a7382eae50e3 \
           01a26565-d9f1-71b5-bde5-df3b5e39e095 01a26565-e132-7ab4-b1fd-9fd1f4ce29e0 \
           01a26565-e7cd-7a9a-89a9-397c55a6965c 01a26565-ed64-7ff7-ba81-2e106e56bfe5 \
           01a263b7-1768-7d12-8e45-33cc64596ee0 01a263b7-4a92-78a8-94cd-c3970f71c0af \
           01a263b7-3ee6-7941-ade4-b5e12fbb063a 01a26a21-3a88-7a45-89e4-0b7dfd07df43; do
  grep -q "$row" "$R" && pass "receipt names row $row" || bad "receipt missing row $row"
done

python3 -I - "$M" <<'PY' || fail=1
import json
import sys

m = json.load(open(sys.argv[1], encoding="utf-8"))
ok = True


def show(cond, label):
    global ok
    print(("PASS " if cond else "FAIL ") + label)
    ok = ok and cond


OWNERS = ["DESIGN-PUBLISH", "P0", "PLATFORM", "S02", "S04", "SPEC-V2", "T1", "T10", "T11"]
REISSUE_EDGE = "01a26a21-3a88-7a45-89e4-0b7dfd07df43"

show(len(m["link_rows"]["written_2026_12_11"]) == 10, "LNK.1 the ten prior rows are recorded")
show(m["link_rows"]["reissue_edge"] == REISSUE_EDGE, "LNK.1 the re-issue edge is recorded")
show(m["link_rows"]["all_present_in_post_snapshot"] is True,
     "LNK.1 every row is present in the post-fix snapshot")
show(sorted(m["owners"]) == sorted(OWNERS), "LNK.2 the nine owners are the measured set")
show(m["live_post"]["open_togaf_by_owner"] == {},
     "LNK.2 no std-togaf package is open for any of the nine owners after the re-issue")
show(m["live_pre"]["open_togaf_by_owner"] == {"PLATFORM": [
    "std-togaf-architecture-artifact-instance-01a2618d-3b2b-7f17-a5e9-71499e5278db:PLATFORM"]},
     "LNK.2 the pre-fix defect is recorded")
show(any(review["verdict"] == "TRUE" and "Architecture Requirement Catalog" in review["pair"]
         for review in m["verifier_reviews"]),
     "LNK.3 the re-issue pair carries a fresh verifier's TRUE verdict")
show(any(review["verdict"] == "REVIEWED" for review in m["verifier_reviews"]),
     "LNK.3 the 2026-12-11 pairs carry their recorded review")
ref = m["ref_post"]
show(ref["open_togaf_by_owner"] == m["live_post"]["open_togaf_by_owner"] == {},
     "LNK.4 both halves report no open std-togaf package for the nine owners")
show(bool(ref.get("artefact_standard_divergence")),
     "LNK.4 the different-class artefact-standard divergence is recorded with both results")
show(sorted(m["residual_non_togaf"]) == ["PLATFORM", "S04", "note"],
     "the different-class residuals are recorded, not hidden")
sys.exit(0 if ok else 1)
PY

exit "$fail"
