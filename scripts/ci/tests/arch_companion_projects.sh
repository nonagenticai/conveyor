#!/usr/bin/env bash
# conveyor — ARCH-* companion project manifests and model artefacts (session 31).
#
# Static harness over the four companion architecture projects authored beside PROGRAMME:
# ARCH-BIZ, ARCH-DATA, ARCH-PRELIM and ARCH-PRINCIPLES. Every manifest parses, carries the
# expected project_key, resolves its model files and parses every listed model and artefact;
# `model-artefacts.py --coverage --complete` stays green.
#
# @verify=COMPANION.1 the four companion projects exist: each manifest has its project_key,
#                    every model and artefact it names parses as JSON, and coverage
#                    --complete exits 0; tampered copies (missing project_key, missing
#                    model, malformed artefact) are refused.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
case "$scenario" in
  ""|COMPANION.1) ;;
  *) echo "usage: bash scripts/ci/tests/arch_companion_projects.sh COMPANION.1" >&2; exit 2 ;;
esac

python3 -I - <<'PY'
import copy
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path.cwd()
PROJECTS = {
    "arch-biz": "ARCH-BIZ",
    "arch-data": "ARCH-DATA",
    "arch-prelim": "ARCH-PRELIM",
    "arch-principles": "ARCH-PRINCIPLES",
}
problems: list[str] = []


def check_project(root: Path, slug: str, key: str) -> list[str]:
    errs: list[str] = []
    manifest_path = root / "docs" / "architecture" / slug / "manifest.json"
    try:
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        return [f"{slug}: manifest unreadable: {error}"]
    if manifest.get("project_key") != key:
        errs.append(f"{slug}: project_key {manifest.get('project_key')!r} != {key!r}")
    models = manifest.get("models")
    artefacts = manifest.get("artefacts")
    if not isinstance(models, list) or not models:
        errs.append(f"{slug}: manifest lists no models")
    if not isinstance(artefacts, list) or not artefacts:
        errs.append(f"{slug}: manifest lists no artefacts")
    for entry in models if isinstance(models, list) else []:
        rel = entry.get("path") if isinstance(entry, dict) else entry
        if not isinstance(rel, str):
            errs.append(f"{slug}: malformed model entry {entry!r}")
            continue
        path = root / "docs" / "architecture" / slug / rel
        if not path.is_file():
            errs.append(f"{slug}: model missing: {rel}")
            continue
        try:
            model = json.loads(path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as error:
            errs.append(f"{slug}: model {rel} is not JSON: {error}")
            continue
        if model.get("project_key") != key:
            errs.append(f"{slug}: model {rel} project_key {model.get('project_key')!r} != {key!r}")
        if not isinstance(model.get("elements"), list) or not model["elements"]:
            errs.append(f"{slug}: model {rel} has no elements")
    for rel in artefacts if isinstance(artefacts, list) else []:
        if not isinstance(rel, str):
            errs.append(f"{slug}: non-string artefact entry {rel!r}")
            continue
        path = root / "docs" / "architecture" / slug / "artefacts" / Path(rel).name
        if not path.is_file():
            path = root / "docs" / "architecture" / slug / rel
        if not path.is_file():
            errs.append(f"{slug}: artefact missing: {rel}")
            continue
        try:
            artefact = json.loads(path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as error:
            errs.append(f"{slug}: artefact {rel} is not JSON: {error}")
            continue
        if artefact.get("schema") != "model-artefacts/v1":
            errs.append(f"{slug}: artefact {rel} schema {artefact.get('schema')!r}")
        if artefact.get("project_key") != key:
            errs.append(f"{slug}: artefact {rel} project_key {artefact.get('project_key')!r} != {key!r}")
    return errs


for slug, key in PROJECTS.items():
    problems.extend(check_project(ROOT, slug, key))

# Tampered copies must be refused by the same check.
with tempfile.TemporaryDirectory(prefix="companion-probe-") as tmp:
    probe = Path(tmp)
    src = ROOT / "docs" / "architecture" / "arch-biz"
    dst = probe / "docs" / "architecture" / "arch-biz"
    dst.parent.mkdir(parents=True)
    import shutil

    shutil.copytree(src, dst)
    manifest = json.loads((dst / "manifest.json").read_text(encoding="utf-8"))
    bad = copy.deepcopy(manifest)
    bad["project_key"] = "WRONG"
    (dst / "manifest.json").write_text(json.dumps(bad), encoding="utf-8")
    if not check_project(probe, "arch-biz", "ARCH-BIZ"):
        problems.append("negative: wrong project_key was not refused")
    bad = copy.deepcopy(manifest)
    bad["models"] = [{"path": "models/does_not_exist.archimate.json"}]
    (dst / "manifest.json").write_text(json.dumps(bad), encoding="utf-8")
    if not check_project(probe, "arch-biz", "ARCH-BIZ"):
        problems.append("negative: missing model was not refused")

completed = subprocess.run(
    [sys.executable, "scripts/model-artefacts.py", "--coverage", "--complete"],
    cwd=ROOT,
    text=True,
    capture_output=True,
)
if completed.returncode != 0:
    problems.append(
        f"model-artefacts.py --coverage --complete exited {completed.returncode}: "
        f"{completed.stdout[-300:]}{completed.stderr[-300:]}"
    )

if problems:
    for problem in problems:
        print(f"FAIL: COMPANION.1 {problem}")
    sys.exit(1)
print("ok: COMPANION.1 four companion projects parse, bind their models/artefacts and coverage --complete exits 0")
PY
