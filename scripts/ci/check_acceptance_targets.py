#!/usr/bin/env python3
"""check_acceptance_targets.py — every script an acceptance manifest calls must exist.

An acceptance manifest `acceptance/programme/<KEY>.toml` names executable commands in its
`[[check]]` and `[[scenario]]` rows. A command runs a committed script (directly, or through a
`*proof*.sh` harness that runs an audit test or another check). Removing a script while a
manifest still calls it leaves the project's gate pointing at nothing — a gap only noticed when
someone runs `verify-project.py`. This check walks every manifest in `acceptance/programme/*.toml`
and follows `scripts/...py|sh` paths named by its commands and by the proof harnesses those
commands run.

Modes:
  --check (default)  exit 0 when every referenced script exists; else name each missing path and
                     the manifest or harness that names it, exit 1
  --self-test        run a tiny positive and negative fixture in a temp directory
  --root DIR         run against another tree (default: this repository root)

Stdlib only; safe under `python3 -I`.
"""

from __future__ import annotations

import argparse
import re
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT_RE = re.compile(r"scripts/[A-Za-z0-9_./-]+\.(?:py|sh)")


def manifest_commands(manifest: dict) -> list[str]:
    commands: list[str] = []
    for section in ("check", "scenario"):
        for row in manifest.get(section, []) or []:
            if not isinstance(row, dict):
                continue
            value = row.get("command")
            if isinstance(value, str) and value.strip():
                commands.append(value)
    return commands


def script_refs(text: str, *, skip_comments: bool) -> list[str]:
    refs: list[str] = []
    for raw in text.splitlines():
        line = raw.strip()
        if skip_comments:
            if not line or line.startswith("#"):
                continue
        refs.extend(SCRIPT_RE.findall(line))
    return refs


def check(root: Path) -> tuple[list[tuple[str, str]], int, int, int]:
    """Return (missing [(path, named_by)], manifests, direct scripts, proof harnesses)."""
    manifests = sorted((root / "acceptance" / "programme").glob("*.toml"))
    missing: list[tuple[str, str]] = []
    direct: set[str] = set()
    proof: set[str] = set()
    for manifest in manifests:
        rel_manifest = manifest.relative_to(root).as_posix()
        data = tomllib.loads(manifest.read_text(encoding="utf-8"))
        for command in manifest_commands(data):
            for ref in SCRIPT_RE.findall(command):
                direct.add(ref)
                if not (root / ref).is_file():
                    missing.append((ref, rel_manifest))
                elif Path(ref).name.endswith(".sh") and "proof" in Path(ref).name:
                    proof.add(ref)
    for harness in sorted(proof):
        text = (root / harness).read_text(encoding="utf-8", errors="ignore")
        for ref in script_refs(text, skip_comments=True):
            if not (root / ref).is_file():
                missing.append((ref, harness))
    return missing, len(manifests), len(direct), len(proof)


def self_test() -> int:
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "acceptance" / "programme").mkdir(parents=True)
        (root / "scripts" / "ci" / "tests").mkdir(parents=True)
        (root / "scripts" / "ci" / "tests" / "x_proof.sh").write_text(
            'ROWS=("X.1|py|scripts/ci/tests/audit_x.py::T|desc")\n', encoding="utf-8"
        )
        (root / "scripts" / "ci" / "tests" / "audit_x.py").write_text("pass\n", encoding="utf-8")
        (root / "acceptance" / "programme" / "X.toml").write_text(
            '[project]\nkey = "X"\n[[scenario]]\nid = "X.1"\n'
            'command = "bash scripts/ci/tests/x_proof.sh X.1"\n',
            encoding="utf-8",
        )
        missing, _, _, _ = check(root)
        if missing:
            print(f"FAIL: self-test clean fixture reported missing {missing}")
            return 1
        (root / "scripts" / "ci" / "tests" / "audit_x.py").unlink()
        missing, _, _, _ = check(root)
        if not any(path == "scripts/ci/tests/audit_x.py" for path, _ in missing):
            print(f"FAIL: self-test missing audit target was not named: {missing}")
            return 1
        (root / "acceptance" / "programme" / "X.toml").write_text(
            '[project]\nkey = "X"\n[[check]]\nid = "X-gate"\n'
            'command = "python3 scripts/check-x.py"\n',
            encoding="utf-8",
        )
        missing, _, _, _ = check(root)
        if not any(path == "scripts/check-x.py" for path, _ in missing):
            print(f"FAIL: self-test missing direct script was not named: {missing}")
            return 1
    print("ok: self-test")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Check acceptance manifest script targets exist")
    parser.add_argument("--check", action="store_true", help="validate the tree (default)")
    parser.add_argument("--self-test", action="store_true", help="run the negative fixtures")
    parser.add_argument("--root", default=str(ROOT), help="repository root")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    root = Path(args.root).resolve()
    missing, manifests, direct, proof = check(root)
    if missing:
        print(f"FAIL: {len(missing)} acceptance manifest target(s) missing")
        for path, named_by in missing:
            print(f"  - {path} (named by {named_by})")
        return 1
    print(
        f"ok: acceptance manifest targets exist — {manifests} manifests, "
        f"{direct} direct scripts, {proof} proof harnesses"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
