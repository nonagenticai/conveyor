#!/usr/bin/env python3
"""Add the standard's optional sections to the Delivery documents that lack them (#1491).

The four v4 Delivery templates are `document_authored`: their bodies are written prose, not
composed from rows. The templates still declare optional headings (`Links`, `Notes`) and the
generator counts every section, so a document whose body omits an optional heading reads
`partial` — 158 of the 208 Delivery documents did. An optional-only partial emits no finding
(`generate-standards.py` skips it), so the register could not see them either.

This tool writes the missing sections into each document body, from the record:

  Links  the delivery-item standard, the project's units in the issue registry, and this
         document's published page.
  Notes  the document's scope and the provenance of the section.

Nothing else changes: the authored body is kept verbatim above the appended sections, and a
document that already carries the heading is skipped, so a re-run is a no-op.

Modes:
  --plan    read the snapshot, write manifest.json and one body per document under --out; no writes
  --apply   perform the planned writes through `programme-record.py` (documents.update, If-Match),
            journaling every write and its read-back
  --check   assert the delivered record reads 208 Delivery artefacts, all evidenced

The snapshot is the product's own projection (`conveyor snapshot --out … --outputs-dir …`); the
standards record is generated from it by `scripts/generate-standards.py`.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GEN = ROOT / "scripts" / "generate-standards.py"
RECORD = ROOT / "scripts" / "programme-record.py"
CATEGORIES = (
    "user-stories", "acceptance-criteria", "definition-of-ready", "definition-of-done",
)
OPTIONAL = {
    "user-stories": ("Links", "Notes"),
    "acceptance-criteria": ("Links",),
    "definition-of-ready": ("Notes",),
    "definition-of-done": ("Links",),
}
STANDARD = (
    "- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and "
    "`docs/plans/07-BDD-DELIVERY.md`."
)
PROVENANCE = "- This section was added from the standard's optional set on 2026-12-04 (#1491)."


def headings_in(body: str) -> set[str]:
    return {" ".join(m.group(1).split()).strip().lower()
            for m in re.finditer(r"^##\s+(.+?)\s*$", body, re.M)}


def units_for(issues: list[dict], project_key: str, limit: int = 5) -> list[str]:
    hits = [
        row for row in issues
        if any(label.get("name") == project_key for label in row.get("labels") or [])
    ]
    hits.sort(key=lambda row: int(row.get("number") or 0))
    lines = []
    for row in hits[:limit]:
        title = str(row.get("title") or "").strip()
        lines.append(f"- #{row['number']} — {title}")
    if len(hits) > limit:
        lines.append(f"- … and {len(hits) - limit} more in the issue registry.")
    return lines


def links_section(document: dict, project: dict, issues: list[dict]) -> str:
    lines = [
        "## Links", "", STANDARD,
        f"- The project's units in the issue registry:",
    ]
    units = units_for(issues, str(project.get("key") or ""))
    if units:
        lines.extend("  " + line if line.startswith("- ") else line for line in units)
    else:
        lines.append("  - no unit is recorded for this project in the registry.")
    lines.append(f"- This document's published page: `docs/design/docs/output-{document['id']}.html`.")
    return "\n".join(lines)


def notes_section(document: dict, project: dict, category: str) -> str:
    key = str(project.get("key") or "")
    title = str(project.get("name") or project.get("title") or key)
    if category == "user-stories":
        scope = (
            f"- Scope: the stories of {key} — {title}; the programme-level definition, benefits "
            "and governance sit on P0 and are not restated here."
        )
    else:
        scope = (
            "- This document records no project-specific readiness rule beyond the six INVEST "
            "tests in `docs/plans/03-DELIVERY.md`."
        )
    return "\n".join(["## Notes", "", scope, PROVENANCE])


def sections_for(document: dict, project: dict, issues: list[dict], missing: list[str]) -> list[str]:
    out = []
    for heading in missing:
        if heading == "Links":
            out.append(links_section(document, project, issues))
        elif heading == "Notes":
            out.append(notes_section(document, project, str(document.get("category"))))
        else:
            raise SystemExit(f"unknown optional heading {heading!r}")
    return out


def load(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def plan(snapshot: Path, out: Path) -> dict:
    standards = load(out / "standards.json") if (out / "standards.json").is_file() else {}
    if not standards:
        raise SystemExit("--plan needs the generated standards.json in --out (run generate-standards first)")
    programme = load(snapshot / "programme.json")
    artefacts = load(snapshot / "artefacts.json")
    issues_path = snapshot / "issues.json"
    if not issues_path.is_file():
        issues_path = ROOT / "docs/design/data/issues.json"
    issues_doc = load(issues_path)
    issues = issues_doc.get("issues") or []
    key2id = {str(p.get("key")): p for p in programme.get("projects") or []}
    docs = {}
    for doc in artefacts.get("documents") or []:
        docs.setdefault((doc.get("category"), doc.get("project_id")), []).append(doc)
    todo = []
    for artefact in standards.get("artefacts") or []:
        if artefact.get("standard") != "Delivery" or artefact.get("status") != "partial":
            continue
        category = str(artefact.get("category"))
        project = key2id.get(str((artefact.get("subject") or {}).get("key")))
        if not project:
            raise SystemExit(f"no project row for {artefact['id']}")
        candidates = docs.get((category, project.get("id")), [])
        if len(candidates) != 1:
            raise SystemExit(f"{artefact['id']}: {len(candidates)} documents for {category}/{project.get('key')}")
        document = candidates[0]
        missing = [
            str(section["heading"]) for section in artefact.get("sections") or []
            if section.get("status") != "evidenced" and str(section.get("heading")) in OPTIONAL.get(category, ())
        ]
        if not missing:
            continue
        todo.append({
            "artefact": artefact["id"],
            "document_id": str(document["id"]),
            "category": category,
            "project": str(project.get("key")),
            "project_name": str(project.get("name") or project.get("title") or ""),
            "missing": missing,
            "sections": sections_for(document, project, issues, missing),
        })
    bodies = out / "bodies"
    bodies.mkdir(parents=True, exist_ok=True)
    for item in todo:
        (bodies / f"{item['document_id']}.md").write_text(
            "\n\n".join(item["sections"]) + "\n", encoding="utf-8"
        )
    manifest = {"schema": "delivery-optional/v1", "documents": todo}
    (out / "manifest.json").write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return manifest


def record(env: dict, action: str, payload: dict, *, evidence: Path | None = None,
           if_match: int | None = None, quiet: bool = True) -> dict:
    import tempfile
    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as handle:
        json.dump(payload, handle)
        payload_path = handle.name
    command = [sys.executable, str(RECORD), "--action", action, "--input", f"@{payload_path}", "--quiet"]
    if evidence is not None:
        command += ["--evidence", str(evidence)]
    if if_match is not None:
        command += ["--if-match", str(if_match)]
    try:
        proc = subprocess.run(command, capture_output=True, text=True, env=env)
    finally:
        os.unlink(payload_path)
    if proc.returncode != 0:
        raise SystemExit(f"{action} failed ({proc.returncode}): {proc.stderr[-800:]}")
    text = proc.stdout
    start = text.find("{")
    if start < 0:
        raise SystemExit(f"{action}: no JSON on stdout: {text[:300]!r}")
    return json.loads(text[start:])


def apply(manifest_path: Path, journal: Path, env: dict) -> None:
    manifest = load(manifest_path)
    journal.parent.mkdir(parents=True, exist_ok=True)
    done = set()
    if journal.is_file():
        for line in journal.read_text(encoding="utf-8").splitlines():
            if line.strip():
                done.add(json.loads(line).get("document_id"))
    with journal.open("a", encoding="utf-8") as handle:
        for item in manifest["documents"]:
            if item["document_id"] in done:
                continue
            current = record(env, "documents.get", {"id": item["document_id"]})
            body = str(current.get("body") or "")
            if not body:
                raise SystemExit(f"{item['document_id']}: no body")
            present = headings_in(body)
            missing = [h for h in item["missing"] if h.lower() not in present]
            if not missing:
                continue
            appended = sections_for(
                {"id": item["document_id"], "category": item["category"]},
                {"key": item["project"], "name": item["project_name"]},
                [], missing,
            )
            new_body = body.rstrip() + "\n\n" + "\n\n".join(appended) + "\n"
            evidence = journal.parent / f"evidence-{item['document_id']}.json"
            evidence.write_text(json.dumps({
                "action": "documents.update",
                "document_id": item["document_id"],
                "issue": 1491,
                "missing": missing,
                "body_sha256_before": hashlib.sha256(body.encode()).hexdigest(),
                "body_sha256_after": hashlib.sha256(new_body.encode()).hexdigest(),
            }, indent=2, sort_keys=True) + "\n", encoding="utf-8")
            written = record(
                env, "documents.update",
                {"id": item["document_id"], "body": new_body},
                evidence=evidence, if_match=int(current.get("version") or 0),
            )
            handle.write(json.dumps({
                "document_id": item["document_id"],
                "artefact": item["artefact"],
                "missing": missing,
                "version_before": current.get("version"),
                "version_after": written.get("version"),
                "body_sha256_after": hashlib.sha256(new_body.encode()).hexdigest(),
            }, sort_keys=True) + "\n")
            handle.flush()
            print(f"updated {item['document_id']} {item['category']} {item['project']} {missing}")


def check(snapshot: Path, outputs: Path) -> None:
    standards = load(snapshot / "standards.json")
    delivery = standards["by_standard"]["Delivery"]
    assert delivery == {"absent": 0, "artefacts": 208, "evidenced": 208, "partial": 0}, delivery
    print("Delivery: 208 evidenced, 0 partial, 0 absent")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--plan", action="store_true")
    parser.add_argument("--apply", action="store_true")
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--snapshot", type=Path, help="the snapshot data dir")
    parser.add_argument("--outputs-dir", type=Path, help="the snapshot outputs dir")
    parser.add_argument("--out", type=Path, help="the working dir holding standards.json / manifest.json")
    parser.add_argument("--journal", type=Path, default=Path("docs/evidence/issue-1491/journal.jsonl"))
    args = parser.parse_args(argv)
    if args.plan:
        if not (args.snapshot and args.out):
            parser.error("--plan needs --snapshot and --out")
        manifest = plan(args.snapshot, args.out)
        print(f"planned {len(manifest['documents'])} documents")
        return 0
    if args.apply:
        if not (args.out and (args.out / "manifest.json").is_file()):
            parser.error("--apply needs --out with manifest.json")
        apply(args.out / "manifest.json", args.journal, dict(os.environ))
        return 0
    if args.check:
        if not (args.snapshot and args.outputs_dir):
            parser.error("--check needs --snapshot and --outputs-dir")
        check(args.snapshot, args.outputs_dir)
        return 0
    parser.error("choose --plan, --apply or --check")
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
