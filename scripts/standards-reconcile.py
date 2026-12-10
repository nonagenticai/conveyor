#!/usr/bin/env python3
"""Reconcile the optional-due absent standards artefacts into author / link / decision.

P1 of #1173. The campaign must not author a document that already exists (the #347 lesson: some
absences are a linking gap, not a writing gap) and must not generate waiver prose where the
standard requires a real governance decision (the #967 lesson). This instrument classifies every
optional-due absent artefact from two inputs:

- the live standards record (`artefacts[]` with status/due_state/mandatory/sections), and
- the published outputs index (`docs/design/docs/outputs.js`) plus the rendered output pages.

A row is:
- **link** — an existing published output of the artefact's subject carries every required
  heading of the artefact's category template;
- **decision** — a waiver: the standard records a waiver only as an actual governance decision,
  never as generated prose, so the campaign routes it to the decision owner;
- **author** — neither; the document must be written to the template's headings.

The script never writes the record. It prints the classification and the three counts, and exits
non-zero unless the selection is complete and equals `--expect-classified` when given. `--prior`
adds a report on subjects a prior unit covered (#347's twelve T projects, #967's T13), naming any
prior coverage the live record does not reflect.

Usage:
  scripts/standards-reconcile.py --record /tmp/live-standards.json \
      --outputs docs/design/docs/outputs.js --expect-classified 127
  scripts/standards-reconcile.py --record /tmp/live-standards.json \
      --outputs docs/design/docs/outputs.js --prior 347 --prior 967
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import unicodedata
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
STANDARD = ROOT / "seed/output-standard.json"
PACK = ROOT / "docs/design"

# The prior units the campaign must not re-author. The subject lists are the units' own goals
# (#347: the twelve active T projects' inception outputs; #967: T13's waiver position), not a
# guess from the record.
PRIORS = {
    347: {
        "subjects": ("T4", "T5", "T6", "T7", "T8", "T10", "T11", "T12", "T14", "T15", "T16", "T17"),
        "categories": ("inception-analysis", "architecture-design"),
        "source": "nonagenticai/conveyor#347",
    },
    967: {
        "subjects": ("T13",),
        "categories": ("statement-of-intent", "waiver"),
        "source": "nonagenticai/conveyor#967",
    },
}


def normalize(text: str) -> str:
    folded = unicodedata.normalize("NFKD", text).casefold()
    return re.sub(r"[^a-z0-9]+", " ", folded).strip()


def output_path(declared: str) -> Path:
    if declared.startswith("docs/design/docs/"):
        return ROOT / declared
    if declared.startswith("docs/"):
        return PACK / "docs" / declared[len("docs/") :]
    return PACK / "docs" / declared


def headings(path: Path) -> set[str] | None:
    if not path.is_file():
        return None
    html = path.read_text(encoding="utf-8")
    return {
        normalize(re.sub(r"<[^>]+>", "", inner))
        for _, inner in re.findall(r"<h([1-4])[^>]*>(.*?)</h\1>", html, re.S)
    }


def load_outputs(path: Path) -> list[dict]:
    text = path.read_text(encoding="utf-8")
    if "=" not in text:
        raise SystemExit(f"standards-reconcile: {path} is not a CONVEYOR_OUTPUTS assignment")
    payload = json.loads(text.split("=", 1)[1].strip().rstrip(";"))
    return payload.get("outputs", [])


def classify(record: dict, outputs: list[dict], templates: dict) -> list[dict]:
    by_subject: dict[str, list[dict]] = defaultdict(list)
    for out in outputs:
        by_subject[out.get("project_key")].append(out)

    cache: dict[str, set[str] | None] = {}
    rows = []
    for art in record["artefacts"]:
        if art.get("status") != "absent" or art.get("due_state") != "due" or art.get("mandatory"):
            continue
        subject = art.get("owner_project") or art.get("subject")
        template = templates.get(art["category"]) or {}
        required = [normalize(h) for h in template.get("required", []) if h.strip()]
        evidence = None
        evidence_heads: set[str] = set()
        if required:
            for out in by_subject.get(subject, []):
                if out["id"] not in cache:
                    cache[out["id"]] = headings(output_path(out["path"]))
                heads = cache[out["id"]]
                if heads and set(required) <= heads:
                    evidence = out
                    evidence_heads = heads
                    break
        if evidence is not None:
            klass = "link"
        elif art["category"] == "waiver":
            klass = "decision"
        else:
            klass = "author"
        rows.append(
            {
                "id": art["id"],
                "standard": art.get("standard"),
                "category": art["category"],
                "subject": subject,
                "class": klass,
                "evidence": None
                if evidence is None
                else {
                    "output_id": evidence["id"],
                    "title": evidence.get("title"),
                    "path": str(output_path(evidence["path"]).relative_to(ROOT)),
                },
                "missing_headings": [
                    h for h in template.get("required", []) if normalize(h) not in evidence_heads
                ]
                if klass == "author"
                else [],
            }
        )
    return rows


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--record", required=True, help="the live standards.json to classify")
    parser.add_argument("--outputs", required=True, help="the published outputs index (outputs.js)")
    parser.add_argument(
        "--expect-classified", type=int, help="fail unless exactly this many artefacts were selected"
    )
    parser.add_argument(
        "--prior",
        type=int,
        action="append",
        default=[],
        help="report a prior unit's subjects (#347, #967); repeatable",
    )
    parser.add_argument("--json-out", help="write the classification as JSON")
    parser.add_argument("--md-out", help="write the classification as a Markdown table")
    args = parser.parse_args(argv)

    record = json.loads(Path(args.record).read_text(encoding="utf-8"))
    outputs = load_outputs(Path(args.outputs))
    templates = json.loads(STANDARD.read_text(encoding="utf-8"))["templates"]

    rows = classify(record, outputs, templates)
    counts = Counter(row["class"] for row in rows)
    unclassified = len(rows) - sum(counts.values())

    print(f"standards-reconcile: {len(rows)} optional-due absent artefacts")
    for klass in ("link", "decision", "author"):
        print(f"  {klass:9s} {counts.get(klass, 0)}")
    print(f"  classified {sum(counts.values())} (unclassified {unclassified})")

    failures = []
    if unclassified:
        failures.append(f"{unclassified} artefacts unclassified")
    if args.expect_classified is not None and len(rows) != args.expect_classified:
        failures.append(
            f"selection is {len(rows)}, expected {args.expect_classified} "
            f"(record generated_at {record.get('generated_at')})"
        )

    for row in rows:
        if row["class"] == "link":
            ev = row["evidence"]
            print(f"  link      {row['id']} -> {ev['title']} ({ev['path']})")

    if args.prior:
        print("\nprior-unit report")
        for number in args.prior:
            prior = PRIORS.get(number)
            if prior is None:
                failures.append(f"unknown prior unit #{number}")
                continue
            print(f"  #{number} ({prior['source']}): subjects {len(prior['subjects'])}")
            for row in rows:
                if row["subject"] not in prior["subjects"]:
                    continue
                if row["category"] not in prior["categories"]:
                    continue
                if row["class"] == "author":
                    print(
                        f"    finding   {row['id']}: no published output of this category carries "
                        "the required headings — the prior unit's coverage is not reflected in the "
                        "live record (reconcile before authoring)"
                    )
                else:
                    print(f"    covered   {row['id']} -> {row['class']}")

    if args.json_out:
        Path(args.json_out).write_text(
            json.dumps(
                {
                    "record_generated_at": record.get("generated_at"),
                    "counts": dict(counts),
                    "rows": rows,
                },
                indent=2,
            )
            + "\n",
            encoding="utf-8",
        )
    if args.md_out:
        lines = [
            "| Artefact | Subject | Category | Class | Evidence |",
            "|---|---|---|---|---|",
        ]
        for row in rows:
            ev = row["evidence"]["title"] if row["evidence"] else "—"
            lines.append(
                f"| `{row['id']}` | {row['subject']} | {row['category']} | {row['class']} | {ev} |"
            )
        Path(args.md_out).write_text("\n".join(lines) + "\n", encoding="utf-8")

    for failure in failures:
        print(f"standards-reconcile: {failure}", file=sys.stderr)
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
