#!/usr/bin/env python3
"""Verifier-record-backed proof-tree certificate ingestion (#3002 P3 S5).

The proof tree commits acceptance certificates under `proof/certificates/` and the fresh
`proof/verifier/<theorem>.json` records produced by `proof/scripts/verify-lean.py`. This
script is the honest producer path from those two artefacts to a link-grade record:

* every certificate is verified through `scripts/proof/certificate.py` — fresh verifier
  record, tree digests, exact theorem declaration in `proof/Proof.lean`, standard kernel
  axioms only, contract/theory/implementation digests;
* only a verified certificate whose document carries `grade: refined` is given
  `link_grade: extracted`, the highest grade in the schema's `assumed < traced < extracted`
  vocabulary, backed by its verifier record (path, digest, theorem, axioms, checker identity
  and digests);
* a missing or stale verifier record, a tampered certificate or a non-refined grade is listed
  under `refused` with its reasons and **no** grade — never downgraded silently and never
  reported as extracted.

Honesty boundary: `proofs.record` still refuses a caller-authored `extracted` facts claim
(`422 proof_link_grade_not_produced`) until the cross-repo prover image can import extracted
modules. This script does not write a proof row through that refusal; it produces the
deterministic `conveyor.proof-ingestion/v1` document facts and a status surface over the
committed tree. The trace producer (`scripts/proof/trace.py`) is the parallel path for
`traced` rows through `proofs.render` → `lean4.check` → `proofs.record`.

Commands:
  python3 scripts/proof/ingest.py --check          # verify; non-zero when anything is refused
  python3 scripts/proof/ingest.py --out FILE       # write the deterministic ingestion document
  python3 scripts/proof/ingest.py --status         # print the honest proofs surface (JSON)
  python3 scripts/proof/ingest.py                  # print the ingestion document to stdout

Stdlib only, no network, no clock: two runs over the same tree are byte-identical.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import pathlib
import sys
from typing import Any

ROOT = pathlib.Path(__file__).resolve().parents[2]
SCHEMA = "conveyor.proof-ingestion/v1"
SURFACE_SCHEMA = "conveyor.proof-surface/v1"
CERTIFICATE_DIR = pathlib.Path("proof") / "certificates"
VERIFIER_DIR = pathlib.Path("proof") / "verifier"
PILOT_TRACE = pathlib.Path("proof") / "trace" / "pilot" / "svc-10.2.jsonl"
PILOT_SCENARIO = pathlib.Path("proof") / "trace" / "pilot" / "svc-10.2.scenario.json"
CLASSIFICATION = pathlib.Path("proof") / "classification.json"

# Certificate fields copied into the link document; only fields that exist on the certificate.
LINK_FIELDS = (
    "verify",
    "action",
    "name",
    "method",
    "contract_digest",
    "proof_digest",
    "theory",
    "theory_digest",
    "implementation",
    "implementation_digest",
    "extracted_digest",
    "table_digest",
    "lean_digest",
    "data_digest",
)


class IngestError(Exception):
    """A usage or tree error that prevents building the ingestion document."""


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: pathlib.Path) -> str:
    return sha256_bytes(path.read_bytes())


def canonical(document: Any) -> str:
    """The document's canonical JSON text (sorted keys, no whitespace, ASCII)."""
    return json.dumps(document, sort_keys=True, separators=(",", ":"), ensure_ascii=True)


def load_certificate_module(root: pathlib.Path):
    """Load `scripts/proof/certificate.py` from `root` (the one verifier implementation)."""
    path = root / "scripts" / "proof" / "certificate.py"
    if not path.is_file():
        raise IngestError("scripts/proof/certificate.py is missing")
    spec = importlib.util.spec_from_file_location("conveyor_proof_certificate_ingest", path)
    if spec is None or spec.loader is None:
        raise IngestError("cannot load scripts/proof/certificate.py")
    module = importlib.util.module_from_spec(spec)
    try:
        spec.loader.exec_module(module)
    except Exception as error:  # noqa: BLE001 - surface a broken checker as a refusal
        raise IngestError(f"cannot load scripts/proof/certificate.py: {error}") from None
    return module


def _relative(root: pathlib.Path, path: pathlib.Path) -> str:
    try:
        return path.relative_to(root).as_posix()
    except ValueError:
        return path.as_posix()


def verified_certificates(
    root: pathlib.Path,
) -> tuple[list[dict[str, Any]], list[dict[str, Any]], str | None]:
    """Return `(verified, refused, fatal)` for every proof/certificates/*.json in `root`.

    `verified` entries carry `link_grade: extracted` only because `certificate.verify_certificate`
    returned no errors for them — the verifier record is fresh and the certificate matches the
    tree. `refused` entries carry reasons and no grade. `fatal` names a tree-level failure (for
    example a missing certificate directory or checker) that stops the scan.
    """
    root = pathlib.Path(root).resolve()
    cert_dir = root / CERTIFICATE_DIR
    if not cert_dir.is_dir():
        return [], [], "proof/certificates is missing"
    try:
        module = load_certificate_module(root)
    except IngestError as error:
        return [], [], str(error)

    verified: list[dict[str, Any]] = []
    refused: list[dict[str, Any]] = []
    for cert_path in sorted(cert_dir.glob("*.json"), key=lambda path: path.as_posix()):
        rel = _relative(root, cert_path)
        try:
            cert = json.loads(cert_path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as error:
            refused.append({"certificate": rel, "reasons": [f"cannot read certificate: {error}"]})
            continue
        if not isinstance(cert, dict):
            refused.append({"certificate": rel, "reasons": ["certificate is not a JSON object"]})
            continue
        errors = module.verify_certificate(root, cert_path)
        if errors:
            refused.append({"certificate": rel, "reasons": list(errors)})
            continue
        if cert.get("grade") != "refined":
            refused.append(
                {
                    "certificate": rel,
                    "reasons": [
                        f"grade {cert.get('grade')!r} is not `refined`; no link grade assigned"
                    ],
                }
            )
            continue
        theorem = cert.get("theorem")
        record_path = module.verifier_record_path(root, theorem)
        if not record_path.is_file():
            refused.append(
                {
                    "certificate": rel,
                    "reasons": [f"verifier record for {theorem} is missing"],
                }
            )
            continue
        try:
            record = json.loads(record_path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as error:
            refused.append(
                {
                    "certificate": rel,
                    "reasons": [f"cannot read verifier record for {theorem}: {error}"],
                }
            )
            continue
        if not isinstance(record, dict):
            refused.append(
                {
                    "certificate": rel,
                    "reasons": [f"verifier record for {theorem} is not a JSON object"],
                }
            )
            continue
        link: dict[str, Any] = {
            "kind": "verifier_record",
            "record": _relative(root, record_path),
            "record_sha256": sha256_file(record_path),
            "certificate_sha256": sha256_file(cert_path),
            "theorem": theorem,
            "axioms": sorted(cert.get("axioms", [])),
            "checker": cert.get("checker", {}),
            "digests": record.get("digests", {}),
            "valid": record.get("valid") is True,
        }
        for field in LINK_FIELDS:
            if field in cert:
                link[field] = cert[field]
        entry: dict[str, Any] = {
            "certificate": rel,
            "certificate_sha256": link["certificate_sha256"],
            "verifier_record": link["record"],
            "verifier_record_sha256": link["record_sha256"],
            "theorem": theorem,
            "method": cert.get("method"),
            "certificate_grade": "refined",
            "link_grade": "extracted",
            "link": link,
        }
        if "verify" in cert:
            entry["verify"] = cert["verify"]
        if "name" in cert:
            entry["name"] = cert["name"]
        verified.append(entry)
    verified.sort(key=lambda entry: entry["certificate"])
    refused.sort(key=lambda entry: entry["certificate"])
    return verified, refused, None


def build_document(root: pathlib.Path) -> dict[str, Any]:
    """The deterministic ingestion document for `root`."""
    verified, refused, fatal = verified_certificates(root)
    document: dict[str, Any] = {
        "schema": SCHEMA,
        "certificates": verified,
        "refused": refused,
    }
    if fatal is not None:
        document["error"] = fatal
    return document


def status_document(root: pathlib.Path) -> dict[str, Any]:
    """The honest repository-visible proofs surface: classification, certificates, pilot state."""
    root = pathlib.Path(root).resolve()
    classification: dict[str, Any] = {}
    classification_path = root / CLASSIFICATION
    if classification_path.is_file():
        try:
            loaded = json.loads(classification_path.read_text(encoding="utf-8"))
            if isinstance(loaded, dict):
                classification = loaded
        except (OSError, json.JSONDecodeError):
            classification = {}
    counts = classification.get("counts", {})
    if not isinstance(counts, dict):
        counts = {}
    verified, refused, fatal = verified_certificates(root)
    pilot_trace = root / PILOT_TRACE
    pilot_scenario = root / PILOT_SCENARIO
    traced_certificates = int(counts.get("traced", 0) or 0)
    surface: dict[str, Any] = {
        "schema": SURFACE_SCHEMA,
        "classification": {
            "counts": counts,
            "source": CLASSIFICATION.as_posix(),
        },
        "certificates": {
            "verified": [
                {
                    "certificate": entry["certificate"],
                    "theorem": entry["theorem"],
                    "link_grade": entry["link_grade"],
                    **({"verify": entry["verify"]} if "verify" in entry else {}),
                    **({"name": entry["name"]} if "name" in entry else {}),
                }
                for entry in verified
            ],
            "refused": refused,
        },
        "traced_certificates": traced_certificates,
        "pilot_trace": {
            "trace": PILOT_TRACE.as_posix(),
            "scenario": PILOT_SCENARIO.as_posix(),
            "present": pilot_trace.is_file() and pilot_scenario.is_file(),
            "certificate_recorded": traced_certificates > 0,
        },
    }
    if fatal is not None:
        surface["error"] = fatal
    return surface


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=pathlib.Path, default=ROOT)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="verify every certificate")
    mode.add_argument("--out", type=pathlib.Path, help="write the ingestion document")
    mode.add_argument(
        "--status", action="store_true", help="print the proofs surface document"
    )
    args = parser.parse_args(argv)
    root = args.root.resolve()
    try:
        if args.status:
            surface = status_document(root)
            print(json.dumps(surface, indent=2, sort_keys=True))
            return 0
        document = build_document(root)
        text = json.dumps(document, indent=2, sort_keys=True) + "\n"
        if args.out is not None:
            args.out.write_text(text, encoding="utf-8")
            print(
                f"wrote {args.out} ({len(document['certificates'])} verified, "
                f"{len(document['refused'])} refused)"
            )
        elif args.check:
            if document.get("error"):
                print(f"FAIL: {document['error']}", file=sys.stderr)
                return 1
            if document["refused"]:
                for entry in document["refused"]:
                    reasons = "; ".join(entry.get("reasons", []))
                    print(f"FAIL: {entry['certificate']}: {reasons}", file=sys.stderr)
                return 1
            if not document["certificates"]:
                print("FAIL: no verified certificates in proof/certificates", file=sys.stderr)
                return 1
            print(
                "ok: "
                f"{len(document['certificates'])} verifier-record-backed certificates verified "
                "(link_grade=extracted)"
            )
        else:
            sys.stdout.write(text)
        return 0
    except OSError as error:
        print(f"ingest: refused: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
