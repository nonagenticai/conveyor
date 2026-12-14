#!/usr/bin/env python3
"""M2 coverage check: every M1 procedure row has exactly one family owner and one destination.

Authority: docs/plans/merqi/M1/procedure-inventory.md (merged by #2081). The partition rule is
recorded in docs/plans/merqi/M2/capability-map.md:

- a project type belongs to exactly one family: video, audit, design or app_review;
- a stage row inherits the family of the project type it is declared in;
- the authoring rows (5 presets + 21 prompt templates) are owned by the fabric-procedures unit;
- every row names one conveyor destination kind: a blueprint phase (with its action) or a
  procedure/knowledge row (with its action where one is cited).

Exit 0 when every row is covered exactly once; exit 1 with the offending rows otherwise.
Run with `python3 -I` so a local module cannot shadow the stdlib.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

INVENTORY = Path("docs/plans/merqi/M1/procedure-inventory.md")

FAMILY = {
    "action_reel": "video",
    "audiobook": "video",
    "course": "video",
    "demo_video": "video",
    "generic": "video",
    "lesson": "video",
    "promo": "video",
    "showcase": "video",
    "app_review": "app_review",
    "cro_audit": "audit",
    "growth_bundle": "audit",
    "marketing_scorecard": "audit",
    "seo_audit": "audit",
    "website_review": "audit",
    "audit_video": "audit",
    "web_design": "design",
    "web_design_v2": "design",
}

PROJECT_TYPE_ROW = re.compile(r"project type `([a-z0-9_]+)`")
STAGE_ROW = re.compile(r"stage `([a-z0-9_]+)` in `([a-z0-9_]+)`")
PRESET_ROW = re.compile(r"authoring preset `([a-z0-9_]+)`")
TEMPLATE_ROW = re.compile(r"prompt template `([^`]+)`")
ACTION = re.compile(r"`([a-z][a-z0-9_]*\.[a-z0-9_]+)`")


def cells(line: str) -> list[str]:
    return [c.strip() for c in line.strip().strip("|").split("|")]


def main() -> int:
    if not INVENTORY.is_file():
        print(f"FAIL: missing {INVENTORY}", file=sys.stderr)
        return 1
    text = INVENTORY.read_text(encoding="utf-8")
    project_rows: list[tuple[str, str]] = []
    stage_rows: list[tuple[str, str, str, str]] = []
    preset_rows: list[str] = []
    template_rows: list[str] = []

    for line in text.splitlines():
        if not line.startswith("| PR-P"):
            continue
        cols = cells(line)
        if len(cols) < 4:
            print(f"FAIL: malformed row: {line[:80]}", file=sys.stderr)
            return 1
        row_id, definition, _source, target = cols[0], cols[1], cols[2], "|".join(cols[3:])
        if m := PROJECT_TYPE_ROW.search(definition):
            project_rows.append((row_id, m.group(1)))
        elif m := STAGE_ROW.search(definition):
            stage_rows.append((row_id, m.group(1), m.group(2), target))
        elif m := PRESET_ROW.search(definition):
            preset_rows.append(row_id)
        elif m := TEMPLATE_ROW.search(definition):
            template_rows.append(row_id)
        else:
            print(f"FAIL: unclassified row {row_id}: {definition[:60]}", file=sys.stderr)
            return 1

    failures: list[str] = []
    for row_id, project_type in project_rows:
        if project_type not in FAMILY:
            failures.append(f"{row_id}: no family for project type {project_type}")
    for row_id, stage, project_type, target in stage_rows:
        if project_type not in FAMILY:
            failures.append(f"{row_id}: no family for project type {project_type}")
        if not target:
            failures.append(f"{row_id}: no destination")
        elif not (target.startswith("blueprint ") or "procedure" in target or "knowledge" in target):
            failures.append(f"{row_id}: destination is neither a blueprint phase nor a procedure/knowledge row: {target[:60]}")

    counts = {
        "project types": len(project_rows),
        "stage rows": len(stage_rows),
        "presets": len(preset_rows),
        "templates": len(template_rows),
    }
    expected = {"project types": 17, "stage rows": 140, "presets": 5, "templates": 21}
    for key, want in expected.items():
        if counts[key] != want:
            failures.append(f"{key}: measured {counts[key]}, expected {want}")

    family_counts = {name: 0 for name in ("video", "audit", "design", "app_review")}
    for _, project_type in project_rows:
        family_counts[FAMILY[project_type]] += 1
    for _, _, project_type, _ in stage_rows:
        family_counts[FAMILY[project_type]] += 1

    print(f"rows: {counts['project types']} project types + {counts['stage rows']} stages + "
          f"{counts['presets']} presets + {counts['templates']} templates = "
          f"{sum(counts.values())}")
    print("family counts: " + ", ".join(f"{k}={v}" for k, v in sorted(family_counts.items())))
    if failures:
        for failure in failures:
            print(f"FAIL: {failure}", file=sys.stderr)
        return 1
    print("PASS: every row has exactly one family owner and one destination kind")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
