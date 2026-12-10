#!/usr/bin/env python3
"""S17 seed reproduction check — #2098 SEED.7.

The pinned SWE-bench parquet is NOT committed in this tree (S17 named gap
v1-s17-1; accepted absence recorded in docs/decisions/0033-seed-catalogue-decisions.md
D-SEED-1).  `--byte-compare` therefore validates the committed JSON locks
(`seed/benchmark/images-verified50-v1.lock.json` and `seed/benchmark/verified50-v1.json`),
records their sha256 hashes in a run receipt, and says in the receipt that the
parquet byte-comparison was not run.  It never claims a comparison it did not make.

If a pinned parquet is ever committed, this check refuses until the byte
comparison is pinned: hashing the file is not a byte-comparison.

Stdlib only — no PyYAML, no parquet reader.
"""

from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
BENCH = ROOT / "seed/benchmark"
LOCK = BENCH / "images-verified50-v1.lock.json"
GENERATED = BENCH / "verified50-v1.json"
RECEIPT_DIR = ROOT / "docs/evidence/seed-workflows"
RECEIPT = RECEIPT_DIR / "seed-reproduce-receipt.json"
ADR = "docs/decisions/0033-seed-catalogue-decisions.md"
DECISION = "D-SEED-1"


class Gap(Exception):
    pass


def sha256(path: pathlib.Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def load(path: pathlib.Path):
    if not path.is_file():
        raise Gap(f"{path.relative_to(ROOT)} is missing")
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        raise Gap(f"{path.relative_to(ROOT)} is not valid JSON: {exc}") from exc


def validate_locks():
    lock = load(LOCK)
    generated = load(GENERATED)
    images = lock.get("images")
    if not isinstance(images, dict) or not images:
        raise Gap(f"{LOCK.relative_to(ROOT)} carries no images map")
    bad = [
        name
        for name, entry in images.items()
        if not isinstance(entry, dict)
        or not isinstance(entry.get("digest"), str)
        or not entry["digest"].startswith("sha256:")
        or len(entry["digest"]) != len("sha256:") + 64
    ]
    if bad:
        raise Gap(f"{LOCK.relative_to(ROOT)} has malformed digests: {', '.join(bad[:3])}")
    generated_count = len(generated) if isinstance(generated, (dict, list)) else 0
    if not generated_count:
        raise Gap(f"{GENERATED.relative_to(ROOT)} is empty")
    return len(images), generated_count, generated


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="S17 seed reproduction (#2098 SEED.7)")
    parser.add_argument(
        "--byte-compare",
        action="store_true",
        help="validate the committed JSON locks and write the run receipt",
    )
    args = parser.parse_args(argv)
    if not args.byte_compare:
        parser.print_usage(sys.stderr)
        print("GAP: --byte-compare is the only supported mode", file=sys.stderr)
        return 2

    try:
        parquets = sorted(BENCH.glob("*.parquet"))
        if parquets:
            names = ", ".join(path.name for path in parquets)
            raise Gap(
                f"a pinned parquet is now committed ({names}); the JSON locks-only mode "
                "must be replaced by the pinned byte comparison before SEED.7 is claimed"
            )
        lock_count, generated_count, _ = validate_locks()
    except Gap as gap:
        print(f"GAP: {gap}", file=sys.stderr)
        return 1

    stamp = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    receipt = {
        "recorded_at": stamp,
        "command": "python3 tools/seed-benchmark/reproduce.py --byte-compare",
        "mode": "json-locks-only",
        "byte_compare": False,
        "reason": "the pinned parquet is absent from the tree (S17 named gap v1-s17-1)",
        "decision": f"{ADR} {DECISION}",
        "artifacts": [
            {"path": str(LOCK.relative_to(ROOT)), "sha256": sha256(LOCK), "images": lock_count},
            {"path": str(GENERATED.relative_to(ROOT)), "sha256": sha256(GENERATED), "entries": generated_count},
        ],
    }
    RECEIPT_DIR.mkdir(parents=True, exist_ok=True)
    RECEIPT.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    print(
        f"seed reproduction (locks-only): {lock_count} images, {generated_count} generated entries; "
        f"receipt {RECEIPT.relative_to(ROOT)}"
    )
    print("byte comparison NOT run: the pinned parquet is absent (v1-s17-1, D-SEED-1)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
