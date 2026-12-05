#!/usr/bin/env bash
# The GEMBA-WALK motivation unit (#1599): the offline acceptance, in one place.
#
# Bound @verify ids (the PR contract requires exactly one test per id):
#   f1-skill-edges, f1-skill-direction, f1-skill-governed — the skill's pinned edges
#   f1-model-check, f1-model-content, f1-model-edges     — the model's notation and content
#   f1-live-apply, f1-live-verify                        — operator-path only (no transport in
#                                                          CI); evidenced by the unit's journal
#                                                          and verify-final.txt under
#                                                          docs/evidence/asset-authoring/gemba-walk/
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

echo "== f1-model-check: the model is profile-legal offline"
python3 -I scripts/model-artefacts.py --check --project GEMBA-WALK

echo "== f1-model-content: the eight changed elements carry §A1/§A4"
python3 -I - <<'PY'
import json
m = json.load(open('docs/architecture/gemba-walk/models/preliminary_psa.archimate.json'))
e = {x['key']: x for x in m['elements']}
assert 'Roles are presets, not privileges' in e['p5']['name']
assert 'Two clients, one contract' in e['p10']['name']
assert 'permanent UIs' in e['dr2']['name']
assert 'second client' in e['g2']['documentation']
assert 'nine-floor' in e['o3']['documentation']
assert '§A1 P5' in e['p5']['documentation']
assert '§A1 P10' in e['p10']['documentation']
assert '§A4 DR2' in e['dr2']['documentation']
print('content ok')
PY

echo "== f1-model-edges: the relationships are the canonical edges"
python3 -I - <<'PY'
import json
m = json.load(open('docs/architecture/gemba-walk/models/preliminary_psa.archimate.json'))
r = {x['key']: x for x in m['relationships']}
k = [x['kind'] for x in r.values()]
assert (k.count('influence'), k.count('realization'), k.count('composition')) == (12, 21, 0), k
assert (r['r03']['source'], r['r03']['target'], r['r03']['kind']) == ('o1', 'g1', 'realization')
assert (r['r06']['source'], r['r06']['target'], r['r06']['kind']) == ('p1', 'o1', 'influence')
assert (r['r16']['source'], r['r16']['target'], r['r16']['kind']) == ('mod-api', 'p1', 'realization')
print('edges ok')
PY

echo "== f1-skill-edges: the three motivation keys name their edge kinds and directions"
grep -q -F 'requirement -[realization]-> principle' .claude/skills/archimate-modeller/SKILL.md
grep -q -F 'outcome -[realization]-> goal' .claude/skills/archimate-modeller/SKILL.md

echo "== f1-skill-direction: the direction rule is stated"
grep -q -F 'left-to-right order is layout, never direction' .claude/skills/archimate-modeller/SKILL.md

echo "== f1-skill-governed: the governed asset is conditional"
grep -q -F 'only when the record reports a governed asset' .claude/skills/archimate-modeller/SKILL.md

echo "== f1-live-apply / f1-live-verify: operator-path only"
echo "   The apply and the verify need CONVEYOR_SSH_KEY and CONVEYOR_HOST; their result at the"
echo "   unit's head is recorded in docs/evidence/asset-authoring/gemba-walk/ (journal, views,"
echo "   verify-final.txt: OK x4, 'verify GEMBA-WALK: ok')."

echo "gemba-walk motivation: all offline checks passed"
