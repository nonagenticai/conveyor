#!/usr/bin/env python3
"""Derive the proof extraction index from the committed manifests (#2423 P2).

Every committed `proof/generated/manifest.json` records what the BDD→Lean pipeline proved for
one scenario at a time: the `@verify` id, the theorem, the statement, the link (backend, name,
type), the link grade, the evidence command and the two digests. The design pack publishes that
as one index — `docs/design/data/extraction.json` — so a reader (and `proofs.catalogue`) sees
what was proved, how strongly it is linked to the code, and what is NOT proved, without reading
`proof/` or querying a database.

The index is a BUILD OUTPUT, never a tracked file: `scripts/ci/build-design-pack.sh` regenerates
it, and the publish's manifest rehash names it. A hand edit is caught by `--check`, which
regenerates the bytes in memory and refuses to agree with a stale or forged file.

The index also carries `links`: the declared extraction link descriptors under `proof/links/*.toml`
(#2912), loaded through `scripts/proof/links.py` and sorted deterministically, so a reader sees
which scenario kernels drive the extraction and which legacy leaves stay in the start-from list.

`gaps` are carried verbatim from each manifest's `gaps` list, with the manifest that named them,
plus the #2581 conformance audit's rows from `proof/audit/conformance.json`, each carrying
`{verify, reason, kind, source, evidence}` where `kind` is the audit classification
(`proven`, `extraction-wall`, `unimplemented`, `contradicted`). A gap is a scenario the proof
pipeline could not formalise or an audited acceptance criterion — it is publishable as an
absence and is never promoted into `extractions`: the index must not turn "not proved" into
"proved", and an audit row whose verify has an extraction is dropped rather than shadowing it.

Determinism. Every array is sorted by its own key (manifest path, then `verify`), every object is
serialised with sorted keys, and the two-space indentation plus trailing newline match the other
design-pack writers. Two runs over the same manifests and the same CI environment are
byte-identical; the CI identity is read from `GITHUB_REPOSITORY`/`GITHUB_RUN_ID`/`GITHUB_SHA`
and is `null` when a variable is absent (a local run), so the environment is part of the input
rather than a timestamp smuggled into the bytes.

Run:
  python3 scripts/proof/extraction-index.py            # write the index
  python3 scripts/proof/extraction-index.py --check    # exit 1 if it is absent or stale

The gate composes the two: `scripts/ci/build-design-pack.sh` generates the index before the
manifest rehash, then `--check` confirms the bytes. On a clean checkout `--check` alone is
correctly red — the index is a gitignored build output — and the "absent" refusal names the
generator to run.
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import os
import sys
from pathlib import Path

SCHEMA = "conveyor-extraction/v1"
OUTPUT = Path("docs") / "design" / "data" / "extraction.json"
MANIFEST_GLOB = ("proof", "generated")
# #2581: the conformance audit's typed gaps, merged into `gaps` beside the manifest gaps. Each
# row contributes `{verify, reason, kind, source, evidence}` verbatim — `kind` is the audit
# classification (`proven`, `extraction-wall`, `unimplemented`, `contradicted`).
AUDIT_CONFORMANCE = Path("proof") / "audit" / "conformance.json"
AUDIT_GAP_FIELDS = ("verify", "reason", "kind", "source", "evidence")

# The fields a manifest scenario contributes, in the order the issue names them. A missing field is
# written as null rather than omitted, so every row has one shape a reader can rely on.
SCENARIO_FIELDS = (
    "verify",
    "theorem",
    "statement",
    "link",
    "grade",
    "evidence_command",
    "lean_sha256",
    "extracted_sha256",
)

ENV_KEYS = {
    "repository": "GITHUB_REPOSITORY",
    "run_id": "GITHUB_RUN_ID",
    "sha": "GITHUB_SHA",
}


def _load_links_module():
    """Load the sibling `links.py` by path (independent of cwd and sys.path)."""
    path = Path(__file__).resolve().parent / "links.py"
    spec = importlib.util.spec_from_file_location("proof_links", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


_LINKS = _load_links_module()


def repo_root() -> Path:
    """The checkout root, from this file's location (`scripts/proof/`)."""
    return Path(__file__).resolve().parents[2]


def manifests(root: Path) -> list[Path]:
    """Every committed manifest under `proof/generated`, in a stable path order."""
    base = root.joinpath(*MANIFEST_GLOB)
    if not base.is_dir():
        return []
    return sorted(base.rglob("manifest.json"))


def ci_identity(environ: dict[str, str]) -> dict[str, str | None]:
    """The CI identity, or null fields when a variable is absent or blank."""
    identity: dict[str, str | None] = {}
    for field, key in ENV_KEYS.items():
        raw = environ.get(key)
        identity[field] = raw if raw and raw.strip() else None
    return identity


def _relative_source(root: Path, manifest: Path) -> str:
    try:
        return manifest.relative_to(root).as_posix()
    except ValueError:
        return manifest.as_posix()


def audit_rows(root: Path) -> list[dict]:
    """The committed conformance audit's gap rows, or [] when no audit result exists."""
    path = root / AUDIT_CONFORMANCE
    if not path.is_file():
        return []
    document = json.loads(path.read_text(encoding="utf-8"))
    rows: list[dict] = []
    for row in document.get("scenarios") or []:
        missing = [field for field in AUDIT_GAP_FIELDS if field not in row]
        if missing:
            raise ValueError(f"{AUDIT_CONFORMANCE.as_posix()}: audit row missing {missing}")
        if not row["verify"]:
            raise ValueError(f"{AUDIT_CONFORMANCE.as_posix()}: audit row with empty verify")
        rows.append({field: row[field] for field in AUDIT_GAP_FIELDS})
    return rows


def build(root: Path, environ: dict[str, str] | None = None) -> dict:
    """Build the index document for `root` and the given environment (default: this process')."""
    environ = environ if environ is not None else dict(os.environ)
    found = manifests(root)

    extractions: list[dict] = []
    gaps: list[dict] = []
    sources: list[str] = []

    for manifest in found:
        source = _relative_source(root, manifest)
        document = json.loads(manifest.read_text(encoding="utf-8"))
        sources.append(source)

        for scenario in document.get("scenarios") or []:
            row = {field: scenario.get(field) for field in SCENARIO_FIELDS}
            row["source"] = source
            extractions.append(row)

        for gap in document.get("gaps") or []:
            gaps.append(
                {
                    "verify": gap.get("verify"),
                    "reason": gap.get("reason"),
                    "source": source,
                }
            )

    # #2581: the conformance audit's typed gaps join the same list; a hand-edited or missing
    # audit file is caught by `--check` because its rows are part of the deterministic input.
    gaps.extend(audit_rows(root))

    # The gap list must never shadow a proof: a `verify` that has an extraction is not a gap, and
    # if a manifest said both the extraction wins (the pipeline proved it) — but the contradiction
    # is recorded by dropping the gap rather than by publishing a proof and a gap for one id.
    proven = {row["verify"] for row in extractions if row.get("verify") is not None}
    gaps = [gap for gap in gaps if gap.get("verify") not in proven]

    extractions.sort(key=lambda row: (row["source"], str(row.get("verify")), str(row.get("theorem"))))
    gaps.sort(key=lambda row: (row["source"], str(row.get("verify")), str(row.get("reason"))))
    links = _LINKS.index_rows(root)

    return {
        "schema": SCHEMA,
        "ci": ci_identity(environ),
        "manifests": sorted(sources),
        "extractions": extractions,
        "gaps": gaps,
        "links": links,
    }


def render(document: dict) -> bytes:
    """Serialise the index as the deterministic bytes the pack writes."""
    return (json.dumps(document, indent=2, sort_keys=True, ensure_ascii=False) + "\n").encode(
        "utf-8"
    )


def generate(root: Path, environ: dict[str, str] | None = None) -> tuple[bytes, dict]:
    """The deterministic bytes and document of the index for `root`."""
    document = build(root, environ)
    return render(document), document


def index_path(root: Path) -> Path:
    """The index path inside `root` (`docs/design/data/extraction.json`)."""
    return root / OUTPUT


def write(root: Path, out: Path | None = None, environ: dict[str, str] | None = None) -> tuple[bytes, dict]:
    """Write the index (default `root/docs/design/data/extraction.json`); return its bytes."""
    target = out if out is not None else index_path(root)
    payload, document = generate(root, environ)
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(payload)
    return payload, document


def check(root: Path, out: Path | None = None, environ: dict[str, str] | None = None) -> tuple[bool, str]:
    """Whether the on-disk index matches the regenerated bytes; `(ok, reason)`."""
    target = out if out is not None else index_path(root)
    payload, _ = generate(root, environ)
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
        help="exit 1 if the index is absent or stale instead of writing it",
    )
    args = parser.parse_args(argv)

    root = repo_root()
    label = OUTPUT.as_posix()

    if args.check:
        ok, reason = check(root)
        if not ok:
            if reason == "absent":
                print(
                    f"extraction-index: no index at {label}; it is a build output — run "
                    "`bash scripts/ci/build-design-pack.sh` (which runs "
                    "`python3 scripts/proof/extraction-index.py`) to generate it",
                    file=sys.stderr,
                )
            else:
                print(
                    f"extraction-index: {label} is stale or hand-edited; "
                    "run `python3 scripts/proof/extraction-index.py`",
                    file=sys.stderr,
                )
            return 1
        _, document = generate(root)
        print(
            f"extraction-index: {label} is current "
            f"({len(document['extractions'])} extraction(s), {len(document['gaps'])} gap(s), "
            f"{len(document['links'])} link(s))"
        )
        return 0

    _, document = write(root)
    print(
        f"extraction-index: wrote {label} "
        f"({len(document['extractions'])} extraction(s), {len(document['gaps'])} gap(s), "
        f"{len(document['links'])} link(s))"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
