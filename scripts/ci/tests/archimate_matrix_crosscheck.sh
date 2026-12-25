#!/usr/bin/env bash
# conveyor — independent cross-check of the ArchiMate 3.2 relationship-legality matrix
# transcription (crates/domain/src/profile/archimate.rs) against the committed registry
# snapshot (docs/evidence/architecture-buildout/archimate-matrix-crosscheck-2026-12-22/).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/archimate_matrix_crosscheck.sh ARCHMTX.1
#   bash scripts/ci/tests/archimate_matrix_crosscheck.sh ARCHMTX.2
# Reads committed source and evidence only: no network, no clock, no database, no cargo compile.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=ARCHMTX.1 the cross-check report and registry snapshot exist; the snapshot carries
#                 ruleset_id and the verbatim license_notice; the offline replay checker passes
#                 against archimate.rs (61 concepts / 11 relationships / 671 rows / 11,443
#                 allowed triples, 0 mismatches).
# @verify=ARCHMTX.2 a negative fixture — one triple removed or added in a temp snapshot copy —
#                 makes the replay checker fail (exit 1), proving the checker is not vacuous.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import json
import subprocess
import sys
import tempfile
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
EVIDENCE = ROOT / "docs/evidence/architecture-buildout/archimate-matrix-crosscheck-2026-12-22"
README = EVIDENCE / "README.md"
SNAPSHOT = EVIDENCE / "registry-matrix.json"
CHECKER = ROOT / "scripts/ci/check-archimate-matrix.py"
RS = ROOT / "crates/domain/src/profile/archimate.rs"
ERRORS = []


def error(message):
    ERRORS.append(f"{tag} {message}")


def read_json(path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except OSError as exc:
        error(f"{path} is unreadable: {exc}")
    except json.JSONDecodeError as exc:
        error(f"{path} is not valid JSON: {exc}")
    return None


def run_checker(snapshot):
    return subprocess.run(
        [
            sys.executable,
            "-I",
            str(CHECKER),
            "--snapshot",
            str(snapshot),
            "--rs",
            str(RS),
        ],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
    )


if tag == "ARCHMTX.1":
    if not README.is_file() or README.stat().st_size < 200:
        error("cross-check README.md is missing or too small")
    if not SNAPSHOT.is_file():
        error("registry-matrix.json snapshot is missing")
    if not CHECKER.is_file():
        error("scripts/ci/check-archimate-matrix.py is missing")
    snap = read_json(SNAPSHOT)
    if snap is not None:
        ruleset = snap.get("ruleset_id")
        if not isinstance(ruleset, str) or not ruleset.strip():
            error("snapshot lacks ruleset_id")
        elif ruleset not in ("archimate-3.2/archi-5.10.0",):
            # The snapshot pins the registry ruleset this evidence package was measured against.
            error(f"snapshot ruleset_id {ruleset!r} is not archimate-3.2/archi-5.10.0")
        license_notice = snap.get("license_notice")
        if not isinstance(license_notice, str) or "Permission is hereby granted" not in license_notice:
            error("snapshot lacks the verbatim license_notice")
        elif "Copyright (c)" not in license_notice:
            error("snapshot license_notice lacks the copyright line")
        if len(snap.get("concepts") or []) != 61:
            error("snapshot concepts count is not 61")
        if len(snap.get("relationship_types") or []) != 11:
            error("snapshot relationship_types count is not 11")
        matrix = snap.get("matrix") or {}
        triples = sum(len(v) for v in matrix.values() if isinstance(v, list))
        if len(matrix) != 671 or triples != 11443:
            error(f"snapshot matrix counts {len(matrix)} rows / {triples} triples != 671 / 11443")
    result = run_checker(SNAPSHOT)
    merged = (result.stdout + result.stderr).strip()
    if result.returncode != 0:
        error(f"replay checker exited {result.returncode}: {merged[:500]}")
    else:
        for token in (
            "concepts=61",
            "relationships=11",
            "rows=671",
            "allowed_triples=11443",
            "mismatches=0",
        ):
            if token not in merged:
                error(f"replay checker summary lacks {token!r}: {merged[:300]}")

elif tag == "ARCHMTX.2":
    if not SNAPSHOT.is_file():
        error("registry-matrix.json snapshot is missing")
    snap = read_json(SNAPSHOT)
    if snap is not None:
        baseline = run_checker(SNAPSHOT)
        if baseline.returncode != 0:
            error(
                f"baseline replay checker exited {baseline.returncode} before tampering: "
                f"{(baseline.stdout + baseline.stderr).strip()[:300]}"
            )
        else:
            matrix = snap.get("matrix")
            concepts = snap.get("concepts") or []
            if not isinstance(matrix, dict) or not matrix or not concepts:
                error("snapshot lacks a usable matrix/concepts for the negative fixture")
            else:
                with tempfile.TemporaryDirectory(prefix="archimate-matrix-crosscheck.") as tmp:
                    tmpdir = Path(tmp)

                    # Fixture 1: remove one allowed triple from a row with >= 2 targets.
                    removed = json.loads(json.dumps(snap))
                    removed_target = None
                    for key in sorted(removed["matrix"]):
                        targets = removed["matrix"][key]
                        if isinstance(targets, list) and len(targets) >= 2:
                            removed_target = targets.pop()
                            break
                    if removed_target is None:
                        error("could not find a row with >= 2 targets to remove a triple from")
                    else:
                        path = tmpdir / "removed.json"
                        path.write_text(json.dumps(removed, indent=2) + "\n", encoding="utf-8")
                        result = run_checker(path)
                        merged = result.stdout + result.stderr
                        if result.returncode != 1:
                            error(
                                f"removed-triple snapshot: checker exited {result.returncode}, "
                                "expected 1"
                            )
                        elif "FAIL:" not in merged or "extra in Rust" not in merged:
                            error(
                                "removed-triple snapshot: checker did not report the extra triple: "
                                f"{merged.strip()[:300]}"
                            )

                    # Fixture 2: add one illegal triple to a row.
                    added = json.loads(json.dumps(snap))
                    added_target = None
                    for key in sorted(added["matrix"]):
                        targets = added["matrix"][key]
                        if isinstance(targets, list):
                            missing = [c for c in concepts if c not in targets]
                            if missing:
                                added_target = missing[0]
                                targets.append(added_target)
                                break
                    if added_target is None:
                        error("could not find a row to add one triple to")
                    else:
                        path = tmpdir / "added.json"
                        path.write_text(json.dumps(added, indent=2) + "\n", encoding="utf-8")
                        result = run_checker(path)
                        merged = result.stdout + result.stderr
                        if result.returncode != 1:
                            error(f"added-triple snapshot: checker exited {result.returncode}, expected 1")
                        elif "FAIL:" not in merged or "missing in Rust" not in merged:
                            error(
                                "added-triple snapshot: checker did not report the missing triple: "
                                f"{merged.strip()[:300]}"
                            )

else:
    error(f"unknown scenario {tag!r}")
    print(f"usage: {sys.argv[0]} ARCHMTX.1|ARCHMTX.2", file=sys.stderr)
    sys.exit(2)

if ERRORS:
    for line in ERRORS:
        print(f"FAIL: {line}", file=sys.stderr)
    sys.exit(1)
print(f"ok: {tag} archimate matrix crosscheck scenario passed")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  ARCHMTX.1) run_check ARCHMTX.1 ;;
  ARCHMTX.2) run_check ARCHMTX.2 ;;
  *)
    echo "usage: bash scripts/ci/tests/archimate_matrix_crosscheck.sh ARCHMTX.1|ARCHMTX.2" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "archimate_matrix_crosscheck: FAIL" >&2
  exit 1
fi
