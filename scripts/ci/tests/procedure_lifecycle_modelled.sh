#!/usr/bin/env bash
# T16's procedure-lifecycle model (conveyor#1577 @verify=bpmn-lifecycle-modelled). Offline:
#   1. every procedure action the registry row names has a step in the model;
#   2. both supersede forms are stated (in place, and the new-version fork t16 records);
#   3. the model passes the official BPMN 2.0 schema and the semantic rules;
#   4. the manifest cites the binding JSON and the binding's `xml` resolves.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

MODEL="docs/architecture/t16/models/procedure_lifecycle.bpmn"
BINDING="docs/architecture/t16/models/procedure_lifecycle.json"
MANIFEST="docs/architecture/t16/manifest.json"
fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

[ -f "$MODEL" ] && ok "the lifecycle model exists" || bad "no $MODEL"

# 1. Every procedure action in the registry row is a step (its id names the action).
for action in create get list update retire; do
  if grep -q "procedures\.$action" "$MODEL"; then
    ok "procedures.$action is a step"
  else
    bad "procedures.$action is not in the model"
  fi
done

# 2. Both supersede forms are stated: the in-place one and t16's new-version alternative.
grep -q 'supersede_in_place' "$MODEL" \
  && ok "the in-place supersede is stated" \
  || bad "the in-place supersede is absent"
grep -q 'supersede_new_version' "$MODEL" \
  && ok "the new-version supersede (t16's alternative) is stated" \
  || bad "the new-version supersede is absent"

# 4. The manifest cites the binding JSON (never the .bpmn directly) and the xml resolves.
if python3 -I - "$MANIFEST" "$BINDING" <<'PY'
import json
import sys

manifest = json.load(open(sys.argv[1], encoding="utf-8"))
binding = json.load(open(sys.argv[2], encoding="utf-8"))
assert binding["artifact_type_key"] == "process_flow", binding.get("artifact_type_key")
assert binding["xml"] == "models/procedure_lifecycle.bpmn", binding.get("xml")
assert "models/procedure_lifecycle.json" in manifest.get("processes", []), manifest.get(
    "processes"
)
PY
then
  ok "the manifest cites the binding and the binding's xml resolves"
else
  bad "the manifest/binding citation is broken"
fi

# 3. The official schema plus the semantic rules; this model is clean, not grandfathered.
if python3 -I scripts/ci/bpmn-validate.py --source "$MODEL" >/dev/null; then
  ok "the model passes the official schema and the semantic rules"
else
  bad "the model fails the official validation"
fi

if [ "$fail" -ne 0 ]; then
  echo "procedure_lifecycle_modelled: FAILED"
  exit 1
fi
echo "procedure_lifecycle_modelled: passed"
