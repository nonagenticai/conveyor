#!/usr/bin/env bash
# conveyor — the five ARCH-* projects' closure package (close plan P2.2–P3.2, 2026-12-28).
#
# Each ARCH-* project declares 18 outputs in the A3 plan (docs/plans/architecture/
# a3-remediation-plan.json). This fixture proves that each project's closure package under
# docs/plans/ARCH-<KEY>/ carries every declared output as a grounded document (front-matter with
# the project and document id, non-empty body, no placeholder), that the closure review records
# the closed state honestly (Open items: None after the live closure acts of 2026-12-29), and
# that the project's acceptance receipt (docs/evidence/rework/ARCH-<KEY>/scenario-runs.json)
# binds the manifest and the proof harness at HEAD with every scenario passing.
#
# @verify=ARCP.1 — each ARCH-* project's docs/plans/ARCH-<KEY>/ carries all 18 A3 declared outputs as front-matter documents whose project matches the project key, and the closure review records the closed state with Open items: None
# @verify=ARCP.2 — each ARCH-* project's scenario-run receipt binds the manifest and proof harness digests at HEAD and records every manifest scenario passing at the receipt's source sha
#
# Offline: reads committed files only; no network, no database, no compile.
# Usage: bash scripts/ci/tests/arch_projects_closure_package.sh [ARCP.1|ARCP.2]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|ARCP.1|ARCP.2) ;;
  *) echo "arch_projects_closure_package: unknown scenario $only" >&2; exit 2 ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

import hashlib
import json
import pathlib
import re
import sys
import tomllib

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
KEYS = ["ARCH-BIZ", "ARCH-DATA", "ARCH-MODEL", "ARCH-PRELIM", "ARCH-PRINCIPLES"]
# declared output suffix -> file in docs/plans/<KEY>/
OUTPUT_FILES = {
    "project-brief": "project-brief.md",
    "inception-analysis": "inception-analysis.md",
    "architecture-analysis": "architecture-analysis.md",
    "architecture-design": "architecture-design.md",
    "architecture-artifact": "artifact-register.md",
    "statement-of-architecture-work": "statement-of-architecture-work.md",
    "delivery-contract": "delivery-contract.md",
    "compliance-review": "compliance-review.md",
    "project-wbs": "project-wbs-baseline-registers.md",
    "project-baseline": "project-wbs-baseline-registers.md",
    "project-registers": "project-wbs-baseline-registers.md",
    "change-control": "change-control.md",
    "user-stories": "user-stories.md",
    "acceptance-criteria": "acceptance-criteria.md",
    "definition-of-ready": "definition-of-ready.md",
    "definition-of-done": "definition-of-done.md",
    "evidence": "evidence.md",
    "closure-review": "closure-review.md",
}
ANCHORS = {
    "ARCH-BIZ": ["#3861", "#3862"],
    "ARCH-DATA": ["#3863", "#3864", "#3865", "#3866", "#3867"],
    "ARCH-MODEL": ["#3868", "#3869", "#3870"],
    "ARCH-PRELIM": ["#3871", "#3872"],
    "ARCH-PRINCIPLES": ["#3873", "#3874", "#3875"],
}
PLACEHOLDER = re.compile(r"\b(TODO|TBD|FIXME|XXX|lorem ipsum)\b", re.IGNORECASE)


def fail(message: str) -> None:
    print(f"FAIL: {message}")
    raise SystemExit(1)


def ok(identifier: str, reason: str) -> None:
    print(f"ok: {identifier} {reason}")


def load_plan() -> dict:
    return json.loads(PLAN.read_text(encoding="utf-8"))


def front_matter(text: str) -> dict[str, str]:
    if not text.startswith("---\n"):
        return {}
    end = text.find("\n---", 4)
    if end < 0:
        return {}
    out: dict[str, str] = {}
    for line in text[4:end].splitlines():
        if ":" in line:
            key, value = line.split(":", 1)
            out[key.strip()] = value.strip()
    return out


def body(text: str) -> str:
    if text.startswith("---\n"):
        end = text.find("\n---", 4)
        if end >= 0:
            return text[end + 4 :].strip()
    return text.strip()


def scenario_arcp1() -> None:
    plan = load_plan()
    for key in KEYS:
        proj = [p for p in plan["projects"] if p["key"] == key][0]
        declared = proj["declared_outputs"]
        if len(declared) != 18:
            fail(f"ARCP.1 {key} the plan declares {len(declared)} outputs, expected 18")
        folder = ROOT / "docs" / "plans" / key
        if not folder.is_dir():
            fail(f"ARCP.1 {key} has no closure package folder docs/plans/{key}/")
        for output in declared:
            suffix = output.split(":", 1)[1] if ":" in output else output
            name = OUTPUT_FILES.get(suffix)
            if not name:
                fail(f"ARCP.1 {key} declared output {output} has no mapped file")
            path = folder / name
            if not path.is_file():
                fail(f"ARCP.1 {key} missing declared output {output} ({name})")
            text = path.read_text(encoding="utf-8")
            meta = front_matter(text)
            if not meta:
                fail(f"ARCP.1 {key} {name} has no YAML front-matter")
            if meta.get("project") != key:
                fail(f"ARCP.1 {key} {name} front-matter project is {meta.get('project')!r}")
            document = meta.get("document") or ""
            if not document.startswith(f"{key}/"):
                fail(f"ARCP.1 {key} {name} front-matter document is {document!r}")
            if len(body(text)) < 80:
                fail(f"ARCP.1 {key} {name} body is too short to be a grounded document")
            if PLACEHOLDER.search(text):
                fail(f"ARCP.1 {key} {name} carries a placeholder marker")
        review = (folder / "closure-review.md").read_text(encoding="utf-8")
        match = re.search(r"(?m)^##\s+Open items\s*$(.*?)(?=^##\s|\Z)", review, re.S | re.M)
        if not match:
            fail(f"ARCP.1 {key} closure-review has no ## Open items section")
        content = match.group(1).strip().strip(".").strip().lower()
        if content not in ("", "none", "no open items"):
            fail(f"ARCP.1 {key} closure-review records open items while the project is closed: {match.group(1).strip()!r}")
        if "closed" not in review.lower():
            fail(f"ARCP.1 {key} closure-review does not record the closed state")
    ok(
        "ARCP.1",
        "each ARCH-* docs/plans folder carries all 18 declared outputs with matching front-matter "
        "and a closure review that records the closed state with Open items: None",
    )


def sha256_file(path: pathlib.Path) -> str:
    return "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()


def scenario_arcp2() -> None:
    for key in KEYS:
        manifest = tomllib.loads(
            (ROOT / "acceptance" / "programme" / f"{key}.toml").read_text(encoding="utf-8")
        )
        expected_ids = {str(row["id"]) for row in manifest.get("scenario") or []}
        receipt_path = ROOT / "docs" / "evidence" / "rework" / key / "scenario-runs.json"
        if not receipt_path.is_file():
            fail(f"ARCP.2 {key} has no scenario-run receipt {receipt_path.relative_to(ROOT)}")
        receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
        if receipt.get("schema") != "scenario-runs/v1":
            fail(f"ARCP.2 {key} receipt schema is {receipt.get('schema')!r}")
        if receipt.get("project") != key:
            fail(f"ARCP.2 {key} receipt names project {receipt.get('project')!r}")
        source = str(receipt.get("source_sha") or "")
        if not re.fullmatch(r"[0-9a-f]{40}", source):
            fail(f"ARCP.2 {key} receipt source_sha {source!r} is not a 40-hex sha")
        files = receipt.get("scenario_files") or {}
        for relative in (f"acceptance/programme/{key}.toml", "scripts/ci/tests/arch_projects_acceptance_proof.sh"):
            if relative not in files:
                fail(f"ARCP.2 {key} receipt scenario_files omits {relative}")
            actual = sha256_file(ROOT / relative)
            if files[relative] != actual:
                fail(f"ARCP.2 {key} receipt digest for {relative} does not match HEAD")
        passed: set[str] = set()
        for run in receipt.get("runs") or []:
            if str(run.get("status") or "").lower() != "passed" or run.get("exit") not in (0, None):
                fail(f"ARCP.2 {key} receipt has a non-passing run: {run.get('id')}")
            passed.update(str(item) for item in run.get("scenario_keys") or [])
        missing = sorted(expected_ids - passed)
        if missing:
            fail(f"ARCP.2 {key} receipt records no passing run for {missing}")
    ok(
        "ARCP.2",
        "each ARCH-* scenario-run receipt binds the manifest and proof harness digests at HEAD and "
        "records every declared scenario passing",
    )


SCENARIOS = {"ARCP.1": scenario_arcp1, "ARCP.2": scenario_arcp2}

for identifier, run in SCENARIOS.items():
    if ONLY and ONLY != identifier:
        continue
    run()
PY
