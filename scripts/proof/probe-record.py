#!/usr/bin/env python3
"""Record the executed contradiction-probe results at this tree (#2720).

`proof/classification/probe-results.json` is the record `bridge-report.py --check` reads to
accept a `contradicted` label: a probe must have run at this exact tree (contract, witness
runner, witness test and action registry digests) and failed as required (non-zero exit, the
`CONTRADICTED <verify>` marker seen). `proof/scripts/audit-witnesses.sh` writes it after running
every witness; proof CI diffs it (`git diff --exit-code`), so a hand-authored or stale record
fails the run.

Usage (single probe update, merging into the existing record):
  python3 scripts/proof/probe_record.py --verify svc-31.2 --command "..." \\
      --expect-exit 1 --exit 1 --marker-seen
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCHEMA = "conveyor.classification-probes/v1"
RELATIVE = Path("proof/classification/probe-results.json")


def _sha(path: Path) -> str | None:
    if not path.is_file():
        return None
    return hashlib.sha256(path.read_bytes()).hexdigest()


def contract_digest(root: Path, contracts_doc: dict, verify: str) -> str | None:
    for contract in contracts_doc.get("contracts", []):
        if contract.get("verify") == verify:
            fields = {key: contract.get(key) for key in ("verify", "action", "given", "then")}
            canonical = json.dumps(fields, sort_keys=True, separators=(",", ":")).encode()
            return hashlib.sha256(canonical).hexdigest()
    return None


def digests(root: Path, contracts_doc: dict, verify: str) -> dict:
    return {
        "contract_sha256": contract_digest(root, contracts_doc, verify),
        "witness_runner_sha256": _sha(root / "proof/audit/witnesses/proof_bridge.py"),
        "witness_test_sha256": _sha(root / "crates/actions/tests/proof_bridge_witnesses.rs"),
        "actions_registry_sha256": _sha(root / "docs/design/data/actions.json"),
    }


def make_entry(root: Path, contracts_doc: dict, verify: str, result: dict) -> dict:
    return {
        "command": result["command"],
        "expect_exit": int(result["expect_exit"]),
        "exit": int(result["exit"]),
        "marker_seen": bool(result["marker_seen"]),
        "digests": digests(root, contracts_doc, verify),
    }


def write_record(root: Path, results: dict[str, dict]) -> Path:
    contracts_doc = json.loads((root / "proof/contracts/contracts.json").read_text(encoding="utf-8"))
    probes = {
        verify: make_entry(root, contracts_doc, verify, result)
        for verify, result in sorted(results.items())
    }
    document = {"schema": SCHEMA, "probes": probes}
    path = root / RELATIVE
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(document, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return path


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--verify", required=True)
    parser.add_argument("--command", required=True)
    parser.add_argument("--expect-exit", type=int, required=True)
    parser.add_argument("--exit", type=int, required=True)
    parser.add_argument("--marker-seen", action="store_true")
    args = parser.parse_args(argv)
    root = args.root.resolve()
    path = root / RELATIVE
    existing: dict = {}
    if path.is_file():
        existing = json.loads(path.read_text(encoding="utf-8")).get("probes", {})
    existing[args.verify] = {
        "command": args.command,
        "expect_exit": args.expect_exit,
        "exit": args.exit,
        "marker_seen": bool(args.marker_seen),
    }
    write_record(root, existing)
    print(f"wrote {path.relative_to(root)} ({len(existing)} probe(s))")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
