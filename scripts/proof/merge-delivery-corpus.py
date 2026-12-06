#!/usr/bin/env python3
"""Merge the committed unit corpus into the pack's delivery record (conveyor#1579 P1.2).

The pack's `delivery.json` is generated from the live database by `conveyor snapshot`; its
`units` are the governed delivery rows. The proof corpus is a committed artefact under
`docs/evidence/units/<run>/delivery.json` (written by `collect-units.sh render`). This step adds
that corpus to the draft as `delivery.corpus` before the audit and the install, so the published
record carries the units the programme's guarantees were measured on. It never replaces the
governed `units` rows and never invents a corpus:

* no committed corpus — the draft is left untouched and the step says so (`corpus` absent);
* a corpus that is unreadable, carries no units, or fails the reference check — a failed publish,
  never an empty corpus quietly published.

Usage:
  merge-delivery-corpus.py --data docs/design/data --evidence docs/evidence/units
  merge-delivery-corpus.py --self-test
"""

from __future__ import annotations

import argparse
import json
import pathlib
import sys
import tempfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import collect_units  # noqa: E402  (same-directory module; its ROOT is the checkout)


def newest_corpus(evidence: pathlib.Path) -> pathlib.Path | None:
    """The committed corpus with the greatest `generated_at` (path breaks a tie)."""
    best: tuple[str, str, pathlib.Path] | None = None
    for path in sorted(evidence.glob("*/delivery.json")):
        try:
            document = json.loads(path.read_text())
        except (OSError, json.JSONDecodeError) as error:
            raise SystemExit(f"merge-delivery-corpus: unreadable corpus {path}: {error}")
        stamp = document.get("generated_at") or ""
        key = (stamp, str(path), path)
        if best is None or key[:2] > best[:2]:
            best = key
    return best[2] if best else None


def validated(path: pathlib.Path) -> dict:
    """The corpus, or a failed publish naming what is wrong with it."""
    try:
        document = json.loads(path.read_text())
    except (OSError, json.JSONDecodeError) as error:
        raise SystemExit(f"merge-delivery-corpus: unreadable corpus {path}: {error}")
    corpus = document.get("corpus")
    if not isinstance(corpus, dict) or not isinstance(corpus.get("units"), list):
        raise SystemExit(f"merge-delivery-corpus: {path} carries no corpus.units")
    if not corpus["units"]:
        raise SystemExit(f"merge-delivery-corpus: {path} carries an empty corpus")
    if not document.get("baseline"):
        raise SystemExit(f"merge-delivery-corpus: {path} names no contract baseline")
    gaps = collect_units.delivery_gaps(document)
    if gaps:
        raise SystemExit(
            f"merge-delivery-corpus: {path} has units without references: {gaps[:3]}"
        )
    return document


def merge(data_dir: pathlib.Path, evidence: pathlib.Path) -> int:
    target = data_dir / "delivery.json"
    if not target.exists():
        raise SystemExit(f"merge-delivery-corpus: no snapshot delivery.json in {data_dir}")
    path = newest_corpus(evidence)
    if path is None:
        print("merge-delivery-corpus: no committed corpus; delivery.corpus not added")
        return 0
    document = validated(path)
    draft = json.loads(target.read_text())
    draft["corpus"] = document["corpus"]
    draft["baseline"] = document["baseline"]
    target.write_text(json.dumps(draft, indent=2, sort_keys=True) + "\n")
    units = len(document["corpus"]["units"])
    sha = str(document["corpus"].get("corpus_sha256") or "")[:16]
    print(
        f"merge-delivery-corpus: corpus {sha}… from {path.relative_to(evidence)}: "
        f"{units} unit(s), baseline {document['baseline']}"
    )
    return 0


def self_test() -> int:
    def corpus(stamp: str, sha: str) -> dict:
        return {
            "schema": "design-snapshot/v1",
            "generated_at": stamp,
            "baseline": collect_units.contract_baseline(),
            "corpus": {
                "source": "self-test",
                "collected_at": stamp,
                "corpus_sha256": sha,
                "counts": {"completed": 1},
                "units": [
                    {
                        "key": "x/y#1",
                        "issue_ref": "x/y#1",
                        "repo": "x/y",
                        "lane": "issue/1-a",
                        "pr_url": "https://github.com/x/y/pull/10",
                        "merge_sha": "m10",
                        "status": "closed",
                        "facts": {},
                        "failed_rules": [],
                    }
                ],
            },
        }

    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        data = root / "data"
        evidence = root / "u"
        data.mkdir()
        draft = {
            "schema": "design-snapshot/v1",
            "generated_at": "2026-12-06T00:00:00Z",
            "units": [{"id": "governed-row"}],
        }
        (data / "delivery.json").write_text(json.dumps(draft))
        (evidence / "2026-11-30-certified").mkdir(parents=True)
        (evidence / "2026-12-06-certified").mkdir(parents=True)
        (evidence / "2026-11-30-certified" / "delivery.json").write_text(
            json.dumps(corpus("2026-11-30T00:00:00Z", "old"))
        )
        (evidence / "2026-12-06-certified" / "delivery.json").write_text(
            json.dumps(corpus("2026-12-06T00:00:00Z", "new"))
        )

        assert merge(data, evidence) == 0
        merged = json.loads((data / "delivery.json").read_text())
        assert merged["corpus"]["corpus_sha256"] == "new", "the newest corpus was not chosen"
        assert merged["units"] == [{"id": "governed-row"}], "the governed rows were replaced"
        assert merged["generated_at"] == "2026-12-06T00:00:00Z", "the header was rewritten"
        assert merged["baseline"] == collect_units.contract_baseline()

        # A corpus with no units is a failed publish, never an empty published corpus.
        (evidence / "2026-12-06-certified" / "delivery.json").write_text(
            json.dumps({"generated_at": "2026-12-06T00:00:00Z", "corpus": {"units": []}})
        )
        try:
            merge(data, evidence)
        except SystemExit:
            pass
        else:
            raise AssertionError("an empty corpus merged")

        # A unit without a merge commit is refused.
        (evidence / "2026-12-06-certified" / "delivery.json").write_text(
            json.dumps(corpus("2026-12-06T00:00:00Z", "new"))
        )
        broken = corpus("2026-12-06T00:00:00Z", "new")
        broken["corpus"]["units"][0]["merge_sha"] = None
        (evidence / "2026-12-06-certified" / "delivery.json").write_text(json.dumps(broken))
        try:
            merge(data, evidence)
        except SystemExit:
            pass
        else:
            raise AssertionError("a corpus with a unit missing its merge merged")

        # No committed corpus: the draft is untouched and the step succeeds.
        empty = root / "empty"
        empty.mkdir()
        before = (data / "delivery.json").read_text()
        assert merge(data, empty) == 0
        assert (data / "delivery.json").read_text() == before, "a no-op rewrote the draft"

    print("merge-delivery-corpus self-test: ok")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--data", type=pathlib.Path)
    parser.add_argument("--evidence", type=pathlib.Path)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if not args.data or not args.evidence:
        parser.error("--data and --evidence are required")
    return merge(args.data, args.evidence)


if __name__ == "__main__":
    sys.exit(main())
