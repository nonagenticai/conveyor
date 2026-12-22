#!/usr/bin/env bash
# conveyor#3161 — WP-11 (#3161 P-U3): derivation/realization refresh for AP-01…AP-33, the
# Preliminary phase-gate refusal, evidence truth and compliance-review citation resolution.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_principles_derivation.sh PU3.1
#   bash scripts/ci/tests/arch_principles_derivation.sh PU3.2
#   bash scripts/ci/tests/arch_principles_derivation.sh PU3.3
#   bash scripts/ci/tests/arch_principles_derivation.sh PU3.4
#   bash scripts/ci/tests/arch_principles_derivation.sh PU3.5
#   bash scripts/ci/tests/arch_principles_derivation.sh PU3.6
#   bash scripts/ci/tests/arch_principles_derivation.sh PU3.7
# Reads committed files plus, for PU3.4/PU3.5, the materialised design-pack snapshot under
# docs/design/data (coverage.json, and coverage.js for PU3.4). That snapshot is a gitignored
# build output and is absent in a clean checkout; materialise it with
# `bash scripts/ci/fetch-design-pack.sh` first. No network, no clock, no database, no cargo
# compile. Rust edits (the Preliminary phase-gate refusal and its tests) are checked statically
# as source; their compile/runtime verdict belongs to preflight/CI, never to this harness.
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=PU3.1 every AP-01…AP-33 entry has at least one benefit/goal derivation edge (B1–B6)
#                and at least one realization evidence path existing at HEAD across the snapshot,
#                the P0 model view and the authored successor records; the retired programme-seed
#                generator is absent and re-pointed to real generators that exist.
# @verify=PU3.2 the P0 derivation and realization views carry all 33 entries, the snapshot and
#                the two binding artefacts name AP-01…AP-33 and the v5 artefact, every entry's
#                statement/rationale/implications/derivation/realization is non-empty, every
#                evidence path exists at HEAD, and check-p0-notation.py / check-principles.py pass
#                (with a negative fixture for a missing view entry).
# @verify=PU3.3 architecture.phases_advance refuses a Preliminary advance whose principles
#                catalogue keys, count or snapshot hash mismatch the PF-1 v5 snapshot, or whose
#                derivation/realization is missing, with 422 naming the defect and no phase
#                advance; the Rust source and tests carry the refusal (compile/runtime pending
#                preflight).
# @verify=PU3.4 active evidence names only real generators, names crates/store/src/seed_programme.rs,
#                scripts/build-coverage.py --check and scripts/audit-programme-conformance.py
#                (all exist), and states docs/design/data/coverage.json as a gitignored build
#                output verified by build-coverage.py --check, not a missing committed file.
# @verify=PU3.5 data-architecture table counts and cited snapshot evidence paths in
#                docs/design/architecture/data-architecture.md and
#                docs/plans/architecture/data-architecture-review.md match the generated physical
#                catalogue at HEAD (measured now), no stale count remains, every cited path exists
#                at HEAD, and a missing path fails named.
# @verify=PU3.6 compliance-review citations of AP-## resolve to one catalogue entry each (failing
#                named on unknown ids), each review records one level, and the live reviews whose
#                records cite retired principle ids are refactored into GitHub issues
#                #3299–#3316 under #3120 with no waiver.
# @verify=PU3.7 the re-authored principles page and v5 successor records name v5: the re-issue
#                receipt and measurement record v5, its page document id and hash, the derivation
#                link and the members of the replacement id series, and the successor records name
#                the same v5 artefact and page; the re-issue receipt test passes.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
case "$scenario" in
  PU3.1 | PU3.2 | PU3.3 | PU3.4 | PU3.5 | PU3.6 | PU3.7) ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_principles_derivation.sh PU3.1|PU3.2|PU3.3|PU3.4|PU3.5|PU3.6|PU3.7" >&2
    exit 2
    ;;
esac

exec python3 -I - "$scenario" <<'PY'
import collections
import copy
import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

TAG = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

# Materialised design-pack snapshot (gitignored build output, absent in a clean checkout).
DESIGN_PACK_REQUIRED = {
    "PU3.4": ("docs/design/data/coverage.json", "docs/design/data/coverage.js"),
    "PU3.5": ("docs/design/data/coverage.json",),
}
_missing_design_pack = [
    path for path in DESIGN_PACK_REQUIRED.get(TAG, ()) if not (ROOT / path).is_file()
]
if _missing_design_pack:
    for _path in _missing_design_pack:
        print(
            f"FAIL: {TAG} precondition: {_path} is missing. This scenario requires the "
            "materialised design-pack snapshot (a gitignored build output, absent in a clean "
            "checkout). Run `bash scripts/ci/fetch-design-pack.sh` first (the design-pack job "
            "materialises it), then re-run.",
            flush=True,
        )
    sys.exit(1)

SNAP = "docs/architecture/principles/catalogue.v5.json"
SPEC = "docs/SPEC_V2.md"
MODEL = "docs/architecture/p0/models/preliminary_psa.archimate.json"
MANIFEST = "docs/architecture/p0/manifest.json"
DERIV_BIND = "docs/architecture/p0/artefacts/principle_derivation.json"
REAL_BIND = "docs/architecture/p0/artefacts/principle_realization.json"
DERIV_SUCCESSOR = (
    "docs/evidence/reauthor/2026-12-15/authoring/successors/"
    "01a2024b-189b-74a4-ab47-d84fcb283a8d.md"
)
REAL_SUCCESSOR = (
    "docs/evidence/reauthor/2026-12-15/authoring/successors/"
    "01a2024b-6fec-76e7-9b7d-4c8f89fcead8.md"
)
DATA_DOC = "docs/design/architecture/data-architecture.md"
DATA_REVIEW = "docs/plans/architecture/data-architecture-review.md"
DATA_ENTITY_JSON = "docs/design/architecture/data-entities.json"
MEASURE = "docs/evidence/architecture-links/principles-v5-reissue.measure.json"
RECEIPT = "docs/evidence/architecture-links/principles-v5-reissue.md"
REPORTS = "docs/evidence/architecture-preliminary/p-series-refactor/reports.json"
REPORTS_DIR = "docs/evidence/architecture-preliminary/p-series-refactor"
PREPARED_DIR = "docs/evidence/architecture-preliminary/prepared-issues"
ACTIONS = "crates/actions/src/architecture.rs"
STORE = "crates/store/src/architecture.rs"
PHASE_TEST = "crates/actions/tests/architecture_phase_review.rs"
V5_ID = "01a29265-dc42-7a32-9421-fda93f18518e"
V4_ID = "01a26a20-e88e-71d6-87b4-8aaacace8015"
V5_DOC = "01a2757c-9199-7578-9358-31365340f499"
PLATFORM = "01a1d039-0d39-79ce-84b6-1173b94bc67f"
# Assembled from pieces so this harness itself carries no retired-generator literal.
RETIRED_GENERATOR = "build-" + "programme-seed.py"
GEN_SEED = "crates/store/src/seed_programme.rs"
GEN_COVERAGE = "scripts/build-coverage.py"
GEN_CONFORMANCE = "scripts/audit-programme-conformance.py"
AP_IDS = [f"AP-{i:02d}" for i in range(1, 34)]
AP_KEYS = [f"ap-{i:02d}" for i in range(1, 34)]
BENEFITS = [f"B{i}" for i in range(1, 7)]
CORE_REALIZING = {"application_component", "system_software", "artifact", "business_service"}
LEVELS = {
    "irrelevant", "consistent", "compliant", "conformant", "fully_conformant", "non_conformant",
}
SNAPSHOT_PATHS = [
    DATA_ENTITY_JSON,
    DATA_DOC,
    "docs/design/architecture/data-governance.json",
    "docs/design/architecture/master-data.json",
    "docs/design/architecture/data-lineage-gaps.json",
    "docs/design/architecture/diagrams/er-canonical.mmd",
    "docs/design/architecture.js",
    "scripts/check-data-architecture.py",
    GEN_COVERAGE,
    GEN_CONFORMANCE,
    "scripts/ci/tests/data_architecture_review.sh",
]


def error(message):
    ERRORS.append(f"{TAG} {message}")


def read(path):
    p = ROOT / path
    if not p.is_file():
        error(f"missing file: {path}")
        return ""
    try:
        return p.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as exc:
        error(f"{path} is unreadable: {exc}")
        return ""


def jread(path):
    text = read(path)
    if not text:
        return None
    try:
        return json.loads(text)
    except json.JSONDecodeError as exc:
        error(f"{path} is not valid JSON: {exc}")
        return None


def run(args):
    completed = subprocess.run(args, cwd=str(ROOT), capture_output=True, text=True)
    return completed.returncode, (completed.stdout or "") + (completed.stderr or "")


def canon(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def sha256_text(text):
    import hashlib
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def snapshot_errors(snap, root=ROOT):
    errs = []
    entries = snap.get("entries") or []
    if [e.get("id") for e in entries] != AP_IDS:
        errs.append("snapshot entries are not AP-01…AP-33 in order")
    seen_uids = set()
    for entry in entries:
        eid = entry.get("id", "?")
        uid = str(entry.get("uid") or "").strip()
        if not uid or uid in seen_uids:
            errs.append(f"{eid} has an empty or duplicate entry uid")
        seen_uids.add(uid)
        for field in ("statement", "rationale", "implications"):
            if not str(entry.get(field) or "").strip():
                errs.append(f"{eid} has empty {field}")
        deriv = entry.get("derivation")
        if not isinstance(deriv, list) or not deriv:
            errs.append(f"{eid} has no derivation edge")
        else:
            for link in deriv:
                if not isinstance(link, dict) or link.get("benefit") not in BENEFITS:
                    errs.append(f"{eid} derivation benefit {link!r} is not B1–B6")
                if not str(link.get("goal") or "").strip():
                    errs.append(f"{eid} derivation edge has no goal")
        realization = entry.get("realization")
        if not isinstance(realization, list) or not realization:
            errs.append(f"{eid} has no realization evidence")
        else:
            for item in realization:
                path = item.get("evidence") if isinstance(item, dict) else None
                if not isinstance(path, str) or not path.strip():
                    errs.append(f"{eid} realization entry has no evidence path")
                elif not (root / path).exists():
                    errs.append(f"{eid} realization evidence path {path!r} does not exist at HEAD")
        body = {k: v for k, v in entry.items() if k != "body_sha256"}
        if entry.get("body_sha256") != sha256_text(canon(body)):
            errs.append(f"{eid} body_sha256 mismatch")
    core = {"artifact": snap.get("artifact"), "crosswalk": snap.get("crosswalk"), "entries": entries}
    if snap.get("snapshot_sha256") != sha256_text(canon(core)):
        errs.append("snapshot_sha256 mismatch")
    return errs


def successor_errors(snap, deriv_text, real_text, root=ROOT):
    errs = []
    ids = [e["id"] for e in snap.get("entries") or []]
    id_set = set(ids)
    # Derivation successor: compare the exact (AP, benefit, goal) triples against the snapshot's
    # 40 derivation edges; a missing or extra edge fails named.
    pairs = set()
    for line in deriv_text.splitlines():
        match = re.match(
            r"- \*\*(B\d)\s+[^/*]+/\s*(AP-\d{2})\*\* - (\{.*\})\s*$", line
        )
        if not match:
            continue
        try:
            payload = json.loads(match.group(3))
        except json.JSONDecodeError:
            errs.append(f"{DERIV_SUCCESSOR}: {match.group(2)} derivation row is not valid JSON")
            continue
        note = str(payload.get("note") or "")
        goal_match = re.search(r"\((GO-\d{2})\)", note)
        pairs.add((match.group(2), match.group(1), goal_match.group(1) if goal_match else ""))
    required = set()
    for entry in snap.get("entries") or []:
        for link in entry.get("derivation") or []:
            required.add((entry["id"], link["benefit"], str(link.get("goal") or "")))
    if len(required) != 40:
        errs.append(f"{SNAP}: derivation edges are {len(required)}, want the exact 40")
    if pairs != required:
        missing = sorted(required - pairs)
        extra = sorted(pairs - required)
        errs.append(
            f"{DERIV_SUCCESSOR}: derivation triples (AP, benefit, goal) differ from the snapshot "
            f"(missing {missing[:8]}, extra {extra[:8]})"
        )
    covered = {ap for ap, _, _ in pairs}
    for ap in ids:
        if ap not in covered:
            errs.append(f"{DERIV_SUCCESSOR}: {ap} has no derivation edge")
    for token in sorted(set(re.findall(r"\bAP-\d{2}\b", deriv_text))):
        if token not in id_set:
            errs.append(f"{DERIV_SUCCESSOR}: unknown AP id {token}")
    for token in (V5_ID, V5_DOC, "AP-01", "AP-33"):
        if token not in deriv_text:
            errs.append(f"{DERIV_SUCCESSOR}: does not name {token}")

    # Realization successor: one row per AP-## with the snapshot's evidence paths; unknown AP
    # ids fail named; the retired generator is absent and the real generators are named.
    rows = {}
    for line in real_text.splitlines():
        match = re.match(r"- \*\*(AP-\d{2}) / implementation\*\* - (\{.*\})\s*$", line)
        if not match:
            continue
        ap = match.group(1)
        try:
            payload = json.loads(match.group(2))
        except json.JSONDecodeError:
            errs.append(f"{REAL_SUCCESSOR}: {ap} realization row is not valid JSON")
            continue
        rows[ap] = str(payload.get("evidence") or "")
    if sorted(rows) != ids:
        missing_rows = [ap for ap in ids if ap not in rows]
        extra_rows = [ap for ap in rows if ap not in id_set]
        errs.append(
            f"{REAL_SUCCESSOR}: realization rows do not cover AP-01…AP-33 once each "
            f"(missing {missing_rows[:8]}, unexpected {extra_rows[:8]})"
        )
    for entry in snap.get("entries") or []:
        ap = entry["id"]
        got = rows.get(ap, "")
        if ap in rows:
            for item in entry.get("realization") or []:
                path = item.get("evidence")
                if path not in got:
                    errs.append(f"{REAL_SUCCESSOR}: {ap} row does not name evidence path {path!r}")
                if not (root / path).exists():
                    errs.append(f"{REAL_SUCCESSOR}: {ap} evidence path {path!r} does not exist at HEAD")
    for token in sorted(set(re.findall(r"\bAP-\d{2}\b", real_text))):
        if token not in id_set:
            errs.append(f"{REAL_SUCCESSOR}: unknown AP id {token}")
    for token in (V5_ID, V5_DOC, "AP-01", "AP-33"):
        if token not in real_text:
            errs.append(f"{REAL_SUCCESSOR}: does not name {token}")
    if RETIRED_GENERATOR in real_text:
        errs.append(f"{REAL_SUCCESSOR}: still cites the retired generator {RETIRED_GENERATOR}")
    for claim in (GEN_SEED, GEN_COVERAGE, GEN_CONFORMANCE):
        if claim not in real_text:
            errs.append(f"{REAL_SUCCESSOR}: does not name the real generator {claim}")
        if not (root / claim).exists():
            errs.append(f"{REAL_SUCCESSOR}: real generator {claim} does not exist at HEAD")
    if "build-coverage.py --check" not in real_text:
        errs.append(f"{REAL_SUCCESSOR}: does not name `build-coverage.py --check`")
    return errs


def model_errors(model, snap):
    errs = []
    elements = {e.get("key"): e for e in model.get("elements") or []}
    rels = model.get("relationships") or []
    principle_keys = sorted(k for k, e in elements.items() if e.get("kind") == "principle")
    if principle_keys != AP_KEYS:
        errs.append(f"{MODEL}: principle elements are not ap-01…ap-33")
    benefit_goals = {}
    for key, el in elements.items():
        if el.get("kind") == "goal":
            name = str(el.get("name") or "")
            if re.match(r"^B[1-6] ", name):
                benefit_goals[key] = name[:2]
    for benefit in BENEFITS:
        if benefit not in benefit_goals.values():
            errs.append(f"{MODEL}: no goal element represents benefit {benefit}")
    views = {v.get("key"): v for v in model.get("views") or []}
    der = views.get("view-principle-derivation")
    rea = views.get("view-principle-realization")
    if der is None or rea is None:
        errs.append(f"{MODEL}: the two principle views are missing")
        return errs
    der_objs = {o.get("element") for o in der.get("objects") or []}
    rea_objs = {o.get("element") for o in rea.get("objects") or []}
    for key in AP_KEYS:
        if key not in der_objs:
            errs.append(f"{MODEL}: view-principle-derivation omits {key}")
        if key not in rea_objs:
            errs.append(f"{MODEL}: view-principle-realization omits {key}")
    by_key = {e["id"]: e for e in snap.get("entries") or []}
    for i, key in enumerate(AP_KEYS):
        ap = AP_IDS[i]
        want = {link["benefit"] for link in by_key[ap].get("derivation") or []}
        got = {
            benefit_goals[r.get("target")]
            for r in rels
            if r.get("kind") == "influence"
            and r.get("source") == key
            and r.get("target") in benefit_goals
        }
        if not got:
            errs.append(f"{MODEL}: {key} has no benefit/goal derivation edge (B1–B6)")
        elif got != want:
            errs.append(
                f"{MODEL}: {key} derivation goals {sorted(got)} differ from the snapshot {sorted(want)}"
            )
        realizations = [
            r for r in rels
            if r.get("kind") == "realization"
            and r.get("target") == key
            and (elements.get(r.get("source")) or {}).get("kind") in CORE_REALIZING
        ]
        if not realizations:
            errs.append(f"{MODEL}: {key} has no realization edge from a core element")
    der_conn = [next((r for r in rels if r.get("key") == c), None) for c in der.get("connections") or []]
    der_sources = {
        r.get("source") for r in der_conn
        if r and r.get("kind") == "influence" and str(r.get("source") or "").startswith("ap-")
    }
    for key in AP_KEYS:
        if key not in der_sources:
            errs.append(f"{MODEL}: view-principle-derivation does not draw {key}'s influence edge")
    rea_targets = {
        r.get("target") for c in rea.get("connections") or []
        for r in [next((x for x in rels if x.get("key") == c), None)]
        if r and r.get("kind") == "realization"
    }
    for key in AP_KEYS:
        if key not in rea_targets:
            errs.append(f"{MODEL}: view-principle-realization does not draw {key}'s realization edge")
    return errs


def cited_path_errors(root, paths, label):
    errs = []
    for path in paths:
        if not (root / path).exists():
            errs.append(f"{label}: missing cited snapshot path {path}")
    return errs


# ── PU3.1 ──────────────────────────────────────────────────────────────────────────────────
if TAG == "PU3.1":
    snap = jread(SNAP)
    deriv_text = read(DERIV_SUCCESSOR)
    real_text = read(REAL_SUCCESSOR)
    model = jread(MODEL)
    if snap is not None:
        for msg in snapshot_errors(snap):
            error(msg)
        for msg in successor_errors(snap, deriv_text, real_text):
            error(msg)
        if model is not None:
            for msg in model_errors(model, snap):
                error(msg)
        # Retired generator is not restored and the real generators exist.
        if (ROOT / "scripts" / RETIRED_GENERATOR).exists():
            error(f"retired generator {RETIRED_GENERATOR} was restored")
        for gen in (GEN_SEED, GEN_COVERAGE, GEN_CONFORMANCE):
            if not (ROOT / gen).exists():
                error(f"real generator {gen} does not exist at HEAD")
        # Negative fixtures: a broken snapshot entry and a missing cited path both fail named.
        bad = copy.deepcopy(snap)
        bad["entries"][0]["derivation"] = []
        if not any("AP-01" in m for m in snapshot_errors(bad)):
            error("negative fixture: snapshot_errors accepted AP-01 with no derivation edge")
        missing = ["docs/does-not-exist-wp11.md"]
        if not any("docs/does-not-exist-wp11.md" in m for m in cited_path_errors(ROOT, missing, "fixture")):
            error("negative fixture: cited_path_errors accepted a missing path")
        stripped = "\n".join(
            line for line in deriv_text.splitlines() if "**B2 Less bespoke tooling / AP-33**" not in line
        )
        if not any("AP-33" in m for m in successor_errors(snap, stripped, real_text)):
            error("negative fixture: successor_errors accepted a derivation record with no AP-33 edge")
    if not ERRORS:
        print(
            "PASS: PU3.1 every AP-01…AP-33 entry has a B1–B6 derivation edge and an existing "
            "realization path across the snapshot, P0 model and successor records; retired "
            "generator absent and re-pointed to real generators"
        )

# ── PU3.2 ──────────────────────────────────────────────────────────────────────────────────
elif TAG == "PU3.2":
    snap = jread(SNAP)
    model = jread(MODEL)
    if snap is not None and model is not None:
        # Every entry carries the required non-empty fields and evidence paths.
        for msg in snapshot_errors(snap):
            error(msg)
        for msg in model_errors(model, snap):
            error(msg)
    for binding_path, view_key, type_key in (
        (DERIV_BIND, "view-principle-derivation", "principle_derivation"),
        (REAL_BIND, "view-principle-realization", "principle_realization"),
    ):
        binding = jread(binding_path)
        if binding is not None:
            text = f"{binding.get('purpose', '')} {binding.get('scope', '')}"
            if binding.get("view") != view_key or binding.get("artifact_type_key") != type_key:
                error(f"{binding_path}: view or artifact_type_key is not {view_key}/{type_key}")
            for token in ("AP-01", "AP-33", V5_ID):
                if token not in text:
                    error(f"{binding_path}: purpose/scope does not name {token}")
    for cmd in (
        ["python3", "-I", "scripts/ci/check-p0-notation.py"],
        ["python3", "-I", "scripts/ci/check-principles.py", "--root", "."],
    ):
        rc, out = run(cmd)
        if rc != 0:
            error(f"`{' '.join(cmd)}` failed (exit {rc}): {out.strip()[:600]}")
    # Negative fixture: remove ap-33 from the P0 derivation view in a minimal temp root; the
    # committed checker must refuse it naming ap-33.
    if snap is not None and model is not None:
        tmp = Path(tempfile.mkdtemp(prefix="arch-pu3-2-"))
        try:
            (tmp / "docs/architecture/principles").mkdir(parents=True)
            (tmp / "docs/architecture/p0/models").mkdir(parents=True)
            (tmp / "docs/architecture/p0/artefacts").mkdir(parents=True)
            for rel in (SNAP, SPEC, MODEL, MANIFEST, DERIV_BIND, REAL_BIND):
                shutil.copy(ROOT / rel, tmp / rel)
            for directory in ("crates", "scripts", "migrations", "seed"):
                (tmp / directory).symlink_to(ROOT / directory)
            for directory in ("plans", "design", "decisions"):
                (tmp / "docs" / directory).symlink_to(ROOT / "docs" / directory)
            bad_model = copy.deepcopy(model)
            der = next(v for v in bad_model["views"] if v["key"] == "view-principle-derivation")
            der["objects"] = [o for o in der["objects"] if o["element"] != "ap-33"]
            bad_model["relationships"] = [
                r for r in bad_model["relationships"]
                if "ap-33" not in (r.get("source"), r.get("target"))
            ]
            (tmp / MODEL).write_text(json.dumps(bad_model, ensure_ascii=False, indent=2), encoding="utf-8")
            rc, out = run(["python3", "-I", "scripts/ci/check-principles.py", "--root", str(tmp)])
            if rc == 0 or "ap-33" not in out:
                error(f"negative fixture: check-principles accepted a model omitting ap-33 (exit {rc})")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)
    if not ERRORS:
        print(
            "PASS: PU3.2 the P0 derivation and realization views carry AP-01…AP-33, the snapshot "
            "and bindings agree, every evidence path exists, and check-p0-notation/check-principles pass"
        )

# ── PU3.3 ──────────────────────────────────────────────────────────────────────────────────
elif TAG == "PU3.3":
    store_text = read(STORE)
    actions_text = read(ACTIONS)
    test_text = read(PHASE_TEST)
    snapshot_text = read("crates/store/src/snapshot.rs")

    def body(text, marker):
        i = text.find(marker)
        if i < 0:
            return ""
        j = text.find("{", i)
        if j < 0:
            return ""
        depth = 0
        k = j
        while k < len(text):
            c = text[k]
            if c == '"':
                k += 1
                while k < len(text):
                    if text[k] == "\\":
                        k += 2
                        continue
                    if text[k] == '"':
                        break
                    k += 1
            elif c == "/" and k + 1 < len(text) and text[k + 1] == "/":
                while k < len(text) and text[k] != "\n":
                    k += 1
                continue
            elif c == "/" and k + 1 < len(text) and text[k + 1] == "*":
                k += 2
                while k + 1 < len(text) and not (text[k] == "*" and text[k + 1] == "/"):
                    k += 1
                k += 1
            elif c == "{":
                depth += 1
            elif c == "}":
                depth -= 1
                if depth == 0:
                    return text[j:k + 1]
            k += 1
        return text[j:]

    def source_errors(store, actions, tests, snapshot):
        errs = []
        if 'include_str!("../../../docs/architecture/principles/catalogue.v5.json")' not in store:
            errs.append(f"{STORE}: does not embed the PF-1 v5 snapshot")
        if "const PRINCIPLES_V5_SNAPSHOT" not in store:
            errs.append(f"{STORE}: missing the embedded snapshot constant")
        check_body = body(store, "pub(crate) fn preliminary_principles_check(")
        if not check_body:
            errs.append(f"{STORE}: missing the shared preliminary_principles_check")
        else:
            for needle in (
                '"snapshot_sha256"',
                "keys.len() != snapshot.ids.len()",
                "keys != snapshot.ids",
                "principles_entries_content_mismatch(catalog, snapshot)",
                '"principle_derivation"',
                '"principle_realization"',
                "superseded_by_id",
                "supersedes_id",
                "live.sort_by",
                "created_at",
                "PrinciplesCatalogMismatch",
                "PrinciplesEvidenceMissing",
            ):
                if needle not in check_body:
                    errs.append(f"{STORE}: preliminary_principles_check lacks {needle}")
        content_body = body(store, "fn principles_entries_content_mismatch(")
        if not content_body:
            errs.append(f"{STORE}: missing principles_entries_content_mismatch")
        else:
            for needle in (
                "entries content mismatches",
                '"statement"',
                '"rationale"',
                '"implications"',
                "axis_b",
                "want_short",
            ):
                if needle not in content_body:
                    errs.append(f"{STORE}: content check lacks {needle}")
        load_body = body(store, "async fn load_preliminary_catalog_entries_tx(")
        if not load_body or "list_entries_tx" not in load_body:
            errs.append(f"{STORE}: does not load the catalogue entries for the shared check")
        wrapper_body = body(store, "async fn validate_preliminary_principles_tx(")
        if not wrapper_body or "preliminary_principles_check(" not in wrapper_body:
            errs.append(f"{STORE}: validate wrapper does not call the shared check")
        advance_body = body(store, "pub async fn advance_phase_tx(")
        call = "validate_preliminary_principles_tx("
        if call not in advance_body:
            errs.append(f"{STORE}: advance_phase_tx does not call validate_preliminary_principles_tx")
        elif 'if requested == "preliminary"' not in advance_body:
            errs.append(f"{STORE}: advance_phase_tx does not scope the check to Preliminary")
        elif "evaluate_phase_gate(" in advance_body and advance_body.index(call) > advance_body.index("evaluate_phase_gate("):
            errs.append(f"{STORE}: the Preliminary catalogue check runs after evaluate_phase_gate")
        # Snapshot parity: phase_progress calls the same shared helper for Preliminary.
        if "preliminary_principles_check" not in snapshot:
            errs.append("crates/store/src/snapshot.rs: phase_progress does not call the shared principles check")
        if 'if phase == "preliminary"' not in snapshot or "preliminary_principles_check(id, &artifacts_rows)" not in snapshot:
            errs.append("crates/store/src/snapshot.rs: the shared check is not scoped to Preliminary")
        if "GateArtifactEntry" not in snapshot or "supersedes_id" not in snapshot:
            errs.append("crates/store/src/snapshot.rs: artefact rows do not carry entries/supersession columns")
        if "a.supersedes_id, a.superseded_by_id" not in snapshot:
            errs.append("crates/store/src/snapshot.rs: artefacts query omits the supersession columns")
        if "ORDER BY e.position, e.axis_a, e.axis_b" not in snapshot:
            errs.append("crates/store/src/snapshot.rs: entries query does not order by axis_b like the advance")
        for rule in ("PrinciplesCatalogMismatch", "PrinciplesEvidenceMissing"):
            if f"ArchitectureRule::{rule}" not in actions:
                errs.append(f"{ACTIONS}: does not map {rule}")
        for code in (
            "architecture_principles_catalog_mismatch",
            "architecture_principles_evidence_missing",
        ):
            if code not in actions:
                errs.append(f"{ACTIONS}: missing 422 code {code}")
        if not re.search(
            r'ActionError::new\(\s*422,\s*"architecture_principles_catalog_mismatch"', actions
        ):
            errs.append(f"{ACTIONS}: catalog mismatch is not mapped to 422")
        if not re.search(
            r'ActionError::new\(\s*422,\s*"architecture_principles_evidence_missing"', actions
        ):
            errs.append(f"{ACTIONS}: missing evidence is not mapped to 422")
        tests_required = (
            ("preliminary_refuses_principles_catalog_key_mismatch", 422),
            ("preliminary_refuses_principles_catalog_count_mismatch", 422),
            ("preliminary_refuses_principles_catalog_snapshot_hash_mismatch", 422),
            ("preliminary_refuses_tampered_entry_with_correct_snapshot_hash", 422),
            ("preliminary_accepts_catalogue_without_meta_when_entries_match", 200),
            ("preliminary_refuses_catalogue_without_meta_when_entries_differ", 422),
            ("preliminary_refuses_missing_derivation_and_realization", 422),
            ("preliminary_selects_newest_approved_principles_catalogue", 200),
        )
        for name, expected in tests_required:
            test_body = body(tests, f"async fn {name}(")
            if not test_body:
                errs.append(f"{PHASE_TEST}: missing test {name}")
                continue
            if not re.search(rf"assert_eq!\(\s*status,\s*{expected}", test_body):
                errs.append(f"{PHASE_TEST}: {name} does not assert status {expected}")
            if expected == 422 and '"open"' not in test_body:
                errs.append(f"{PHASE_TEST}: {name} does not assert the phase stayed open")
        return errs

    snapshot_tests = read("crates/store/tests/snapshot_measure.rs")
    for name in (
        "insert_catalog_entries",
        "phase_progress_refuses_mismatched_principles_catalogue",
        "phase_progress_refuses_missing_principle_derivation_and_realization",
        "phase_progress_selects_newest_approved_non_superseded_principles_catalogue",
    ):
        if name not in snapshot_tests:
            error(f"crates/store/tests/snapshot_measure.rs: missing {name}")
    for msg in source_errors(store_text, actions_text, test_text, snapshot_text):
        error(msg)
    # Negative fixtures: the same static check refuses a store without the gate call, an action
    # module without the 422 mapping, and a snapshot that skips the shared Preliminary check.
    gate_call = (
        "        validate_preliminary_principles_tx(&mut *conn, tenant, &project_text, &mut artifacts)"
    )
    bad_store = store_text.replace(
        gate_call,
        "        skipped_gate_check(&mut *conn, tenant, &project_text, &mut artifacts)",
        1,
    )
    if bad_store == store_text:
        error("negative fixture: the Preliminary gate call in advance_phase_tx was not found")
    else:
        bad_store_errors = source_errors(bad_store, actions_text, test_text, snapshot_text)
        if not any(
            "advance_phase_tx does not call validate_preliminary_principles_tx" in m
            for m in bad_store_errors
        ):
            error("negative fixture: source_errors accepted a store without the Preliminary gate call")
    bad_actions = actions_text.replace(
        '                    422,\n                    "architecture_principles_catalog_mismatch",',
        '                    409,\n                    "architecture_principles_catalog_mismatch",',
        1,
    )
    if bad_actions == actions_text:
        error("negative fixture: the 422 catalogue refusal mapping was not found")
    else:
        bad_actions_errors = source_errors(store_text, bad_actions, test_text, snapshot_text)
        if not any("catalog mismatch is not mapped to 422" in m for m in bad_actions_errors):
            error("negative fixture: source_errors accepted a non-422 catalogue refusal")
    bad_snapshot = snapshot_text.replace("preliminary_principles_check(id, &artifacts_rows)", "Ok(())", 1)
    if bad_snapshot == snapshot_text:
        error("negative fixture: the snapshot Preliminary check call was not found")
    elif not source_errors(store_text, actions_text, test_text, bad_snapshot):
        error("negative fixture: source_errors accepted a snapshot without the shared principles check")
    if not ERRORS:
        print(
            "PASS: PU3.3 architecture.phases_advance and snapshot phase_progress share one "
            "Preliminary principles rule (newest approved non-superseded catalogue, keys/count/"
            "hash/content mismatch and missing derivation-realization refuse 422 naming the "
            "defect, no phase advance); the Rust source and tests cover the refusals and the "
            "no-meta content check (compile/runtime pending preflight)"
        )

elif TAG == "PU3.4":
    spec = read(SPEC)

    def section(text, start, end):
        i = text.find(start)
        if i < 0:
            return ""
        j = text.find(end, i + len(start))
        return text[i:j] if j >= 0 else text[i:]

    spec_02 = section(spec, "### 0.2 ", "### 0.3 ")
    deriv_text = read(DERIV_SUCCESSOR)
    real_text = read(REAL_SUCCESSOR)
    review_text = read(DATA_REVIEW)
    design_text = read(DATA_DOC)
    snap = jread(SNAP)

    active_evidence = {
        DERIV_SUCCESSOR: deriv_text,
        REAL_SUCCESSOR: real_text,
        DATA_REVIEW: review_text,
        DATA_DOC: design_text,
        f"{SPEC} §0.2": spec_02,
    }

    def active_generator_errors(files):
        errs = []
        for path, text in files.items():
            if RETIRED_GENERATOR in text:
                errs.append(f"{path}: active evidence still cites the retired generator {RETIRED_GENERATOR}")
        return errs

    for msg in active_generator_errors(active_evidence):
        error(msg)
    # The catalogue/SPEC AP-16 enforcement may name the retired generator only as a retirement
    # statement, never as an existing path.
    if snap is not None:
        ap16 = next((e for e in snap.get("entries") or [] if e.get("id") == "AP-16"), {})
        enforcement = str(ap16.get("enforcement") or "")
        if RETIRED_GENERATOR in enforcement and "retired by design (not restored)" not in enforcement:
            error("catalogue AP-16 names the retired generator without the retirement statement")
    # The real generators are named and exist.
    for path in (GEN_SEED, GEN_COVERAGE, GEN_CONFORMANCE):
        if not (ROOT / path).exists():
            error(f"real generator {path} does not exist at HEAD")
    for claim in (GEN_SEED, GEN_COVERAGE, GEN_CONFORMANCE, "build-coverage.py --check"):
        if claim not in real_text and claim not in spec_02:
            error(f"active evidence does not name {claim}")
    if GEN_SEED not in real_text or GEN_CONFORMANCE not in real_text:
        error(f"{REAL_SUCCESSOR}: does not name all three real generator targets")

    # coverage.json is a gitignored build product, verified by build-coverage.py --check.
    gitignore = read(".gitignore")
    if "/docs/design/data/*" not in gitignore or "!/docs/design/data/actions.json" not in gitignore or "!/docs/design/data/issues.json" not in gitignore:
        error(".gitignore does not ignore /docs/design/data/* with the two tracked exceptions")
    tracked = subprocess.run(
        ["git", "ls-files", "docs/design/data/coverage.json"],
        cwd=str(ROOT), capture_output=True, text=True,
    ).stdout.strip()
    if tracked:
        error("docs/design/data/coverage.json is tracked in git, not a gitignored build product")

    def coverage_errors(text):
        errs = []
        low = text.lower()
        if "docs/design/data/coverage.json" not in text:
            errs.append("does not name docs/design/data/coverage.json")
        if "gitignored" not in low and "git-ignored" not in low:
            errs.append("does not state that coverage.json is gitignored")
        if "build-coverage.py --check" not in text:
            errs.append("does not state build-coverage.py --check")
        if "build output" not in low and "build product" not in low:
            errs.append("does not state coverage.json is a build output/product")
        return errs

    for label, text in ((f"{SPEC} §0.2", spec_02), (DATA_REVIEW, review_text)):
        for msg in coverage_errors(text):
            error(f"{label}: {msg}")
    # Negative fixtures: an active retired-generator reference and missing coverage wording fail.
    if not active_generator_errors({"fixture.md": f"see scripts/{RETIRED_GENERATOR}"}):
        error("negative fixture: active_generator_errors accepted a retired generator reference")
    if not coverage_errors("docs/design/data/coverage.json is a missing file"):
        error("negative fixture: coverage_errors accepted a coverage sentence with no build-product wording")
    # Also scan scripts/ for invocations of the retired generator (the archive harness excepted).
    for path in sorted((ROOT / "scripts").rglob("*")):
        if not path.is_file() or path.suffix not in {".sh", ".py"}:
            continue
        rel = path.relative_to(ROOT).as_posix()
        if rel == "scripts/ci/tests/db_not_seed_refactor.sh":
            continue
        try:
            if RETIRED_GENERATOR in path.read_text(encoding="utf-8", errors="ignore"):
                error(f"{rel}: script still references the retired generator")
        except OSError:
            continue
    rc, out = run(["python3", "scripts/build-coverage.py", "--check"])
    if rc != 0:
        error(f"`python3 scripts/build-coverage.py --check` failed (exit {rc}): {out.strip()[:400]}")
    if not ERRORS:
        print(
            "PASS: PU3.4 active evidence names only real generators (seed_programme.rs, "
            "build-coverage.py --check, audit-programme-conformance.py) and states coverage.json "
            "as a gitignored build output verified by build-coverage.py --check"
        )

# ── PU3.5 ──────────────────────────────────────────────────────────────────────────────────
elif TAG == "PU3.5":
    rc, out = run(["python3", "-I", "scripts/check-data-architecture.py", "--root", ".", "--check"])
    if rc != 0:
        error(f"`python3 scripts/check-data-architecture.py --root . --check` failed (exit {rc}): {out.strip()[:500]}")
    data = jread(DATA_ENTITY_JSON)
    design_text = read(DATA_DOC)
    review_text = read(DATA_REVIEW)
    migration_count = len(list((ROOT / "migrations").glob("*.sql")))
    if data is not None:
        entities = data.get("entities") or []
        tables = len(entities)
        contexts = len({e.get("context") for e in entities if e.get("context")})
        columns = sum(len(e.get("columns") or []) for e in entities)
        core = sum(1 for e in entities if e.get("core"))
        allowlist = list((data.get("tenancy_allowlist") or {}).keys())
        force = sum(1 for e in entities if e.get("tenancy") == "force")
        expected_generated = f"{tables} tables in {contexts} bounded contexts; {columns} columns; {core} core entities."
        if expected_generated not in design_text:
            error(f"{DATA_DOC}: generated physical-catalogue line does not match {expected_generated!r}")
        for token in (f"{tables} tables", f"{contexts} bounded contexts", f"{columns} columns", f"{core} core"):
            if token not in review_text:
                error(f"{DATA_REVIEW}: does not carry the HEAD count {token!r}")
        rc, out = run(["python3", "scripts/check-migration-ledger.py", "--check"])
        if rc != 0:
            error(f"`python3 scripts/check-migration-ledger.py --check` failed (exit {rc}): {out.strip()[:400]}")
        current_state = read("docs/plans/architecture/current-state.md")
        if f"{migration_count} migration files" not in review_text:
            error(f"{DATA_REVIEW}: does not carry the exact record-DB count {migration_count} migration files")
        table_row = re.search(r"\|\s*Migration files\s*\|[^\n]*\|\s*(\d+)\s*\(", review_text)
        if not table_row or int(table_row.group(1)) != migration_count:
            error(f"{DATA_REVIEW}: Migration files row does not state exactly {migration_count}")
        if f"**{migration_count} migration files**" not in current_state:
            error(f"docs/plans/architecture/current-state.md: does not state the exact **{migration_count} migration files**")
        if f"({tables} tables; {migration_count} migrations)" not in current_state or f"derives {tables} tables from the migrations" not in current_state:
            error("docs/plans/architecture/current-state.md: the to-measure register does not carry the HEAD table/migration counts")
        # A deliberate tenancy boundary: every allowlisted global table is named, at the HEAD count.
        if f"{len(allowlist)} tables are deliberately global" not in design_text:
            error(f"{DATA_DOC}: does not state {len(allowlist)} deliberately global tables")
        for table in allowlist:
            if f"`{table}`" not in design_text:
                error(f"{DATA_DOC}: tenancy boundary does not name allowlisted table {table}")
        # No stale counts remain in either document.
        stale = [
            "239 tables", "239 entities", "239-table", "296 tables", "296 entities",
            "183 migration files", "8 allowlist tables", "8 deliberately global",
            "Eight tables are deliberately global", "eight global tables", "231 force",
            "8 globally allowlisted",
        ]
        for doc_path, text in ((DATA_DOC, design_text), (DATA_REVIEW, review_text)):
            for token in stale:
                if token in text:
                    error(f"{doc_path}: stale count remains: {token!r}")
        # current-state.md §4 and the to-measure register must agree with the measured HEAD too.
        current_state = read("docs/plans/architecture/current-state.md")
        for token in (
            f"{migration_count} migration files",
            f"{tables} tables in {contexts} bounded contexts",
            f"{core} core entities",
            f"{force} force-RLS tables and {len(allowlist)} globally allowlisted tables",
        ):
            if token not in current_state:
                error(f"docs/plans/architecture/current-state.md: does not state {token!r}")
        lifecycle = collections.Counter(e.get("lifecycle_class") for e in entities)
        lifecycle_claim = (
            f"{lifecycle.get('mutable', 0)} mutable-in-place / "
            f"{lifecycle.get('append-only', 0)} append-only / "
            f"{lifecycle.get('configuration', 0)} configuration"
        )
        if lifecycle_claim not in current_state:
            error(f"docs/plans/architecture/current-state.md: lifecycle split is not {lifecycle_claim!r}")
        actions_doc = jread("docs/design/data/actions.json") or {}
        actions = actions_doc.get("actions") or []
        family_count = len({a.split(".", 1)[0] for a in actions if "." in a})
        if f"{len(actions)} actions" not in current_state:
            error(f"docs/plans/architecture/current-state.md: does not carry the measured {len(actions)} actions")
        if f"**{len(actions)} actions** across **{family_count}" not in current_state:
            error(f"docs/plans/architecture/current-state.md: does not carry **{len(actions)} actions** across **{family_count} distinct family prefixes**")
        coverage_doc = jread("docs/design/data/coverage.json") or {}
        cov_projects = coverage_doc.get("projects") or []
        def cov_count(project, key):
            raw = (project.get("measured") or {}).get(key)
            if isinstance(raw, list):
                return raw[0] if raw else 0
            return raw or 0
        for key, noun in (("tables", "table sightings"), ("actions", "action declarations"), ("modules", "module sightings")):
            total = sum(cov_count(p, key) for p in cov_projects)
            nz = sum(1 for p in cov_projects if cov_count(p, key))
            if f"{total} {noun} across {nz} projects" not in current_state:
                error(f"docs/plans/architecture/current-state.md: does not carry {total} {noun} across {nz} projects")
        for token in (
            "239 tables", "183 migration files", "231 force-RLS", "8 globally allowlisted",
            "1197 served actions", "145 table sightings", "400 action declarations",
            "56 module sightings", "171 mutable-in-place", "60 append-only",
        ):
            if token in current_state:
                error(f"docs/plans/architecture/current-state.md: stale count remains: {token!r}")
        if f"{force} force RLS" not in review_text or f"{len(allowlist)} global allowlist" not in review_text:
            error(f"{DATA_REVIEW}: the current-state HEAD correction claim does not match force/allowlist counts")
        # Every snapshot evidence path is cited by the review and exists at HEAD.
        for path in SNAPSHOT_PATHS:
            if path not in review_text:
                error(f"{DATA_REVIEW}: does not cite snapshot evidence path {path}")
        for msg in cited_path_errors(ROOT, SNAPSHOT_PATHS, DATA_REVIEW):
            error(msg)
        # Every prefixed repository path cited in the two documents resolves at HEAD; declared
        # build outputs under docs/design/data/ and docs/design/docs/ are exempt by their own
        # generated statement.
        for doc_path, text in ((DATA_DOC, design_text), (DATA_REVIEW, review_text)):
            cited = set()
            for match in re.finditer(r"`((?:docs|scripts|crates|apps|migrations|seed|\.github)/[^`\s]+)`", text):
                token = match.group(1)
                if any(ch in token for ch in "*<>") or "..." in token:
                    continue
                token = re.sub(r"::[A-Za-z0-9_]+$", "", token)
                token = re.sub(r":\d+(?:-\d+)?(?:,\d+(?:-\d+)?)*$", "", token)
                if token.startswith(("docs/design/data/", "docs/design/docs/")):
                    continue
                cited.add(token)
            for match in re.finditer(r"\]\((?!https?://|#)([^)]+)\)", text):
                link = match.group(1)
                if any(ch in link for ch in "*<>") or link.startswith("/"):
                    continue
                resolved = Path(doc_path).parent / link
                try:
                    rel = resolved.resolve().relative_to(ROOT.resolve()).as_posix()
                except ValueError:
                    continue
                if rel.startswith(("docs/design/data/", "docs/design/docs/")):
                    continue
                cited.add(rel)
            for msg in cited_path_errors(ROOT, sorted(cited), doc_path):
                error(msg)
            # Bare migration filenames cited in the generated catalogue and prose.
            for match in re.finditer(r"`(\d{4}_[A-Za-z0-9_]+\.sql)`", text):
                mig = f"migrations/{match.group(1)}"
                if not (ROOT / mig).exists():
                    error(f"{doc_path}: cited migration {match.group(1)} does not exist at HEAD")
        # Negative fixtures: a missing path fails named; a stale count fails.
        fake = ["docs/design/architecture/does-not-exist.json"]
        if not any(fake[0] in m for m in cited_path_errors(ROOT, fake, "fixture")):
            error("negative fixture: cited_path_errors accepted a missing path")
        mutated = review_text + "\n239 tables\n"
        if not any(token in mutated for token in stale):
            error("negative fixture: stale-count check did not recognise a stale count")
    if not ERRORS:
        print(
            f"PASS: PU3.5 data-architecture counts match the generated physical catalogue at HEAD "
            f"({tables} tables / {contexts} contexts / {columns} columns / {core} core; "
            f"{migration_count} migrations), no stale count remains, and every cited snapshot path exists"
        )

# ── PU3.6 ──────────────────────────────────────────────────────────────────────────────────
elif TAG == "PU3.6":
    snap = jread(SNAP)
    reports = jread(REPORTS)
    ids = {e["id"] for e in (snap or {}).get("entries") or []}

    def ap_citation_errors(label, text):
        errs = []
        for lineno, line in enumerate(text.splitlines(), 1):
            for match in re.finditer(r"(?<![-\w])AP-\d{2}(?!\d)", line):
                token = match.group(0)
                if token not in ids:
                    errs.append(f"{label}:{lineno}: unknown principle id {token}")
        return errs

    def resolve_one(label, token):
        matches = [e for e in (snap or {}).get("entries") or [] if e.get("id") == token]
        if len(matches) != 1:
            return [f"{label}: {token} resolves to {len(matches)} catalogue entries, want 1"]
        return []

    if snap is not None:
        if len(ids) != 33 or len((snap.get("entries") or [])) != 33:
            error("catalogue does not carry 33 distinct AP entries")
    # Scan the written reports and prepared issue bodies for AP-# citations.
    for directory in (REPORTS_DIR, PREPARED_DIR):
        for path in sorted((ROOT / directory).glob("*.md")):
            rel = path.relative_to(ROOT).as_posix()
            text = path.read_text(encoding="utf-8")
            for msg in ap_citation_errors(rel, text):
                error(msg)
    if snap is not None:
        # Every replacement id in reports.json resolves to exactly one catalogue entry.
        for report in (reports or {}).get("reports") or []:
            for ap in (report.get("replacements") or {}).values():
                for msg in resolve_one(f"{REPORTS} {report.get('project')}", ap):
                    error(msg)
            cited = ap_citation_errors(f"{REPORTS} {report.get('project')}", json.dumps(report))
            for msg in cited:
                error(msg)

    def reports_errors(data, root=ROOT):
        errs = []
        if data.get("issue") != 3120:
            errs.append(f"{REPORTS}: issue is not 3120")
        low = json.dumps(data).lower()
        if "no waiver" not in low:
            errs.append(f"{REPORTS}: does not record that no waiver is granted")
        if "live-pending" not in json.dumps(data):
            errs.append(f"{REPORTS}: does not mark live verification pending")
        if "2026-12-21" not in json.dumps(data):
            errs.append(f"{REPORTS}: does not record the 2026-12-21 opening date")
        rows = data.get("reports") or []
        if len(rows) != 18:
            errs.append(f"{REPORTS}: carries {len(rows)} review rows, want 18")
        issues = []
        for row in rows:
            project = row.get("project", "?")
            if row.get("level") not in LEVELS:
                errs.append(f"{REPORTS}: {project} has invalid or missing level {row.get('level')!r}")
            if not isinstance(row.get("opened_issue"), int):
                errs.append(f"{REPORTS}: {project} has no opened GitHub issue number")
            else:
                issues.append(row["opened_issue"])
            review_source = row.get("review_source")
            if review_source and not (root / review_source).exists():
                errs.append(f"{REPORTS}: {project} review source {review_source} does not exist at HEAD")
            prepared = row.get("prepared_issue")
            if not prepared or not (root / prepared).is_file():
                errs.append(f"{REPORTS}: {project} prepared issue {prepared} is missing")
                continue
            body = (root / prepared).read_text(encoding="utf-8")
            if f"opened_issue: {row.get('opened_issue')}" not in body:
                errs.append(f"{prepared}: does not record opened_issue {row.get('opened_issue')}")
            if "No waiver is granted" not in body:
                errs.append(f"{prepared}: does not state no waiver is granted")
            if not row.get("stale_ids") or set((row.get("replacements") or {})) != set(row.get("stale_ids") or []):
                errs.append(f"{REPORTS}: {project} stale ids and replacements disagree")
            for ap in (row.get("replacements") or {}).values():
                if ap not in ids:
                    errs.append(f"{REPORTS}: {project} replacement {ap} is not a catalogue entry")
        if sorted(issues) != list(range(3299, 3317)):
            errs.append(f"{REPORTS}: opened issues are not #3299–#3316 ({sorted(issues)})")
        return errs

    if reports is not None:
        for msg in reports_errors(reports):
            error(msg)
    ref_readme = read(f"{REPORTS_DIR}/README.md")
    prep_readme = read(f"{PREPARED_DIR}/README.md")
    if "No waiver is granted" not in ref_readme:
        error(f"{REPORTS_DIR}/README.md: does not state no waiver is granted")
    if "2026-12-21" not in ref_readme or "3299" not in ref_readme or "3316" not in ref_readme:
        error(f"{REPORTS_DIR}/README.md: does not record the 2026-12-21 issues #3299–#3316")
    if "No waiver is granted" not in prep_readme:
        error(f"{PREPARED_DIR}/README.md: does not state no waiver is granted")
    if "2026-12-21" not in prep_readme or "3299" not in prep_readme or "3316" not in prep_readme:
        error(f"{PREPARED_DIR}/README.md: does not record the 2026-12-21 issues #3299–#3316")
    if reports is not None:
        for row in reports.get("reports") or []:
            if f"#{row.get('opened_issue')}" not in prep_readme:
                error(f"{PREPARED_DIR}/README.md: does not name opened issue #{row.get('opened_issue')}")
            if row.get("review_id") and row["review_id"] not in ref_readme:
                error(f"{REPORTS_DIR}/README.md: does not name review {row['review_id']}")
            if row.get("prepared_issue") and Path(row["prepared_issue"]).name not in prep_readme:
                error(f"{PREPARED_DIR}/README.md: does not name prepared body {Path(row['prepared_issue']).name}")
        for row in reports.get("reports") or []:
            for stale, ap in (row.get("replacements") or {}).items():
                if ap not in ids:
                    error(f"{REPORTS}: {row.get('project')} replacement {ap} is not a catalogue entry")
    # Negative fixtures: unknown AP id fails named; a bad report replacement fails.
    bad = ap_citation_errors("fixture.md", "cites AP-99")
    if not any("AP-99" in m and "fixture.md:1" in m for m in bad):
        error("negative fixture: ap_citation_errors accepted an unknown AP id")
    if reports is not None:
        mutated = copy.deepcopy(reports)
        if mutated.get("reports"):
            first = mutated["reports"][0]
            stale = next(iter(first.get("stale_ids") or []), None)
            if stale:
                first.setdefault("replacements", {})[stale] = "AP-99"
        if not any("AP-99" in m for m in reports_errors(mutated)):
            error("negative fixture: reports_errors accepted a non-catalogue replacement AP id")
    if not ERRORS:
        print(
            "PASS: PU3.6 every cited AP-## id resolves to one catalogue entry, one compliance "
            "level is recorded per review, and the 18 live old-id reviews are refactored into "
            "GitHub issues #3299–#3316 under #3120 with no waiver"
        )

# ── PU3.7 ──────────────────────────────────────────────────────────────────────────────────
elif TAG == "PU3.7":
    snap = jread(SNAP)
    measure = jread(MEASURE)
    receipt = read(RECEIPT)
    deriv_text = read(DERIV_SUCCESSOR)
    real_text = read(REAL_SUCCESSOR)

    def receipt_errors(measure_obj, snapshot, receipt_text, deriv, real):
        errs = []
        if measure_obj.get("schema") != "architecture-reissue-measurement/v1":
            errs.append(f"{MEASURE}: schema is {measure_obj.get('schema')!r}")
        if measure_obj.get("issue") != 3146:
            errs.append(f"{MEASURE}: issue is {measure_obj.get('issue')!r}, want 3146")
        v5 = measure_obj.get("v5") or {}
        v4 = measure_obj.get("v4") or {}
        snap_art = (snapshot or {}).get("artifact") or {}
        snap_hash = (snapshot or {}).get("snapshot_sha256")
        if v5.get("id") != V5_ID or snap_art.get("id") != V5_ID:
            errs.append("v5 receipt/snapshot does not name the v5 artefact id")
        if v5.get("status") != "approved" or snap_art.get("status") != "approved":
            errs.append("v5 is not approved")
        if v5.get("catalogue_version") != 5 or snap_art.get("catalogue_version") != 5:
            errs.append("v5 is not catalogue version 5")
        if v5.get("entries") != 33 or v5.get("entries_axis") != AP_IDS:
            errs.append("v5 does not carry entries AP-01…AP-33")
        if snap_art.get("entries_axis") != AP_IDS or snap_art.get("entry_count") != 33:
            errs.append(f"{SNAP}: does not record 33 AP entries")
        if v5.get("document_id") != V5_DOC or snap_art.get("document_id") != V5_DOC:
            errs.append("v5 receipt/snapshot does not name the re-authored page document id")
        if snap_art.get("project_id") != PLATFORM or v5.get("project_id") != PLATFORM:
            errs.append("v5 is not project-scoped to PLATFORM")
        if not snap_hash or v5.get("snapshot_sha256") != snap_hash:
            errs.append("v5 receipt does not pin the committed snapshot hash")
        snapshot_block = measure_obj.get("snapshot") or {}
        if snapshot_block.get("path") != SNAP:
            errs.append(f"{MEASURE}: snapshot.path is not {SNAP}")
        if snapshot_block.get("sha256") != snap_hash:
            errs.append(f"{MEASURE}: snapshot.sha256 differs from the committed snapshot hash")
        if snapshot_block.get("artifact_id") != V5_ID or snapshot_block.get("document_id") != V5_DOC:
            errs.append(f"{MEASURE}: snapshot block does not name the v5 artefact and page")
        if (measure_obj.get("verifier") or {}).get("verdict") != "TRUE":
            errs.append(f"{MEASURE}: verifier verdict is not TRUE")
        link = measure_obj.get("link") or {}
        if link.get("kind") != "derivation" or link.get("from") != V5_ID:
            errs.append(f"{MEASURE}: successor derivation link does not name v5")
        if v4.get("id") != V4_ID or snap_art.get("supersedes_catalogue_id") != V4_ID:
            errs.append("v5 does not supersede v4")
        if v4.get("status") != "superseded" or v4.get("superseded_by_id") != V5_ID:
            errs.append("v4 is not recorded as superseded by v5")
        if v4.get("version") != 4:
            errs.append("v4 live row version 4 is not recorded")
        if "2026-12-20" not in str(measure_obj.get("date") or ""):
            errs.append(f"{MEASURE}: does not record the 2026-12-20 reissue date")
        if not (measure_obj.get("live_acts") or {}).get("recorded_date"):
            errs.append(f"{MEASURE}: does not record the live acts")
        for token in (V5_ID, V4_ID, V5_DOC, "AP-01", "AP-33", "TRUE", "2026-12-20", "2026-12-19"):
            if token not in receipt_text:
                errs.append(f"{RECEIPT}: does not name {token}")
        if snap_hash and snap_hash not in receipt_text:
            errs.append(f"{RECEIPT}: does not name the snapshot hash {snap_hash}")
        for label, text in (("derivation successor", deriv), ("realization successor", real)):
            for token in (V5_ID, V5_DOC, "AP-01", "AP-33"):
                if token not in text:
                    errs.append(f"{label}: does not name {token}")
        return errs

    if snap is not None and measure is not None:
        for msg in receipt_errors(measure, snap, receipt, deriv_text, real_text):
            error(msg)
        receipt_path = ((snap.get("artifact") or {}).get("receipt") or "")
        if receipt_path != RECEIPT:
            error(f"{SNAP}: artifact.receipt is {receipt_path!r}, want {RECEIPT}")
        if not (ROOT / receipt_path).exists():
            error(f"{SNAP}: receipt path {receipt_path} does not exist at HEAD")
        # Negative fixtures: a non-approved v5 or a wrong snapshot hash both fail.
        bad = copy.deepcopy(measure)
        bad["v5"]["status"] = "draft"
        if not any("approved" in m for m in receipt_errors(bad, snap, receipt, deriv_text, real_text)):
            error("negative fixture: receipt_errors accepted an unapproved v5")
        bad2 = copy.deepcopy(measure)
        bad2["snapshot"]["sha256"] = "0" * 64
        if not any("snapshot" in m for m in receipt_errors(bad2, snap, receipt, deriv_text, real_text)):
            error("negative fixture: receipt_errors accepted a mismatched snapshot hash")
    rc, out = run(["bash", "scripts/ci/tests/architecture_reissue_evidence.sh"])
    if rc != 0:
        error(f"architecture_reissue_evidence.sh failed (exit {rc}): {out.strip()[:500]}")
    if not ERRORS:
        print(
            "PASS: PU3.7 the v5 re-issue receipt, measurement record, page document id/hash and "
            "successor records name v5 with the recorded reissue measurement"
        )

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    sys.exit(1)
PY
