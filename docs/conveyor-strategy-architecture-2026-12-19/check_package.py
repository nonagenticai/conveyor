#!/usr/bin/env python3
"""Deterministic checks for the #3100 architecture document package.

    python3 docs/conveyor-strategy-architecture-2026-12-19/check_package.py

Exit 0 = all checks pass.  Exit 1 = at least one failure (listed on stdout).
"""
from __future__ import annotations

import hashlib
import re
import subprocess
import sys
import unicodedata
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT))
import build_package as bp  # noqa: E402

FAIL: list[str] = []


def fail(msg: str) -> None:
    FAIL.append(msg)


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def check_manifest() -> int:
    mf = ROOT / "MANIFEST.sha256"
    if not mf.is_file():
        fail("MANIFEST.sha256 missing (run build_package.py)")
        return 0
    listed: dict[str, str] = {}
    for i, line in enumerate(mf.read_text().splitlines(), 1):
        if not line.strip():
            continue
        m = re.fullmatch(r"([0-9a-f]{64})  (.+)", line)
        if not m:
            fail(f"MANIFEST.sha256:{i}: malformed line")
            continue
        listed[m.group(2)] = m.group(1)
    expected = set(bp.manifest_files())
    for rel in sorted(expected - set(listed)):
        fail(f"manifest: missing entry for {rel}")
    for rel in sorted(set(listed) - expected):
        fail(f"manifest: stale entry for {rel} (file no longer a content file)")
    for rel, digest in listed.items():
        p = ROOT / rel
        if not p.is_file():
            fail(f"manifest: {rel} does not exist")
        elif sha256(p) != digest:
            fail(f"manifest: hash mismatch for {rel} (run build_package.py)")
    return len(listed)


def slugify(heading: str) -> str:
    s = re.sub(r"`([^`]*)`", r"\1", heading)
    s = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", s)
    s = re.sub(r"[*_~]", "", s)
    s = s.strip().lower()
    out = []
    for ch in s:
        cat = unicodedata.category(ch)
        if ch in (" ", "-"):
            out.append("-")
        elif ch == "_" or cat[0] in ("L", "N"):
            out.append(ch)
    return re.sub(r"-+", "-", "".join(out)).strip("-")


def anchors_of(path: Path) -> set[str]:
    seen: dict[str, int] = {}
    anchors: set[str] = set()
    in_fence = False
    for line in path.read_text().splitlines():
        if line.startswith("```"):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        m = re.match(r"^(#{1,6})\s+(.*?)\s*#*\s*$", line)
        if not m:
            continue
        slug = slugify(m.group(2))
        n = seen.get(slug, 0)
        seen[slug] = n + 1
        anchors.add(slug if n == 0 else f"{slug}-{n}")
    return anchors


LINK_RE = re.compile(r"\[[^\]]*\]\(\s*([^)\s]+)(?:\s+\"[^\"]*\")?\s*\)")


def check_links() -> int:
    checked = 0
    anchor_cache: dict[Path, set[str]] = {}
    for rel in bp.reading_order():
        path = ROOT / rel
        in_fence = False
        for lineno, line in enumerate(path.read_text().splitlines(), 1):
            if line.startswith("```"):
                in_fence = not in_fence
                continue
            if in_fence:
                continue
            for target in LINK_RE.findall(line):
                if re.match(r"^(https?:|mailto:|tel:)", target) or target.startswith("<"):
                    continue
                checked += 1
                pathpart, _, anchor = target.partition("#")
                pathpart = unquote(pathpart)
                dest = (path / pathpart).resolve() if pathpart else path
                if not dest.exists():
                    fail(f"{rel}:{lineno}: link target does not exist: {target}")
                    continue
                if anchor and dest.suffix == ".md":
                    if dest not in anchor_cache:
                        anchor_cache[dest] = anchors_of(dest)
                    if anchor.lower() not in anchor_cache[dest]:
                        fail(f"{rel}:{lineno}: anchor not found in {dest.name}: #{anchor}")
    return checked


def check_mermaid() -> int:
    blocks = 0
    for rel in bp.reading_order():
        lines = (ROOT / rel).read_text().splitlines()
        i = 0
        while i < len(lines):
            if lines[i].strip() == "```mermaid":
                blocks += 1
                j = i + 1
                while j < len(lines) and not lines[j].startswith("```"):
                    j += 1
                if j == len(lines):
                    fail(f"{rel}:{i + 1}: unterminated mermaid fence")
                    break
                if j == i + 1:
                    fail(f"{rel}:{i + 1}: empty mermaid block")
                i = j + 1
            else:
                i += 1
    return blocks


def check_ids() -> int:
    bounds = {"AP": 20, "C": 22, "VS": 3, "ST": 14, "COA": 7}
    pat = re.compile(r"\b(AP|C|VS|ST|COA)-(\d{2})\b")
    refs = 0
    for rel in bp.reading_order():
        for lineno, line in enumerate((ROOT / rel).read_text().splitlines(), 1):
            for fam, num in pat.findall(line):
                refs += 1
                n = int(num)
                if n < 1 or n > bounds[fam]:
                    fail(f"{rel}:{lineno}: {fam}-{num} outside 01..{bounds[fam]:02d}")
    defined = {
        "AP": ("00-decisions/01-principles-authoritative.md", 20),
        "C": ("00-decisions/02-capability-catalogue-decision.md", 22),
        "VS": ("01-prior/02-strategy-motivation-analysis.md", 3),
        "ST": ("01-prior/02-strategy-motivation-analysis.md", 14),
        "COA": ("01-prior/02-strategy-motivation-analysis.md", 7),
    }
    for fam, (rel, count) in defined.items():
        text = (ROOT / rel).read_text()
        for n in range(1, count + 1):
            token = f"{fam}-{n:02d}"
            if token not in text:
                fail(f"{rel}: {token} not defined")
    return refs


def check_self_contained() -> int:
    n = 0
    for rel in bp.TOP + ["INDEX.md"]:
        p = ROOT / rel
        if not p.is_file():
            continue
        n += 1
        for lineno, line in enumerate(p.read_text().splitlines(), 1):
            if "~/Downloads" in line or "/Users/" in line:
                fail(f"{rel}:{lineno}: owner-local path in a top-level document")
    return n


def check_table_c() -> None:
    """The authored Table C strategy artefacts (#3116) pass their own checker."""
    script = ROOT / "05-model/check_strategy_artefacts.py"
    if not script.is_file():
        fail("05-model/check_strategy_artefacts.py missing")
        return
    completed = subprocess.run(
        [sys.executable, "-I", str(script)], capture_output=True, text=True, cwd=str(ROOT)
    )
    if completed.returncode != 0:
        detail = ((completed.stdout or "") + (completed.stderr or "")).strip().splitlines()
        fail("table C strategy artefacts: " + " | ".join(detail[:4]))


def check_kpi_heatmap_view() -> None:
    """The authored KPI set, heat-map criteria and Goal/Objective/Service view (#3121) pass."""
    script = ROOT / "05-model/check_kpi_heatmap_view.py"
    if not script.is_file():
        fail("05-model/check_kpi_heatmap_view.py missing")
        return
    completed = subprocess.run(
        [sys.executable, "-I", str(script)], capture_output=True, text=True, cwd=str(ROOT)
    )
    if completed.returncode != 0:
        detail = ((completed.stdout or "") + (completed.stderr or "")).strip().splitlines()
        fail("KPI/heat-map/Goal-Objective-Service view: " + " | ".join(detail[:4]))


def check_adm_phases() -> None:
    """The authored Phase D/E/H/A coverage content (#3157) passes its own checker."""
    script = ROOT / "05-model/check_adm_phases.py"
    if not script.is_file():
        fail("05-model/check_adm_phases.py missing")
        return
    completed = subprocess.run(
        [sys.executable, "-I", str(script)], capture_output=True, text=True, cwd=str(ROOT)
    )
    if completed.returncode != 0:
        detail = ((completed.stdout or "") + (completed.stderr or "")).strip().splitlines()
        fail("ADM phase coverage content: " + " | ".join(detail[:4]))


def main() -> int:
    entries = check_manifest()
    links = check_links()
    blocks = check_mermaid()
    ids = check_ids()
    tops = check_self_contained()
    check_table_c()
    check_kpi_heatmap_view()
    check_adm_phases()
    if FAIL:
        print(f"FAIL ({len(FAIL)} problem(s))")
        for f in FAIL:
            print(" -", f)
        return 1
    print(f"PASS: {entries} manifest entries verified; {links} links; {blocks} mermaid blocks; "
          f"{ids} ID references in range and defined; {tops} top-level docs self-contained; "
          "Table C strategy artefacts checked; KPI/heat-map/Goal-Objective-Service view checked; "
          "ADM phase coverage content checked")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
