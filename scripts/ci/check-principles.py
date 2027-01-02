#!/usr/bin/env python3
"""check-principles — the PF-1 v5 architecture-principles gate.

Offline, committed files only. It refuses:

  1. a snapshot (`docs/architecture/principles/catalogue.v5.json`) that is not the approved
     PF-1 v5 artefact carrying exactly AP-01…AP-33 with body and snapshot hashes, entry uids,
     complete statement/rationale/implications/category/origin/enforcement, derivation links to
     benefits B1–B6, realization evidence paths existing at HEAD, and the full old-to-new crosswalk;
  2. any divergence between the snapshot and the checked projection in `docs/SPEC_V2.md` §3
     (id, short name, statement, enforcement — all 33 rows in order);
  3. any divergence between the snapshot and the P0 model (`preliminary_psa.archimate.json`:
     principle elements ap-01…ap-33 with entry uid/version, the derivation and realization views,
     `manifest.json`, and the two binding artefacts);
  4. a legacy principle citation outside the named allowlist — the retired SPEC, PF-1 v4,
     data-principle and design-fixture forms — reported as file:line with the matched text; and
     an unresolved `AP-##` citation.

The named allowlist (paths excluded by name, asserted to stay minimal):
  * `seed/output-standard.json` — severity labels P1… (not principle citations)
  * `seed/catalogue.json` — catalogue labels P0…P3 (not principle citations)
  * `docs/evidence/**` — immutable approved artefact bodies / historical evidence and receipts
  * `docs/design/data/**` — generated design-pack data snapshot (the fetched pack writes large
    generated JSON/JS here; not authored principle citations)
  * `docs/design/docs/**` — generated mirror of the docs tree (design-pack copy)
  * `docs/architecture/content/**` — historical design-pack snapshot
  * `docs/architecture/gemba-walk/**` — historical design-pack snapshot
  * `docs/conveyor-strategy-architecture-2026-12-19/**` — the #3100 decision-record package, which
    names the retired ids and the old→new crosswalk as history
  * `docs/decisions/**` — approved ADR records are immutable history (content-bound by the ADR
    register); their legacy citations stay as history
  * `docs/architecture/principles/catalogue.v5.json` — the crosswalk alias table itself
  * `docs/SPEC_V2.md` D100 decision row and the crosswalk block between the
    `principles-crosswalk` markers (the alias table itself)

Scan set: `docs/**`, `.claude/skills/**`, `crates/**`, `scripts/**`, `seed/**` (text files;
binary assets and build outputs are skipped by extension/directory). A `P<n>` token is a legacy
citation when it is an explicit principle citation (`SPEC … P#`, `PF-1 … P#`, `principles … P#`,
`§3 …` token), a design-fixture id, a data-principle id, or a bare legacy token in a
principle-bearing document (SPEC, architecture plans and narrations, data architecture, inceptions).
Ambiguous bare `P<n>` not resolvable by source namespace is refused with `file:line`.

Exit 0 with a summary, or non-zero with one FAIL line per finding.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SNAPSHOT = "docs/architecture/principles/catalogue.v5.json"
SPEC = "docs/SPEC_V2.md"
MODEL = "docs/architecture/p0/models/preliminary_psa.archimate.json"
MANIFEST = "docs/architecture/p0/manifest.json"
DERIVATION = "docs/architecture/p0/artefacts/principle_derivation.json"
REALIZATION = "docs/architecture/p0/artefacts/principle_realization.json"
PLATFORM = "01a1d039-0d39-79ce-84b6-1173b94bc67f"
V4_ID = "01a26a20-e88e-71d6-87b4-8aaacace8015"
LIVE_ID = "01a29265-dc42-7a32-9421-fda93f18518e"
LIVE_DOC = "01a2757c-9199-7578-9358-31365340f499"
LIVE_TYPE = "01a1f2c1-1399-75fe-b9ec-33018daf4067"
LIVE_APPROVER = "01a1e8a7-8b23-76a9-9114-aafb95f7a545"
LIVE_REVIEWED_AT = "2026-12-20T07:41:24.885794Z"
STALE_ROW = "01a2024a-b65e-7ac0-85ae-9d5faa632ab0"
IDS = [f"AP-{i:02d}" for i in range(1, 34)]
KEYS = [f"ap-{i:02d}" for i in range(1, 34)]
BENEFITS = {"B1", "B2", "B3", "B4", "B5", "B6"}
CORE_REALIZING = {"application_component", "system_software", "artifact", "business_service"}
MOTIVATION_TARGETS = {"goal", "outcome"}
CATEGORIES = {"system_invariant", "architecture_principle", "data_principle"}

ALLOWLIST_PREFIXES = (
    ("seed/output-standard.json", "severity labels P1… (not principle citations)"),
    ("seed/catalogue.json", "catalogue labels P0…P3 (not principle citations)"),
    ("docs/evidence/", "immutable approved artefact bodies / historical evidence and receipts"),
    ("docs/design/data/", "generated design-pack data snapshot (not authored citations)"),
    ("docs/design/docs/", "generated mirror of the docs tree (design-pack copy)"),
    ("docs/architecture/content/", "historical design-pack snapshot"),
    ("docs/architecture/gemba-walk/", "historical design-pack snapshot"),
    ("docs/conveyor-strategy-architecture-2026-12-19/", "the #3100 decision-record package (names the retired ids and crosswalk as history)"),
    ("docs/decisions/", "approved ADR records are immutable history (content-bound by the ADR register); their legacy citations stay as history"),
    ("docs/architecture/principles/catalogue.v5.json", "the crosswalk alias table itself"),
)

SCAN_ROOTS = ("docs", ".claude/skills", "crates", "scripts", "seed")
SCAN_EXTENSIONS = {".md", ".json", ".mmd", ".js", ".cjs", ".rs", ".py", ".sh", ".toml", ".yml", ".yaml"}
SKIP_DIRS = {".git", "node_modules", "target", "__pycache__", "dist", "build", ".venv"}

PRINCIPLE_BEARING = (
    "docs/SPEC_V2.md",
    "docs/plans/architecture/programme-architecture.md",
    "docs/plans/architecture/capability-model.md",
    "docs/plans/architecture/plateau-plan.md",
    "docs/plans/architecture/future-state.md",
    "docs/plans/architecture/current-state.md",
    "docs/plans/architecture/service-catalogue.md",
    "docs/plans/architecture/data-architecture-review.md",
    "docs/plans/architecture/preliminary/preliminary-phase-assessment.md",
    "docs/plans/inception/",
    "docs/design/architecture/data-architecture.md",
)
# T12's P1–P12 are the twelve organisation-loop stages, not principles; its principle lines are
# re-keyed to AP-## and the lint still catches every explicit citation there.
NOT_BARE_SCANNED = (
    "docs/plans/inception/T12/",
    "docs/plans/inception/GEMBA-WALK/",
    "docs/plans/inception/agent-layer/",
    "docs/plans/T19F/",
    "docs/plans/GEMBA-WALK.md",
)
# The §3 of this document is its improvement plan, with numbered parts of its own.
OWN_SECTION_3 = ("docs/plans/inception/agent-layer/2026-12-05-agent-layer-measurement.md",)

CROSSWALK_START = "<!-- principles-crosswalk:start -->"
CROSSWALK_END = "<!-- principles-crosswalk:end -->"


def canon(value) -> str:
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def sha256_text(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def load_json(path: Path, problems: list[str], label: str):
    if not path.is_file():
        problems.append(f"{label}: missing file {path}")
        return None
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as exc:
        problems.append(f"{label}: unreadable JSON ({exc})")
        return None


def check_snapshot(root: Path, problems: list[str]):
    snap = load_json(root / SNAPSHOT, problems, "snapshot")
    if snap is None:
        return None
    if snap.get("schema") != "architecture-principles-catalogue/v5":
        problems.append(f"{SNAPSHOT}: schema is {snap.get('schema')!r}")
    artifact = snap.get("artifact") or {}
    for key, want in (("id", LIVE_ID), ("artifact_kind", "principles_catalog"),
                      ("catalogue_version", 5), ("artifact_version", 1), ("row_version", 2),
                      ("status", "approved"), ("project_id", PLATFORM),
                      ("phase_code", "preliminary"), ("plateau", "psa"),
                      ("document_id", LIVE_DOC), ("artifact_type_id", LIVE_TYPE),
                      ("author_id", LIVE_APPROVER), ("reviewer_id", LIVE_APPROVER),
                      ("reviewed_at", LIVE_REVIEWED_AT), ("supersedes_id", None),
                      ("superseded_by_id", None), ("supersedes_catalogue_id", V4_ID),
                      ("entry_count", 33), ("adoption_date", "2026-12-19")):
        if artifact.get(key) != want:
            problems.append(f"{SNAPSHOT}: artifact.{key} is {artifact.get(key)!r}, want {want!r}")
    for key in ("id", "document_id", "title", "owner_decision", "receipt"):
        if not str(artifact.get(key) or "").strip():
            problems.append(f"{SNAPSHOT}: artifact.{key} is empty")
    if artifact.get("entries_axis") != IDS:
        problems.append(f"{SNAPSHOT}: artifact.entries_axis is not AP-01…AP-33")

    entries = snap.get("entries") or []
    if not isinstance(entries, list) or len(entries) != 33:
        problems.append(f"{SNAPSHOT}: entries count is {len(entries) if isinstance(entries, list) else 'not a list'}, want 33")
        entries = entries if isinstance(entries, list) else []
    if [e.get("id") for e in entries if isinstance(e, dict)] != IDS:
        problems.append(f"{SNAPSHOT}: entry ids are not AP-01…AP-33 in order")
    uids: set[str] = set()
    for entry in entries:
        if not isinstance(entry, dict):
            continue
        eid = entry.get("id", "?")
        uid = str(entry.get("uid") or "").strip()
        if not uid or uid in uids:
            problems.append(f"{SNAPSHOT}: {eid} has an empty or duplicate entry uid")
        uids.add(uid)
        for field in ("short_name", "statement", "rationale", "implications", "category",
                      "origin", "enforcement"):
            if not str(entry.get(field) or "").strip():
                problems.append(f"{SNAPSHOT}: {eid} has empty {field}")
        if entry.get("category") not in CATEGORIES:
            problems.append(f"{SNAPSHOT}: {eid} category {entry.get('category')!r} is not one of {sorted(CATEGORIES)}")
        deriv = entry.get("derivation")
        if not isinstance(deriv, list) or not deriv:
            problems.append(f"{SNAPSHOT}: {eid} has no derivation link")
        else:
            for link in deriv:
                benefit = link.get("benefit") if isinstance(link, dict) else None
                if benefit not in BENEFITS:
                    problems.append(f"{SNAPSHOT}: {eid} derivation benefit {benefit!r} is not in B1–B6")
        realization = entry.get("realization")
        if not isinstance(realization, list) or not realization:
            problems.append(f"{SNAPSHOT}: {eid} has no realization evidence")
        else:
            for item in realization:
                evidence = item.get("evidence") if isinstance(item, dict) else None
                if not isinstance(evidence, str) or not evidence.strip():
                    problems.append(f"{SNAPSHOT}: {eid} realization entry has no evidence path")
                    continue
                if not (root / evidence).exists():
                    problems.append(f"{SNAPSHOT}: {eid} realization evidence {evidence!r} does not exist at HEAD")
        body = {k: v for k, v in entry.items() if k != "body_sha256"}
        if entry.get("body_sha256") != sha256_text(canon(body)):
            problems.append(f"{SNAPSHOT}: {eid} body_sha256 does not match its body")

    core = {"artifact": artifact, "crosswalk": snap.get("crosswalk"), "entries": entries}
    if snap.get("snapshot_sha256") != sha256_text(canon(core)):
        problems.append(f"{SNAPSHOT}: snapshot_sha256 does not match the snapshot content")

    cw = snap.get("crosswalk") or {}
    expected_groups = {
        "spec_v2_s3": {"P1": "AP-11", "P2": "AP-01", "P3": "AP-02", "P4": "AP-03",
                       "P5": "AP-04", "P6": "AP-05", "P7": "AP-06", "P8": "AP-07",
                       "P9": "AP-08", "P10": "AP-09", "P11": "AP-10"},
        "pf1_v4": {f"P{i}": f"AP-{i + 10:02d}" for i in range(1, 11)},
        "data_principles_dp": {f"DP-{i}": f"AP-{i + 20:02d}" for i in range(1, 14)},
        "data_phase_c": {f"P{i}": f"AP-{i + 20:02d}" for i in range(1, 7)},
        "data_review": {f"P{i}": f"AP-{i + 20:02d}" for i in range(7, 14)},
    }
    for group, wanted in expected_groups.items():
        actual = cw.get(group)
        if actual != wanted:
            problems.append(f"{SNAPSHOT}: crosswalk.{group} does not map the retired ids to AP-##")
    proposed = cw.get("proposed_v5_ap") or {}
    if sorted(proposed) != [f"AP-{i:02d}" for i in range(1, 21)]:
        problems.append(f"{SNAPSHOT}: crosswalk.proposed_v5_ap does not cover AP-01…AP-20")
    fixture = cw.get("design_fixture") or {}
    if sorted(fixture) != [f"P-0{i}" for i in range(1, 7)]:
        problems.append(f"{SNAPSHOT}: crosswalk.design_fixture does not cover the six design fixture ids")
    for group, mapping in cw.items():
        if isinstance(mapping, dict):
            for old, new in mapping.items():
                if new not in IDS:
                    problems.append(f"{SNAPSHOT}: crosswalk.{group}[{old!r}] target {new!r} is not an AP id")
    if cw.get("spec_v2_s3", {}).get("P1") != "AP-11" or cw.get("pf1_v4", {}).get("P1") != "AP-11":
        problems.append(f"{SNAPSHOT}: crosswalk SPEC and PF-1 v4 first-entry aliases must both map to AP-11")
    return snap


def check_spec(root: Path, snap, problems: list[str]) -> None:
    if snap is None:
        return
    path = root / SPEC
    if not path.is_file():
        problems.append(f"{SPEC}: missing")
        return
    lines = path.read_text(encoding="utf-8").splitlines()
    start = next((i for i, line in enumerate(lines) if line.startswith("## 3.")), None)
    end = next((i for i, line in enumerate(lines) if i > (start or 0) and line.startswith("## 4.")), None)
    if start is None or end is None:
        problems.append(f"{SPEC}: §3 heading or §4 boundary is missing")
        return
    rows = []
    for idx in range(start, end):
        line = lines[idx]
        if line.startswith("| AP-"):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            if len(cells) != 4:
                problems.append(f"{SPEC}:{idx + 1}: §3 row does not have 4 columns")
                continue
            rows.append((idx + 1, cells))
    expected = [(e["id"], e["short_name"], e["statement"], e["enforcement"]) for e in snap["entries"]]
    got = [(c[0], c[1], c[2], c[3]) for _, c in rows]
    if len(rows) != 33 or [c[0] for _, c in rows] != IDS:
        problems.append(f"{SPEC}: §3 must project AP-01…AP-33 in order (found {len(rows)} rows)")
    for (lineno, cells), exp in zip(rows, expected):
        if tuple(cells) != exp:
            problems.append(f"{SPEC}:{lineno}: §3 row {cells[0]} differs from the snapshot")

    # AP-## citations anywhere in SPEC must resolve to a snapshot entry.
    for idx, line in enumerate(lines, 1):
        for match in re.finditer(r"\bAP-(\d{2})\b", line):
            if match.group(0) not in IDS:
                problems.append(f"{SPEC}:{idx}: unresolved citation {match.group(0)}")


def check_model(root: Path, snap, problems: list[str]) -> None:
    model = load_json(root / MODEL, problems, "model")
    if snap is None or model is None:
        return
    by_id = {e["id"]: e for e in snap["entries"]}
    elements = {e.get("key"): e for e in model.get("elements") or []}
    principle_elements = {k: e for k, e in elements.items() if e.get("kind") == "principle"}
    if sorted(principle_elements) != sorted(KEYS):
        problems.append(f"{MODEL}: principle elements are not ap-01…ap-33 ({len(principle_elements)} found)")
    for i in range(1, 34):
        key = f"ap-{i:02d}"
        entry = by_id[f"AP-{i:02d}"]
        el = elements.get(key)
        if el is None:
            problems.append(f"{MODEL}: missing principle element {key}")
            continue
        if entry["id"] not in str(el.get("name") or ""):
            problems.append(f"{MODEL}: {key} name does not name {entry['id']}")
        meta = el.get("meta") or {}
        if meta.get("pf1_entry_uid") != entry["uid"]:
            problems.append(f"{MODEL}: {key} meta.pf1_entry_uid does not match the snapshot uid")
        if meta.get("pf1_version") != "v5":
            problems.append(f"{MODEL}: {key} meta.pf1_version is not 'v5'")
        doc = str(el.get("documentation") or "")
        if f"PF-1 v5 {entry['id']}" not in doc or entry["uid"] not in doc:
            problems.append(f"{MODEL}: {key} documentation does not name PF-1 v5 {entry['id']} and its entry uid")

    rels = {r.get("key"): r for r in model.get("relationships") or []}

    def kind_of(key: str) -> str:
        return str((elements.get(key) or {}).get("kind"))

    for i in range(1, 34):
        key = f"ap-{i:02d}"
        inf = [r for r in rels.values() if r.get("kind") == "influence"
               and r.get("source") == key and kind_of(r.get("target")) in MOTIVATION_TARGETS]
        rea = [r for r in rels.values() if r.get("kind") == "realization"
               and r.get("target") == key and kind_of(r.get("source")) in CORE_REALIZING]
        if not inf:
            problems.append(f"{MODEL}: {key} has no influence edge to goal/outcome")
        if not rea:
            problems.append(f"{MODEL}: {key} has no realization edge from a core element")

    views = {v.get("key"): v for v in model.get("views") or []}
    der = views.get("view-principle-derivation")
    rea_v = views.get("view-principle-realization")
    if der is None or rea_v is None:
        problems.append(f"{MODEL}: the two principle views are missing")
    else:
        der_objs = {o.get("element") for o in der.get("objects") or []}
        rea_objs = {o.get("element") for o in rea_v.get("objects") or []}
        if not set(KEYS) <= der_objs:
            problems.append(f"{MODEL}: view-principle-derivation omits AP principles")
        if not set(KEYS) <= rea_objs:
            problems.append(f"{MODEL}: view-principle-realization omits AP principles")
        der_edges = [rels.get(c) for c in der.get("connections") or []]
        rea_edges = [rels.get(c) for c in rea_v.get("connections") or []]
        der_influenced = {r.get("source") for r in der_edges
                          if r and r.get("kind") == "influence" and kind_of(r.get("target")) in MOTIVATION_TARGETS}
        rea_realized = {r.get("target") for r in rea_edges
                        if r and r.get("kind") == "realization" and kind_of(r.get("source")) in CORE_REALIZING}
        for key in KEYS:
            if key not in der_influenced:
                problems.append(f"{MODEL}: view-principle-derivation does not draw the influence edge for {key}")
            if key not in rea_realized:
                problems.append(f"{MODEL}: view-principle-realization does not draw the realization edge for {key}")

    manifest = load_json(root / MANIFEST, problems, "manifest")
    if isinstance(manifest, dict):
        sources = "\n".join(str(s) for s in manifest.get("sources") or [])
        if STALE_ROW in json.dumps(manifest):
            problems.append(f"{MANIFEST}: still names the stale row {STALE_ROW}")
        if snap["artifact"]["id"] not in sources:
            problems.append(f"{MANIFEST}: sources do not name the PF-1 v5 artefact {snap['artifact']['id']}")
        if "AP-01" not in sources or "AP-33" not in sources:
            problems.append(f"{MANIFEST}: sources do not name AP-01…AP-33")
        if manifest.get("principles") != KEYS:
            problems.append(f"{MANIFEST}: principles is not the 33 ap-## keys")

    for label, path, view, key in (
        ("derivation", DERIVATION, "view-principle-derivation", "principle_derivation"),
        ("realization", REALIZATION, "view-principle-realization", "principle_realization"),
    ):
        binding = load_json(root / path, problems, label)
        if not isinstance(binding, dict):
            continue
        if binding.get("model") != "models/preliminary_psa.archimate.json":
            problems.append(f"{path}: model is {binding.get('model')!r}")
        if binding.get("view") != view or binding.get("artifact_type_key") != key:
            problems.append(f"{path}: view or artifact_type_key is not {view}/{key}")
        text = f"{binding.get('purpose', '')} {binding.get('scope', '')}"
        if "AP-01" not in text or "AP-33" not in text:
            problems.append(f"{path}: purpose/scope does not name AP-01…AP-33")
        if snap["artifact"]["id"] not in text:
            problems.append(f"{path}: purpose/scope does not name the PF-1 v5 artefact id")


def allowlisted(path: str, line: str, in_crosswalk: bool) -> str | None:
    for prefix, reason in ALLOWLIST_PREFIXES:
        if path == prefix or path.startswith(prefix):
            return reason
    if path == SPEC:
        if in_crosswalk or "| **D100** |" in line:
            return "the D100 crosswalk alias table itself"
    return None


def explicit_citation(line: str, start: int, end: int, own_section_3: bool = False) -> bool:
    """Whether a P# token at [start,end) is a legacy principle citation by explicit context."""
    pre = line[:start]
    # SPEC_V2/SPEC ... P# within a short window, unless a decision D#/issue # intervenes.
    m = re.search(r"\bSPEC(?:_V2|\s+V2)?\b([^\n]{0,24})$", pre)
    if m and not re.search(r"\bD\d+\b|#\d+|;|\bT\d+[A-Za-z]?|\bS\d+[A-Za-z]?", m.group(1)):
        return True
    if re.search(r"\bPF-1(?:\s*v\d+)?\b([^\n]{0,24})$", pre):
        return True
    if re.search(r"(?<![-\w])[Pp]rinciples?\b([^\n]{0,32})$", pre):
        return True
    if re.search(r"\bdata(?:\s+architecture)?\s+principles?\b([^\n]{0,24})$", pre, re.IGNORECASE):
        return True
    if not own_section_3 and re.search(r"§3(?![\d.\u2013-])([^\n]{0,24})$", pre):
        return True
    return False


def structural_non_citation(line: str, start: int, end: int) -> bool:
    """Obvious non-principle P# tokens: plan phases, slices, priorities, ids, code constants."""
    pre = line[:start]
    post = line[end:]
    if re.match(r"\s*#{1,6}\s+", line):
        return True
    if re.search(r"(?:\bissue\s+#\d+|#\d+|\bconveyor#\d+|§\d+(?:\.\d+)?|\bT\d+[A-Za-z]?|\bS\d+[A-Za-z]?|\bW\d+)\s+$", pre):
        return True
    if re.search(r"#\d+\s*\(\s*$", pre):
        return True
    if re.search(r"\bP\d+\s*=+\s*$", pre):
        return True
    if re.search(r"(?:\bphase|\bstage|\bpart|\bslice|\bpriority|\bseverity|\bplan'?s?|\bscenario|\bstep)\s*[:=]?\s*[\"']?$", pre, re.IGNORECASE):
        return True
    if re.search(r"\"(?:priority|severity)\"\s*:\s*[\"']?$", pre, re.IGNORECASE):
        return True
    if re.search(r"(?:\bpriority|\bseverity)\s*[:=]\s*[\"']?$", pre, re.IGNORECASE):
        return True
    if re.search(r"§\s*$", pre) or re.search(r"(?:\bconst|\blet|\bvar|\bdef)\s+$", pre):
        return True
    if re.search(r"\$\{$", pre) or re.search(r"(--?>|-\.->|-->|--)\s*$", pre):
        return True
    if post.startswith("[") and pre.endswith(" "):
        return True
    if re.search(r"\bP\d+\s*[–/—-]\s*$", pre):
        return True
    if re.search(r"/\s*$", pre) or post.startswith("/"):  # P1/P10 list still caught by explicit/principle docs
        return False
    return False


def bare_scanned(path: str) -> bool:
    if any(path == p or path.startswith(p) for p in NOT_BARE_SCANNED):
        return False
    return path == SPEC or any(path == p or path.startswith(p) for p in PRINCIPLE_BEARING)


def check_citations(root: Path, problems: list[str]) -> int:
    import os
    scanned = 0
    files: set[Path] = set()
    allow_dirs = tuple(prefix for prefix, _ in ALLOWLIST_PREFIXES if prefix.endswith("/"))
    skip_files = {prefix for prefix, _ in ALLOWLIST_PREFIXES if not prefix.endswith("/")}
    for top in SCAN_ROOTS:
        base = root / top
        if not base.exists():
            continue
        for dirpath, dirnames, filenames in os.walk(base):
            reldir = Path(dirpath).relative_to(root).as_posix()
            kept = []
            for d in dirnames:
                if d in SKIP_DIRS:
                    continue
                child = f"{reldir}/{d}/" if reldir != "." else f"{d}/"
                if any(child.startswith(prefix) for prefix in allow_dirs):
                    continue
                kept.append(d)
            dirnames[:] = kept
            for name in filenames:
                rel = f"{reldir}/{name}"
                if rel in skip_files or any(rel.startswith(prefix) for prefix in allow_dirs):
                    continue
                path = Path(dirpath) / name
                if path.suffix.lower() not in SCAN_EXTENSIONS:
                    continue
                if not path.is_file():
                    continue
                files.add(path)
    for path in sorted(files):
        rel = path.relative_to(root).as_posix()
        try:
            text = path.read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError):
            continue
        scanned += 1
        in_crosswalk = False
        for lineno, line in enumerate(text.splitlines(), 1):
            if rel == SPEC:
                if CROSSWALK_START in line:
                    in_crosswalk = True
                    continue
                if CROSSWALK_END in line:
                    in_crosswalk = False
                    continue
            if allowlisted(rel, line, in_crosswalk):
                continue
            flagged: list[tuple[int, int, str]] = []
            # Legacy data principles DP-# and the design-fixture P-0# form are citations everywhere.
            for m in re.finditer(r"(?<![\w-])DP-\d{1,2}(?![\w-]|\.\w)", line):
                flagged.append((m.start(), m.end(), m.group(0)))
            for m in re.finditer(r"(?<![\w-])P-\d{2}(?![\w-]|\.\w)", line):
                flagged.append((m.start(), m.end(), m.group(0)))
            # Legacy bare P# tokens (1..13).
            for m in re.finditer(r"(?<![\w-])P-?(\d{1,2})(?![\w-]|\.\w)", line):
                num = int(m.group(1))
                if not 1 <= num <= 13:
                    continue
                start, end = m.start(), m.end()
                if rel == SPEC:
                    flagged.append((start, end, m.group(0)))
                    continue
                if explicit_citation(line, start, end, rel in OWN_SECTION_3):
                    flagged.append((start, end, m.group(0)))
                    continue
                if bare_scanned(rel) and not structural_non_citation(line, start, end):
                    flagged.append((start, end, m.group(0)))
            # Unresolved AP-## citations are refused: every in-range AP id must resolve, and
            # an out-of-range AP id is a citation only in an explicit principle context.
            for m in re.finditer(r"(?<![\w-])AP-(\d{2})(?!\d)", line):
                token = m.group(0)
                if token in IDS:
                    continue
                if int(m.group(1)) <= 33 or explicit_citation(line, m.start(), m.end()):
                    problems.append(f"{rel}:{lineno}: unresolved citation {token}: {line.strip()[:120]}")
            for start, end, token in sorted(set(flagged)):
                problems.append(f"{rel}:{lineno}: legacy principle citation {token!r}: {line.strip()[:140]}")
    return scanned


def main() -> int:
    parser = argparse.ArgumentParser(description="check PF-1 v5 principles snapshot, projection, model and citations")
    parser.add_argument("--root", default=str(ROOT), help="repository root (default: this checkout)")
    args = parser.parse_args()
    root = Path(args.root).resolve()
    problems: list[str] = []

    snap = check_snapshot(root, problems)
    check_spec(root, snap, problems)
    check_model(root, snap, problems)
    scanned = check_citations(root, problems)
    if problems:
        for problem in problems:
            print(f"FAIL: {problem}", file=sys.stderr)
        return 1
    print(f"check-principles: ok (33 entries AP-01…AP-33; SPEC §3 projection equal; "
          f"P0 model 33 derived and realized; citation lint clean over {scanned} files)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
