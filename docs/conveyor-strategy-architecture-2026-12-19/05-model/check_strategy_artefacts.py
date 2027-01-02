#!/usr/bin/env python3
"""Offline checker for the Table C strategy artefacts (#3116; stdlib only; no network, no DB).

Usage: python3 05-model/check_strategy_artefacts.py [STRATEGY-ARTEFACTS.md]

Checks the authored Table C page (05-model/STRATEGY-ARTEFACTS.md):
  * the four parts TABC.1..TABC.4 and the exact counts (9 BMC blocks x 3 canvases, 3 horizons,
    4 SWOT template slots, 4 Balanced Scorecard template perspectives, 4 workshop inputs,
    3 workshops x 3 items, 3 Continuum levels, 3 ArchiMate approaches, 2 industry template
    references, 5 capability-identification steps, 9 TC-GAP rows);
  * the slide 53/54/55/56 source facts and the verbatim slide 53/54/55 wording;
  * every horizon cell and SWOT/BSC slot points to its recorded content or names an open question
    (the content itself is checked by scripts/strategy-artefacts.py);
  * the source citations resolve, the profile facts hold (application_function is not one of the
    61 kinds; application_component/artifact/specialization exist) and no legacy principle id
    appears in the page.

Scope: package-content structure and source grounding only; not a live publish, render, hash or
DB check.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEFAULT = HERE / "STRATEGY-ARTEFACTS.md"
PACKAGE = HERE.parent
ROOT = HERE.parents[2]

BMC_BLOCKS = [
    ("key_partners", "Key partners", "partners and suppliers"),
    ("key_activities", "Key activities", "activities"),
    ("value_propositions", "Value propositions", "value"),
    ("customer_relationships", "Customer relationships", "relationships"),
    ("customer_segments", "Customer segments", "customer segments"),
    ("key_resources", "Key resources", "resources"),
    ("channels", "Channels", "channels"),
    ("cost_structure", "Cost structure", "cost structure"),
    ("revenue_streams", "Revenue streams", "revenue streams"),
]
HORIZONS = [
    ("H1", "Improvements to the current situation"),
    ("H2", "Renewal and new business"),
    ("H3", "Innovation and future developments"),
]
WORKSHOPS = {
    "Inputs": ["Ambition", "Vision", "Public policy", "Market"],
    "Workshop 1": ["Three horizons", "Business Model Canvas", "Power grid"],
    "Workshop 2": ["Business Model Canvas", "Target operating model", "Business blueprint"],
    "Workshop 3": ["Adaptive architecture", "Value stream map", "Capability map"],
}
SWOT_FIELDS = ["Strengths", "Weaknesses", "Opportunities", "Threats"]
BSC_PERSPECTIVES = ["Financial", "Customer", "Internal business processes", "Learning and growth"]
GAPS = [f"TC-GAP-{n:02d}" for n in range(1, 10)]
LEGACY_PRINCIPLE_RE = re.compile(r"\b(P(?:[1-9]|1[01])|AP-\d\d|DP-\d+|PR-\d\d)\b")


def cells(line: str) -> list[str]:
    return [c.strip() for c in line.strip().strip("|").split("|")]


def bare(value: str) -> str:
    return value.strip().strip("`").strip()


def table_rows(block: str) -> list[list[str]]:
    rows = []
    for line in block.splitlines():
        s = line.strip()
        if not s.startswith("|") or not s.endswith("|"):
            continue
        got = cells(s)
        if all(re.fullmatch(r":?-{3,}:?", c) for c in got):
            continue
        rows.append(got)
    return rows


def settled(cell: str, artefact: str) -> bool:
    """Whether a cell points to its recorded content or names an open question."""
    return f"`{artefact}.md`" in cell or re.search(r"`SQ-\d`", cell) is not None


def section(text: str, marker: str) -> str:
    idx = text.find(marker)
    if idx < 0:
        return ""
    rest = text[idx + len(marker):]
    nxt = rest.find("\n## ")
    return marker + (rest[:nxt] if nxt >= 0 else rest)


def main() -> int:
    path = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else DEFAULT
    errors: list[str] = []

    def err(msg: str) -> None:
        errors.append(msg)

    try:
        text = path.read_text(encoding="utf-8")
    except OSError as exc:
        print(f"FAIL: cannot read {path}: {exc}")
        return 1

    # ---- sections exist ----
    markers = [
        "## 1. Business Model Canvas by planning horizon",
        "## 2. Three-horizon planning, SWOT and Balanced Scorecard",
        "## 3. Strategic-workshop sequence",
        "## 4. Enterprise Continuum and industry capability templates",
        "## 5. Gap register and verification",
    ]
    for marker in markers:
        if section(text, marker) == "":
            err(f"missing section: {marker}")
    if errors:
        for e in errors:
            print(f"FAIL: {e}")
        return 1

    s1 = section(text, markers[0])
    s2 = section(text, markers[1])
    s3 = section(text, markers[2])
    s4 = section(text, markers[3])
    s5 = section(text, markers[4])

    # ---- header counts and scenarios ----
    for scenario in ("TABC.1", "TABC.2", "TABC.3", "TABC.4"):
        if scenario not in text:
            err(f"scenario id {scenario} is not named")
    for needle in (
        "3 canvases", "9 Canvas blocks", "3 horizons", "4 SWOT template slots",
        "4 Balanced Scorecard template perspectives", "4 inputs, 3 workshops, 3 items per workshop",
        "3 Continuum levels, 3 ArchiMate approaches, 2 industry template references, "
        "5 capability-identification steps", "TC-GAP-01…TC-GAP-09",
    ):
        if needle not in text:
            err(f"count summary missing {needle!r}")

    # ---- Part 1: BMC by planning horizon ----
    if "Use one canvas for each planning horizon." not in s1:
        err("§1 does not state the slide 55 rule 'Use one canvas for each planning horizon.'")
    if "The Business Model Canvas spans Workshops 1 and 2." not in text:
        err("the slide 53 rule 'The Business Model Canvas spans Workshops 1 and 2.' is missing")
    if "3 canvases × 9 blocks = 27 cells" not in s1:
        err("§1.2 does not state the 3 canvases × 9 blocks = 27 cells count")
    for header in ("Shared strategy", "Department strategy"):
        if header not in s1:
            err(f"§1.1 horizon table lacks the column {header!r}")
    h_rows = [r for r in table_rows(s1) if r and bare(r[0]) in ("H1", "H2", "H3")]
    if len(h_rows) != 3:
        err(f"§1.1 has {len(h_rows)} horizon canvas rows, expected 3")
    for key, phrase in HORIZONS:
        row = next((r for r in h_rows if r and bare(r[0]) == key), None)
        if row is None:
            err(f"§1.1 lacks canvas row {key}")
            continue
        if len(row) != 4:
            err(f"§1.1 {key} row has {len(row)} cells, expected 4")
            continue
        if phrase not in row[1]:
            err(f"§1.1 {key} horizon phrase missing {phrase!r}")
        if not all(settled(cell, "three-horizon-planning") for cell in row[2:4]):
            err(f"§1.1 {key} horizon cell names neither its content nor an open question")
    block_rows = []
    for r in table_rows(s1):
        if len(r) == 5 and re.fullmatch(r"\d+", r[0] or ""):
            block_rows.append(r)
    if len(block_rows) != 9:
        err(f"§1.2 has {len(block_rows)} Canvas block rows, expected 9")
    seen_keys = []
    for i, (key, name, prompt) in enumerate(BMC_BLOCKS, 1):
        row = next((r for r in block_rows if f"`{key}`" in r[1]), None)
        if row is None:
            err(f"§1.2 lacks Canvas block {key}")
            continue
        seen_keys.append(key)
        if bare(row[0]) != str(i):
            err(f"§1.2 block {key} has number {row[0]!r}, expected {i}")
        if name not in row[2]:
            err(f"§1.2 block {key} does not name {name!r}")
        if prompt not in row[3].lower():
            err(f"§1.2 block {key} prompt does not carry {prompt!r}")
        if key == "key_activities":
            if "`capability`" not in row[4] or "articles §4" not in row[4]:
                err("§1.2 key_activities anchor must be `capability` from articles §4")
        elif "GAP" not in row[4]:
            err(f"§1.2 block {key} has an ArchiMate anchor without a source (must stay GAP)")
    if seen_keys != [k for k, _, _ in BMC_BLOCKS]:
        err(f"§1.2 block keys out of order or incomplete: {seen_keys}")
    if "no invented content" not in s1.lower():
        err("§1.3 does not state that canvas cells carry no invented content")
    for key in ("cost_structure", "revenue_streams"):
        row = next((r for r in table_rows(s1) if len(r) >= 4 and bare(r[0]) == key), None)
        if row is None or "GAP" not in row[-1]:
            err(f"§1.3 {key} must be recorded as GAP (commercial model not in sources)")
    if "TC-GAP-01" not in s1 or "TC-GAP-02" not in s1:
        err("§1 does not cite TC-GAP-01/TC-GAP-02")

    # ---- Part 2: three-horizon planning, SWOT, Balanced Scorecard ----
    for header in ("Shared strategy", "Department strategy"):
        if header not in s2:
            err(f"§2.1 three-horizon table lacks the column {header!r}")
    h2_rows = [r for r in table_rows(s2) if r and bare(r[0]) in ("H1", "H2", "H3")]
    if len(h2_rows) != 3:
        err(f"§2.1 has {len(h2_rows)} three-horizon rows, expected 3")
    for key, phrase in HORIZONS:
        row = next((r for r in h2_rows if r and bare(r[0]) == key), None)
        if row is None:
            err(f"§2.1 lacks horizon row {key}")
            continue
        if len(row) != 4:
            err(f"§2.1 {key} row has {len(row)} cells, expected 4")
            continue
        if phrase not in row[1]:
            err(f"§2.1 {key} horizon phrase missing {phrase!r}")
        if not all(settled(cell, "three-horizon-planning") for cell in row[2:4]):
            err(f"§2.1 {key} strategy cell names neither its content nor an open question")
    for field in SWOT_FIELDS:
        row = next((r for r in table_rows(s2) if len(r) >= 4 and r[0] in "1234" and field in r[1]), None)
        if row is None:
            err(f"§2.2 lacks SWOT template slot {field!r}")
        elif not settled(row[2], "swot-balanced-scorecard"):
            err(f"§2.2 SWOT slot {field!r} names neither its content nor an open question")
    if "`[T]`" not in s2:
        err("§2 does not mark the SWOT/BSC template slots as [T]")
    if "AS-01…AS-08" not in s2:
        err("§2.2 does not cite the AS-01…AS-08 assessment inventory")
    for perspective in BSC_PERSPECTIVES:
        row = next((r for r in table_rows(s2) if len(r) >= 4 and r[0] in "1234" and perspective in r[1]), None)
        if row is None:
            err(f"§2.3 lacks Balanced Scorecard template perspective {perspective!r}")
        elif not settled(row[2], "swot-balanced-scorecard"):
            err(f"§2.3 perspective {perspective!r} names neither its content nor an open question")
    for needle in ("articles §3", "no target is invented", "P-BA-05", "#3121", "GO-01…GO-12", "TC-GAP-03", "TC-GAP-04"):
        if needle not in s2:
            err(f"§2 does not cite {needle!r}")

    # ---- Part 3: strategic-workshop sequence ----
    w_rows = {r[0]: r for r in table_rows(s3) if len(r) >= 3 and r[0] in WORKSHOPS}
    for stage, items in WORKSHOPS.items():
        row = w_rows.get(stage)
        if row is None:
            err(f"§3.1 lacks workshop row {stage!r}")
            continue
        got = [i.strip() for i in row[1].split(";") if i.strip()]
        if got != items:
            err(f"§3.1 {stage} items are {got}, expected {items}")
        if "slide" not in row[2] and "slides" not in row[2]:
            err(f"§3.1 {stage} row does not cite the slide source")
    rule_row = next((r for r in table_rows(s3) if len(r) >= 2 and r[0] == "Rule"), None)
    if rule_row is None or "The Business Model Canvas spans Workshops 1 and 2." not in rule_row[1]:
        err("§3.1 lacks the cross-workshop BMC rule row")
    notes_row = next((r for r in table_rows(s3) if len(r) >= 2 and r[0] == "Notes"), None)
    if notes_row is None or "blank" not in notes_row[1] or "slide 56" not in notes_row[1]:
        err("§3.1 notes row must record slide 56 workshop notes as blank")
    for needle in ("685800", "3448050", "6210300", "8972550", "04-originals/", "TC-GAP-05", "slide 56"):
        if needle not in s3:
            err(f"§3 does not carry {needle!r}")
    if "same slide 53" not in s3:
        err("§3 does not record that both decks carry the same slide 53")

    # ---- Part 4: Enterprise Continuum and industry templates ----
    for level in ("Architecture Building Block (ABB)", "Solution Building Block (SBB)", "Deployed solutions"):
        if level not in s4:
            err(f"§4.1 lacks Continuum level {level!r}")
    lvl_rows = [r for r in table_rows(s4) if r and any(
        tag in r[0] for tag in ("Architecture Building Block (ABB)", "Solution Building Block (SBB)", "Deployed solutions"))]
    if len(lvl_rows) != 3:
        err(f"§4.1 has {len(lvl_rows)} Continuum level rows, expected 3")
    dep_row = next((r for r in lvl_rows if "Deployed solutions" in r[0]), None)
    if dep_row is None or "GAP" not in dep_row[-1]:
        err("§4.1 deployed-solutions row must stay GAP")
    flat_s4 = " ".join(s4.split())
    for needle in ('does not use "plateaus"', "Plateaus are a separate abstraction", "TC-GAP-06"):
        if needle not in s4 and needle not in flat_s4:
            err(f"§4 does not state {needle!r}")
    approaches = ["New architectures", "An additional layer", "Separate models"]
    a_rows = []
    for r in table_rows(s4):
        if len(r) >= 4 and re.fullmatch(r"\d+", r[0] or "") and any(a in r[1] for a in approaches):
            a_rows.append(r)
    if len(a_rows) != 3:
        err(f"§4.2 has {len(a_rows)} approach rows, expected 3")
    for idx, name in enumerate(approaches, 1):
        if not any(r[0] == str(idx) and name in r[1] for r in a_rows):
            err(f"§4.2 lacks approach {idx} {name!r}")
    for needle in ("application_function", "TC-GAP-07", "application_component", "artifact",
                   "specialization", "IT4IT", ".exe", ".jar", "articles §7"):
        if needle not in s4:
            err(f"§4.2 does not carry {needle!r}")
    for needle in ("BIAN", "Business Architecture Guild", "reference only", "articles §5",
                   "C-01…C-22", "vocabulary does not change", "TC-GAP-08"):
        if needle not in s4:
            err(f"§4.3 does not carry {needle!r}")
    step_rows = [r for r in table_rows(s4) if len(r) == 2 and re.fullmatch(r"[1-5]", r[0] or "")]
    if len(step_rows) != 5:
        err(f"§4.3 has {len(step_rows)} capability-identification steps, expected 5")

    # ---- gap register and verification ----
    gap_rows = [r for r in table_rows(s5) if r and r[0] in GAPS]
    if sorted(r[0] for r in gap_rows) != GAPS:
        err(f"§5 gap register rows are {sorted(r[0] for r in gap_rows)}, expected {GAPS}")
    if "strategy-artefacts.py --check" not in s5:
        err("§5 verification does not name strategy-artefacts.py --check")
    if "check_strategy_artefacts.py" not in s5 or "check_package.py" not in s5:
        err("§5 verification does not name check_strategy_artefacts.py and check_package.py")

    # ---- source citations and files resolve ----
    for citation in (
        "DECISION-REGISTER.md", "Table C", "03-sources/06-framework-application.md",
        "03-sources/01-deck-togaf-adm-non-agentic.md",
        "03-sources/02-deck-adm-applied-architecture-capability.md",
        "03-sources/03-articles-digest.md", "04-originals/", "slide 54", "slide 55",
        "slide 53", "slide 56",
    ):
        if citation not in text:
            err(f"the page does not cite {citation!r}")
    for rel in (
        "DECISION-REGISTER.md", "BUSINESS-ARCHITECTURE.md",
        "03-sources/06-framework-application.md",
        "03-sources/01-deck-togaf-adm-non-agentic.md",
        "03-sources/02-deck-adm-applied-architecture-capability.md",
        "03-sources/03-articles-digest.md",
        "04-originals/TOGAF-ADM-Non-Agentic-English-Reviewed.pptx",
        "04-originals/ADM-Applied-on-Architecture-Capability.pptx",
        "05-model/README.md", "05-model/OUT-CATALOGUE.md",
    ):
        if not (PACKAGE / rel).is_file():
            err(f"cited package source does not exist: {rel}")

    # ---- profile facts (61 kinds / 11 relationships) ----
    profile = ROOT / "crates/domain/src/profile/archimate.rs"
    if not profile.is_file():
        err(f"profile source missing: {profile}")
    else:
        ptext = profile.read_text(encoding="utf-8")
        try:
            el_block = ptext.split("pub static ELEMENT_KINDS", 1)[1].split("];", 1)[0]
            rel_block = ptext.split("pub static RELATIONSHIP_KINDS", 1)[1].split("];", 1)[0]
            kinds = dict(re.findall(r'kind:\s*"([a-z_]+)",\s*layer:\s*Some\(Layer::([A-Za-z]+)\)', el_block))
            rels = dict(re.findall(r'kind:\s*"([a-z_]+)",\s*rule:\s*RelationshipRule::([A-Za-z]+)', rel_block))
        except (IndexError, ValueError):
            kinds, rels = {}, {}
        if len(kinds) != 61 or len(rels) != 11:
            err(f"profile parse found {len(kinds)} kinds / {len(rels)} relationships, expected 61/11")
        for kind in ("application_component", "application_service", "application_interface", "data_object", "artifact"):
            if kind not in kinds:
                err(f"profile is missing the kind {kind!r} the page relies on")
        if "specialization" not in rels:
            err("profile is missing the specialization relationship the §4.2 approach 3 relies on")

    # ---- no legacy principle ids in the authored page ----
    for match in LEGACY_PRINCIPLE_RE.finditer(text):
        err(f"legacy principle id token {match.group(0)!r} appears in the authored page")

    if errors:
        print(f"FAIL: {len(errors)} error(s) in {path.name}")
        for e in errors[:100]:
            print(f"  - {e}")
        if len(errors) > 100:
            print(f"  ... and {len(errors) - 100} more")
        return 1

    print(
        "PASS: STRATEGY-ARTEFACTS.md authors the four Table C artefacts "
        "(TABC.1 BMC 3 canvases x 9 blocks; TABC.2 3 horizons + SWOT/BSC templates; "
        "TABC.3 4 inputs / 3 workshops; TABC.4 3 Continuum levels + 3 approaches + 2 industry "
        "references + 5 identification steps; 9 TC-GAP rows); profile 61 kinds / 11 relationships"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
