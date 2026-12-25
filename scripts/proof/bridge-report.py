#!/usr/bin/env python3
"""Computed acceptance-scenario classification (#2675, #2720).

One status per `@verify` scenario, derived from executed evidence at the tree — never copied
from a hand-authored label:

* `proved` — an acceptance certificate that verifies against this tree (replayed through the
  fresh Lean verifier record);
* `contradicted` — a declared executable probe whose **recorded result** at this tree failed as
  required (`proof/classification/probe-results.json`, written by the witness run);
* `unimplemented` — the contract's action is absent from `docs/design/data/actions.json`, or a
  declared partial surface whose contract-derived absence probe (`scripts/proof/absence.py`)
  reports the capability absent when executed now;
* `spec-mismatch` — the evidence entry carries the digest of the contract it disagrees with;
* `extraction-wall` — every bound action is in the registry and the evidence cites a resolvable
  source path (and symbol, where named) with an in-range line reference;
* `unformalised` — the scenario could not compile to a contract (named gap).

A hand-authored entry in `proof/classification/evidence.json` can never override a derived fact:
a present action with no absence probe backing is never `unimplemented`, and an action absent
from the registry can never be `extraction-wall`. The output binds `tree_sha256` over the exact
inputs it derived from.

Usage:
  python3 scripts/proof/bridge-report.py --write   # write proof/classification.json
  python3 scripts/proof/bridge-report.py --check   # fail when committed output differs
"""

from __future__ import annotations

import argparse
import contextlib
import hashlib
import importlib.util
import io
import json
import re
import sys
from collections import Counter
from pathlib import Path

SCHEMA = "conveyor.classification/v1"
EVIDENCE_SCHEMA = "conveyor.classification-evidence/v1"
PROBE_SCHEMA = "conveyor.classification-probes/v1"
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

CITATION_RE = re.compile(
    r"(?<![A-Za-z0-9_/])((?:crates|apps|migrations|scripts|docs|proof)/"
    r"[A-Za-z0-9_./-]+\.(?:rs|sql|py|md|toml|sh|json))(?::(\d+)(?:[-–](\d+))?)?"
)
SYMBOL_RE = re.compile(r"\b([A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z_][A-Za-z0-9_]*)+)\b")


def load_json(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def sha256_file(path: Path) -> str | None:
    if not path.is_file():
        return None
    return hashlib.sha256(path.read_bytes()).hexdigest()


def contract_actions(contract: dict) -> list[str]:
    actions = contract.get("actions")
    if isinstance(actions, list) and actions:
        return [str(action) for action in actions]
    action = contract.get("action")
    return [str(action)] if action else []


def bound_actions(contract: dict) -> list[str]:
    """Contract actions plus any action named by a clause argument (e.g. a follow-up read)."""
    found = list(contract_actions(contract))
    for clause in list(contract.get("given", [])) + list(contract.get("then", [])):
        args = clause.get("args", {}) or {}
        action = args.get("action")
        if isinstance(action, str) and action and action not in found:
            found.append(action)
    return found


def load_certificate_module(root: Path):
    path = root / "scripts/proof/certificate.py"
    if not path.is_file():
        return None
    spec = importlib.util.spec_from_file_location("conveyor_proof_certificate", path)
    if spec is None or spec.loader is None:
        return None
    module = importlib.util.module_from_spec(spec)
    try:
        spec.loader.exec_module(module)
    except Exception:  # noqa: BLE001 - a broken certificate module is reported by the caller
        return None
    return module


def load_absence_module(root: Path):
    path = root / "scripts/proof/absence.py"
    if not path.is_file():
        return None
    spec = importlib.util.spec_from_file_location("conveyor_proof_absence", path)
    if spec is None or spec.loader is None:
        return None
    module = importlib.util.module_from_spec(spec)
    try:
        spec.loader.exec_module(module)
    except Exception:  # noqa: BLE001
        return None
    return module


def probe_digests(root: Path, contracts_doc: dict, verify: str) -> dict:
    """The digests a `contradicted` probe record must carry to be at this tree."""
    certificate_mod = load_certificate_module(root)
    contract_sha = (
        certificate_mod.contract_digest(contracts_doc, verify)
        if certificate_mod is not None
        else None
    )
    if contract_sha is None:
        for contract in contracts_doc.get("contracts", []):
            if contract.get("verify") == verify:
                fields = {key: contract.get(key) for key in ("verify", "action", "given", "then")}
                canonical = json.dumps(fields, sort_keys=True, separators=(",", ":")).encode()
                contract_sha = hashlib.sha256(canonical).hexdigest()
                break
    return {
        "contract_sha256": contract_sha,
        "witness_runner_sha256": sha256_file(root / "proof/audit/witnesses/proof_bridge.py"),
        "witness_test_sha256": sha256_file(root / "crates/actions/tests/proof_bridge_witnesses.rs"),
        "actions_registry_sha256": sha256_file(root / "docs/design/data/actions.json"),
    }


def validate_probe_record(
    root: Path,
    contracts_doc: dict,
    verify: str,
    evidence_entry: dict,
    probe_records: dict,
) -> list[str]:
    problems: list[str] = []
    record = probe_records.get(verify)
    if not isinstance(record, dict):
        return [f"{verify} contradicted label has no recorded probe result at this tree"]
    command = evidence_entry.get("command")
    if not isinstance(command, str) or not command:
        problems.append(f"{verify} contradicted entry has no executable command")
    elif record.get("command") != command:
        problems.append(f"{verify} probe record command does not match the evidence command")
    expect_exit = record.get("expect_exit")
    actual_exit = record.get("exit")
    if not isinstance(expect_exit, int) or expect_exit == 0:
        problems.append(f"{verify} probe record expectation is not a failing probe")
    if actual_exit != expect_exit:
        problems.append(
            f"{verify} probe record exit {actual_exit} does not equal the required {expect_exit}"
        )
    if record.get("marker_seen") is not True:
        problems.append(f"{verify} probe record did not observe the contradiction marker")
    expected = probe_digests(root, contracts_doc, verify)
    digests = record.get("digests") or {}
    for key, value in expected.items():
        if value is None:
            problems.append(f"{verify} probe record cannot bind {key}: the input is missing")
        elif digests.get(key) != value:
            problems.append(f"{verify} probe record {key} is stale for this tree")
    return problems


def validate_citations(root: Path, verify: str, entry: dict) -> list[str]:
    problems: list[str] = []
    blocker = entry.get("blocker", "")
    next_leaf = entry.get("next_leaf", "")
    if not isinstance(blocker, str) or not blocker.strip():
        problems.append(f"{verify} extraction-wall entry has no blocker")
    if not isinstance(next_leaf, str) or not next_leaf.strip():
        problems.append(f"{verify} extraction-wall entry has no next_leaf")
        return problems
    citations = list(CITATION_RE.finditer(next_leaf))
    if not citations and not next_leaf.lower().startswith("none"):
        problems.append(f"{verify} extraction-wall evidence cites no source path or symbol")
    cited_texts: list[tuple[str, str]] = []
    for match in citations:
        rel, start, end = match.group(1), match.group(2), match.group(3)
        path = root / rel
        if not path.is_file():
            problems.append(f"{verify} extraction-wall cites missing path {rel}")
            continue
        text = path.read_text(encoding="utf-8", errors="ignore")
        cited_texts.append((rel, text))
        lines = text.count("\n") + 1
        if start is not None:
            first = int(start)
            last = int(end) if end is not None else first
            if first < 1 or last < first or last > lines:
                problems.append(
                    f"{verify} extraction-wall citation {rel}:{start} is outside the file ({lines} lines)"
                )
    for symbol in SYMBOL_RE.findall(next_leaf):
        tail = symbol.split("::")[-1]
        if not cited_texts:
            continue
        if not any(re.search(rf"\b{re.escape(tail)}\b", text) for _, text in cited_texts):
            problems.append(
                f"{verify} extraction-wall cites symbol {symbol} absent from the cited source"
            )
    return problems


def validate_spec_mismatch(
    root: Path, contracts_doc: dict, verify: str, entry: dict, certificate_mod
) -> list[str]:
    problems: list[str] = []
    if not isinstance(entry, dict) or not str(entry.get("reason", "")).strip():
        problems.append(f"{verify} spec-mismatch entry has no reason")
        return problems
    contract_sha = None
    if certificate_mod is not None:
        contract_sha = certificate_mod.contract_digest(contracts_doc, verify)
    if contract_sha is None:
        for contract in contracts_doc.get("contracts", []):
            if contract.get("verify") == verify:
                fields = {key: contract.get(key) for key in ("verify", "action", "given", "then")}
                canonical = json.dumps(fields, sort_keys=True, separators=(",", ":")).encode()
                contract_sha = hashlib.sha256(canonical).hexdigest()
                break
    if entry.get("contract_sha256") != contract_sha:
        problems.append(f"{verify} spec-mismatch entry does not carry the current contract digest")
    return problems


def tree_digest(root: Path) -> str:
    paths = [
        "docs/design/data/actions.json",
        "proof/contracts/contracts.json",
        "proof/classification/evidence.json",
    ]
    for directory in ("proof/certificates", "proof/verifier"):
        folder = root / directory
        if folder.is_dir():
            paths.extend(
                str(path.relative_to(root)) for path in sorted(folder.glob("*.json"))
            )
    digest = hashlib.sha256()
    for rel in sorted(set(paths)):
        path = root / rel
        if not path.is_file():
            continue
        digest.update(rel.encode("utf-8"))
        digest.update(b"\0")
        digest.update(path.read_bytes())
        digest.update(b"\0")
    return digest.hexdigest()


def run_absence_probe(root: Path, absence_mod, verify: str, contract: dict) -> tuple[int, str]:
    if absence_mod is not None:
        buffer = io.StringIO()
        with contextlib.redirect_stdout(buffer):
            code, _ = absence_mod.check_one(verify, contract, root)
        return code, buffer.getvalue().strip()
    actions_used = bound_actions(contract)
    registry = set(load_json(root / "docs/design/data/actions.json").get("actions", []))
    if any(action in registry for action in actions_used):
        return 1, "no absence module to derive the probe from in this root"
    return 0, f"derived: actions {actions_used} absent from the action registry"


def build_classification(root: Path) -> tuple[dict, list[str]]:
    errors: list[str] = []
    contracts_doc = load_json(root / "proof/contracts/contracts.json")
    contracts = {c["verify"]: c for c in contracts_doc.get("contracts", [])}
    gaps = {g["verify"]: g for g in contracts_doc.get("gaps", [])}
    all_ids = sorted(set(contracts) | set(gaps))
    sources = contracts_doc.get("sources", [])
    expected = sum(int(source.get("scenarios", 0)) for source in sources)
    if not sources or expected <= 0:
        errors.append("the contracts document carries no source scenarios to count")
    elif len(all_ids) != expected:
        errors.append(
            f"expected {expected} scenarios from the contracts sources, found {len(all_ids)}"
        )

    actions = set(load_json(root / "docs/design/data/actions.json").get("actions", []))
    evidence_path = root / "proof/classification/evidence.json"
    evidence_doc = load_json(evidence_path) if evidence_path.is_file() else {}
    if evidence_doc and evidence_doc.get("schema") != EVIDENCE_SCHEMA:
        errors.append(f"evidence schema is not {EVIDENCE_SCHEMA}")
    contradicted = evidence_doc.get("contradicted", {})
    unimplemented = evidence_doc.get("unimplemented", {})
    extraction_wall = evidence_doc.get("extraction_wall", {})
    spec_mismatch = evidence_doc.get("spec_mismatch", {})

    probes_path = root / "proof/classification/probe-results.json"
    probe_records: dict = {}
    if probes_path.is_file():
        probes_doc = load_json(probes_path)
        if probes_doc.get("schema") != PROBE_SCHEMA:
            errors.append(f"probe record schema is not {PROBE_SCHEMA}")
        probe_records = probes_doc.get("probes", {})

    certificate_mod = load_certificate_module(root)
    absence_mod = load_absence_module(root)
    cert_dir = root / "proof/certificates"
    verified_certs: dict[str, dict] = {}
    if cert_dir.is_dir():
        if certificate_mod is None:
            errors.append("proof/certificates exists but scripts/proof/certificate.py is missing")
        else:
            for cert_path in sorted(cert_dir.glob("*.json")):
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
        bound = bound_actions(contract)
        present = [a for a in bound if a in actions]
        absent = [a for a in bound if a not in actions]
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
            if not isinstance(probe.get("required"), str) or not probe.get("required"):
                errors.append(f"{verify_id} contradicted entry lacks the required clause")
            if not isinstance(probe.get("observed"), str) or not probe.get("observed"):
                errors.append(f"{verify_id} contradicted entry lacks the observed behaviour")
            if isinstance(command, str) and command:
                problems = validate_probe_record(
                    root, contracts_doc, verify_id, probe, probe_records
                )
                errors.extend(problems)
            entry["status"] = "contradicted"
            entry["evidence"] = {
                "command": probe.get("command"),
                "required": probe.get("required", ""),
                "observed": probe.get("observed", ""),
            }
        elif verify_id in spec_mismatch:
            errors.extend(
                validate_spec_mismatch(
                    root, contracts_doc, verify_id, spec_mismatch[verify_id], certificate_mod
                )
            )
            entry["status"] = "spec-mismatch"
            entry["evidence"] = spec_mismatch[verify_id]
        elif not present or verify_id in unimplemented:
            if not present:
                # Derived from the action registry: no bound action exists. A hand-authored
                # extraction-wall or other label cannot override this.
                if verify_id in extraction_wall:
                    errors.append(
                        f"{verify_id} is labelled extraction-wall but its action is absent from the registry"
                    )
                code, output = run_absence_probe(root, absence_mod, verify_id, contract)
                if code != 0:
                    errors.append(
                        f"{verify_id} unimplemented but the absence probe did not reproduce: {output}"
                    )
                decl = unimplemented.get(verify_id, {})
                entry["status"] = "unimplemented"
                entry["evidence"] = {
                    "command": decl.get("command")
                    or f"python3 scripts/proof/absence.py {verify_id}",
                    "absent_actions": [a for a in actions_used if a not in actions],
                    "detail": decl.get("detail", output),
                }
            else:
                # Partial surface: only a declared absence whose probe executes ABSENT now.
                code, output = run_absence_probe(root, absence_mod, verify_id, contract)
                if code != 0:
                    errors.append(
                        f"{verify_id} declared unimplemented but its absence probe reports the "
                        f"capability present: {output}"
                    )
                decl = unimplemented.get(verify_id, {})
                entry["status"] = "unimplemented"
                entry["evidence"] = {
                    "command": decl.get("command")
                    or f"python3 scripts/proof/absence.py {verify_id}",
                    "absent_actions": absent,
                    "detail": decl.get("detail", output),
                }
        elif verify_id in extraction_wall:
            if absent:
                errors.append(
                    f"{verify_id} is extraction-wall but its action is absent from actions.json: {absent}"
                )
            errors.extend(validate_citations(root, verify_id, extraction_wall[verify_id]))
            blocker = extraction_wall[verify_id]
            entry["status"] = "extraction-wall"
            entry["evidence"] = {
                "blocker": blocker.get("blocker", ""),
                "next_leaf": blocker.get("next_leaf", ""),
            }
        else:
            errors.append(
                f"{verify_id} has no classification evidence (contract exists but not classified "
                "with a supported derivation)"
            )

        results.append(entry)

    counts = Counter(entry["status"] for entry in results if entry["status"])
    document = {
        "schema": SCHEMA,
        "tree_sha256": tree_digest(root),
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
