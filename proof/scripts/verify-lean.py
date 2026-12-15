#!/usr/bin/env python3
"""Verify one Lean theorem with an axiom check (#2649 P3).

The HTTP prover currently treats `sorry`, custom `axiom` declarations and `native_decide` as
valid (exit 0, warnings only) and returns no axiom evidence. This wrapper is the honest check
the bridge uses until that service is fixed:

1. reject forbidden constructs in the source (`sorry`, `admit`, an `axiom` declaration,
   `native_decide`, `bv_decide`) outside comments;
2. append `#print axioms <theorem>`, run the Lean command and require exit 0;
3. parse the `#print axioms` line and accept only the standard kernel axioms
   (`propext`, `Classical.choice`, `Quot.sound`). Any other axiom (`sorryAx`, a custom axiom,
   `Lean.ofReduceBool`, a per-proof native axiom) is refused and named.

Usage:
  python3 proof/scripts/verify-lean.py --theorem NAME [--lean-cmd "lake env lean"] FILE
  python3 proof/scripts/verify-lean.py --theorem NAME --lean-cmd "fake-lean" FILE

Exit 0 valid, 1 invalid, 2 usage/invocation error. Prints one JSON object to stdout.
"""

from __future__ import annotations

import argparse
import json
import re
import shlex
import subprocess
import sys
import tempfile
from pathlib import Path

STANDARD_AXIOMS = {"propext", "Classical.choice", "Quot.sound"}
FORBIDDEN_TOKENS = ("sorry", "admit", "native_decide", "bv_decide")
AXIOM_DECL_RE = re.compile(r"^\s*(?:private\s+|protected\s+)?axiom\s+", re.MULTILINE)
DEPENDS_RE = re.compile(r"depends on axioms:\s*\[([^\]]*)\]")
NO_AXIOMS_RE = re.compile(r"does not depend on any axioms")


def strip_comments(source: str) -> str:
    """Remove `--` line comments and nested `/- ... -/` block comments for token scanning."""
    out: list[str] = []
    i = 0
    depth = 0
    n = len(source)
    while i < n:
        two = source[i : i + 2]
        if depth == 0 and two == "--":
            j = source.find("\n", i)
            i = n if j == -1 else j
            continue
        if two == "/-":
            depth += 1
            i += 2
            continue
        if depth > 0 and two == "-/":
            depth -= 1
            i += 2
            continue
        if depth == 0:
            out.append(source[i])
        i += 1
    return "".join(out)


def source_reasons(source: str) -> list[str]:
    code = strip_comments(source)
    reasons: list[str] = []
    if AXIOM_DECL_RE.search(code):
        reasons.append("source declares an axiom")
    for token in FORBIDDEN_TOKENS:
        if re.search(rf"(?<![A-Za-z0-9_.]){re.escape(token)}(?![A-Za-z0-9_.])", code):
            reasons.append(f"source uses {token}")
    return reasons


def parse_axioms(output: str) -> list[str] | None:
    """The axiom list `#print axioms` reported, or None when the report is absent."""
    match = DEPENDS_RE.search(output)
    if match:
        body = match.group(1).strip()
        if not body:
            return []
        return [part.strip() for part in body.split(",") if part.strip()]
    if NO_AXIOMS_RE.search(output):
        return []
    return None


def verify(source: str, theorem: str, lean_cmd: str) -> dict:
    reasons = source_reasons(source)
    if not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_'.]*", theorem):
        return {
            "valid": False,
            "theorem": theorem,
            "axioms": [],
            "reasons": ["theorem name is not a Lean identifier"],
        }

    with tempfile.TemporaryDirectory(prefix="verify-lean-") as tmp:
        path = Path(tmp) / "Check.lean"
        path.write_text(f"{source}\n\n#print axioms {theorem}\n", encoding="utf-8")
        command = [*shlex.split(lean_cmd), str(path)]
        try:
            proc = subprocess.run(
                command,
                capture_output=True,
                text=True,
                timeout=120,
                check=False,
            )
        except FileNotFoundError:
            return {
                "valid": False,
                "theorem": theorem,
                "axioms": [],
                "reasons": [f"Lean command not found: {lean_cmd}"],
            }
        except subprocess.TimeoutExpired:
            return {
                "valid": False,
                "theorem": theorem,
                "axioms": [],
                "reasons": ["Lean check timed out after 120s"],
            }

    combined = f"{proc.stdout}\n{proc.stderr}"
    axioms = parse_axioms(combined)
    if proc.returncode != 0:
        detail = (proc.stderr or proc.stdout).strip().splitlines()
        reasons.append(
            "Lean exited " + str(proc.returncode) + (f": {detail[0]}" if detail else "")
        )
    if axioms is None:
        reasons.append("no `#print axioms` report in Lean output")
    else:
        nonstandard = [axiom for axiom in axioms if axiom not in STANDARD_AXIOMS]
        for axiom in nonstandard:
            reasons.append(f"non-standard axiom: {axiom}")

    return {
        "valid": not reasons,
        "theorem": theorem,
        "axioms": axioms if axioms is not None else [],
        "reasons": reasons,
    }


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--theorem", required=True)
    parser.add_argument("--lean-cmd", default="lake env lean")
    parser.add_argument("source", type=Path)
    args = parser.parse_args(argv)
    try:
        source = args.source.read_text(encoding="utf-8")
    except OSError as error:
        print(json.dumps({"valid": False, "reasons": [f"cannot read source: {error}"]}))
        return 2
    verdict = verify(source, args.theorem, args.lean_cmd)
    print(json.dumps(verdict, sort_keys=True))
    return 0 if verdict["valid"] else 1


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
