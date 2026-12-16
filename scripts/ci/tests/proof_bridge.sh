#!/usr/bin/env bash
# Acceptance harness for the proof bridge (#2649, #2665, #2675).
#   BRIDGE-KERNEL-1   the compiled contract emits a Lean Scenario + structural obligation and
#                     the generated module imports only the contract (and, later, domain) layer
#   BRIDGE-VERIFIER-1 sorry / custom axioms are refused and the offending axiom is named
#
# @verify=BRIDGE-KERNEL-1 — the compiled contract emits a Lean Scenario + structural obligation
# @verify=BRIDGE-VERIFIER-1 — sorry / custom axioms are refused and the offending axiom is named
# @verify=BRIDGE-S1-THEORY-1 — svc-10.2 contract lowers to a semantic Lean obligation
# @verify=BRIDGE-S1-KERNEL-1 — the runtime refusal path uses the extracted kernel
# @verify=BRIDGE-S1-THEOREM-1 — svc_10_2_holds is declared and the axiom verifier runs
# @verify=BRIDGE-S1-CONTROLS-1 — mutation and rename controls exist and are wired
# @verify=BRIDGE-S1-CERT-1 — the acceptance certificate verifies
# @verify=PBCERT-1 — a certificate whose axiom list disagrees with the Lean build is refused
# @verify=PBCERT-2 — a renamed or modified proof invalidates the certificate
# @verify=PBCERT-3 — standalone and CI certificate checks agree on every control
# @verify=BRIDGE-BINDINGS-1 — every AS acceptance scenario has a contract or a named gap
# @verify=BRIDGE-CLASS-1 — every scenario carries one computed status with evidence
# @verify=BRIDGE-CLASS-2 — each contradicted scenario is reproduced against the real handler
# @verify=BRIDGE-CLASS-3 — each unimplemented scenario is absent from the action registry
# @verify=BRIDGE-CLASS-4 — the audit and the pipeline cannot drift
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

if runs BRIDGE-S1-THEORY-1; then
  if python3 -I - <<'PY'
from pathlib import Path
import re, sys

problems = []
scenarios = Path("proof/lean/Conveyor/Scenarios.lean").read_text(encoding="utf-8")
board = Path("proof/lean/Conveyor/Domain/Board.lean")
if not board.is_file():
    problems.append("Conveyor/Domain/Board.lean is missing")
else:
    board_text = board.read_text(encoding="utf-8")
    for needle in ("def decide", "def refusalStatus", "def Acceptance.HoldsWith"):
        if needle not in board_text:
            problems.append(f"Domain/Board.lean is missing `{needle}`")
    for token in ("sorry", "native_decide", "axiom "):
        if re.search(rf"(?<![A-Za-z0-9_.]){re.escape(token.strip())}(?![A-Za-z0-9_.])", board_text):
            problems.append(f"Domain/Board.lean contains `{token.strip()}`")
imports = [m.group(1).strip() for m in re.finditer(r"^import\s+(\S+)", scenarios, re.M)]
for name in imports:
    if name != "Conveyor.Contract" and not name.startswith("Conveyor.Domain."):
        problems.append(f"Scenarios.lean imports outside the allowed layers: {name}")
if "Conveyor.Domain.Board" not in imports:
    problems.append("Scenarios.lean does not import Conveyor.Domain.Board")
for needle in (
    "def svc_10_2_boardAcceptance : Conveyor.Domain.Board.Acceptance :=",
    "def svc_10_2_semantics (decide : Conveyor.Domain.Board.Facts → Conveyor.Domain.Board.Decision) : Prop :=",
    "Conveyor.Domain.Board.Acceptance.HoldsWith decide svc_10_2_boardAcceptance",
):
    if needle not in scenarios:
        problems.append(f"Scenarios.lean is missing `{needle}`")
if not re.search(r"refusedStatus := 409\b", scenarios):
    problems.append("svc-10.2 acceptance does not lower to refusedStatus := 409")
if not re.search(r"rowUnchanged := true\b", scenarios):
    problems.append("svc-10.2 acceptance does not lower to rowUnchanged := true")
for p in problems:
    print(f"FAIL: {p}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then ok BRIDGE-S1-THEORY-1; else bad BRIDGE-S1-THEORY-1; fi
fi

if runs BRIDGE-S1-KERNEL-1; then
  if python3 -I - <<'PY'
from pathlib import Path
import sys

problems = []
kernel = Path("crates/proof-core/src/board.rs")
if not kernel.is_file():
    problems.append("crates/proof-core/src/board.rs is missing")
else:
    text = kernel.read_text(encoding="utf-8")
    for needle in ("pub enum MoveDecision", "pub fn decide_move", "MoveDecision::Archived", "MoveDecision::UnknownCardType", "MoveDecision::NoEntry", "MoveDecision::NotAllowed"):
        if needle not in text:
            problems.append(f"board kernel is missing `{needle}`")
lib = Path("crates/proof-core/src/lib.rs").read_text(encoding="utf-8")
if "pub mod board;" not in lib:
    problems.append("proof-core does not declare the board module")
domain = Path("crates/domain/src/board.rs").read_text(encoding="utf-8")
if "conveyor_proof_core::board::decide_move(" not in domain:
    problems.append("domain::board::may_move does not call the extracted kernel")
if "if card.archived_at.is_some()" in domain.split("pub fn may_move", 1)[-1].split("pub fn", 1)[0]:
    problems.append("domain::board::may_move still carries a second decision copy")
matrix = Path("crates/actions/src/board/matrix.rs").read_text(encoding="utf-8")
if "may_move(card, from, to, rules)" not in matrix:
    problems.append("matrix::ensure_move no longer calls may_move")
workflow = Path(".github/workflows/proof.yml").read_text(encoding="utf-8")
if "cargo test --locked -p conveyor-proof-core --lib board" not in workflow:
    problems.append("proof.yml does not run the board kernel tests")
for p in problems:
    print(f"FAIL: {p}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then ok BRIDGE-S1-KERNEL-1; else bad BRIDGE-S1-KERNEL-1; fi
fi

if runs BRIDGE-S1-THEOREM-1; then
  if python3 -I - <<'PY'
from pathlib import Path
import re, sys

problems = []
proof = Path("proof/Proof.lean").read_text(encoding="utf-8")
if not re.search(r"^theorem svc_10_2_holds\b", proof, re.M):
    problems.append("proof/Proof.lean does not declare theorem svc_10_2_holds")
if "conveyor_proof_core.board.decide_move" not in proof:
    problems.append("proof/Proof.lean has no #check/refinement link to the extracted decide_move")
for token in ("sorry", "native_decide", "axiom "):
    if re.search(rf"(?<![-A-Za-z0-9_.]){re.escape(token.strip())}(?![A-Za-z0-9_.])", proof):
        problems.append(f"proof/Proof.lean contains `{token.strip()}`")
verifier = Path("proof/scripts/verify-slice.sh")
if not verifier.is_file() or not verifier.stat().st_mode & 0o111:
    problems.append("proof/scripts/verify-slice.sh is missing or not executable")
workflow = Path(".github/workflows/proof.yml").read_text(encoding="utf-8")
if "bash proof/scripts/verify-slice.sh svc_10_2_holds" not in workflow:
    problems.append("proof.yml does not run verify-slice.sh svc_10_2_holds")
for p in problems:
    print(f"FAIL: {p}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then ok BRIDGE-S1-THEOREM-1; else bad BRIDGE-S1-THEOREM-1; fi
fi

if runs BRIDGE-S1-CONTROLS-1; then
  if python3 -I - <<'PY'
from pathlib import Path
import sys

problems = []
mutation = Path("proof/scripts/mutation-check.sh").read_text(encoding="utf-8")
for needle in ("board.rs", "decide_move", "Domain.Board", "refusedStatus"):
    if needle not in mutation:
        problems.append(f"mutation-check.sh lacks the `{needle}` control")
negative = Path("proof/scripts/negative-control.sh").read_text(encoding="utf-8")
if "decide_move" not in negative:
    problems.append("negative-control.sh lacks the decide_move rename control")
workflow = Path(".github/workflows/proof.yml").read_text(encoding="utf-8")
if "bash proof/scripts/mutation-check.sh" not in workflow:
    problems.append("proof.yml does not run mutation-check.sh")
if "bash proof/scripts/negative-control.sh" not in workflow:
    problems.append("proof.yml does not run negative-control.sh")
for p in problems:
    print(f"FAIL: {p}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then ok BRIDGE-S1-CONTROLS-1; else bad BRIDGE-S1-CONTROLS-1; fi
fi

if runs BRIDGE-S1-CERT-1; then
  if python3 -I scripts/proof/tests/test_certificate.py >/dev/null 2>&1 \
    && python3 -I scripts/proof/certificate.py --check >/dev/null 2>&1; then
    ok BRIDGE-S1-CERT-1
  else
    bad BRIDGE-S1-CERT-1
  fi
fi

if runs PBCERT-1; then
  if python3 -I proof/tests/test_verifier_controls.py PBCert1AxiomReplay >/dev/null; then
    ok PBCERT-1
  else
    bad PBCERT-1
  fi
fi

if runs PBCERT-2; then
  if python3 -I proof/tests/test_verifier_controls.py PBCert2ProofBinding >/dev/null; then
    ok PBCERT-2
  else
    bad PBCERT-2
  fi
fi

if runs PBCERT-3; then
  if python3 -I proof/tests/test_verifier_controls.py PBCert3OneVerifier >/dev/null; then
    ok PBCERT-3
  else
    bad PBCERT-3
  fi
fi

if runs BRIDGE-BINDINGS-1; then
  if python3 -I - <<'PY'
from pathlib import Path
import json, sys

problems = []
contracts = json.loads(Path("proof/contracts/contracts.json").read_text(encoding="utf-8"))
total = len(contracts.get("contracts", [])) + len(contracts.get("gaps", []))
if total != 57:
    problems.append(f"expected 57 scenarios across contracts and gaps, found {total}")
ids = {c["verify"] for c in contracts.get("contracts", [])} | {g["verify"] for g in contracts.get("gaps", [])}
if len(ids) != 57:
    problems.append(f"expected 57 distinct @verify ids, found {len(ids)}")
for gap in contracts.get("gaps", []):
    if not str(gap.get("reason", "")).startswith("no binding for "):
        problems.append(f"{gap.get('verify')}: gap reason is not named: {gap.get('reason')!r}")
for contract in contracts.get("contracts", []):
    actions = contract.get("actions") or [contract.get("action")]
    if not all(isinstance(a, str) and a for a in actions):
        problems.append(f"{contract.get('verify')}: empty action")
    if contract.get("action") != actions[0]:
        problems.append(f"{contract.get('verify')}: action is not actions[0]")
    if not contract.get("given") or not contract.get("then"):
        problems.append(f"{contract.get('verify')}: missing given/then clauses")
services = {c.get("service") for c in contracts.get("contracts", [])} | {g.get("service") for g in contracts.get("gaps", [])}
if len(services) != 14:
    problems.append(f"expected 14 AS services in contracts/gaps, found {len(services)}")
lean = Path("proof/lean/Conveyor/Scenarios.lean").read_text(encoding="utf-8")
for contract in contracts.get("contracts", []):
    ident = "".join(ch if ch.isalnum() else "_" for ch in contract["verify"])
    if f"def {ident} : Scenario :=" not in lean:
        problems.append(f"Scenarios.lean is missing def {ident}")
bindings = {p.name for p in Path("proof/bindings").glob("as-*.toml")}
if len(bindings) < 14:
    problems.append(f"expected at least 14 binding files (one per AS service), found {len(bindings)}")
for p in problems:
    print(f"FAIL: {p}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then ok BRIDGE-BINDINGS-1; else bad BRIDGE-BINDINGS-1; fi
fi

if runs BRIDGE-CLASS-1; then
  if python3 -I scripts/proof/tests/test_bridge_report.py >/dev/null 2>&1 \
    && python3 -I scripts/proof/bridge-report.py --check >/dev/null 2>&1; then
    ok BRIDGE-CLASS-1
  else
    bad BRIDGE-CLASS-1
  fi
fi

if runs BRIDGE-CLASS-2; then
  if python3 -I - <<'PY'
from pathlib import Path
import json, re, sys

problems = []
evidence = json.loads(Path("proof/classification/evidence.json").read_text(encoding="utf-8"))
contradicted = evidence.get("contradicted", {})
if len(contradicted) != 1:
    problems.append(f"expected 1 contradicted evidence row (svc-31.2 after #2718 fixed 11), found {len(contradicted)}")
runner = Path("proof/audit/witnesses/proof_bridge.py")
if not runner.is_file():
    problems.append("executable witness runner proof/audit/witnesses/proof_bridge.py is missing")
else:
    text = runner.read_text(encoding="utf-8")
    tests_file = Path("crates/actions/tests/proof_bridge_witnesses.rs")
    if not tests_file.is_file():
        problems.append("crates/actions/tests/proof_bridge_witnesses.rs is missing")
    else:
        tests_text = tests_file.read_text(encoding="utf-8")
        for verify in sorted(contradicted):
            command = contradicted[verify].get("command", "")
            if "proof/audit/witnesses/proof_bridge.py" not in command:
                problems.append(f"{verify}: contradicted command is not the executable witness runner: {command!r}")
            if not contradicted[verify].get("required") or not contradicted[verify].get("observed"):
                problems.append(f"{verify}: contradicted evidence lacks required/observed")
            if f'"{verify}": "' not in text:
                problems.append(f"{verify}: witness runner has no test mapping")
        for m in re.finditer(r'"svc-[0-9.]+": "([a-z0-9_]+)"', text):
            test_fn = m.group(1)
            if f"fn {test_fn}(" not in tests_text:
                problems.append(f"witness test `{test_fn}` is missing from the Rust test file")
static_witnesses = sorted(p.name for p in Path("proof/audit/witnesses").glob("svc-*.py"))
if static_witnesses:
    problems.append(f"static source-regex contradicted witnesses remain: {static_witnesses}")
for p in problems:
    print(f"FAIL: {p}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then ok BRIDGE-CLASS-2; else bad BRIDGE-CLASS-2; fi
fi

if runs BRIDGE-CLASS-3; then
  if python3 -I scripts/proof/absence.py --all >/dev/null 2>&1; then
    ok BRIDGE-CLASS-3
  else
    bad BRIDGE-CLASS-3
  fi
fi

if runs BRIDGE-CLASS-4; then
  if python3 -I - <<'PY'
from pathlib import Path
import json, sys

problems = []
classification = json.loads(Path("proof/classification.json").read_text(encoding="utf-8"))
verdicts = json.loads(Path("proof/audit/verdicts.json").read_text(encoding="utf-8"))
by_class = {row["verify"]: row["status"] for row in classification["scenarios"]}
audit = {row["verify"]: row["classification"] for row in verdicts["verdicts"]}
if set(by_class) != set(audit):
    problems.append(f"id sets differ: only pipeline={sorted(set(by_class)-set(audit))} only audit={sorted(set(audit)-set(by_class))}")
status_map = {"proven": "proved", "extraction-wall": "extraction-wall", "unimplemented": "unimplemented", "contradicted": "contradicted"}
for verify in sorted(set(by_class) & set(audit)):
    expected = status_map.get(audit[verify], audit[verify])
    if by_class[verify] != expected:
        problems.append(f"{verify}: pipeline {by_class[verify]!r} != audit {audit[verify]!r}")
for p in problems:
    print(f"FAIL: {p}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then ok BRIDGE-CLASS-4; else bad BRIDGE-CLASS-4; fi
fi

exit "$fail"
