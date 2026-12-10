#!/usr/bin/env bash
# @verify=w2v-ui-1 — the manifest and UML model load and every source citation resolves at HEAD.
# @verify=w2v-ui-2 — the unbound draft is the recorded refusal, not a silent pass.
# @verify=w2v-ui-3 — both determinations carry required:false with a reason and resolving sources.
# @verify=w2v-ui-4 — the Leptos consuming unit is named by the artefact set (#1823).
# @verify=walk-studio-7 — the model carries the game studio artefact panel element.
# @verify=walk-studio-8 — the artefact set's checks pass with the recorded draft refusal.
# @verify=w2v-ui-5 — the Bevy consuming unit is named by the artefact set (#1824), and the
#   component view carries this unit's game studio artefact panel element.
# @verify=P4.1 — the component view carries #1823's captions pane and annotations panel, and the
#   model carries the captions-job and annotations sequences.
# @verify=P4.2 — the artefact checks run at this unit's head; the only model-check failure is the
#   recorded unbound-draft line.
# the sweep's data file coverage (its tagged test is apps/web/e2e/studio.spec.ts) — exactly the
#   register: every §1 capability row has a family, every family's register fragment resolves, and
#   the §2 gap rows are exactly 1-10.
#
# The artefact set is a DRAFT: no artefact binds the model, so the model check's only acceptable
# failure is the exact "no artefact binds this model" line. Publication is programme-architect's
# live-record act; this script proves the draft is honest and self-consistent.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

bash scripts/ci/tests/architecture_sources.sh

python3 - <<'PY'
import json
manifest = json.load(open("docs/architecture/w2v-ui/manifest.json"))
assert manifest["schema"] == "model-artefacts/v1", manifest["schema"]
assert manifest["project_key"] == "W2V-UI", manifest["project_key"]
assert manifest["models"] == [{"path": "w2v-ui-surfaces.uml.json"}], manifest["models"]
assert manifest["artefacts"] == [] and manifest["processes"] == []
for lang in ("uml", "bpmn"):
    note = manifest["notation"][lang]
    assert note["required"] is False, (lang, note)
    assert note["reason"].strip(), (lang, "empty reason")
    assert note["sources"], (lang, "no sources")
model = json.load(open("docs/architecture/w2v-ui/w2v-ui-surfaces.uml.json"))
assert model["language"] == "uml" and model["project_key"] == "W2V-UI"
view_keys = [view["key"] for view in model["views"]]
assert len(view_keys) == 5, view_keys
for view in model["views"]:
    assert view["objects"] and view["connections"], view["key"]
# #1824's element and #1823's two elements: drawn in the component view.
element_keys = {element["key"] for element in model["elements"]}
for key in ("cmp-walk-artefact-panel", "cmp-captions-pane", "cmp-annotations-panel"):
    assert key in element_keys, f"the {key} element is missing"
component_view = next(view for view in model["views"] if view["key"] == "view-w2v-ui-components")
placed = {obj["element"] for obj in component_view["objects"]}
for key in ("cmp-walk-artefact-panel", "cmp-captions-pane", "cmp-annotations-panel"):
    assert key in placed, f"{key} is not in the component view"
# #1823's two sequences: the captions job and the annotations CRUD run.
for key in ("view-captions-job-sequence", "view-annotations-sequence"):
    assert key in view_keys, f"the {key} view is missing"
print("w2v-ui artefacts: manifest, model and determinations are the legal draft shape")
PY

for determination in docs/architecture/w2v-ui/archimate-determination.md \
                     docs/architecture/w2v-ui/lean4-determination.md; do
  [ -s "$determination" ] || { echo "missing determination: $determination" >&2; exit 1; }
done

# The unbound draft: exit 1 with EXACTLY the recorded line, nothing else.
set +e
output="$(python3 -I scripts/model-artefacts.py --check --project W2V-UI 2>&1)"
status=$?
set -e
if [ "$status" -ne 1 ]; then
  echo "model check exited $status, expected the recorded unbound-draft refusal (1)" >&2
  echo "$output" >&2
  exit 1
fi
expected="FAIL: w2v-ui-surfaces.uml.json: no artefact binds this model"
if [ "$output" != "$expected" ]; then
  echo "model check failed with an unexpected line:" >&2
  echo "$output" >&2
  exit 1
fi

# The artefact set names its two consuming units; each is a ready issue in the programme.
for consumer in '#1823' '#1824'; do
  grep -qF "$consumer" docs/architecture/w2v-ui/README.md || {
    echo "the artefact set does not name its consuming unit $consumer" >&2
    exit 1
  }
done

# The completeness sweep's data file is guarded against register drift: every §1 capability row
# is claimed by a family, every family's fragment resolves to the register, and the §2 gap rows
# are exactly the ones the file names. A register edit without the data file fails here.
python3 - <<'PY'
import json
import re

text = open("docs/plans/08-W2V-GAP-REGISTER.md").read()
sec1 = text.split("## 1.", 1)[1].split("## 2.", 1)[0]
sec2 = text.split("## 2.", 1)[1].split("## 3.", 1)[0]
sec3 = text.split("## 3.", 1)[1].split("## 4.", 1)[0] if "## 4." in text.split("## 3.", 1)[1] else text.split("## 3.", 1)[1]
rows = re.findall(r"^\| ([^|]+?) \| ([^|]+?) \|", sec1, re.M)
caps = [cap.strip().replace("`", "") for cap, state in rows if cap.strip().lower() != "capability"]
gaps = sorted({int(n) for n in re.findall(r"^\| (\d+) \|", sec2, re.M)})
families = json.load(open("apps/web/e2e/studio-families.json"))["families"]
assert caps, "no §1 capability rows parsed"
assert gaps == list(range(1, 11)), gaps
blob = " || ".join(caps).lower()
refs = set()
for family in families:
    register = family.get("register", "")
    if register.startswith("§2 gap "):
        refs.add(int(register.split()[-1]))
    elif register.startswith("§3 "):
        unit = re.match(r"§3 (U\d+)", register)
        assert unit and re.search(rf"^### {unit.group(1)} —", sec3, re.M), (
            family["family"],
            register,
        )
    elif register.startswith("§1 "):
        assert register[3:].lower() in blob, (family["family"], register)
    else:
        raise AssertionError((family["family"], register))
assert refs == set(gaps), (sorted(refs), gaps)
uncovered = [
    cap
    for cap in caps
    if not any(
        family.get("register", "").startswith("§1 ")
        and family["register"][3:].lower() in cap.lower()
        for family in families
    )
]
assert not uncovered, uncovered
print(f"studio families: {len(families)} families cover the register ({len(caps)} §1 row(s), §2 gaps 1-10)")
PY

echo "w2v-ui artefacts: the draft refusal is the recorded one; both consuming units are named"
