#!/usr/bin/env python3
"""SEED.7 — the seed-benchmark reproduction and its byte-comparison receipt.

Decision D-SEED-1 (`docs/decisions/0033-seed-catalogue-decisions.md`) records that **no
`*.parquet` is committed in this tree** (S17 named gap `v1-s17-1`). The accepted absence is
honest, so this verifier never fabricates a parquet and never claims a byte comparison it did
not perform:

  * it validates the two committed locks —
      seed/benchmark/verified50-v1.json
      seed/benchmark/images-verified50-v1.lock.json
    (schema, dataset revision, 50 unique instances, image lock cross-check, non-empty
    FAIL_TO_PASS, generated eval-script end marker);
  * it hashes both committed artifacts (sha256 + byte size + row count);
  * it records the pinned parquet's sha256/size from `docs/evidence/S17-CORE.md` and reports
    the parquet's absence;
  * it writes `docs/evidence/seed-workflows/seed-reproduce-receipt.json` with
    `byte_compare: false` and the reason, because no parquet is committed and no pure-Python
    parquet reader/writer is pinned. A byte comparison is never claimed.

If a pinned parquet is later committed, the check refuses (exit 2) until a byte comparison is
pinned — exactly as D-SEED-1 requires. `--parquet PATH` byte-compares a downloaded parquet
(sha256 + size, stdlib only; parsing is not needed for a byte comparison) against the
recorded pin.

Modes:
  (default) / --byte-compare   validate, hash, write the receipt; exit 0
  --check                      validate and compare the recomputed hashes to the committed
                               receipt (the committed pin); exit non-zero on any drift
  --parquet PATH               additionally byte-compare that file to the pinned sha256/size

Python stdlib only (hashlib, json, argparse, pathlib). No pyarrow, no cargo.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path

# --- pins (docs/evidence/S17-CORE.md:47-48, tools/seed-benchmark/src/main.rs) -------------
DATASET = "SWE-bench/SWE-bench_Verified"
DATASET_REVISION = "78f471bf655a3137b2e8a75af1501690ec009ec3"
PARQUET_SHA256 = "030cfd7f2a704c4c0226e7f104c725a3b41230b1d3517f9c915ad7ea5be3fa25"
PARQUET_BYTES = 6_304_616

EXPECTED_ROWS = 50
SCHEMA = 1
SLUG = "verified50-v1"

ROOT = Path(__file__).resolve().parents[2]
SEED_JSON = ROOT / "seed/benchmark/verified50-v1.json"
LOCK_JSON = ROOT / "seed/benchmark/images-verified50-v1.lock.json"
RECEIPT = ROOT / "docs/evidence/seed-workflows/seed-reproduce-receipt.json"
PARQUET_GLOBS = ("seed/benchmark/*.parquet", "tools/seed-benchmark/*.parquet")

BYTE_COMPARE_REASON = (
    "D-SEED-1 / v1-s17-1: no *.parquet is committed in this tree; the committed locks are "
    "validated and hashed instead. Python stdlib cannot read parquet and no pure-Python "
    "writer is pinned, so a byte comparison is never claimed."
)

INSTANCE_KEYS = (
    "instance_id",
    "repo",
    "version",
    "base_commit",
    "image",
    "problem_statement",
    "oracle_files",
    "gold_patch",
    "test_patch",
    "fail_to_pass",
    "pass_to_pass",
    "eval_script",
    "parser",
)


class Refusal(Exception):
    """A failed invariant. Carries the process exit code."""

    def __init__(self, message: str, code: int = 1) -> None:
        super().__init__(message)
        self.code = code


def sha256(raw: bytes) -> str:
    return hashlib.sha256(raw).hexdigest()


def is_hex64(value: object) -> bool:
    return isinstance(value, str) and len(value) == 64 and all(c in "0123456789abcdef" for c in value)


def is_sha256_digest(value: object) -> bool:
    return isinstance(value, str) and value.startswith("sha256:") and is_hex64(value[7:])


def load_json(path: Path) -> tuple[dict, bytes]:
    if not path.is_file():
        raise Refusal(f"absent: {path.relative_to(ROOT)}")
    raw = path.read_bytes()
    try:
        return json.loads(raw), raw
    except json.JSONDecodeError as exc:
        raise Refusal(f"{path.relative_to(ROOT)} is not valid JSON: {exc}") from exc


def validate_seed(seed: dict) -> None:
    where = SEED_JSON.relative_to(ROOT)
    if seed.get("schema") != SCHEMA:
        raise Refusal(f"{where}: schema {seed.get('schema')!r} != {SCHEMA}")
    if seed.get("slug") != SLUG:
        raise Refusal(f"{where}: slug {seed.get('slug')!r} != {SLUG!r}")
    if seed.get("dataset") != DATASET:
        raise Refusal(f"{where}: dataset {seed.get('dataset')!r} != {DATASET!r}")
    if seed.get("dataset_revision") != DATASET_REVISION:
        raise Refusal(f"{where}: dataset_revision {seed.get('dataset_revision')!r} != the pin")
    for field in ("seed_sha256", "image_lock_sha256"):
        if not is_hex64(seed.get(field)):
            raise Refusal(f"{where}: {field} is not a 64-hex sha256")

    instances = seed.get("instances")
    if not isinstance(instances, list):
        raise Refusal(f"{where}: instances is not a list")
    if len(instances) != EXPECTED_ROWS:
        raise Refusal(f"{where}: {len(instances)} instances, expected {EXPECTED_ROWS}")
    ids = [row.get("instance_id") for row in instances]
    if len(set(ids)) != len(ids):
        raise Refusal(f"{where}: duplicate instance_id")
    for row in instances:
        iid = row.get("instance_id", "<missing>")
        missing = [k for k in INSTANCE_KEYS if k not in row]
        if missing:
            raise Refusal(f"{where}: {iid} lacks {missing}")
        if not row["fail_to_pass"]:
            raise Refusal(f"{where}: {iid}: FAIL_TO_PASS is empty")
        if ">>>>> End Test Output" not in row["eval_script"]:
            raise Refusal(f"{where}: {iid}: generated eval script has no end marker")


def validate_lock(lock: dict) -> dict:
    where = LOCK_JSON.relative_to(ROOT)
    registry = lock.get("registry")
    images = lock.get("images")
    if not isinstance(registry, str) or not registry:
        raise Refusal(f"{where}: registry is absent")
    if not isinstance(images, dict):
        raise Refusal(f"{where}: images is not an object")
    if len(images) != EXPECTED_ROWS:
        raise Refusal(f"{where}: {len(images)} images, expected {EXPECTED_ROWS}")
    for iid, entry in images.items():
        if not is_sha256_digest(entry.get("digest")) or not entry.get("repository"):
            raise Refusal(f"{where}: {iid}: digest/repository is malformed")
    return lock


def cross_check(seed: dict, lock: dict) -> None:
    """Every seed instance's image must be the lock's repository@digest under its registry."""
    registry = lock["registry"]
    images = lock["images"]
    for row in seed["instances"]:
        iid = row["instance_id"]
        entry = images.get(iid)
        if entry is None:
            raise Refusal(f"{SEED_JSON.relative_to(ROOT)}: {iid} is absent from the image lock")
        expected = f"{registry}/{entry['repository']}@{entry['digest']}"
        if row["image"] != expected:
            raise Refusal(f"{SEED_JSON.relative_to(ROOT)}: {iid} image != lock ({expected})")


def find_committed_parquet() -> list[Path]:
    found: list[Path] = []
    for pattern in PARQUET_GLOBS:
        found.extend(sorted(ROOT.glob(pattern)))
    return found


def build_receipt(seed: dict, seed_raw: bytes, lock_raw: bytes, parquet: Path | None) -> dict:
    committed = find_committed_parquet()
    if committed:
        names = ", ".join(str(p.relative_to(ROOT)) for p in committed)
        raise Refusal(
            f"a parquet is committed in the tree ({names}); D-SEED-1's accepted absence no "
            "longer holds and no byte comparison is pinned — refuse until the comparison is pinned",
            code=2,
        )

    parquet_pin = {
        "sha256": PARQUET_SHA256,
        "bytes": PARQUET_BYTES,
        "present": False,
        "verified": False,
    }
    if parquet is not None:
        raw = parquet.read_bytes()
        digest = sha256(raw)
        parquet_pin.update(
            present=True,
            verified=digest == PARQUET_SHA256 and len(raw) == PARQUET_BYTES,
            supplied_sha256=digest,
            supplied_bytes=len(raw),
        )
        if not parquet_pin["verified"]:
            raise Refusal(
                f"{parquet} != the pinned parquet (sha256 {digest}, {len(raw)} bytes; "
                f"pin {PARQUET_SHA256}, {PARQUET_BYTES} bytes)"
            )

    return {
        "schema": SCHEMA,
        "scenario": "SEED.7",
        "producer": "tools/seed-benchmark/reproduce.py",
        "byte_compare": False,
        "byte_compare_reason": BYTE_COMPARE_REASON,
        "dataset": DATASET,
        "dataset_revision": DATASET_REVISION,
        "rows": len(seed["instances"]),
        "declared_seed_sha256": seed["seed_sha256"],
        "declared_image_lock_sha256": seed["image_lock_sha256"],
        "artifacts": [
            {
                "path": str(SEED_JSON.relative_to(ROOT)),
                "sha256": sha256(seed_raw),
                "bytes": len(seed_raw),
                "rows": len(seed["instances"]),
            },
            {
                "path": str(LOCK_JSON.relative_to(ROOT)),
                "sha256": sha256(lock_raw),
                "bytes": len(lock_raw),
                "rows": EXPECTED_ROWS,
            },
        ],
        "parquet_pin": parquet_pin,
    }


def render(receipt: dict) -> bytes:
    # Deterministic: sorted keys, fixed indent, trailing newline. No timestamp.
    return (json.dumps(receipt, indent=2, sort_keys=True, ensure_ascii=False) + "\n").encode()


def run_validation(parquet: Path | None) -> dict:
    seed, seed_raw = load_json(SEED_JSON)
    lock, lock_raw = load_json(LOCK_JSON)
    validate_seed(seed)
    lock = validate_lock(lock)
    cross_check(seed, lock)
    receipt = build_receipt(seed, seed_raw, lock_raw, parquet)
    return receipt


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description="SEED.7 seed-benchmark reproduction verifier")
    mode = parser.add_mutually_exclusive_group()
    # @verify=SEED.7 — the reproduction validates, hashes and writes its byte-comparison receipt.
    mode.add_argument("--byte-compare", action="store_true", help="validate, hash and write the receipt")
    mode.add_argument("--check", action="store_true", help="compare recomputed hashes to the committed receipt")
    parser.add_argument("--parquet", type=Path, help="byte-compare a downloaded parquet to the pin")
    args = parser.parse_args(argv)

    try:
        receipt = run_validation(args.parquet)
    except Refusal as exc:
        print(f"SEED.7 FAIL: {exc}", file=sys.stderr)
        return exc.code

    seed_artifact = receipt["artifacts"][0]
    lock_artifact = receipt["artifacts"][1]
    print(
        f"SEED.7 artifacts: {seed_artifact['path']} sha256 {seed_artifact['sha256']} "
        f"rows {seed_artifact['rows']}"
    )
    print(
        f"SEED.7 artifacts: {lock_artifact['path']} sha256 {lock_artifact['sha256']} "
        f"images {lock_artifact['rows']}"
    )
    print(
        f"SEED.7 declared pins: seed_sha256 {receipt['declared_seed_sha256']} "
        f"image_lock_sha256 {receipt['declared_image_lock_sha256']}"
    )
    if receipt["declared_image_lock_sha256"] != lock_artifact["sha256"]:
        print(
            "SEED.7 WARN: declared image_lock_sha256 does not equal the committed lock file's "
            "sha256 (pre-existing drift; recorded, not claimed equal)",
            file=sys.stderr,
        )
    parquet_pin = receipt["parquet_pin"]
    if args.parquet is not None:
        print(f"SEED.7 parquet byte-compare: {args.parquet} matches the pin")
    else:
        print(
            f"SEED.7 parquet pin {PARQUET_SHA256} ({PARQUET_BYTES} bytes): absent "
            f"(D-SEED-1 / v1-s17-1)"
        )
    print(f"SEED.7 byte_compare: {receipt['byte_compare']} — {BYTE_COMPARE_REASON}")

    rendered = render(receipt)
    if args.check:
        if not RECEIPT.is_file():
            print(f"SEED.7 FAIL: committed receipt absent at {RECEIPT.relative_to(ROOT)}", file=sys.stderr)
            return 1
        if RECEIPT.read_bytes() != rendered:
            print(
                f"SEED.7 FAIL: {RECEIPT.relative_to(ROOT)} differs from the reproduced receipt "
                "(an artifact or the pin drifted)",
                file=sys.stderr,
            )
            return 1
        print(f"SEED.7 PASS: {RECEIPT.relative_to(ROOT)} matches the reproduction")
        return 0

    RECEIPT.parent.mkdir(parents=True, exist_ok=True)
    RECEIPT.write_bytes(rendered)
    print(f"SEED.7 receipt: wrote {RECEIPT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
