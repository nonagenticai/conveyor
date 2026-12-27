#!/usr/bin/env bash
# conveyor#3157 — Phase D Technology Architecture model (ADM-D-GAP-03 closed 2026-12-22, session 19):
# the CONVEYOR-TECHNOLOGY model, the three Phase D views and the six Phase D artefact types.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_technology_model.sh ARCHTECH.1
#   bash scripts/ci/tests/arch_technology_model.sh ARCHTECH.2
#   bash scripts/ci/tests/arch_technology_model.sh ARCHTECH.3
#   bash scripts/ci/tests/arch_technology_model.sh ARCHTECH.4
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=ARCHTECH.1 the CONVEYOR-TECHNOLOGY model carries one element per ADM-PHASES §1.1/§1.2
#                 TECH-B/TECH-T item of the row's kind, every element kind is in the profile and
#                 every relationship is legal under the ArchiMate 3.2 registry matrix;
#                 model-artefacts.py --check --project CONVEYOR-TECHNOLOGY exits 0
# @verify=ARCHTECH.2 the three Phase D views exist (platform_decomposition, processing,
#                 environments_locations) with their viewpoints, place every object and draw
#                 only declared relationships of the edge kinds the archimate-modeller skill pins
#                 for the key
# @verify=ARCHTECH.3 the six seeded Phase D artefact types are populated: the three diagram
#                 bindings in docs/architecture/conveyor-technology/artefacts, the
#                 technology_portfolio catalog (30 entries) and the application_technology_matrix
#                 and system_technology_matrix matrices in ADM-PHASE-ARTEFACTS.json phase_d
# @verify=ARCHTECH.4 ADM-D-GAP-03 is closed in the package docs (ADM-PHASES.md, ARCHITECTURE-VISION.md,
#                 gap inventory); ADM-D-GAP-04 records closed 2026-12-25 live-executed (session 30)
#                 with the session-30 live-act evidence cited, and a tampered copy that claims
#                 closure without the dated live-executed marker is refused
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
ERRORS = []
PROFILE = ROOT / "crates/domain/src/profile/archimate.rs"
PROJECT = ROOT / "docs/architecture/conveyor-technology"
MODEL_REL = "docs/architecture/conveyor-technology/models/technology_hld.archimate.json"
MANIFEST_REL = "docs/architecture/conveyor-technology/manifest.json"
PKG = ROOT / "docs/conveyor-strategy-architecture-2026-12-19"
DOC_REL = "docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASES.md"
JSON_REL = "docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASE-ARTEFACTS.json"
VISION_REL = "docs/conveyor-strategy-architecture-2026-12-19/ARCHITECTURE-VISION.md"
INVENTORY_REL = "docs/plans/architecture-buildout/TOGAF-ARCHIMATE-GAP-INVENTORY.md"
SKILL_REL = ".claude/skills/archimate-modeller/SKILL.md"
VIEW_KEYS = ("platform_decomposition", "processing", "environments_locations")


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(rel):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{rel} is unreadable: {exc}")
        return ""


def read_json(rel):
    text = read(rel)
    if not text:
        return {}
    try:
        return json.loads(text)
    except json.JSONDecodeError as exc:
        error(f"{rel} is not valid JSON: {exc}")
        return {}


def profile():
    text = read("crates/domain/src/profile/archimate.rs")
    try:
        el_block = text.split("pub static ELEMENT_KINDS", 1)[1].split("];", 1)[0]
        t_block = text.split("pub static MATRIX_TARGETS", 1)[1].split("];", 1)[0]
        r_block = text.split("pub static RELATIONSHIP_MATRIX", 1)[1].split("];", 1)[0]
    except IndexError:
        error("profile static blocks not found")
        return set(), [], {}
    kinds = set(re.findall(r'kind:\s*"([a-z_0-9]+)"', el_block))
    targets = re.findall(r'"([a-z_0-9]+)"', t_block)
    mask = {}
    for src_kind, rel, val in re.findall(
        r'\("([a-z_]+)",\s*"([a-z_]+)",\s*(0x[0-9a-fA-F_]+|\d+)\)', r_block
    ):
        mask[(src_kind, rel)] = int(val.replace("_", ""), 0)
    return kinds, targets, mask


def legal(mask, targets, rel, sk, tk):
    if sk not in targets or tk not in targets:
        return False
    return bool(mask.get((sk, rel), 0) >> targets.index(tk) & 1)


kinds, targets, mask = profile()
manifest = read_json(MANIFEST_REL)
model = read_json(MODEL_REL)
phase_d = read_json(JSON_REL).get("phase_d") or {}
baseline = phase_d.get("technology_baseline") or []
target = phase_d.get("technology_target") or []
els = {e.get("key"): e for e in model.get("elements", []) if isinstance(e, dict)}
rels = {r.get("key"): r for r in model.get("relationships", []) if isinstance(r, dict)}
views = {v.get("key"): v for v in model.get("views", []) if isinstance(v, dict)}

if tag == "ARCHTECH.1":
    if model.get("project_key") != "CONVEYOR-TECHNOLOGY" or manifest.get("project_key") != "CONVEYOR-TECHNOLOGY":
        error("model/manifest project_key is not CONVEYOR-TECHNOLOGY")
    if model.get("language") != "archimate" or model.get("language_version") != "3.2":
        error("model language is not archimate 3.2")
    if model.get("phase_code") != "d" or model.get("plateau") != "hld":
        error("model phase/plateau is not d/hld")
    for item in baseline + target:
        key = item["id"].lower()
        el = els.get(key)
        if el is None:
            error(f"{item['id']}: no element {key!r} in the model")
            continue
        if el.get("kind") != item.get("kind"):
            error(f"{item['id']}: element kind {el.get('kind')!r} != {item.get('kind')!r}")
        if not str(el.get("name") or "").strip() or not str(el.get("documentation") or "").strip():
            error(f"{item['id']}: element has no name/documentation")
    for key, el in els.items():
        if el.get("kind") not in kinds:
            error(f"element {key!r} kind {el.get('kind')!r} is out-of-profile")
    for key, r in rels.items():
        sk = els.get(r.get("source"), {}).get("kind")
        tk = els.get(r.get("target"), {}).get("kind")
        if r.get("source") not in els or r.get("target") not in els:
            error(f"relationship {key!r} names an undeclared element")
            continue
        if not legal(mask, targets, r.get("kind"), sk, tk):
            error(f"relationship {key!r} {r.get('kind')} ({sk} -> {tk}) is illegal under the matrix")
    completed = subprocess.run(
        [sys.executable, "-I", "scripts/model-artefacts.py", "--check", "--project", "CONVEYOR-TECHNOLOGY"],
        cwd=str(ROOT), capture_output=True, text=True,
    )
    if completed.returncode != 0:
        error(f"model-artefacts.py --check --project CONVEYOR-TECHNOLOGY exited {completed.returncode}: "
              f"{(completed.stdout + completed.stderr).strip()[:300]}")
    if len(els) != 37 or len(rels) != 17 or len(views) != 3:
        error(f"model counts {len(els)}/{len(rels)}/{len(views)} != 37/17/3")

elif tag == "ARCHTECH.2":
    skill = read(SKILL_REL)
    pinned = {}
    for key in VIEW_KEYS:
        prefix = f"| `{key}` |"
        line = next((l for l in skill.splitlines() if l.strip().startswith(prefix)), None)
        if line is None:
            error(f"skill lacks the pinned edge row for {key}")
            continue
        cell = line.strip()[len(prefix):].strip().rstrip("|").strip()
        cell = cell.replace("\\|", "|").strip("` ")
        allowed = []
        for seg in cell.split(";"):
            seg = seg.strip().strip("`").strip()
            m = re.match(r"([a-z_|]+)\s*-\[([a-z]+)\]->\s*([a-z_|]+)$", seg)
            if not m:
                error(f"skill edge segment for {key} is unparseable: {seg!r}")
                continue
            allowed.append((set(m.group(1).split("|")), m.group(2), set(m.group(3).split("|"))))
        pinned[key] = allowed
    want_views = {
        "view-platform-decomposition": ("platform_decomposition", "Technology"),
        "view-processing": ("processing", "Technology Usage"),
        "view-environments-locations": ("environments_locations", "Implementation and Deployment"),
    }
    for vkey, (type_key, viewpoint) in want_views.items():
        view = views.get(vkey)
        if view is None:
            error(f"view {vkey!r} missing")
            continue
        if view.get("artifact_type_key") != type_key:
            error(f"{vkey}: artifact_type_key {view.get('artifact_type_key')!r} != {type_key!r}")
        if (view.get("meta") or {}).get("viewpoint") != viewpoint:
            error(f"{vkey}: viewpoint {(view.get('meta') or {}).get('viewpoint')!r} != {viewpoint!r}")
        placed = [o.get("element") for o in view.get("objects") or []]
        if not placed:
            error(f"{vkey}: places no objects")
        for el in placed:
            if el not in els:
                error(f"{vkey}: places undeclared element {el!r}")
        if len(set(placed)) != len(placed):
            error(f"{vkey}: places an element twice")
        conns = view.get("connections") or []
        if not conns:
            error(f"{vkey}: draws no connections")
        for ckey in conns:
            r = rels.get(ckey)
            if r is None:
                error(f"{vkey}: draws undeclared relationship {ckey!r}")
                continue
            if r.get("source") not in placed or r.get("target") not in placed:
                error(f"{vkey}: draws {ckey!r} whose ends are not both placed")
            sk = els.get(r.get("source"), {}).get("kind")
            tk = els.get(r.get("target"), {}).get("kind")
            ok = any(
                sk in srcs and r.get("kind") == rel and tk in tgts
                for srcs, rel, tgts in pinned.get(type_key, [])
            )
            if not ok:
                error(f"{vkey}: edge {ckey!r} ({sk} -[{r.get('kind')}]-> {tk}) is not a pinned {type_key} edge")

elif tag == "ARCHTECH.3":
    mapping = {
        "platform_decomposition": "view-platform-decomposition",
        "processing": "view-processing",
        "environments_locations": "view-environments-locations",
    }
    listed = [Path(a).name for a in manifest.get("artefacts") or []]
    for type_key, vkey in mapping.items():
        if f"{type_key}.json" not in listed:
            error(f"manifest artefacts lacks {type_key}.json")
            continue
        b = read_json(f"docs/architecture/conveyor-technology/artefacts/{type_key}.json")
        if b.get("artifact_type_key") != type_key or b.get("view") != vkey:
            error(f"{type_key}.json: artifact_type_key/view mismatch")
        for field in ("authoring_key", "title", "purpose", "viewpoint", "ruleset"):
            if not str(b.get(field) or "").strip():
                error(f"{type_key}.json: missing {field}")
        if b.get("model") != "models/technology_hld.archimate.json":
            error(f"{type_key}.json: model path is not models/technology_hld.archimate.json")
    arts = {a.get("artifact_type_key"): a for a in phase_d.get("artefacts") or [] if isinstance(a, dict)}
    if sorted(arts) != ["application_technology_matrix", "system_technology_matrix", "technology_portfolio"]:
        error(f"phase_d.artefacts keys are {sorted(arts)}, expected the three document-backed Phase D types")
    portfolio = arts.get("technology_portfolio") or {}
    if portfolio.get("artifact_kind") != "catalog" or portfolio.get("phase_code") != "d" or portfolio.get("plateau") != "hld":
        error("technology_portfolio binding is not catalog/d/hld")
    pe = portfolio.get("entries") or []
    if sorted(e.get("axis_a") for e in pe) != sorted([i["id"] for i in baseline] + [i["id"] for i in target]):
        error("technology_portfolio entries do not cover TECH-B/TECH-T exactly once")
    for e in pe:
        v = e.get("value") or {}
        for f in ("name", "kind", "set", "description", "model_element", "source"):
            if not str(v.get(f) or "").strip():
                error(f"technology_portfolio {e.get('axis_a')}: missing {f}")
        if v.get("model_element") not in els:
            error(f"technology_portfolio {e.get('axis_a')}: model_element {v.get('model_element')!r} not in the model")
        if e.get("axis_b") != "":
            error(f"technology_portfolio {e.get('axis_a')}: catalog axis_b must be empty")
    for tk in ("application_technology_matrix", "system_technology_matrix"):
        art = arts.get(tk) or {}
        if art.get("artifact_kind") != "matrix" or art.get("phase_code") != "d" or art.get("plateau") != "hld":
            error(f"{tk} binding is not matrix/d/hld")
        entries = art.get("entries") or []
        if not entries:
            error(f"{tk}: no entries")
        for e in entries:
            v = e.get("value") or {}
            if not str(e.get("axis_b") or "").strip():
                error(f"{tk} {e.get('axis_a')}: missing axis_b")
            if str(e.get("axis_b") or "").lower() not in els:
                error(f"{tk} {e.get('axis_a')}: axis_b {e.get('axis_b')!r} is not a model element")
            if not str(v.get("source") or "").strip():
                error(f"{tk} {e.get('axis_a')}: missing value.source")
            if not str(v.get("evidence") or "").strip():
                error(f"{tk} {e.get('axis_a')}: missing value.evidence")
    m = phase_d.get("model") or {}
    if m.get("project_key") != "CONVEYOR-TECHNOLOGY" or m.get("elements") != len(els) or m.get("relationships") != len(rels) or m.get("views") != len(views):
        error(f"phase_d.model counts {m.get('elements')}/{m.get('relationships')}/{m.get('views')} != model {len(els)}/{len(rels)}/{len(views)}")
    doc = read(DOC_REL)
    for needle in (
        "### 1.4 Technology architecture model",
        "`technology_portfolio`",
        "`application_technology_matrix`",
        "`system_technology_matrix`",
        "CONVEYOR-TECHNOLOGY",
    ):
        if needle not in doc:
            error(f"ADM-PHASES.md lacks {needle!r}")

elif tag == "ARCHTECH.4":
    gaps = {g.get("id"): g for g in phase_d.get("gaps") or [] if isinstance(g, dict)}
    d3 = (gaps.get("ADM-D-GAP-03") or {}).get("text", "")
    d4 = (gaps.get("ADM-D-GAP-04") or {}).get("text", "")
    if "closed 2026-12-22" not in d3 or "CONVEYOR-TECHNOLOGY" not in d3:
        error("phase_d ADM-D-GAP-03 text does not record the closed CONVEYOR-TECHNOLOGY model")
    def d4_closed_live_executed(text):
        return "closed 2026-12-25" in text and "live-executed" in text and "session 30" in text

    if not d4_closed_live_executed(d4):
        error("phase_d ADM-D-GAP-04 must record closed 2026-12-25 live-executed (session 30)")
    d4_source = str((gaps.get("ADM-D-GAP-04") or {}).get("source", ""))
    if "session-30-live-acts-2026-12-25" not in d4_source:
        error("phase_d ADM-D-GAP-04 source does not cite the session-30 live-act evidence")
    doc = read(DOC_REL)
    d3_row = next((l for l in doc.splitlines() if l.strip().startswith("| `ADM-D-GAP-03` |")), "")
    d4_row = next((l for l in doc.splitlines() if l.strip().startswith("| `ADM-D-GAP-04` |")), "")
    if not d3_row or "closed 2026-12-22" not in d3_row:
        error("ADM-PHASES.md ADM-D-GAP-03 row does not record closed 2026-12-22")
    if not d4_row or not d4_closed_live_executed(d4_row) or "live-pending" in d4_row:
        error("ADM-PHASES.md ADM-D-GAP-04 row must record closed 2026-12-25 live-executed (session 30) and must not say live-pending")
    if d4_row and "session-30-live-acts-2026-12-25" not in d4_row:
        error("ADM-PHASES.md ADM-D-GAP-04 row does not cite the session-30 live-act evidence")
    # Negative fixture: a tampered copy claiming closure without the dated live-executed marker
    # must be refused by the same predicate (fail-closed).
    tampered_payload = d4.replace("closed 2026-12-25", "closed")
    if tampered_payload == d4 or d4_closed_live_executed(tampered_payload):
        error("ARCHTECH.4 negative fixture: a tampered ADM-D-GAP-04 payload without 'closed 2026-12-25' was accepted")
    tampered_row = d4_row.replace("closed 2026-12-25", "closed")
    if d4_row and (tampered_row == d4_row or d4_closed_live_executed(tampered_row)):
        error("ARCHTECH.4 negative fixture: a tampered ADM-D-GAP-04 row without 'closed 2026-12-25' was accepted")
    vision = read(VISION_REL)
    if "CONVEYOR-TECHNOLOGY" not in vision and "ADM-D-GAP-03" not in vision:
        error("ARCHITECTURE-VISION.md does not record the Phase D model / ADM-D-GAP-03 closure")
    inv = read(INVENTORY_REL)
    if "CONVEYOR-TECHNOLOGY" not in inv and "ADM-D-GAP-03" not in inv:
        error("TOGAF-ARCHIMATE-GAP-INVENTORY.md does not record the Phase D model")
    stale_texts = (
        ("the DRAFT Motivation/Strategy model stays 143 elements / 217 relationships", doc, "ADM-PHASES.md"),
        ("Technology-layer model elements (`ADM-D-GAP-03`) and the live artefact row/approval (`ADM-D-GAP-04`) stay open", vision, "ARCHITECTURE-VISION.md"),
        ("`ADM-D-GAP-03` | Technology-layer model elements | the profile admits", doc, "ADM-PHASES.md"),
    )
    for stale, where, where_name in stale_texts:
        if stale in where:
            error(f"{where_name}: stale open-gap text remains: {stale!r}")
    m = phase_d.get("model") or {}
    if m.get("status", "").lower().startswith("live") or "approved" in str(m.get("status", "")).lower():
        error("phase_d.model claims a live/approved status")
    if "live-pending" not in str(m.get("status", "")).lower() and "draft" not in str(m.get("status", "")).lower():
        error("phase_d.model status must be a draft/live-pending status")

else:
    error(f"unknown scenario {tag!r}")
    print(f"usage: {sys.argv[0]} ARCHTECH.1|ARCHTECH.2|ARCHTECH.3|ARCHTECH.4", file=sys.stderr)
    sys.exit(2)

if ERRORS:
    for line in ERRORS:
        print(f"FAIL: {line}", file=sys.stderr)
    sys.exit(1)
print(f"ok: {tag} arch technology model scenario passed")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  ARCHTECH.1) run_check ARCHTECH.1 ;;
  ARCHTECH.2) run_check ARCHTECH.2 ;;
  ARCHTECH.3) run_check ARCHTECH.3 ;;
  ARCHTECH.4) run_check ARCHTECH.4 ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_technology_model.sh ARCHTECH.1|ARCHTECH.2|ARCHTECH.3|ARCHTECH.4" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_technology_model: FAIL" >&2
  exit 1
fi
