#!/usr/bin/env python3
"""Computed acceptance-scenario classification (#2675).

One status per `@verify` scenario, derived from the compiled contract, the action registry, a
verified acceptance certificate, and the declared witnesses. The status is never copied from
the audit: `contradicted` requires a declared executable probe, `unimplemented` is derived from
the contract's action being absent from `docs/design/data/actions.json` (or a declared absence
probe for a partial surface), and `proved` requires a certificate that verifies against the
tree. The audit convergence test checks that the two verdict sets agree.

Usage:
  python3 scripts/proof/bridge-report.py --write   # write proof/classification.json
  python3 scripts/proof/bridge-report.py --check   # fail when committed output differs
"""

from __future__ import annotations

import argparse
import json
import sys
from collections import Counter
from pathlib import Path

SCHEMA = "conveyor.classification/v1"
EVIDENCE_SCHEMA = "conveyor.classification-evidence/v1"
STATUSES = (
    "proved",
    "traced",
    "contradicted",
    "unimplemented",
    "extraction-wall",
    "unformalised",
    "spec-mismatch",
)
ROOT = Path(__file__).resolve().parents[2]


def load_json(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def contract_actions(contract: dict) -> list[str]:
    actions = contract.get("actions")
    if isinstance(actions, list) and actions:
        return [str(action) for action in actions]
    action = contract.get("action")
    return [str(action)] if action else []


def build_classification(root: Path) -> tuple[dict, list[str]]:
    errors: list[str] = []
    contracts_doc = load_json(root / "proof/contracts/contracts.json")
    contracts = {c["verify"]: c for c in contracts_doc.get("contracts", [])}
    gaps = {g["verify"]: g for g in contracts_doc.get("gaps", [])}
    all_ids = sorted(set(contracts) | set(gaps))
    if len(all_ids) != 57:
        errors.append(f"expected 57 scenarios from the contracts document, found {len(all_ids)}")

    actions = set(load_json(root / "docs/design/data/actions.json").get("actions", []))
    evidence_path = root / "proof/classification/evidence.json"
    evidence_doc = load_json(evidence_path) if evidence_path.is_file() else {}
    if evidence_doc and evidence_doc.get("schema") != EVIDENCE_SCHEMA:
        errors.append(f"evidence schema is not {EVIDENCE_SCHEMA}")
    contradicted = evidence_doc.get("contradicted", {})
    unimplemented = evidence_doc.get("unimplemented", {})
    extraction_wall = evidence_doc.get("extraction_wall", {})
    spec_mismatch = evidence_doc.get("spec_mismatch", {})

    cert_dir = root / "proof/certificates"
    verified_certs: dict[str, dict] = {}
    if cert_dir.is_dir():
        # The acceptance-certificate checker is supplied by the vertical-slice unit (#2665);
        # a certificate may only be accepted when that checker is present and verifies it.
        sys.path.insert(0, str(Path(__file__).resolve().parent))
        try:
            import certificate as certificate_mod  # noqa: E402
        except ImportError:
            errors.append("proof/certificates exists but scripts/proof/certificate.py is missing")
            certificate_mod = None
        for cert_path in (sorted(cert_dir.glob("*.json")) if certificate_mod else []):
            cert = load_json(cert_path)
            verify_id = cert.get("verify")
            if not verify_id:
                continue
            cert_errors = certificate_mod.verify_certificate(root, cert_path)
            if cert_errors:
                errors.append(
                    f"certificate {cert_path.relative_to(root)} does not verify: "
                    + "; ".join(cert_errors)
                )
                continue
            if cert.get("grade") == "refined":
                verified_certs[verify_id] = {
                    "certificate": str(cert_path.relative_to(root)),
                    "theorem": cert.get("theorem"),
                    "axioms": cert.get("axioms", []),
                    "grade": "refined",
                    "method": cert.get("method"),
                }

    results: list[dict] = []
    for verify_id in all_ids:
        if verify_id in gaps:
            gap = gaps[verify_id]
            results.append(
                {
                    "verify": verify_id,
                    "service": gap.get("service", ""),
                    "status": "unformalised",
                    "action": None,
                    "evidence": {"reason": gap.get("reason", "")},
                }
            )
            continue
        contract = contracts[verify_id]
        actions_used = contract_actions(contract)
        entry: dict = {
            "verify": verify_id,
            "service": contract.get("service", ""),
            "status": "",
            "action": actions_used[0] if len(actions_used) == 1 else actions_used,
            "evidence": {},
        }
        if verify_id in verified_certs:
            entry["status"] = "proved"
            entry["evidence"] = verified_certs[verify_id]
        elif verify_id in contradicted:
            probe = contradicted[verify_id]
            command = probe.get("command")
            if not isinstance(command, str) or not command:
                errors.append(f"{verify_id} contradicted entry has no executable command")
            entry["status"] = "contradicted"
            entry["evidence"] = {
                "command": command,
                "required": probe.get("required", ""),
                "observed": probe.get("observed", ""),
            }
        elif verify_id in spec_mismatch:
            entry["status"] = "spec-mismatch"
            entry["evidence"] = spec_mismatch[verify_id]
        elif verify_id in unimplemented or (
            all(a not in actions for a in actions_used)
            and not (
                isinstance(extraction_wall.get(verify_id), dict)
                and isinstance(extraction_wall[verify_id].get("shipped_action"), str)
                and extraction_wall[verify_id]["shipped_action"] in actions
            )
        ):
            if not actions_used:
                errors.append(f"{verify_id} has no action to check absence for")
            missing = [a for a in actions_used if a not in actions]
            entry["status"] = "unimplemented"
            decl = unimplemented.get(verify_id, {})
            command = decl.get("command")
            if not command and missing:
                command = f"python3 scripts/proof/absence.py {verify_id}"
            if not isinstance(command, str) or not command:
                errors.append(f"{verify_id} unimplemented entry has no absence probe command")
            entry["evidence"] = {
                "command": command,
                "absent_actions": missing,
                "detail": decl.get("detail", ""),
            }
        elif verify_id in extraction_wall:
            blocker = extraction_wall[verify_id]
            entry["status"] = "extraction-wall"
            entry["evidence"] = {
                "blocker": blocker.get("blocker", ""),
                "next_leaf": blocker.get("next_leaf", ""),
            }
            shipped = blocker.get("shipped_action") if isinstance(blocker, dict) else None
            if isinstance(shipped, str) and shipped:
                if shipped in actions:
                    entry["evidence"]["shipped_action"] = shipped
                else:
                    errors.append(
                        f"{verify_id} is extraction-wall via shipped_action {shipped!r}, "
                        "which is absent from actions.json"
                    )
        else:
            errors.append(f"{verify_id} has no classification evidence (contract exists but not classified)")

        # A contradicted scenario may name the intended action while the shipped handler
        # implements it under another name (svc-31.2: lead.intake vs lead.capture); its
        # executable witness is the evidence, so only extraction-wall must be registered.
        # Extraction-wall likewise accepts an explicitly named shipped_action: the contract
        # action is the conceptual step (campaign.outbound_step), enforced by another shipped
        # action (messages.send).
        if entry["status"] == "extraction-wall":
            missing = [a for a in actions_used if a not in actions]
            shipped = extraction_wall.get(verify_id, {}).get("shipped_action")
            if missing and not (isinstance(shipped, str) and shipped in actions):
                errors.append(
                    f"{verify_id} is extraction-wall but its action is absent from actions.json: {missing}"
                )
        results.append(entry)

    counts = Counter(entry["status"] for entry in results if entry["status"])
    document = {
        "schema": SCHEMA,
        "counts": {status: counts.get(status, 0) for status in STATUSES},
        "scenarios": results,
    }
    return document, errors


def render(document: dict) -> bytes:
    text = json.dumps(document, indent=2, sort_keys=True)
    return (text + "\n").encode("utf-8")


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args(argv)
    root = args.root.resolve()
    document, errors = build_classification(root)
    if errors:
        for error in errors:
            print(f"FAIL: {error}", file=sys.stderr)
        return 1
    output = render(document)
    out_path = root / "proof/classification.json"
    if args.write:
        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_bytes(output)
        print(f"wrote {out_path.relative_to(root)} ({len(document['scenarios'])} scenarios)")
        return 0
    if args.check:
        if not out_path.is_file():
            print("FAIL: proof/classification.json is absent", file=sys.stderr)
            return 1
        if out_path.read_bytes() != output:
            print("FAIL: proof/classification.json is not the computed classification", file=sys.stderr)
            return 1
        print(
            "ok: classification current — "
            + ", ".join(f"{k}={v}" for k, v in document["counts"].items())
        )
        return 0
    sys.stdout.buffer.write(output)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
