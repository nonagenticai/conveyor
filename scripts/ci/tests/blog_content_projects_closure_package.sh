#!/usr/bin/env bash
# conveyor — the BLOG-PROGRAMME and CONTENT projects' closure package (T0 delivery #4339, 2026-12-28).
#
# Each project declares 18 outputs in the A3 plan (docs/plans/architecture/
# a3-remediation-plan.json). This fixture proves that each project's closure package under
# docs/plans/<KEY>/ carries every declared output as a grounded document (front-matter with the
# project and document id, non-empty body, no placeholder), that the closure review states the
# gates honestly (it never claims "Open items: None" while the work packages are open, and it
# names the project's open work-package anchors), and that the project's acceptance receipt
# (docs/evidence/rework/<KEY>/scenario-runs.json) binds the manifest and the proof harness at
# HEAD with every scenario passing.
#
# @verify=BCPC.1 — each BLOG-PROGRAMME/CONTENT project's docs/plans/<KEY>/ carries all 18 A3 declared outputs as front-matter documents whose project matches the project key, and the closure review names the open work-package anchors rather than claiming Open items: None
# @verify=BCPC.2 — each BLOG-PROGRAMME/CONTENT project's scenario-run receipt binds the manifest and proof harness digests at HEAD and records every manifest scenario passing at the receipt's source sha
#
# Offline: reads committed files only; no network, no database, no compile.
# Usage: bash scripts/ci/tests/blog_content_projects_closure_package.sh [BCPC.1|BCPC.2]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|BCPC.1|BCPC.2) ;;
  *) echo "blog_content_projects_closure_package: unknown scenario $only" >&2; exit 2 ;;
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
KEYS = ["BLOG-PROGRAMME", "CONTENT"]
PROOF = "scripts/ci/tests/blog_content_projects_acceptance_proof.sh"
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
    "BLOG-PROGRAMME": ["#3879", "#3880", "#3881", "#3882"],
    "CONTENT": ["#3896", "#3897", "#3898"],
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


def scenario_bcpc1() -> None:
    plan = load_plan()
    for key in KEYS:
        proj = [p for p in plan["projects"] if p["key"] == key][0]
        declared = proj["declared_outputs"]
        if len(declared) != 18:
            fail(f"BCPC.1 {key} the plan declares {len(declared)} outputs, expected 18")
        folder = ROOT / "docs" / "plans" / key
        if not folder.is_dir():
            fail(f"BCPC.1 {key} has no closure package folder docs/plans/{key}/")
        for output in declared:
            suffix = output.split(":", 1)[1] if ":" in output else output
            name = OUTPUT_FILES.get(suffix)
            if not name:
                fail(f"BCPC.1 {key} declared output {output} has no mapped file")
            path = folder / name
            if not path.is_file():
                fail(f"BCPC.1 {key} missing declared output {output} ({name})")
            text = path.read_text(encoding="utf-8")
            meta = front_matter(text)
            if not meta:
                fail(f"BCPC.1 {key} {name} has no YAML front-matter")
            if meta.get("project") != key:
                fail(f"BCPC.1 {key} {name} front-matter project is {meta.get('project')!r}")
            document = meta.get("document") or ""
            if not document.startswith(f"{key}/"):
                fail(f"BCPC.1 {key} {name} front-matter document is {document!r}")
            if len(body(text)) < 80:
                fail(f"BCPC.1 {key} {name} body is too short to be a grounded document")
            if PLACEHOLDER.search(text):
                fail(f"BCPC.1 {key} {name} carries a placeholder marker")
        review = (folder / "closure-review.md").read_text(encoding="utf-8")
        lowered = review.lower()
        if "open items: none" in lowered or "open items:  none" in lowered:
            fail(f"BCPC.1 {key} closure-review claims 'Open items: None' while its work packages are open")
        for anchor in ANCHORS[key]:
            if anchor not in review:
                fail(f"BCPC.1 {key} closure-review does not name open anchor {anchor}")
    ok(
        "BCPC.1",
        "each BLOG-PROGRAMME/CONTENT docs/plans folder carries all 18 declared outputs with "
        "matching front-matter and a closure review that names its open anchors",
    )


def sha256_file(path: pathlib.Path) -> str:
    return "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()


def scenario_bcpc2() -> None:
    for key in KEYS:
        manifest = tomllib.loads(
            (ROOT / "acceptance" / "programme" / f"{key}.toml").read_text(encoding="utf-8")
        )
        expected_ids = {str(row["id"]) for row in manifest.get("scenario") or []}
        receipt_path = ROOT / "docs" / "evidence" / "rework" / key / "scenario-runs.json"
        if not receipt_path.is_file():
            fail(f"BCPC.2 {key} has no scenario-run receipt {receipt_path.relative_to(ROOT)}")
        receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
        if receipt.get("schema") != "scenario-runs/v1":
            fail(f"BCPC.2 {key} receipt schema is {receipt.get('schema')!r}")
        if receipt.get("project") != key:
            fail(f"BCPC.2 {key} receipt names project {receipt.get('project')!r}")
        source = str(receipt.get("source_sha") or "")
        if not re.fullmatch(r"[0-9a-f]{40}", source):
            fail(f"BCPC.2 {key} receipt source_sha {source!r} is not a 40-hex sha")
        files = receipt.get("scenario_files") or {}
        for relative in (f"acceptance/programme/{key}.toml", PROOF):
            if relative not in files:
                fail(f"BCPC.2 {key} receipt scenario_files omits {relative}")
        for relative, digest in sorted(files.items()):
            actual = sha256_file(ROOT / relative)
            if digest != actual:
                fail(f"BCPC.2 {key} receipt digest for {relative} does not match HEAD")
        passed: set[str] = set()
        for run in receipt.get("runs") or []:
            if str(run.get("status") or "").lower() != "passed" or run.get("exit") not in (0, None):
                fail(f"BCPC.2 {key} receipt has a non-passing run: {run.get('id')}")
            passed.update(str(item) for item in run.get("scenario_keys") or [])
        missing = sorted(expected_ids - passed)
        if missing:
            fail(f"BCPC.2 {key} receipt records no passing run for {missing}")
    ok(
        "BCPC.2",
        "each BLOG-PROGRAMME/CONTENT scenario-run receipt binds the manifest and proof harness "
        "digests at HEAD and records every declared scenario passing",
    )


SCENARIOS = {"BCPC.1": scenario_bcpc1, "BCPC.2": scenario_bcpc2}

for identifier, run in SCENARIOS.items():
    if ONLY and ONLY != identifier:
        continue
    run()
PY
