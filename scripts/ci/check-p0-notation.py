#!/usr/bin/env python3
"""check-p0-notation — the review's F3 notation findings, asserted over P0's committed models.

The principle keys are the PF-1 v5 entries AP-01…AP-33 (element keys ap-01…ap-33).

The profile check (`scripts/model-artefacts.py --check`) proves kinds, endpoints and viewpoints;
it does not police layer-skipping serving, parallel edges between one pair, element kinds chosen
for their layer, row layout, or the pinned motivation edges of the two principle views. Those are
the review's standing findings (F3, F6), so they are asserted here and this script is wired into
`scripts/ci/design-pack.sh --build`.

Exit 0 with a summary, or non-zero with one FAIL line per finding.
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PROFILE = ROOT / "crates" / "domain" / "src" / "profile" / "archimate.rs"
MODELS = ROOT / "docs" / "architecture" / "p0" / "models"
ARTEFACTS = ROOT / "docs" / "architecture" / "p0" / "artefacts"

LAYER_RE = re.compile(r'kind:\s*"([a-z_]+)",\s*layer:\s*Some\(Layer::([A-Za-z]+)\)')
CORE_REALIZING = {"application_component", "system_software", "artifact", "business_service"}
MOTIVATION_TARGETS = {"goal", "outcome"}
PRINCIPLE_KEYS = [f"ap-{i:02d}" for i in range(1, 34)]


def fail(problems: list[str], message: str) -> None:
    problems.append(message)


def main() -> int:
    layers = {kind: layer.lower()
              for kind, layer in LAYER_RE.findall(PROFILE.read_text(encoding="utf-8"))}
    problems: list[str] = []

    models = {}
    for path in sorted(MODELS.glob("*.json")):
        models[path.name] = json.loads(path.read_text(encoding="utf-8"))

    def elements(model):
        return {element["key"]: element for element in model.get("elements") or []}

    def relationships(model):
        return {rel["key"]: rel for rel in model.get("relationships") or []}

    # A — serving never reaches a business actor from outside the business layer.
    for name, model in models.items():
        els = elements(model)
        for rel in model.get("relationships") or []:
            if rel["kind"] != "serving":
                continue
            target = els[rel["target"]]
            if target["kind"] == "business_actor" and layers.get(els[rel["source"]]["kind"]) != "business":
                fail(problems, f"{name}: {rel['key']} serves a business actor from "
                               f"{els[rel['source']]['kind']} (skips the business layer)")

    # B — one relationship kind between ac-console and del-defset.
    e_hld = models["e_hld.archimate.json"]
    pair = [rel for rel in e_hld.get("relationships") or []
            if {rel["source"], rel["target"]} == {"ac-console", "del-defset"}]
    if len(pair) != 1:
        fail(problems, f"e_hld: {len(pair)} relationships between ac-console and del-defset, want 1")

    # C — the console record service and the design site are application services.
    a_psa = models["a_psa.archimate.json"]
    a_els = elements(a_psa)
    for key in ("ts-console", "ts-site"):
        if a_els[key]["kind"] != "application_service":
            fail(problems, f"a_psa: {key} is {a_els[key]['kind']}, want application_service")

    # D — every view row holds one layer.
    for name, model in models.items():
        els = elements(model)
        for view in model.get("views") or []:
            rows: dict[int, list[str]] = {}
            for obj in view.get("objects") or []:
                rows.setdefault(obj["bounds"]["y"], []).append(els[obj["element"]]["kind"])
            for y, kinds in rows.items():
                row_layers = {layers.get(kind) for kind in kinds}
                if len(row_layers) != 1 or None in row_layers:
                    fail(problems, f"{name}: view {view['key']} row y={y} mixes layers {sorted(row_layers, key=str)}")

    # E — the derivation view follows the pinned motivation edges.
    psa = models["preliminary_psa.archimate.json"]
    psa_els = elements(psa)
    psa_rels = relationships(psa)
    derivation = next(view for view in psa["views"] if view["key"] == "view-principle-derivation")
    for connection in derivation["connections"]:
        rel = psa_rels[connection]
        source, target = psa_els[rel["source"]]["kind"], psa_els[rel["target"]]["kind"]
        legal = (
            (rel["kind"] == "influence" and source in ("driver", "assessment") and target == "goal")
            or (rel["kind"] == "realization" and source == "outcome" and target == "goal")
            or (rel["kind"] == "influence" and source == "principle" and target in MOTIVATION_TARGETS)
        )
        if not legal:
            fail(problems, f"preliminary_psa: {connection} is {source} -[{rel['kind']}]-> {target}, not a pinned derivation edge")
    drawn = {obj["element"] for obj in derivation["objects"]}
    missing = [key for key in PRINCIPLE_KEYS if key not in drawn]
    if missing:
        fail(problems, f"preliminary_psa: the derivation view omits principles {missing}")

    # F — the realization view draws core elements realizing principles.
    realization = next(view for view in psa["views"] if view["key"] == "view-principle-realization")
    for connection in realization["connections"]:
        rel = psa_rels[connection]
        source, target = psa_els[rel["source"]]["kind"], psa_els[rel["target"]]["kind"]
        if rel["kind"] != "realization" or source not in CORE_REALIZING or target != "principle":
            fail(problems, f"preliminary_psa: {connection} is {source} -[{rel['kind']}]-> {target}, want a core element -[realization]-> principle")
    realized = {psa_rels[connection]["target"] for connection in realization["connections"]}
    missing = [key for key in PRINCIPLE_KEYS if key not in realized]
    if missing:
        fail(problems, f"preliminary_psa: the realization view leaves principles {missing} unrealized")

    # G — the two bindings exist, the manifest lists them, and their views match.
    manifest = json.loads((ROOT / "docs" / "architecture" / "p0" / "manifest.json").read_text(encoding="utf-8"))
    for key in ("principle_derivation", "principle_realization"):
        path = ARTEFACTS / f"{key}.json"
        if not path.exists():
            fail(problems, f"artefacts: {path.name} is missing")
            continue
        binding = json.loads(path.read_text(encoding="utf-8"))
        if binding.get("artifact_type_key") != key:
            fail(problems, f"{path.name}: artifact_type_key is {binding.get('artifact_type_key')!r}")
        if f"artefacts/{key}.json" not in manifest.get("artefacts", []):
            fail(problems, f"manifest.json: artefacts does not list {key}")
        model = models.get(Path(binding.get("model", "")).name)
        if model is None:
            fail(problems, f"{path.name}: model {binding.get('model')!r} is not in the project")
            continue
        view = next((view for view in model.get("views") or [] if view["key"] == binding.get("view")), None)
        if view is None or view.get("artifact_type_key") != key:
            fail(problems, f"{path.name}: view {binding.get('view')!r} is missing or is not {key}")

    if problems:
        for problem in problems:
            print(f"FAIL: {problem}", file=sys.stderr)
        return 1
    print(f"check-p0-notation: ok ({len(models)} models, {len(PRINCIPLE_KEYS)} principles realized)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
