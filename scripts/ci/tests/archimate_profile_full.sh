#!/usr/bin/env bash
# conveyor — ArchiMate 3.2 profile completion (owner decision 2026-12-22): all 61 registry
# element kinds and the transcribed registry relationship-legality matrix (ruleset version 2).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/archimate_profile_full.sh ARCHPROF.1
#   bash scripts/ci/tests/archimate_profile_full.sh ARCHPROF.2
#   bash scripts/ci/tests/archimate_profile_full.sh ARCHPROF.3
#   bash scripts/ci/tests/archimate_profile_full.sh ARCHPROF.4
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=ARCHPROF.1 the profile carries all 61 ArchiMate 3.2 registry element kinds across
#                 the eight layers (Business 13, Application 9, Technology 13, Physical 4,
#                 Strategy 4, Motivation 10, Implementation & Migration 5, Composite 3), with
#                 Layer::Physical and the 61-kind profile test.
# @verify=ARCHPROF.2 every ArchiMate relationship carries RelationshipRule::Matrix; the
#                 transcribed matrix has 671 (source, relationship) rows, 11,443 allowed
#                 triples over the 61 x 11 x 61 grid, and relationship_allowed answers the
#                 sampled legal and illegal cells; the validator consults it.
# @verify=ARCHPROF.3 the XMI element-type table maps all 61 profile kinds to their ArchiMate
#                 exchange types, one entry per kind.
# @verify=ARCHPROF.4 the current-profile docs and skills state 61 kinds / 11 relationships and
#                 the registry matrix, with no stale 32-kind or same-layer claim.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import re
import subprocess
import sys
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []
PROFILE = ROOT / "crates/domain/src/profile/archimate.rs"
MOD = ROOT / "crates/domain/src/profile/mod.rs"
XMI = ROOT / "crates/render/src/xmi.rs"
VALIDATE = ROOT / "crates/domain/src/validate.rs"


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(rel):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{rel} is unreadable: {exc}")
        return ""


def static_body(text, name):
    match = re.search(rf"pub static {name}\b[^=]*=\s*&\[(.*?)\];", text, re.S)
    return match.group(1) if match else ""


def elements(text):
    return re.findall(
        r'kind:\s*"([a-z_]+)",\s*layer:\s*Some\(Layer::([A-Za-z]+)\)',
        static_body(text, "ELEMENT_KINDS"),
    )


def relationships(text):
    return re.findall(
        r'kind:\s*"([a-z_]+)",\s*rule:\s*RelationshipRule::([A-Za-z]+)',
        static_body(text, "RELATIONSHIP_KINDS"),
    )


def matrix(text):
    targets = re.findall(r'"([a-z_]+)"', static_body(text, "MATRIX_TARGETS"))
    rows = {}
    for s, r, mask in re.findall(
        r'\("([a-z_]+)",\s*"([a-z_]+)",\s*(0x[0-9a-fA-F]+)\)',
        static_body(text, "RELATIONSHIP_MATRIX"),
    ):
        rows[(s, r)] = int(mask, 16)
    return targets, rows


def legal(targets, rows, relationship, source_kind, target_kind):
    try:
        bit = targets.index(target_kind)
    except ValueError:
        return False
    mask = rows.get((source_kind, relationship))
    return mask is not None and bool((mask >> bit) & 1)


if tag == "ARCHPROF.1":
    text = read("crates/domain/src/profile/archimate.rs")
    els = elements(text)
    if len(els) != 61:
        error(f"ELEMENT_KINDS has {len(els)} kinds, expected 61")
    if len({k for k, _ in els}) != len(els):
        error("ELEMENT_KINDS lists a kind twice")
    layers = {}
    for kind, layer in els:
        layers.setdefault(layer, set()).add(kind)
    want = {
        "Business": 13,
        "Application": 9,
        "Technology": 13,
        "Physical": 4,
        "Strategy": 4,
        "Motivation": 10,
        "Implementation": 5,
        "Composite": 3,
    }
    got = {layer: len(kinds) for layer, kinds in layers.items()}
    if got != want:
        error(f"layer census is {got}, expected {want}")
    for kind in ("equipment", "facility", "distribution_network", "material"):
        if kind not in layers.get("Physical", set()):
            error(f"Physical layer lacks {kind}")
    mod = read("crates/domain/src/profile/mod.rs")
    if "Physical," not in mod:
        error("profile/mod.rs declares no Layer::Physical variant")
    if "fn archimate_profile_has_61_element_kinds_and_11_relationships()" not in mod:
        error("profile/mod.rs lacks the 61-element-kinds profile test")
    if "fn every_registry_kind_is_in_profile_and_none_is_invented()" not in mod:
        error("profile/mod.rs lacks the 61-kind registry test")
    if "61 ArchiMate 3.2 element kinds and 11 relationship kinds" not in text:
        error("archimate.rs module header does not state the 61-kind / 11-relationship profile")

elif tag == "ARCHPROF.2":
    text = read("crates/domain/src/profile/archimate.rs")
    rels = relationships(text)
    if len(rels) != 11:
        error(f"RELATIONSHIP_KINDS has {len(rels)} kinds, expected 11")
    if any(rule != "Matrix" for _, rule in rels):
        error(f"every relationship must carry RelationshipRule::Matrix: {rels}")
    kinds = [k for k, _ in elements(text)]
    targets, rows = matrix(text)
    if len(kinds) != 61 or len(set(kinds)) != 61:
        error(f"ELEMENT_KINDS has {len(kinds)} kinds ({len(set(kinds))} distinct), expected 61 distinct")
    if len(targets) != 61:
        error(f"MATRIX_TARGETS has {len(targets)} kinds, expected 61")
    if len(set(targets)) != len(targets):
        error("MATRIX_TARGETS lists a kind twice")
    if set(targets) != set(kinds):
        error(
            "MATRIX_TARGETS differs from ELEMENT_KINDS: "
            f"missing={sorted(set(kinds) - set(targets))} extra={sorted(set(targets) - set(kinds))}"
        )
    if len(rows) != 671:
        error(f"RELATIONSHIP_MATRIX has {len(rows)} rows, expected 671 (61 sources x 11 relationships)")
    triples = sum(mask.bit_count() for mask in rows.values())
    if triples != 11443:
        error(f"RELATIONSHIP_MATRIX carries {triples} triples, expected 11443")
    for relationship in [k for k, _ in rels]:
        if not any(r == relationship for _, r in rows):
            error(f"RELATIONSHIP_MATRIX has no row for relationship {relationship}")
    legal_cells = [
        ("serving", "capability", "value_stream"),
        ("realization", "requirement", "principle"),
        ("association", "goal", "goal"),
        ("composition", "plateau", "plateau"),
        ("aggregation", "plateau", "capability"),
        ("realization", "application_service", "business_service"),
        ("access", "application_component", "data_object"),
    ]
    illegal_cells = [
        ("composition", "capability", "goal"),
        ("access", "application_component", "node"),
        ("aggregation", "plateau", "deliverable"),
        ("serving", "deliverable", "business_actor"),
        ("realization", "business_function", "application_component"),
    ]
    for relationship, source, target in legal_cells:
        if not legal(targets, rows, relationship, source, target):
            error(f"matrix refuses legal cell {source} -[{relationship}]-> {target}")
    for relationship, source, target in illegal_cells:
        if legal(targets, rows, relationship, source, target):
            error(f"matrix accepts illegal cell {source} -[{relationship}]-> {target}")
    if "pub fn relationship_allowed(relationship: &str, source_kind: &str, target_kind: &str) -> bool" not in text:
        error("archimate.rs lacks relationship_allowed")
    validate = read("crates/domain/src/validate.rs")
    if "RelationshipRule::Matrix =>" not in validate:
        error("validate.rs does not handle RelationshipRule::Matrix")
    if "relationship_allowed(" not in validate:
        error("validate.rs does not call relationship_allowed")
    mod = read("crates/domain/src/profile/mod.rs")
    if "Matrix," not in mod:
        error("profile/mod.rs declares no RelationshipRule::Matrix variant")
    # The canonical registry-vs-profile replay check (scripts/ci/check-archimate-matrix.py) must
    # pass on the committed profile, not a harness-local reimplementation of its verdict.
    checker = ROOT / "scripts/ci/check-archimate-matrix.py"
    if not checker.is_file():
        error("scripts/ci/check-archimate-matrix.py is missing")
    else:
        done = subprocess.run(
            [sys.executable, "-I", str(checker)],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
        )
        if done.returncode != 0:
            error(
                "check-archimate-matrix.py refused the committed profile: "
                f"{(done.stdout + done.stderr).strip()[:400]}"
            )

elif tag == "ARCHPROF.3":
    text = read("crates/domain/src/profile/archimate.rs")
    kinds = [k for k, _ in elements(text)]
    xmi = read("crates/render/src/xmi.rs")
    match = re.search(
        r"const ARCHIMATE_ELEMENT_TYPES: &\[\(&str, &str\)\] = &\[(.*?)\];", xmi, re.S
    )
    if not match:
        error("xmi.rs ARCHIMATE_ELEMENT_TYPES not found")
    else:
        mapped = re.findall(r'\("([a-z_]+)",\s*"([A-Za-z]+)"\)', match.group(1))
        names = [k for k, _ in mapped]
        if len(names) != 61 or len(set(names)) != 61:
            error(f"ARCHIMATE_ELEMENT_TYPES maps {len(names)} kinds ({len(set(names))} distinct), expected 61")
        missing = sorted(set(kinds) - set(names))
        extra = sorted(set(names) - set(kinds))
        if missing or extra:
            error(f"ARCHIMATE_ELEMENT_TYPES differs from the profile: missing={missing} extra={extra}")
        for kind, xmi_type in mapped:
            if not xmi_type or not xmi_type[0].isupper():
                error(f"ARCHIMATE_ELEMENT_TYPES type for {kind} is not an exchange class name: {xmi_type!r}")

elif tag == "ARCHPROF.4":
    docs = [
        ".claude/skills/archimate-modeller/SKILL.md",
        ".claude/skills/strategy-architect/SKILL.md",
        "docs/conveyor-strategy-architecture-2026-12-19/GLOSSARY.md",
        "docs/conveyor-strategy-architecture-2026-12-19/ARCHITECTURE-VISION.md",
        "docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASES.md",
        "docs/conveyor-strategy-architecture-2026-12-19/05-model/README.md",
        "docs/conveyor-strategy-architecture-2026-12-19/05-model/STRATEGY-ARTEFACTS.md",
        "docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASE-ARTEFACTS.json",
        "docs/plans/architecture-buildout/TOGAF-ARCHIMATE-GAP-INVENTORY.md",
        "docs/conveyor-strategy-architecture-2026-12-19/01-prior/02-strategy-motivation-analysis.md",
        "docs/conveyor-strategy-architecture-2026-12-19/00-decisions/04-consistency-audit.md",
        "docs/architecture/conveyor-strategy/README.md",
        "docs/plans/architecture/capability-model.md",
        "docs/conveyor-strategy-architecture-2026-12-19/05-model/conveyor-target.archimate.json",
    ]
    stale = [
        "32 element kinds / 11 relationship kinds",
        "32 kinds / 11 relationships",
        "32 element kinds, 11 relationship kinds",
        "the 32 element kinds",
        "32/11 kinds",
        "the profile stays **32",
        "permissive (no 32",
        "four structural kinds are SameLayer",
        "same-layer structural rule",
        "30 of 61",
        "30-kind profile",
        "SameLayer",
        "same-layer relation",
        "no `constraint` kind exists",
        "30 element kinds / 11 relationship kinds",
        "31 out",
    ]
    for rel in docs:
        text = read(rel)
        if not text:
            continue
        for needle in stale:
            if needle in text:
                error(f"{rel}: stale profile statement {needle!r}")
    for rel in (
        "docs/conveyor-strategy-architecture-2026-12-19/GLOSSARY.md",
        "docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASES.md",
        "docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASE-ARTEFACTS.json",
        "docs/plans/architecture-buildout/TOGAF-ARCHIMATE-GAP-INVENTORY.md",
    ):
        text = read(rel)
        if text and "61 element kinds / 11 relationship kinds" not in text and "61 kinds / 11 relationships" not in text:
            error(f"{rel}: does not state the 61-kind / 11-relationship profile")
    skill = read(".claude/skills/archimate-modeller/SKILL.md")
    if "Registry matrix" not in skill and "registry matrix" not in skill:
        error(".claude/skills/archimate-modeller/SKILL.md: relationships table does not name the registry matrix")
    if "| Physical (4) |" not in skill:
        error(".claude/skills/archimate-modeller/SKILL.md: element table lacks the Physical layer")

else:
    error(f"unknown scenario {tag!r}")
    print(f"usage: {sys.argv[0]} ARCHPROF.1|ARCHPROF.2|ARCHPROF.3|ARCHPROF.4", file=sys.stderr)
    sys.exit(2)

if ERRORS:
    for line in ERRORS:
        print(f"FAIL: {line}", file=sys.stderr)
    sys.exit(1)
print(f"ok: {tag} archimate profile full scenario passed")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  ARCHPROF.1) run_check ARCHPROF.1 ;;
  ARCHPROF.2) run_check ARCHPROF.2 ;;
  ARCHPROF.3) run_check ARCHPROF.3 ;;
  ARCHPROF.4) run_check ARCHPROF.4 ;;
  *)
    echo "usage: bash scripts/ci/tests/archimate_profile_full.sh ARCHPROF.1|ARCHPROF.2|ARCHPROF.3|ARCHPROF.4" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "archimate_profile_full: FAIL" >&2
  exit 1
fi
