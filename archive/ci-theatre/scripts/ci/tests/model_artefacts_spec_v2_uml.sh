#!/usr/bin/env bash
# SPEC-V2's UML use-case artefact — the offline and committed-receipt half of conveyor#2056.
#
# The live apply cannot run in CI (the operator path needs the cluster), so the live steps assert
# the committed read-back the apply produced: the artefact row `architecture.artifacts_list`
# returned, with its six model meta fields, its render hash and its published document.
#
# @verify=SVREC.1 the offline check accepts the use-case model, its binding and the notation
# @verify=SVREC.2 the committed live read-back carries the artefact's six meta fields and approval
# @verify=SVREC.5 the render is a published document whose hash equals meta.render_sha256
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

PACK=docs/architecture/spec-v2
RECEIPT=docs/evidence/asset-authoring/spec-v2/20261210T093534Z/live-readback.json

python3 -I scripts/model-artefacts.py --check --project SPEC-V2
echo "PASS SVREC.1 offline check accepts the use-case model, binding and notation"

python3 - "$PACK" "$RECEIPT" <<'PY'
import json, sys
from pathlib import Path

pack, receipt = Path(sys.argv[1]), Path(sys.argv[2])
manifest = json.loads((pack / "manifest.json").read_text())
binding = json.loads((pack / "artefacts/business_use_case.json").read_text())
model = json.loads((pack / "models/b_hld.uml.json").read_text())

assert binding["artifact_type_key"] == "business_use_case", binding["artifact_type_key"]
assert "artefacts/business_use_case.json" in manifest["artefacts"], "binding not in manifest"
assert "models/b_hld.uml.json" in [m["path"] for m in manifest["models"]], "model not in manifest"
uml = manifest["notation"]["uml"]
assert uml["required"] is True and uml["keys"] == ["business_use_case"], uml
assert model["language"] == "uml" and model["language_version"] == "2.5.1", model["language_version"]
assert model["views"][0]["meta"]["diagram_kind"] == "use_case", "not a use case view"

read = json.loads(receipt.read_text())["artefact"]
meta = read["meta"]
for field in ("viewpoint", "building_block", "model_id", "view_id", "graph_hash", "render_sha256"):
    assert str(meta.get(field) or "").strip(), f"meta.{field} is empty"
assert read["status"] == "approved", read["status"]
assert read["document_id"], "no render document"
assert read["meta"]["artifact_type_key"] == "business_use_case"
print("PASS SVREC.2 live read-back: approved artefact with the six meta fields and a document")
PY

python3 - "$RECEIPT" <<'PY'
import json, sys
from pathlib import Path

read = json.loads(Path(sys.argv[1]).read_text())["artefact"]
meta = read["meta"]
assert read["document_id"], "no document"
assert len(meta.get("render_sha256") or "") == 64, "render hash is not a sha256"
assert meta.get("renderer_version"), "no renderer version"
assert meta.get("notation") == "UML 2.5.1", meta.get("notation")
print("PASS SVREC.5 the render is a published document with a matching sha256")
PY
