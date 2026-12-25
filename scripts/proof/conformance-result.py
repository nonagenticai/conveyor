#!/usr/bin/env python3
"""Derive the committed conformance audit result from the verdicts (#2581).

`proof/audit/verdicts.json` is the audit's one authored record: one verdict per corpus scenario
with its classification, summary, evidence and source. `proof/audit/conformance.json` is the
committed result `scripts/proof/extraction-index.py` publishes into the extraction index's
`gaps`, so it is derived, never authored. Each row is

    {verify, reason: summary, kind: classification, source, evidence}

in verify order, under the verdicts document's baseline and computed class counts.

The corpus (`proof/audit/corpus.json`) names the scenarios; this generator refuses a verdict
set whose verify ids differ from the corpus or whose declared counts differ from the computed
counts, so a partial or hand-edited result cannot be published.

Run:
  python3 scripts/proof/conformance-result.py            # write proof/audit/conformance.json
  python3 scripts/proof/conformance-result.py --check    # exit 1 if absent or stale
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

SCHEMA = "conveyor-conformance-result/v1"
VERDICTS = Path("proof") / "audit" / "verdicts.json"
CORPUS = Path("proof") / "audit" / "corpus.json"
OUTPUT = Path("proof") / "audit" / "conformance.json"
CLASSES = ("proven", "extraction-wall", "unimplemented", "contradicted", "spec-mismatch")


def repo_root() -> Path:
    """The checkout root, from this file's location (`scripts/proof/`)."""
    return Path(__file__).resolve().parents[2]


def build(root: Path) -> dict:
    verdicts_doc = json.loads((root / VERDICTS).read_text(encoding="utf-8"))
    corpus = json.loads((root / CORPUS).read_text(encoding="utf-8"))

    verdicts = verdicts_doc.get("verdicts") or []
    by_verify: dict[str, dict] = {}
    for row in verdicts:
        verify = row.get("verify")
        if not verify:
            raise ValueError("verdict without a verify id")
        if verify in by_verify:
            raise ValueError(f"duplicate verdict for {verify}")
        for field in ("summary", "classification", "source", "evidence"):
            if not row.get(field):
                raise ValueError(f"{verify}: verdict lacks {field}")
        if row["classification"] not in CLASSES:
            raise ValueError(f"{verify}: unknown classification {row['classification']!r}")
        by_verify[verify] = row

    corpus_ids = {row.get("verify") for row in corpus.get("scenarios") or []}
    if set(by_verify) != corpus_ids:
        missing = sorted(corpus_ids - set(by_verify))
        extra = sorted(set(by_verify) - corpus_ids)
        raise ValueError(f"verdict ids differ from the corpus: missing={missing} extra={extra}")

    counts = {kind: 0 for kind in CLASSES}
    scenarios: list[dict] = []
    for verify in sorted(by_verify):
        row = by_verify[verify]
        counts[row["classification"]] += 1
        scenarios.append(
            {
                "verify": verify,
                "reason": row["summary"],
                "kind": row["classification"],
                "source": row["source"],
                "evidence": row["evidence"],
            }
        )
    if verdicts_doc.get("counts") != counts:
        raise ValueError(
            f"declared verdict counts {verdicts_doc.get('counts')} != computed {counts}"
        )

    return {
        "schema": SCHEMA,
        "baseline": verdicts_doc.get("baseline"),
        "counts": counts,
        "scenarios": scenarios,
    }


def render(document: dict) -> bytes:
    """Deterministic bytes: sorted keys, two-space indent, trailing newline."""
    return (json.dumps(document, indent=2, sort_keys=True) + "\n").encode("utf-8")


def check(root: Path) -> tuple[bool, str]:
    target = root / OUTPUT
    payload = render(build(root))
    if not target.is_file():
        return False, "absent"
    if target.read_bytes() != payload:
        return False, "stale"
    return True, "current"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    parser.add_argument(
        "--check",
        action="store_true",
        help="exit 1 if proof/audit/conformance.json is absent, stale or hand-edited",
    )
    args = parser.parse_args(argv)
    root = repo_root()
    label = OUTPUT.as_posix()
    try:
        if args.check:
            ok, reason = check(root)
            if not ok:
                print(
                    f"conformance-result: {label} is {reason}; run "
                    "`python3 scripts/proof/conformance-result.py`",
                    file=sys.stderr,
                )
                return 1
            document = build(root)
            print(
                f"conformance-result: {label} is current "
                f"({len(document['scenarios'])} scenario(s))"
            )
            return 0
        document = build(root)
        (root / OUTPUT).write_bytes(render(document))
    except (ValueError, FileNotFoundError) as error:
        print(f"conformance-result: {error}", file=sys.stderr)
        return 1
    print(f"conformance-result: wrote {label} ({len(document['scenarios'])} scenario(s))")
    return 0


if __name__ == "__main__":
    sys.exit(main())
