#!/usr/bin/env bash
# conveyor#3115 — extend the ArchiMate profile with the plateau kind and the
# transition / Implementation & Migration elements and model plateaus in ArchiMate
# (owner decision 2026-12-19, Table B #7).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/plateau_profile_extension.sh PLAT.1
#   bash scripts/ci/tests/plateau_profile_extension.sh PLAT.2
# Reads committed source and test files only: no network, no clock, no database,
# no cargo compile.
#
# @verify=PLAT.1 the profile carries the plateau kind and the Implementation & Migration
#                 transition element (61 kinds / 11 relationships, registry matrix), its unit
#                 tests assert the extended layer, XMI maps both kinds, and the modelling-skill
#                 checker agrees
# @verify=PLAT.2 a plateau model authored in ArchiMate validates against the extended profile
#                 and binds a Migration viewpoint through the repo's offline model checker
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import json
import re
import subprocess
import sys
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
errors = []


def read(path):
    try:
        return (ROOT / path).read_text(encoding="utf-8")
    except OSError as error:
        errors.append(f"{path} is unreadable: {error}")
        return ""


def block_after(text, marker, stop):
    """Text from `marker` to the next `stop` marker, or the end."""
    start = text.find(marker)
    if start < 0:
        return ""
    end = text.find(stop, start + len(marker))
    return text[start : end if end >= 0 else len(text)]


def static_body(text, name):
    match = re.search(rf"pub static {name}\b[^=]*=\s*&\[(.*?)\];", text, re.S)
    return match.group(1) if match else ""


def archimate_profile():
    text = read("crates/domain/src/profile/archimate.rs")
    elements = re.findall(
        r'kind:\s*"([a-z_]+)",\s*layer:\s*Some\(Layer::([A-Za-z]+)\)',
        static_body(text, "ELEMENT_KINDS"),
    )
    relationships = {}
    for match in re.finditer(
        r'RelationshipKind\s*\{(.*?)\}', static_body(text, "RELATIONSHIP_KINDS"), re.S
    ):
        block = match.group(1)
        kind = re.search(r'kind:\s*"([a-z_]+)"', block)
        if not kind:
            continue
        if "RelationshipRule::Matrix" in block:
            relationships[kind.group(1)] = "Matrix"
        elif "RelationshipRule::SameLayer" in block:
            relationships[kind.group(1)] = "SameLayer"
        elif "RelationshipRule::Kinds" in block:
            relationships[kind.group(1)] = "Kinds"
        else:
            relationships[kind.group(1)] = "Any"
    return text, elements, relationships


def archimate_matrix():
    text = read("crates/domain/src/profile/archimate.rs")
    if "pub static MATRIX_TARGETS" not in text or "pub static RELATIONSHIP_MATRIX" not in text:
        return [], {}
    targets = re.findall(
        r'"([a-z_]+)"', text.split("pub static MATRIX_TARGETS", 1)[1].split("];", 1)[0]
    )
    rows = {
        (s, r): int(mask, 16)
        for s, r, mask in re.findall(
            r'\("([a-z_]+)",\s*"([a-z_]+)",\s*(0x[0-9a-fA-F]+)\)',
            text.split("pub static RELATIONSHIP_MATRIX", 1)[1].split("];", 1)[0],
        )
    }
    return targets, rows


MATRIX_TARGETS, MATRIX_ROWS = archimate_matrix()


def matrix_legal(kind, source_kind, target_kind):
    if not MATRIX_TARGETS:
        return False
    try:
        bit = MATRIX_TARGETS.index(target_kind)
    except ValueError:
        return False
    mask = MATRIX_ROWS.get((source_kind, kind))
    return mask is not None and bool((mask >> bit) & 1)


def run(args):
    completed = subprocess.run(args, cwd=str(ROOT), capture_output=True, text=True)
    return completed.returncode, (completed.stdout or "") + (completed.stderr or "")


FIVE = {"work_package", "deliverable", "implementation_event", "plateau", "gap"}
SAME_LAYER = {"composition", "aggregation", "specialization", "association"}
EXPECTED_PROGRAMME_KEYS = {
    "P-programme-2026",
    "P-programme-D1-spine",
    "P-programme-D2-governance",
    "P-programme-D3-knowledge",
    "P-programme-D4-loop",
    "P-programme-D5-product",
    "P-programme-TARGET",
}

if tag == "PLAT.1":
    source, elements, relationships = archimate_profile()
    if len(elements) != 61:
        errors.append(f"archimate.rs ELEMENT_KINDS has {len(elements)} kinds, expected 61")
    if len({k for k, _ in elements}) != len(elements):
        errors.append("archimate.rs ELEMENT_KINDS lists a kind twice")
    layers = {k: layer for k, layer in elements}
    implementation = {k for k, layer in elements if layer == "Implementation"}
    if implementation != FIVE:
        errors.append(
            "Implementation & Migration layer must be the five kinds "
            f"{sorted(FIVE)}, got {sorted(implementation)}"
        )
    for kind in ("plateau", "implementation_event"):
        if layers.get(kind) != "Implementation":
            errors.append(f"{kind} must be an in-profile Implementation & Migration kind")
    if "61 ArchiMate 3.2 element kinds and 11 relationship kinds" not in source:
        errors.append("archimate.rs module header does not state the 61-kind / 11-relationship profile")
    if len(relationships) != 11:
        errors.append(f"archimate.rs RELATIONSHIP_KINDS has {len(relationships)} kinds, expected 11")
    matrix = {k for k, rule in relationships.items() if rule == "Matrix"}
    if matrix != set(relationships):
        errors.append(
            f"every ArchiMate relationship must carry RelationshipRule::Matrix; matrix={sorted(matrix)}"
        )

    mod_text = read("crates/domain/src/profile/mod.rs")
    if "fn archimate_profile_has_61_element_kinds_and_11_relationships()" not in mod_text:
        errors.append("profile/mod.rs lacks the 61-element-kinds profile test")
    if "assert_eq!(profile.element_kinds.len(), 61)" not in mod_text:
        errors.append("profile/mod.rs does not assert 61 element kinds")
    if "assert_eq!(profile.relationship_kinds.len(), 11)" not in mod_text:
        errors.append("profile/mod.rs does not assert 11 relationship kinds")
    layer_test = block_after(
        mod_text,
        "fn archimate_profile_carries_the_implementation_and_migration_layer()",
        "\n    #[test]",
    )
    if not layer_test:
        errors.append("profile/mod.rs lacks the Implementation & Migration layer test")
    for needle in ("implementation_event", "plateau", "Layer::Implementation"):
        if needle not in layer_test:
            errors.append(f"the Implementation & Migration layer test does not name {needle}")
    registry_test = block_after(
        mod_text, "fn every_registry_kind_is_in_profile_and_none_is_invented()", "\n    #[test]"
    )
    if not registry_test:
        errors.append("profile/mod.rs lacks the 61-kind registry profile test")
    for kind in ("implementation_event", "plateau"):
        if f'"{kind}"' not in registry_test:
            errors.append(f"the registry profile test does not list {kind} as in profile")

    validate_text = read("crates/domain/src/validate.rs")
    plateau_test = block_after(
        validate_text,
        "fn a_plateau_aggregates_architecture_elements_and_sub_plateaus()",
        "\n    #[test]",
    )
    for needle in ("plateau", "capability", "aggregation"):
        if needle not in plateau_test:
            errors.append(f"the plateau aggregation test does not prove {needle}")
    cross_test = block_after(
        validate_text,
        "fn a_plateau_aggregation_of_an_implementation_element_is_illegal()",
        "\n    #[test]",
    )
    for needle in ("implementation_event", "illegal_relationship_endpoints"):
        if needle not in cross_test:
            errors.append(
                f"the illegal plateau implementation-element test does not assert {needle}"
            )

    xmi_text = read("crates/render/src/xmi.rs")
    for mapped in ('("implementation_event", "ImplementationEvent")', '("plateau", "Plateau")'):
        if mapped not in xmi_text:
            errors.append(f"crates/render/src/xmi.rs does not map {mapped}")

    for args in (
        [sys.executable, "-I", "scripts/ci/check-modelling-skills.py", "--skill", "archimate"],
        [sys.executable, "-I", "scripts/ci/check-modelling-skills.py", "--actions", "archimate"],
    ):
        code, out = run(args)
        if code != 0:
            errors.append(f"{' '.join(args[2:])} exited {code}: {out.strip().splitlines()[:2]}")

elif tag == "PLAT.2":
    manifest_path = Path("docs/architecture/conveyor-plateau/manifest.json")
    model_path = Path("docs/architecture/conveyor-plateau/models/plateau_hld.archimate.json")
    binding_path = Path("docs/architecture/conveyor-plateau/artefacts/application_migration.json")
    for path in (manifest_path, model_path, binding_path):
        if not (ROOT / path).is_file():
            errors.append(f"missing {path}")

    if not errors:
        manifest = json.loads(read(manifest_path))
        model = json.loads(read(model_path))
        binding = json.loads(read(binding_path))
        _, elements, relationships = archimate_profile()
        profile_kinds = dict(elements)
        profile_rels = relationships
        if not MATRIX_TARGETS or not MATRIX_ROWS:
            errors.append("the ArchiMate 3.2 relationship matrix was not parsed from archimate.rs")

        if manifest.get("project_key") != "CONVEYOR-PLATEAU":
            errors.append("manifest project_key must be CONVEYOR-PLATEAU")
        if {"path": str(model_path.relative_to("docs/architecture/conveyor-plateau"))} not in manifest.get("models", []):
            errors.append("manifest does not list the plateau model")
        if str(binding_path.relative_to("docs/architecture/conveyor-plateau")) not in manifest.get("artefacts", []):
            errors.append("manifest does not list the application_migration binding")
        sources = " ".join(manifest.get("sources") or [])
        for cited in (
            "docs/plans/architecture/plateau-plan.md",
            "docs/conveyor-strategy-architecture-2026-12-19/DECISION-REGISTER.md",
            "crates/domain/src/profile/archimate.rs",
        ):
            if cited not in sources:
                errors.append(f"manifest sources do not cite {cited}")
        for entry in manifest.get("sources") or []:
            token = str(entry).split(" ")[0].split("§")[0].split(",")[0]
            if token.startswith(("docs/", "crates/", "scripts/", "seed/")) and not (ROOT / token).exists():
                errors.append(f"manifest source does not resolve at HEAD: {token}")

        if model.get("language") != "archimate" or model.get("language_version") != "3.2":
            errors.append("model must be ArchiMate 3.2")
        if not str(model.get("phase_code") or "").strip() or not str(model.get("plateau") or "").strip():
            errors.append("model must name phase_code and plateau")
        model_elements = model.get("elements") or []
        by_key = {}
        for element in model_elements:
            key = element.get("key")
            if not key or key in by_key:
                errors.append(f"model element key missing or duplicated: {key!r}")
                continue
            by_key[key] = element
            kind = element.get("kind")
            if kind not in profile_kinds:
                errors.append(f"element {key!r} kind {kind!r} is out of the extended profile")
        model_rels = model.get("relationships") or []
        rel_by_key = {}
        for relationship in model_rels:
            key = relationship.get("key")
            if not key or key in rel_by_key:
                errors.append(f"relationship key missing or duplicated: {key!r}")
                continue
            rel_by_key[key] = relationship
            kind = relationship.get("kind")
            if kind not in profile_rels:
                errors.append(f"relationship {key!r} kind {kind!r} is out of profile")
                continue
            source = by_key.get(relationship.get("source"))
            target = by_key.get(relationship.get("target"))
            if source is None or target is None:
                errors.append(f"relationship {key!r} names an undeclared element")
                continue
            if profile_rels.get(kind) == "Matrix":
                sk = source.get("kind")
                tk = target.get("kind")
                if sk in profile_kinds and tk in profile_kinds and not matrix_legal(
                    kind, sk, tk
                ):
                    errors.append(
                        f"relationship {key!r}: illegal {kind} under the ArchiMate 3.2 matrix "
                        f"({sk} -> {tk})"
                    )

        kinds_used = {e.get("kind") for e in model_elements}
        for required in ("plateau", "implementation_event", "work_package", "deliverable", "gap"):
            if required not in kinds_used:
                errors.append(f"plateau model does not use the Implementation kind {required}")
        plateaus = [e for e in model_elements if e.get("kind") == "plateau"]
        program_names = " ".join(str(e.get("name", "")) for e in plateaus)
        for key in sorted(EXPECTED_PROGRAMME_KEYS):
            if key not in program_names:
                errors.append(f"plateau model lacks the programme plateau {key}")
        tranche_count = sum(1 for e in plateaus if str(e.get("name", "")).startswith("P-tranche-"))
        if tranche_count != 17:
            errors.append(f"plateau model has {tranche_count} tranche sub-plateaus, expected 17")
        plateau_plan = read("docs/plans/architecture/plateau-plan.md")
        for key in sorted(EXPECTED_PROGRAMME_KEYS):
            if key not in plateau_plan:
                errors.append(f"plateau-plan.md does not name {key}")

        if not any(
            r.get("kind") == "aggregation"
            and (by_key.get(r.get("source")) or {}).get("kind") == "plateau"
            and (by_key.get(r.get("target")) or {}).get("kind") == "plateau"
            for r in model_rels
        ):
            errors.append("plateau model has no plateau-to-sub-plateau aggregation")
        if not any(
            r.get("kind") == "triggering"
            and (by_key.get(r.get("source")) or {}).get("kind") == "implementation_event"
            for r in model_rels
        ):
            errors.append("plateau model has no implementation_event transition trigger")

        views = model.get("views") or []
        view = next((v for v in views if v.get("key") == "view-programme-plateau-roadmap"), None)
        if view is None:
            errors.append("model lacks view-programme-plateau-roadmap")
        else:
            if view.get("kind") != "archimate_view":
                errors.append("roadmap view must be an archimate_view")
            if view.get("artifact_type_key") != "application_migration":
                errors.append("roadmap view must bind artifact_type_key application_migration")
            meta = view.get("meta") or {}
            if meta.get("viewpoint") != "Implementation & Migration / Migration":
                errors.append("roadmap view meta.viewpoint must be Implementation & Migration / Migration")
            if meta.get("metamodel") != "ArchiMate 3.2":
                errors.append("roadmap view meta.metamodel must be ArchiMate 3.2")
            placed = [o.get("element") for o in view.get("objects") or []]
            if not placed:
                errors.append("roadmap view places no elements")
            if len(set(placed)) != len(placed):
                errors.append("roadmap view places an element twice")
            for key in placed:
                if key not in by_key:
                    errors.append(f"roadmap view places undeclared element {key!r}")
            connections = view.get("connections") or []
            if not connections:
                errors.append("roadmap view draws no relationships")
            for key in connections:
                relationship = rel_by_key.get(key)
                if relationship is None:
                    errors.append(f"roadmap view draws undeclared relationship {key!r}")
                elif relationship.get("source") not in placed or relationship.get("target") not in placed:
                    errors.append(f"roadmap view draws {key!r} whose ends are not both placed")

        if binding.get("artifact_type_key") != view.get("artifact_type_key"):
            errors.append("binding artifact_type_key differs from the view's")
        if binding.get("view") != "view-programme-plateau-roadmap":
            errors.append("binding must name view-programme-plateau-roadmap")
        if Path(str(binding.get("model", ""))).name != model_path.name:
            errors.append("binding must name models/plateau_hld.archimate.json")
        if binding.get("ruleset") != "conveyor-archimate-3.2-v1":
            errors.append("binding ruleset must be conveyor-archimate-3.2-v1")
        if binding.get("entries_from_view") is False:
            errors.append("binding entries_from_view must not be false")

    code, out = run(
        [sys.executable, "-I", "scripts/model-artefacts.py", "--check", "--project", "CONVEYOR-PLATEAU"]
    )
    if code != 0:
        errors.append(f"model-artefacts.py --check --project CONVEYOR-PLATEAU exited {code}: {out.strip()}")
else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)

if errors:
    for error in errors:
        print(f"FAIL: {tag} {error}")
    sys.exit(1)

if tag == "PLAT.1":
    print(
        "ok: PLAT.1 profile carries plateau and implementation_event (61 kinds, 11 relationships, registry matrix); "
        "profile tests, validate tests, XMI mapping and the modelling-skill checker agree"
    )
else:
    print(
        "ok: PLAT.2 the CONVEYOR-PLATEAU ArchiMate plateau model validates against the extended profile "
        "and binds the Implementation & Migration / Migration view"
    )
PY
  then
    fail=1
  fi
}

case "$scenario" in
  PLAT.1 | PLAT.2) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/plateau_profile_extension.sh PLAT.1|PLAT.2" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "plateau_profile_extension: FAIL" >&2
  exit 1
fi
