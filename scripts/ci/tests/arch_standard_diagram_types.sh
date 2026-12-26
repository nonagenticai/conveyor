#!/usr/bin/env bash
# WP-2 / WP-3 seeds — the seeded standard diagram/catalog types (migration 0286) and the
# STUDIO / W2V-GAP / W2V-UI UML bindings.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_standard_diagram_types.sh STDTPL.1
#   bash scripts/ci/tests/arch_standard_diagram_types.sh STDTPL.2
#
# Reads committed files only: no network, no clock, no database, no cargo compile.
#
# @verify=STDTPL.1 seed_standard_tx declares 64 rows and carries the seventeen new keys with
#                 their expected kind/phase/plateau (two UML diagram families at c/hld, thirteen
#                 ArchiMate 3.2 standard viewpoints by layer-to-phase convention, and the two
#                 Preliminary catalog types owner-decided 2026-12-23); migration
#                 0286_architecture_standard_diagram_types.sql exists with all seventeen keys in
#                 the NO FORCE/FORCE RLS idempotent backfill pattern and migrate.rs pins 278.
# @verify=STDTPL.2 STUDIO, W2V-GAP and W2V-UI each bind every model view to component_diagram or
#                 sequence_diagram and pass `model-artefacts.py --check`; a tampered fixture
#                 (unbound model or a missing/unknown type key) is refused.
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
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

# The seventeen rows this unit adds: (key, name, artifact_kind, phase_code, plateau, position).
EXPECTED = [
    ("component_diagram", "Component Diagram", "diagram", "c", "hld", 47),
    ("package_diagram", "Package Diagram", "diagram", "c", "hld", 48),
    ("organization", "Organization", "diagram", "b", "hld", 49),
    ("business_process_cooperation", "Business Process Cooperation", "diagram", "b", "hld", 50),
    ("product", "Product", "diagram", "b", "hld", 51),
    ("application_cooperation", "Application Cooperation", "diagram", "c", "hld", 52),
    ("application_structure", "Application Structure", "diagram", "c", "hld", 53),
    ("application_usage", "Application Usage", "diagram", "c", "hld", 54),
    ("service_realization", "Service Realization", "diagram", "c", "hld", 55),
    ("physical", "Physical", "diagram", "d", "hld", 56),
    ("requirements_realization", "Requirements Realization", "diagram", "a", "psa", 57),
    ("strategy", "Strategy", "diagram", "a", "psa", 58),
    ("outcome_realization", "Outcome Realization", "diagram", "a", "psa", 59),
    ("resource", "Resource Map", "diagram", "a", "psa", 60),
    ("layered", "Layered", "diagram", "preliminary", "psa", 61),
    ("terminology_register", "Terminology Register", "catalog", "preliminary", "psa", 62),
    ("project_plan", "Architecture Capability Project Plan", "catalog", "preliminary", "psa", 63),
]
EXPECTED_BY_KEY = {row[0]: row for row in EXPECTED}
MIGRATION = "migrations/0286_architecture_standard_diagram_types.sql"


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(rel):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"cannot read {rel}: {exc}")
        return ""


def parse_seed_rows():
    text = read("crates/store/src/architecture.rs")
    if not text:
        return []
    match = re.search(r"pub async fn seed_standard_tx", text)
    if not match:
        error("crates/store/src/architecture.rs: seed_standard_tx not found")
        return []
    block = text[match.end():]
    header = re.search(r"let rows: \[StandardSeedRow<'_>; (\d+)\] = \[", block)
    if not header:
        error("seed_standard_tx: typed StandardSeedRow array not found")
        return []
    if int(header.group(1)) != 64:
        error(f"seed_standard_tx declares {header.group(1)} rows, expected 64")
    segment = block[header.end():].split("];", 1)[0]
    return re.findall(
        r'\(\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)",\s*'
        r'(true|false),\s*(None|Some\("[^"]*"\))\s*,?\s*\)',
        segment,
        re.S,
    )


def check_seed():
    rows = parse_seed_rows()
    if len(rows) != 64:
        error(f"seed_standard_tx parsed {len(rows)} rows, expected 64")
    by_key = {row[0]: row for row in rows}
    for key, (want_key, want_name, want_kind, want_phase, want_plateau, _pos) in EXPECTED_BY_KEY.items():
        row = by_key.get(key)
        if row is None:
            error(f"seed_standard_tx is missing {key}")
            continue
        got_key, got_name, got_kind, got_phase, got_plateau, got_mandatory, got_extent = row
        if got_key != want_key or got_name != want_name:
            error(f"seed row {key}: key/name {got_key!r}/{got_name!r} != {want_key!r}/{want_name!r}")
        if (got_kind, got_phase, got_plateau) != (want_kind, want_phase, want_plateau):
            error(
                f"seed row {key}: kind/phase/plateau {got_kind!r}/{got_phase!r}/{got_plateau!r} "
                f"!= {want_kind!r}/{want_phase!r}/{want_plateau!r}"
            )
        if got_mandatory != "false":
            error(f"seed row {key}: mandatory is {got_mandatory}, expected false")
        if got_extent != "None":
            error(f"seed row {key}: chart_extent is {got_extent}, expected None")
    keys = [row[0] for row in rows]
    if len(set(keys)) != len(keys):
        error("seed_standard_tx repeats an artifact_type key")


def check_migration():
    path = ROOT / MIGRATION
    if not path.is_file():
        error(f"{MIGRATION} is missing")
        return
    text = path.read_text(encoding="utf-8")
    for needle in (
        "NO FORCE ROW LEVEL SECURITY",
        "FORCE ROW LEVEL SECURITY",
        "ON CONFLICT (tenant_id, key, phase_code, plateau) DO NOTHING",
        "(tenant_id, key, name, artifact_kind, phase_code, plateau, mandatory, position)",
    ):
        if needle not in text:
            error(f"{MIGRATION} lacks {needle!r}")
    for key in EXPECTED_BY_KEY:
        if f"'{key}'" not in text:
            error(f"{MIGRATION} does not create artifact_type {key}")
    match = re.search(r"CROSS JOIN \(VALUES(.*?)\)\s*AS v\(", text, re.S)
    if not match:
        error(f"{MIGRATION}: VALUES block not found")
        return
    rows = re.findall(
        r"\('([a-z_]+)',\s*'([^']*)',\s*'(diagram|catalog)',\s*'([a-z]+)',\s*'([a-z]+)',\s*(\d+)\)",
        match.group(1),
    )
    if len(rows) != len(EXPECTED):
        error(f"{MIGRATION}: parsed {len(rows)} VALUES rows, expected {len(EXPECTED)}")
    by_key = {row[0]: row for row in rows}
    for key, (want_key, want_name, want_kind, want_phase, want_plateau, want_pos) in EXPECTED_BY_KEY.items():
        row = by_key.get(key)
        if row is None:
            error(f"{MIGRATION} is missing {key}")
            continue
        got_key, got_name, got_kind, got_phase, got_plateau, got_pos = row
        if (got_name, got_kind, got_phase, got_plateau, int(got_pos)) != (
            want_name, want_kind, want_phase, want_plateau, want_pos
        ):
            error(
                f"{MIGRATION} row {key}: {got_name!r}/{got_kind!r}/{got_phase!r}/"
                f"{got_plateau!r}/{got_pos} != expected {want_name!r}/{want_kind!r}/"
                f"{want_phase!r}/{want_plateau!r}/{want_pos}"
            )


def check_ledger():
    text = read("crates/store/src/migrate.rs")
    if not text:
        return
    if not re.search(
        r'\(\s*286,\s*"architecture standard diagram types"\.to_owned\(\)\s*,?\s*\)', text
    ):
        error("crates/store/src/migrate.rs does not pin (286, architecture standard diagram types)")
    versions = [
        int(v)
        for v in re.findall(r'\(\s*(\d+),\s*"[^"]+"\.to_owned\(\)\s*,?\s*\)', text)
    ]
    if not versions or max(versions) != 330:
        error(f"crates/store/src/migrate.rs highest ledger version is {max(versions) if versions else None}, expected 330")


def stdtpl_1():
    check_seed()
    check_migration()
    check_ledger()


def run_check_project(project):
    completed = subprocess.run(
        [sys.executable, "-I", "scripts/model-artefacts.py", "--check", "--project", project],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    return completed.returncode, (completed.stdout + completed.stderr).strip()


def check_project_bindings(project):
    directory = ROOT / "docs" / "architecture" / project.lower()
    manifest_path = directory / "manifest.json"
    if not manifest_path.is_file():
        error(f"{project}: manifest.json is missing")
        return
    try:
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        error(f"{project}: manifest.json is not JSON: {exc}")
        return
    artefacts = manifest.get("artefacts") or []
    if not artefacts:
        error(f"{project}: manifest artifacts list is empty")
    uml = (manifest.get("notation") or {}).get("uml") or {}
    keys = uml.get("keys") or []
    for key in ("component_diagram", "sequence_diagram"):
        if key not in keys:
            error(f"{project}: notation.uml.keys does not declare {key}")
    seen_types = set()
    for rel in artefacts:
        binding_path = directory / rel
        if not binding_path.is_file():
            error(f"{project}: binding {rel} does not exist")
            continue
        binding = json.loads(binding_path.read_text(encoding="utf-8"))
        type_key = binding.get("artifact_type_key")
        if type_key not in ("component_diagram", "sequence_diagram"):
            error(f"{project}: binding {rel} has artifact_type_key {type_key!r}")
            continue
        seen_types.add(type_key)
        model_path = directory / str(binding.get("model") or "")
        if not model_path.is_file():
            error(f"{project}: binding {rel} names missing model {binding.get('model')!r}")
            continue
        model = json.loads(model_path.read_text(encoding="utf-8"))
        view = next(
            (v for v in model.get("views") or [] if v.get("key") == binding.get("view")), None
        )
        if view is None:
            error(f"{project}: binding {rel} names missing view {binding.get('view')!r}")
            continue
        if view.get("artifact_type_key") != type_key:
            error(
                f"{project}: binding {rel} type {type_key!r} != view {view.get('key')!r} "
                f"artifact_type_key {view.get('artifact_type_key')!r}"
            )
    for key in ("component_diagram", "sequence_diagram"):
        if key not in seen_types:
            error(f"{project}: no binding carries {key}")
    # Every view in the model carries one of the two seeded type keys and is bound.
    bound_views = set()
    for rel in artefacts:
        binding_path = directory / rel
        if binding_path.is_file():
            bound_views.add(json.loads(binding_path.read_text(encoding="utf-8")).get("view"))
    for model_entry in manifest.get("models") or []:
        model_path = directory / model_entry["path"]
        if not model_path.is_file():
            error(f"{project}: model {model_entry['path']} is missing")
            continue
        model = json.loads(model_path.read_text(encoding="utf-8"))
        for view in model.get("views") or []:
            if view.get("artifact_type_key") not in ("component_diagram", "sequence_diagram"):
                error(f"{project}: view {view.get('key')!r} carries no seeded type key")
            if view.get("key") not in bound_views:
                error(f"{project}: view {view.get('key')!r} has no binding")


def copy_minimal_tree(destination):
    """Copy only what model-artefacts.py --check reads for one project."""
    for rel in ("scripts/model-artefacts.py", "scripts/ci/check-modelling-skills.py",
                "crates/domain/src/profile/archimate.rs", "crates/domain/src/profile/uml.rs"):
        src = ROOT / rel
        dst = destination / rel
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src, dst)
    src_project = ROOT / "docs" / "architecture" / "studio"
    dst_project = destination / "docs" / "architecture" / "studio"
    dst_project.parent.mkdir(parents=True, exist_ok=True)
    shutil.copytree(src_project, dst_project)


def tampered_check(mutate, label):
    with tempfile.TemporaryDirectory(prefix="stdtpl-") as tmp:
        root = Path(tmp)
        copy_minimal_tree(root)
        mutate(root)
        completed = subprocess.run(
            [sys.executable, "-I", "scripts/model-artefacts.py", "--check", "--project", "STUDIO"],
            cwd=root,
            capture_output=True,
            text=True,
        )
        if completed.returncode == 0:
            error(f"negative fixture {label} was accepted: {(completed.stdout + completed.stderr).strip()}")


def mutate_unbound(root):
    path = root / "docs" / "architecture" / "studio" / "manifest.json"
    manifest = json.loads(path.read_text(encoding="utf-8"))
    manifest["artefacts"] = []
    path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")


def mutate_unknown_type(root):
    path = root / "docs" / "architecture" / "studio" / "artefacts" / "component_surface.json"
    binding = json.loads(path.read_text(encoding="utf-8"))
    binding["artifact_type_key"] = "widget_diagram"
    path.write_text(json.dumps(binding, indent=2) + "\n", encoding="utf-8")


def stdtpl_2():
    for project in ("STUDIO", "W2V-GAP", "W2V-UI"):
        code, output = run_check_project(project)
        if code != 0:
            error(f"model-artefacts.py --check --project {project} exited {code}: {output}")
        check_project_bindings(project)
    tampered_check(mutate_unbound, "unbound model")
    tampered_check(mutate_unknown_type, "unknown type key")


if tag == "STDTPL.1":
    stdtpl_1()
elif tag == "STDTPL.2":
    stdtpl_2()
else:
    error(f"unknown scenario {tag}")

if ERRORS:
    for line in ERRORS:
        print("FAIL:", line)
    sys.exit(1)
print(f"ok: {tag} passed")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  ""|STDTPL.1|STDTPL.2)
    if [ -z "$scenario" ] || [ "$scenario" = "STDTPL.1" ]; then run_check STDTPL.1; fi
    if [ -z "$scenario" ] || [ "$scenario" = "STDTPL.2" ]; then run_check STDTPL.2; fi
    ;;
  *)
    echo "FAIL: unknown scenario: $scenario (expected STDTPL.1 or STDTPL.2)" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  exit 1
fi
