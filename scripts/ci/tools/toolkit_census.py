#!/usr/bin/env python3
"""Estate toolkit census — the 2026-11-26 catalogue against the live re-measure.

conveyor#2092 P4.3 (TOOL.20). The 2026-11-26 record named six toolkits. The live re-measure the
T13 closure review reads names four. This check prints the divergence and refuses a missing
toolkit that carries no disposition: promoted, draft-by-design, or pending-live-proof, with a
reason and a source. A missing toolkit without a disposition exits non-zero naming it.

Inputs (repository data, never network):
    docs/evidence/t14/toolkit-catalogue-<date>.json
    docs/evidence/t14/estate-toolkit-remeasure.json

Usage:
    python3 -I scripts/ci/tools/toolkit_census.py --compare 2026-11-26
    python3 -I scripts/ci/tools/toolkit_census.py --self-test

@verify=TOOL.20
"""

from __future__ import annotations

import argparse
import json
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
EVIDENCE = ROOT / "docs/evidence/t14"
DEFAULT_REMEASURE = EVIDENCE / "estate-toolkit-remeasure.json"
ALLOWED_DISPOSITIONS = ("promoted", "draft_by_design", "pending_live_proof")


def _load(path: Path) -> dict:
    try:
        document = json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        raise SystemExit(f"FAILED: input not found: {path}")
    except json.JSONDecodeError as exc:
        raise SystemExit(f"FAILED: input is not JSON: {path}: {exc}")
    if not isinstance(document, dict):
        raise SystemExit(f"FAILED: input must be an object: {path}")
    return document


def _toolkits(document: dict, field: str, path: Path) -> list[str]:
    values = document.get(field)
    if not isinstance(values, list) or not values or not all(isinstance(v, str) for v in values):
        raise SystemExit(f"FAILED: {path} needs a non-empty string array '{field}'")
    if len(set(values)) != len(values):
        raise SystemExit(f"FAILED: {path} '{field}' carries a duplicate toolkit")
    return values


def compare(catalogue_path: Path, remeasure_path: Path) -> tuple[list[str], str]:
    """Return (problems, rendered report). An empty problems list is a pass."""
    catalogue = _load(catalogue_path)
    remeasure = _load(remeasure_path)
    catalogued = _toolkits(catalogue, "toolkits", catalogue_path)
    live = _toolkits(remeasure, "proven_live", remeasure_path)

    missing = [key for key in catalogued if key not in live]
    extra = [key for key in live if key not in catalogued]
    dispositions = remeasure.get("dispositions", {})
    if not isinstance(dispositions, dict):
        return ([f"{remeasure_path} 'dispositions' must be an object"], "")

    lines = [
        f"catalogue={len(catalogued)} ({catalogue.get('date', catalogue_path.stem)})",
        f"live={len(live)}",
        f"missing={len(missing)}",
    ]
    problems: list[str] = []
    for key in missing:
        row = dispositions.get(key)
        if not isinstance(row, dict):
            problems.append(f"UNDISPOSITIONED {key}: no disposition row")
            lines.append(f"  {key}: UNDISPOSITIONED")
            continue
        disposition = row.get("disposition")
        reason = row.get("reason")
        source = row.get("source")
        if disposition not in ALLOWED_DISPOSITIONS:
            problems.append(
                f"UNDISPOSITIONED {key}: disposition {disposition!r} is not one of "
                f"{list(ALLOWED_DISPOSITIONS)}"
            )
            lines.append(f"  {key}: UNDISPOSITIONED (bad disposition)")
            continue
        absent = [
            field
            for field in ("reason", "source")
            if not isinstance(row.get(field), str) or not row[field].strip()
        ]
        if absent:
            problems.append(f"UNDISPOSITIONED {key}: missing {', '.join(absent)}")
            lines.append(f"  {key}: UNDISPOSITIONED (missing {'/'.join(absent)})")
            continue
        lines.append(f"  {key}: {disposition} — {reason} [{source}]")

    orphans = sorted(set(dispositions) - set(missing))
    if orphans:
        lines.append(f"unused_dispositions={len(orphans)} ({', '.join(orphans)})")
    if extra:
        lines.append(f"extra_live={len(extra)} ({', '.join(sorted(extra))})")
    observed = remeasure.get("observed", {}).get("toolkits")
    if isinstance(observed, list):
        lines.append(f"observed_rows={len(observed)} ({', '.join(sorted(observed))})")
        lines.append(
            "note: the divergence is in the live-proved set, not in published row existence; "
            "see the re-measure's observed_rows."
        )
    return problems, "\n".join(lines)


def self_test() -> int:
    failures: list[str] = []
    with tempfile.TemporaryDirectory(prefix="toolkit-census-") as tmp:
        root = Path(tmp)
        six = ["coding", "speech", "transcription", "image_gen", "retrieval", "scientific"]
        four = ["coding", "speech", "transcription", "image_gen"]
        dispositions = {
            "retrieval": {
                "disposition": "draft_by_design",
                "reason": "kept a draft",
                "source": "#2092 P4.2",
            },
            "scientific": {
                "disposition": "pending_live_proof",
                "reason": "probe and one live call unproven",
                "source": "#2092 P4.1",
            },
        }

        def write(name: str, payload: dict) -> Path:
            path = root / name
            path.write_text(json.dumps(payload), encoding="utf-8")
            return path

        catalogue = write(
            "toolkit-catalogue-2026-11-26.json", {"date": "2026-11-26", "toolkits": six}
        )
        good = write(
            "good.json",
            {
                "proven_live": four,
                "dispositions": dispositions,
                "observed": {"toolkits": ["coding", "retrieval", "scientific"]},
            },
        )

        problems, report = compare(catalogue, good)
        if problems:
            failures.append(f"full disposition: unexpected {problems}")
        for needle in ("catalogue=6", "live=4", "missing=2", "retrieval:", "scientific:"):
            if needle not in report:
                failures.append(f"full disposition: report missing {needle!r}")

        no_scientific = write(
            "no-scientific.json",
            {"proven_live": four, "dispositions": {"retrieval": dispositions["retrieval"]}},
        )
        problems, _ = compare(catalogue, no_scientific)
        if not any("UNDISPOSITIONED scientific" in problem for problem in problems):
            failures.append(f"missing disposition: got {problems}")

        empty_reason = write(
            "empty-reason.json",
            {
                "proven_live": four,
                "dispositions": {
                    "retrieval": dispositions["retrieval"],
                    "scientific": {
                        "disposition": "pending_live_proof",
                        "reason": "",
                        "source": "#2092",
                    },
                },
            },
        )
        problems, _ = compare(catalogue, empty_reason)
        if not any("missing reason" in problem for problem in problems):
            failures.append(f"empty reason: got {problems}")

        bad_live = write("bad-live.json", {"proven_live": [], "dispositions": dispositions})
        try:
            compare(catalogue, bad_live)
            failures.append("empty proven_live: expected a refusal")
        except SystemExit as exc:
            if "non-empty string array" not in str(exc):
                failures.append(f"empty proven_live: unexpected refusal {exc}")

    if failures:
        for failure in failures:
            print(f"SELFTEST FAILED: {failure}", file=sys.stderr)
        return 1
    print("SELFTEST: OK (4 cases)")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--compare", metavar="DATE", help="catalogue date, e.g. 2026-11-26")
    parser.add_argument("--catalogue-dir", type=Path, default=EVIDENCE)
    parser.add_argument("--remeasure", type=Path, default=DEFAULT_REMEASURE)
    parser.add_argument("--self-test", action="store_true", help="run the offline self-test")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()
    if not args.compare:
        parser.error("--compare DATE is required (or use --self-test)")

    catalogue_path = args.catalogue_dir / f"toolkit-catalogue-{args.compare}.json"
    problems, report = compare(catalogue_path, args.remeasure)
    print(report)
    if problems:
        for problem in problems:
            print(problem, file=sys.stderr)
        print(f"FAILED: {len(problems)} undispositioned toolkit(s)", file=sys.stderr)
        return 1
    print("OK: every missing toolkit carries a disposition")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
