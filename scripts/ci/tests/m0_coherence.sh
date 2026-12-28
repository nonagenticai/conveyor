#!/usr/bin/env bash
# @verify=M0COH.1
# @verify=M0COH.2
# @verify=M0COH.3
# @verify=M0COH.4
# @verify=M0COH.5
# @verify=M0COH.6
# The merqi M0 definition set states one measured truth (conveyor#2031): the render decision, the
# tranche plan and the seed agree, the decision register matches the records present, and the M1/M2
# acceptance asserts content rather than file existence.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

M0="docs/plans/merqi/M0"
INDEX="docs/plans/merqi/00-INDEX.md"
PLAN="docs/plans/merqi/M0-programme-registration.md"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# M0COH.1 — no current-state render exclusion survives. Past-tense "was out of v1" is D7's own
# history; "in flight" is D11's carrier note. A missing path is a failure, never a pass.
if [ -d "$M0" ] && [ -f "$INDEX" ]; then
  if ! grep -rnE "render[^|]{0,60}out of v1|out of v1[^|]{0,60}render|render is out|D7 excludes render|except render|video/render[^|]*D7|Out:[^|]*render[^|]*D7" "$M0" "$INDEX" \
      | grep -v "was out of v1" | grep -v "in flight"; then
    ok "M0COH.1 no current-state render exclusion"
  else
    bad "M0COH.1 a current-state render exclusion survives"
  fi
else
  bad "M0COH.1 the M0 pack or 00-INDEX is missing"
fi

# M0COH.2 — the register rows match the records, and the index states the same set.
rows=$(grep -c '^| D[0-9]' "$M0/decisions/DECISION-REGISTER.md")
files=$(ls "$M0"/decisions/D[0-9]*.md | wc -l | tr -d ' ')
if [ "$rows" = "$files" ] \
   && grep -q "D1–D10" "$INDEX" && grep -q "D11.*in flight" "$INDEX"; then
  ok "M0COH.2 $rows register rows = $files records; the index names D1–D10 and D11 in flight"
else
  bad "M0COH.2 register rows=$rows files=$files, or the index decision set disagrees"
fi

# M0COH.3 — the A3 re-baseline replaced the 0–16 tranche table with the 14 A3 tranches; no
# tranche exit claims the old applications are retired (D4's no-edit posture is the decision
# record docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md, not a tranche exit).
if python3 -c "import json; d=json.load(open('seed/programme-definition.json')); ts=d['tranches']; assert sorted(t['number'] for t in ts)==list(range(14)); assert not any('old applications are retired' in str(t.get('exit','')).lower() for t in ts)"; then
  ok "M0COH.3 the seed carries the 14 A3 tranches and no exit claims the old applications are retired"
else
  bad "M0COH.3 the seed tranche table disagrees with the A3 re-baseline"
fi

# M0COH.4 — the plan of record and the index state the measured counts.
if node docs/design/scripts/check-coverage.cjs >/dev/null 2>&1 \
   && python3 -I scripts/check-output-standard.py >/dev/null 2>&1 \
   && grep -q "75 projects" "$PLAN"; then
  ok "M0COH.4 coverage and the output standard pass the gates; the plan states 75 projects"
else
  bad "M0COH.4 the coverage gate, the output standard or the plan's measured count disagrees"
fi

# M0COH.5 — the blueprint delta carries the delivered estate and the tenant registry.
if grep -q "M5T tool estate" "$M0/blueprint-delta.md" \
   && grep -q "per-tenant service endpoint registry" "$M0/blueprint-delta.md" \
   && grep -q "tenant-registered external provider" "$M0/blueprint-delta.md"; then
  ok "M0COH.5 the blueprint names the tool estate, the tenant registry and the external provider"
else
  bad "M0COH.5 the blueprint delta is missing the estate or the registry"
fi

# M0COH.6 — the M1/M2 briefs assert named content and carry the six INVEST rows.
for brief in M1-as-is-analysis M2-target-architecture; do
  path="$M0/briefs/$brief.md"
  tocontain=$(grep -c "To contain:" "$path" || true)
  invest=$(grep -cE '^- \[ \] \*\*(Independent|Negotiable|Valuable|Estimable|Small|Testable)\*\*' "$path" || true)
  if [ "$tocontain" -ge 3 ] && [ "$invest" -eq 6 ]; then
    ok "M0COH.6 $brief asserts content ($tocontain To contain rows) with six INVEST rows"
  else
    bad "M0COH.6 $brief has $tocontain To contain rows and $invest INVEST rows"
  fi
done

exit "$fail"
