#!/usr/bin/env bash
# @verify=w2v-ui-1 — the manifest and UML model load and every source citation resolves at HEAD.
# @verify=w2v-ui-2 — the unbound draft is the recorded refusal, not a silent pass.
# @verify=w2v-ui-3 — both determinations carry required:false with a reason and resolving sources.
# @verify=w2v-ui-4 — the Leptos consuming unit is named by the artefact set (#1823).
# @verify=walk-studio-7 — the model carries the game studio artefact panel element.
# @verify=walk-studio-8 — the artefact set's checks pass with the recorded draft refusal.
# @verify=w2v-ui-5 — the Bevy consuming unit is named by the artefact set (#1824), and the
#   component view carries this unit's game studio artefact panel element.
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
assert len(model["views"]) == 3, [v["key"] for v in model["views"]]
for view in model["views"]:
    assert view["objects"] and view["connections"], view["key"]
# #1824's element: the game studio destination's artefact panel, drawn in the component view.
element_keys = {element["key"] for element in model["elements"]}
assert "cmp-walk-artefact-panel" in element_keys, "the game studio artefact panel element is missing"
component_view = next(view for view in model["views"] if view["key"] == "view-w2v-ui-components")
placed = {obj["element"] for obj in component_view["objects"]}
assert "cmp-walk-artefact-panel" in placed, "the game studio artefact panel is not in the component view"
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

echo "w2v-ui artefacts: the draft refusal is the recorded one; both consuming units are named"
