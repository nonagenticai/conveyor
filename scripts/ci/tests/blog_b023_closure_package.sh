#!/usr/bin/env bash
# conveyor — the BLOG-B-023 article project's closure package fixture (#4252, #4253).
#
# @verify=B023CLO.1 — docs/plans/<KEY>/ carries exactly the 9 outputs the A3 plan declares, each a grounded document of this project with no approval field, and the closure review states the failed review run, the unpublished page and the open anchors #4252 and #4253; a missing document and each removed or reversed statement are refused by name
# @verify=B023CLO.2 — the scenario-run receipt binds the manifest and proof harness digests at HEAD and records the scenario passing
#
# B023CLO.2 fails until docs/evidence/rework/<KEY>/scenario-runs.json is generated at the final
# head. An absent receipt is a failure here, never a skip.
#
# When the article is published, the closure review and the statements below change together.
#
# Offline: committed files and temp copies only; no network, no database, no compile.
# Usage: bash scripts/ci/tests/blog_b023_closure_package.sh [B023CLO.1|B023CLO.2]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|B023CLO.1|B023CLO.2) ;;
  *) echo "blog_b023_closure_package: unknown scenario $only" >&2; exit 2 ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

import hashlib
import json
import pathlib
import re
import shutil
import sys
import tempfile
import tomllib

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
KEY = "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING"
PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
FOLDER = ROOT / "docs" / "plans" / KEY
MANIFEST = f"acceptance/programme/{KEY}.toml"
PROOF = "scripts/ci/tests/blog_b023_acceptance_proof.sh"
RECEIPT = f"docs/evidence/rework/{KEY}/scenario-runs.json"
PLACEHOLDER = re.compile(r"\b(TODO|TBD|FIXME|XXX|lorem ipsum)\b", re.IGNORECASE)
# a document of this package never carries a person's or a role's approval
APPROVAL_FIELDS = {"owner", "approved_by", "approver", "signed_by", "signature"}
# what the closure review must say while the article is unpublished: label -> line pattern
STATEMENTS = {
    "recommendation": r"^\*\*Do not close\.\*\* The article is not published\b",
    "failed review run": r"^\| Last review run \| `01a2bb27-b451-7b24-b6eb-40edb002c8eb`: failed\b",
    "public page 404": r"^\| Public page \| HTTP 404\b",
    "unpublished": r"^\| Published \| no \|$",
    "open anchor #4252": r"^- \*\*#4252\*\*: .*\bOPEN\.",
    "open anchor #4253": r"^- \*\*#4253\*\*: .*(?:\n  .*)*\bOPEN\.",
    "Board decision": r"^\| Architecture Board \| not recorded \|$",
    "SRO decision": r"^\| SRO \| not recorded \|$",
    "closure gate": r"^\| Closure gate \| not recorded \|$",
}
FAILURES: list[str] = []


def split_document(text: str) -> tuple[dict[str, str], str]:
    if not text.startswith("---\n") or "\n---\n" not in text[4:]:
        return {}, text
    head, body = text[4:].split("\n---\n", 1)
    meta = dict(line.split(":", 1) for line in head.splitlines() if ":" in line)
    return {name.strip(): value.strip() for name, value in meta.items()}, body.strip()


def package_problems(folder: pathlib.Path, declared: list[str]) -> list[str]:
    problems: list[str] = []
    names = {output.split(":", 1)[1] for output in declared}
    present = {path.stem for path in folder.glob("*.md")}
    problems += [f"missing declared output {KEY}:{name}" for name in sorted(names - present)]
    problems += [f"{name}.md is not a declared output" for name in sorted(present - names)]
    for name in sorted(names & present):
        text = (folder / f"{name}.md").read_text(encoding="utf-8")
        meta, body = split_document(text)
        for field, expected in (
            ("project", KEY),
            ("document", f"{KEY}/{name}"),
            ("category", name),
            ("status", "draft"),
        ):
            if meta.get(field) != expected:
                problems.append(f"{name}.md front-matter {field} is {meta.get(field)!r}")
        for field in sorted(APPROVAL_FIELDS & set(meta)):
            problems.append(f"{name}.md front-matter carries {field}")
        if len(body) < 400:
            problems.append(f"{name}.md body is too short to be a grounded document")
        if PLACEHOLDER.search(text):
            problems.append(f"{name}.md carries a placeholder marker")
    if "closure-review" in present:
        review = (folder / "closure-review.md").read_text(encoding="utf-8")
        for label, pattern in STATEMENTS.items():
            if not re.search(pattern, review, re.MULTILINE):
                problems.append(f"closure-review.md does not state: {label}")
    return problems


def scenario_1() -> None:
    plan = json.loads(PLAN.read_text(encoding="utf-8"))
    declared = next(row for row in plan["projects"] if row["key"] == KEY)["declared_outputs"]
    if len(declared) != 9:
        FAILURES.append(f"B023CLO.1 the plan declares {len(declared)} outputs, expected 9")
        return
    problems = package_problems(FOLDER, declared)
    if problems:
        FAILURES.extend(f"B023CLO.1 {item}" for item in problems)
        return

    def edit(name: str, old: str, new: str):
        def apply(folder: pathlib.Path) -> None:
            path = folder / f"{name}.md"
            text = path.read_text(encoding="utf-8")
            if old not in text:
                raise SystemExit(f"FAIL: B023CLO.1 mutation text {old!r} is not in {name}.md")
            path.write_text(text.replace(old, new), encoding="utf-8")

        return apply

    review = "closure-review"
    cases = [
        (lambda folder, item=item: (folder / f"{item}.md").unlink(), f"{KEY}:{item}")
        for item in (output.split(":", 1)[1] for output in declared)
    ]
    cases += [
        (edit(review, "**Do not close.**", "**Close.**"), "recommendation"),
        (edit(review, "`: failed", "`: succeeded"), "failed review run"),
        (edit(review, "| HTTP 404 on", "| HTTP 200 on"), "public page 404"),
        (edit(review, "| Published | no |", "| Published | yes |"), "unpublished"),
        (edit(review, "**#4252**", "**anchor**"), "open anchor #4252"),
        (edit(review, "0c5c80dd3270`), OPEN.", "0c5c80dd3270`), CLOSED."), "open anchor #4253"),
        (edit(review, "| SRO | not recorded |", "| SRO | approved |"), "SRO decision"),
        (edit("evidence", "status: draft", "status: draft\napproved_by: Board"), "approved_by"),
        (edit("project-brief", "## Scope", "## Scope TBD"), "placeholder"),
    ]
    for apply, needle in cases:
        with tempfile.TemporaryDirectory(prefix="b023clo-") as tmp:
            folder = pathlib.Path(tmp) / KEY
            shutil.copytree(FOLDER, folder)
            apply(folder)
            if not any(needle in item for item in package_problems(folder, declared)):
                FAILURES.append(f"B023CLO.1 a broken copy was accepted: {needle}")
    if not FAILURES:
        print(
            "ok: B023CLO.1 the 9 declared outputs are present and the closure review states the "
            f"failed review, the 404 and open anchors #4252 and #4253; {len(cases)} broken copies "
            "refused"
        )


def scenario_2() -> None:
    path = ROOT / RECEIPT
    if not path.is_file():
        FAILURES.append(
            f"B023CLO.2 no receipt at {RECEIPT}; generate it at the final head with "
            f"python3 -I scripts/ci/scenario_runs.py --project {KEY}"
        )
        return
    receipt = json.loads(path.read_text(encoding="utf-8"))
    manifest = tomllib.loads((ROOT / MANIFEST).read_text(encoding="utf-8"))
    problems: list[str] = []
    if receipt.get("schema") != "scenario-runs/v1" or receipt.get("project") != KEY:
        problems.append("the receipt is not a scenario-runs/v1 receipt of this project")
    if not re.fullmatch(r"[0-9a-f]{40}", str(receipt.get("source_sha") or "")):
        problems.append("source_sha is not a 40-hex sha")
    files = receipt.get("scenario_files") or {}
    for relative in sorted({MANIFEST, PROOF} | set(files)):
        source = ROOT / relative
        actual = (
            "sha256:" + hashlib.sha256(source.read_bytes()).hexdigest()
            if source.is_file()
            else "absent"
        )
        if files.get(relative) != actual:
            problems.append(f"the receipt digest for {relative} does not match HEAD")
    passed: set[str] = set()
    for run in receipt.get("runs") or []:
        if run.get("status") != "passed" or run.get("exit") != 0:
            problems.append(f"the receipt has a non-passing run {run.get('id')}")
        else:
            passed.update(run.get("scenario_keys") or [])
    for row in manifest["scenario"]:
        if row["id"] not in passed:
            problems.append(f"the receipt records no passing run for {row['id']}")
    if problems:
        FAILURES.extend(f"B023CLO.2 {item}" for item in problems)
        return
    print("ok: B023CLO.2 the receipt matches the manifest and harness at HEAD and records a pass")


SCENARIOS = {"B023CLO.1": scenario_1, "B023CLO.2": scenario_2}
for identifier, run in SCENARIOS.items():
    if ONLY in ("", identifier):
        run()
for failure in FAILURES:
    print(f"FAIL: {failure}")
raise SystemExit(1 if FAILURES else 0)
PY
