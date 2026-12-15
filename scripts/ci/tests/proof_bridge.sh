#!/usr/bin/env bash
# Acceptance harness for the proof bridge (#2649):
# @verify=BRIDGE-KERNEL-1 — the compiled contract emits a Lean Scenario + structural obligation and
#                     the generated module imports only the contract (and, later, domain) layer
# @verify=BRIDGE-VERIFIER-1 — sorry / custom axioms are refused and the offending axiom is named
#
# No network, no compile: BRIDGE-KERNEL-1 is a static check of the committed generated Lean and
# the import layering; the real `lake build Conveyor` runs in proof.yml (`proof/scripts/check.sh`).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
runs() { [ -z "$only" ] && return 0; [ "$1" = "$only" ]; }

if runs BRIDGE-KERNEL-1; then
  if python3 -I - <<'PY'
from pathlib import Path
import re, sys

root = Path(".")
try:
    scenarios = (root / "proof/lean/Conveyor/Scenarios.lean").read_text(encoding="utf-8")
    contract = (root / "proof/lean/Conveyor/Contract.lean").read_text(encoding="utf-8")
except OSError as error:
    print(f"FAIL: cannot read the contract Lean files: {error}", file=sys.stderr)
    sys.exit(1)

problems = []
if not scenarios.strip():
    problems.append("Scenarios.lean is empty")
imports = [m.group(1).strip() for m in re.finditer(r"^import\s+(\S+)", scenarios, re.M)]
for name in imports:
    if name != "Conveyor.Contract" and not name.startswith("Conveyor.Domain."):
        problems.append(f"generated Scenarios.lean imports outside the allowed layers: {name}")
if not any(i == "Conveyor.Contract" for i in imports):
    problems.append("generated Scenarios.lean does not import Conveyor.Contract")
for needle in ("def svc_10_2 : Scenario :=", "def svc_10_2_wellFormed : Prop :=",
               "Scenario.WellFormed svc_10_2"):
    if needle not in scenarios:
        problems.append(f"generated Scenarios.lean is missing `{needle}`")
for token in ("sorry", "native_decide", "axiom "):
    if re.search(rf"(?<![A-Za-z0-9_.]){re.escape(token.strip())}(?![A-Za-z0-9_.])", scenarios):
        problems.append(f"generated Scenarios.lean contains `{token.strip()}`")
if re.search(r"^import\s+", contract, re.M):
    problems.append("Contract.lean must import nothing (the generic layer)")
if "structure Scenario" not in contract or "def Scenario.WellFormed" not in contract:
    problems.append("Contract.lean does not define Scenario / Scenario.WellFormed")
for p in problems:
    print(f"FAIL: {p}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then ok BRIDGE-KERNEL-1; else bad BRIDGE-KERNEL-1; fi
fi

if runs BRIDGE-VERIFIER-1; then
  if python3 -I proof/tests/test_verifier_controls.py >/dev/null; then
    ok BRIDGE-VERIFIER-1
  else
    bad BRIDGE-VERIFIER-1
  fi
fi

exit "$fail"
