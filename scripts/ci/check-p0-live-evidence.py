#!/usr/bin/env python3
"""check-p0-live-evidence — the committed evidence for #1633's two live scenarios.

`p0-principle-apply` and `p0-legacy-retire` cannot run in CI (they need the operator path), so
their evidence is committed under `docs/evidence/asset-authoring/p0/` and this check asserts it:

  * `apply-second.txt` — the second `--apply --project P0` run reports `writes=0` (idempotent);
  * `verify-final.txt` — every one of P0's six artefacts reads `OK`, and the run says
    `verify P0: ok`;
  * `retire-verify.json` — both legacy project-less rows read `superseded` against a distinct
    approved P0 replacement, and the live coverage read reports zero project-less rows.

A missing or edited evidence file fails the check, so the evidence cannot rot silently.
Exit 0 with a summary, or non-zero with one FAIL line per problem.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
EVIDENCE = ROOT / "docs" / "evidence" / "asset-authoring" / "p0"
ARTEFACT_KEYS = ("solution_concept", "business_capability_map", "benefits_diagram",
                 "project_context_diagram", "principle_derivation", "principle_realization")


def main() -> int:
    problems: list[str] = []

    second = (EVIDENCE / "apply-second.txt")
    if not second.exists():
        problems.append("apply-second.txt is missing (the idempotence run was not recorded)")
    else:
        text = second.read_text(encoding="utf-8")
        if "writes=0" not in text:
            problems.append("apply-second.txt does not report writes=0")

    final = (EVIDENCE / "verify-final.txt")
    if not final.exists():
        problems.append("verify-final.txt is missing (the live verify was not recorded)")
    else:
        text = final.read_text(encoding="utf-8")
        for key in ARTEFACT_KEYS:
            if f"OK     {key}" not in text:
                problems.append(f"verify-final.txt has no OK line for {key}")
        if "verify P0: ok" not in text:
            problems.append("verify-final.txt does not report `verify P0: ok`")

    retire = EVIDENCE / "retire-verify.json"
    if not retire.exists():
        problems.append("retire-verify.json is missing (the legacy retire was not recorded)")
    else:
        document = json.loads(retire.read_text(encoding="utf-8"))
        legacy = document.get("legacy") or []
        if len(legacy) != 2:
            problems.append(f"retire-verify.json lists {len(legacy)} legacy rows, want 2")
        replacements = set()
        for row in legacy:
            if row.get("status") != "superseded":
                problems.append(f"{row.get('id')} is {row.get('status')!r}, want superseded")
            if not row.get("replaced_by_id"):
                problems.append(f"{row.get('id')} names no replaced_by_id")
            else:
                replacements.add(row["replaced_by_id"])
            if row.get("replacement_status") != "approved":
                problems.append(f"{row.get('id')}'s replacement is not approved")
        if len(replacements) != len(legacy):
            problems.append("the legacy rows do not point at distinct replacements")
        if document.get("coverage_projectless") != 0:
            problems.append(f"coverage_projectless is {document.get('coverage_projectless')!r}, want 0")

    if problems:
        for problem in problems:
            print(f"FAIL: {problem}", file=sys.stderr)
        return 1
    print("check-p0-live-evidence: ok (apply writes=0, 6 artefacts OK, 2 legacy rows retired, 0 project-less)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
