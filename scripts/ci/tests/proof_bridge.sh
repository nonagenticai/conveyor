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
# @verify=PBC-1 — every mis-bound extraction-wall row binds the implementing action
# @verify=PBC-2 — AS-33 is extraction-wall over the implemented sales actions and named tests
# @verify=PBC-3 — classification labels are derived from executed evidence
# @verify=PBC-4 — absence probes are derived from the contract and name the real surface
# @verify=PBC-5 — AS-40 binds the page-spec publication surface (site.publish_page)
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
for theorem in ("svc_10_2_holds", "svc_08_2_holds", "verify_route_holds"):
    if theorem not in workflow:
        problems.append(f"proof.yml does not run verify-slice.sh {theorem}")
if "bash proof/scripts/verify-slice.sh" not in workflow:
    problems.append("proof.yml does not invoke verify-slice.sh")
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
corpus = json.loads(Path("proof/audit/corpus.json").read_text(encoding="utf-8"))
expected_total = int(corpus.get("scenario_count", 0))
if not expected_total:
    problems.append("corpus.json has no scenario_count")
total = len(contracts.get("contracts", [])) + len(contracts.get("gaps", []))
if total != expected_total:
    problems.append(f"expected {expected_total} scenarios across contracts and gaps, found {total}")
ids = {c["verify"] for c in contracts.get("contracts", [])} | {g["verify"] for g in contracts.get("gaps", [])}
if len(ids) != expected_total:
    problems.append(f"expected {expected_total} distinct @verify ids, found {len(ids)}")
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
expected_services = {row.get("service") for row in corpus.get("scenarios", [])}
if services != expected_services:
    problems.append(
        f"expected {len(expected_services)} AS services in contracts/gaps, found {len(services)} "
        f"(missing={sorted(expected_services - services)}, extra={sorted(services - expected_services)})"
    )
lean = Path("proof/lean/Conveyor/Scenarios.lean").read_text(encoding="utf-8")
for contract in contracts.get("contracts", []):
    ident = "".join(ch if ch.isalnum() else "_" for ch in contract["verify"])
    if f"def {ident} : Scenario :=" not in lean:
        problems.append(f"Scenarios.lean is missing def {ident}")
bindings = {p.name for p in Path("proof/bindings").glob("as-*.toml")}
expected_bindings = int(corpus.get("source_count", 0))
if len(bindings) < expected_bindings:
    problems.append(
        f"expected at least {expected_bindings} binding files (one per AS service), found {len(bindings)}"
    )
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
verdicts = json.loads(Path("proof/audit/verdicts.json").read_text(encoding="utf-8"))
contradicted = evidence.get("contradicted", {})
expected_contradicted = int((verdicts.get("counts") or {}).get("contradicted", 0))
if len(contradicted) != expected_contradicted:
    problems.append(
        f"expected {expected_contradicted} contradicted evidence rows (matching verdicts.json), found {len(contradicted)}"
    )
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
contracts_doc = json.loads(Path("proof/contracts/contracts.json").read_text(encoding="utf-8"))
gaps = {g["verify"] for g in contracts_doc.get("gaps", [])}
by_class = {row["verify"]: row["status"] for row in classification["scenarios"]}
audit = {row["verify"]: row["classification"] for row in verdicts["verdicts"]}
if set(by_class) != set(audit):
    problems.append(f"id sets differ: only pipeline={sorted(set(by_class)-set(audit))} only audit={sorted(set(audit)-set(by_class))}")
# A contracts gap has no compiled contract, so the pipeline labels it unformalised while the
# audit still classes the implemented acceptance criterion; only gaps may carry that pipeline status.
unformalised = {verify for verify, status in by_class.items() if status == "unformalised"}
if unformalised != gaps:
    problems.append(
        f"pipeline unformalised {sorted(unformalised)} != contracts gaps {sorted(gaps)}"
    )
status_map = {"proven": "proved", "extraction-wall": "extraction-wall", "unimplemented": "unimplemented", "contradicted": "contradicted"}
for verify in sorted(set(by_class) & set(audit)):
    if verify in gaps:
        continue
    expected = status_map.get(audit[verify], audit[verify])
    if by_class[verify] != expected:
        problems.append(f"{verify}: pipeline {by_class[verify]!r} != audit {audit[verify]!r}")
for p in problems:
    print(f"FAIL: {p}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then ok BRIDGE-CLASS-4; else bad BRIDGE-CLASS-4; fi
fi

if runs PBC-1; then
  if python3 -I - <<'PY'
from pathlib import Path
import json, re, sys

problems = []
root = Path(".")
contracts_doc = json.loads((root / "proof/contracts/contracts.json").read_text(encoding="utf-8"))
contracts = {c["verify"]: c for c in contracts_doc["contracts"]}
actions = set(json.loads((root / "docs/design/data/actions.json").read_text(encoding="utf-8"))["actions"])
evidence = json.loads((root / "proof/classification/evidence.json").read_text(encoding="utf-8"))
classification = {s["verify"]: s for s in json.loads((root / "proof/classification.json").read_text(encoding="utf-8"))["scenarios"]}

lib = (root / "crates/proof-core/src/lib.rs").read_text(encoding="utf-8")
role_impl = re.search(r"impl Role \{.*?fn as_str.*?\{(.*?)\n    \}", lib, re.S)
scope_impl = re.search(r"impl Scope \{.*?fn as_str.*?\{(.*?)\n    \}", lib, re.S)
roles = set(re.findall(r'=> "([a-z_]+)"', role_impl.group(1) if role_impl else ""))
scopes = set(re.findall(r'=> "([a-z]+:[a-z]+)"', scope_impl.group(1) if scope_impl else ""))
if not roles or not scopes:
    problems.append("could not read the compiled Role/Scope vocabulary from crates/proof-core/src/lib.rs")
for verify, contract in contracts.items():
    for clause in contract.get("given", []):
        args = clause.get("args", {}) or {}
        if "role" in args and str(args["role"]) not in roles:
            problems.append(f"{verify}: role {args['role']!r} is outside the compiled Role vocabulary")
        if "scope" in args and str(args["scope"]) not in scopes:
            problems.append(f"{verify}: scope {args['scope']!r} is outside the compiled Scope vocabulary")

def action_of(v):
    return contracts[v].get("action")

checks = [
    ("svc-14.4", action_of("svc-14.4") == "meetings.close_item", "meetings.close_item records via='meeting' decisions and recomputes arithmetic"),
    ("svc-16.1", [t for t in contracts["svc-16.1"]["then"] if t["name"] == "response_contains"][0]["args"].get("action") == "positions.chart", "svc-16.1 clause names positions.chart"),
    ("svc-43.2", action_of("svc-43.2") == "approvals.decide", "svc-43.2 binds approvals.decide"),
    ("svc-43.3", action_of("svc-43.3") == "projects.execute" and "projects:write" in (root / "crates/actions/src/board/projects.rs").read_text(encoding="utf-8"), "svc-43.3 binds projects.execute and its scope"),
    ("svc-43.4", "mcp middleware" in str(evidence["extraction_wall"].get("svc-43.4", {}).get("next_leaf", "")).lower(), "svc-43.4 evidence names the /mcp middleware before projects.execute"),
    ("svc-43.1", [g for g in contracts["svc-43.1"]["given"] if g["name"] == "authorised_seat"][0]["args"].get("scope") == "projects:write" and "mcp/tasks.rs" in str(evidence["extraction_wall"].get("svc-43.1", {}).get("next_leaf", "")), "svc-43.1 scope is projects:write and task updates cite mcp/tasks.rs"),
    ("svc-01.4", [t["args"].get("items") for t in contracts["svc-01.4"]["then"] if t["name"] == "response_contains"] == [["programmes", "items"]] and any(t["name"] == "identity_carried" and t["args"].get("field") == "id" for t in contracts["svc-01.4"]["then"]) and "solo_project" not in json.dumps(contracts["svc-01.4"]["then"]) and "pinned_id" not in json.dumps(contracts["svc-01.4"]["then"]), "svc-01.4 clauses name the real items/project id fields"),
    ("svc-08.1", "charter_asset_id" in json.dumps(contracts["svc-08.1"]) and "charter_artifact" not in json.dumps(contracts["svc-08.1"]) and "job_binding" in json.dumps(contracts["svc-08.1"]), "svc-08.1 names charter_asset_id and the PM job binding"),
    ("svc-08.2", "approval_decision" in json.dumps(contracts["svc-08.2"]) and '"status": "409"' in json.dumps(contracts["svc-08.2"], indent=2), "svc-08.2 counts approval_decision rows and refuses 409"),
    ("svc-31.4", action_of("svc-31.4") == "messages.send", "svc-31.4 binds the real outbound surface messages.send"),
    ("svc-12.4", action_of("svc-12.4") == "ops.k8s_scale", "svc-12.4 binds the destructive action ops.k8s_scale (last named gap closed)"),
    ("svc-41.4", classification["svc-41.4"]["status"] == "spec-mismatch" and "contract_sha256" in evidence.get("spec_mismatch", {}).get("svc-41.4", {}), "svc-41.4 is reclassified spec-mismatch with the contract digest"),
]
for verify, ok, what in checks:
    if not ok:
        problems.append(f"{verify}: {what} unmet")
for verify in ("svc-14.4", "svc-16.1", "svc-43.2", "svc-43.3", "svc-43.4", "svc-43.1", "svc-01.4", "svc-08.1"):
    if verify not in evidence.get("extraction_wall", {}):
        problems.append(f"{verify}: no extraction-wall evidence after rebinding")
for action in ("meetings.close_item", "positions.chart", "approvals.decide", "projects.execute", "messages.send", "site.publish_page"):
    if action not in actions:
        problems.append(f"bound action {action} is absent from actions.json")
for p in problems:
    print(f"FAIL: {p}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then ok PBC-1; else bad PBC-1; fi
fi

if runs PBC-2; then
  if python3 -I - <<'PY'
from pathlib import Path
import json, re, sys

root = Path(".")
problems = []
evidence = json.loads((root / "proof/classification/evidence.json").read_text(encoding="utf-8"))
classification = {s["verify"]: s for s in json.loads((root / "proof/classification.json").read_text(encoding="utf-8"))["scenarios"]}
verdicts = {r["verify"]: r for r in json.loads((root / "proof/audit/verdicts.json").read_text(encoding="utf-8"))["verdicts"]}
conformance = {r["verify"]: r for r in json.loads((root / "proof/audit/conformance.json").read_text(encoding="utf-8"))["scenarios"]}
m3 = (root / "crates/actions/tests/m3.rs").read_text(encoding="utf-8")
runs = (root / "crates/actions/src/process/runs.rs").read_text(encoding="utf-8")
sales_tests = (root / "crates/actions/tests/sales_lead_order.rs").read_text(encoding="utf-8")

# #2911 audited main, where the AS-33 sales.* family was absent. This branch (#2719) implements
# sales.advance and sales.approve, so the merged truth is extraction-wall over the named tests.
stale = ("accepts 404 as success", "#[ignore] placeholder", "ignores 404")
required_tests = ("a_qualified_lead_advances_to_an_order", "an_unqualified_lead_cannot_reach_the_order_step",
                  "a_job_cannot_approve_its_own_sale", "a_missing_sales_procedure_fails_closed")
for verify in ("svc-33.1", "svc-33.2", "svc-33.3", "svc-33.4"):
    entry = evidence.get("extraction_wall", {}).get(verify)
    if not isinstance(entry, dict) or not entry.get("blocker") or not entry.get("next_leaf"):
        problems.append(f"{verify}: no extraction-wall evidence with blocker and next_leaf")
    if verify in evidence.get("unimplemented", {}):
        problems.append(f"{verify}: still declared unimplemented")
    if classification[verify]["status"] != "extraction-wall":
        problems.append(f"{verify}: classification is {classification[verify]['status']!r}, not extraction-wall")
    if verdicts[verify]["classification"] != "extraction-wall" or conformance[verify]["kind"] != "extraction-wall":
        problems.append(f"{verify}: audit classification is not extraction-wall")
    if verdicts[verify]["summary"] != conformance[verify]["reason"]:
        problems.append(f"{verify}: verdict summary differs from conformance reason")
    for phrase in stale:
        if phrase in json.dumps(verdicts[verify]):
            problems.append(f"{verify}: verdict still carries stale claim {phrase!r}")
for fn in required_tests:
    if not re.search(rf"async fn {fn}\(", sales_tests):
        problems.append(f"sales_lead_order.rs lacks fn {fn}")

for fn in ("m3_sales_procedure_run", "m3_sales_gate_refusal", "m3_sales_procedure_runs_to_gate", "m3_sales_ungated_transition_refused"):
    match = re.search(rf"async fn {fn}\(", m3)
    if not match:
        problems.append(f"m3.rs lacks fn {fn}")
        continue
    before = m3[max(0, match.start() - 200):match.start()]
    if "#[ignore" in before:
        problems.append(f"{fn} is ignored")
run = re.search(r"async fn m3_sales_procedure_run\(.*?\n\}", m3, re.S)
if not run or "assert_eq!(status, 201" not in run.group(0):
    problems.append("m3_sales_procedure_run does not assert 201")
gate = re.search(r"async fn m3_sales_gate_refusal\(.*?\n\}", m3, re.S)
if not gate or "assert_eq!(status, 412" not in gate.group(0):
    problems.append("m3_sales_gate_refusal does not assert 412")
if "crm_lead.READY" not in m3:
    problems.append("m3.rs does not publish/use crm_lead.READY")
if "process.not_published" not in runs:
    problems.append("runs.rs has no process.not_published refusal")
for p in problems:
    print(f"FAIL: {p}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then ok PBC-2; else bad PBC-2; fi
fi

if runs PBC-3; then
  if python3 -I scripts/proof/tests/test_bridge_report.py >/dev/null 2>&1 \
    && python3 -I scripts/proof/bridge-report.py --check >/dev/null 2>&1; then
    ok PBC-3
  else
    bad PBC-3
  fi
fi

if runs PBC-4; then
  if python3 -I - <<'PY'
from pathlib import Path
import importlib.util, json, subprocess, sys

root = Path(".")
problems = []
contracts_doc = json.loads((root / "proof/contracts/contracts.json").read_text(encoding="utf-8"))
by_id = {c["verify"]: c for c in contracts_doc["contracts"]}
classification = json.loads((root / "proof/classification.json").read_text(encoding="utf-8"))
text = (root / "scripts/proof/absence.py").read_text(encoding="utf-8")
for stale in ("PublishStartIn", "PublishStatusOut", "campaign.outbound_step", "crates/actions/src/publish.rs", "ARCH_ACTION", "publish_checks", "contract_metadata_check"):
    if stale in text:
        problems.append(f"absence.py still hardcodes {stale!r}")
if 'name = ' not in text or "handler_source" not in text:
    problems.append("absence.py does not derive handlers from the action registry/source")
if by_id["svc-40.1"]["action"] != "site.publish_page":
    problems.append("svc-40.1 action is not site.publish_page")
if by_id["svc-31.4"]["action"] != "messages.send":
    problems.append("svc-31.4 action is not messages.send")
if by_id["svc-06.3"]["action"] != "architecture.contracts_request":
    problems.append("svc-06.3 action is not architecture.contracts_request")

def run(*args):
    return subprocess.run(["python3", "-I", "scripts/proof/absence.py", *args], cwd=root, capture_output=True, text=True)

# #2911 ran on main, where AS-06.3's metadata validation and AS-31.4's outbound consent gate
# were absent; this branch (#2719) implements both, so the contract-derived probes report
# PRESENT/STALE (rc 1) and the classification must be re-audited.
r = run("svc-06.3")
if r.returncode != 1 or not r.stdout.startswith("PRESENT/STALE svc-06.3") or not all(f in r.stdout for f in ("purpose", "scope", "review_date")):
    problems.append(f"svc-06.3 probe is not contract-derived PRESENT/STALE: rc={r.returncode} {r.stdout.strip()}")
r = run("svc-31.4")
if r.returncode != 1 or not r.stdout.startswith("PRESENT/STALE svc-31.4") or "messages.send" not in r.stdout or "consent" not in r.stdout:
    problems.append(f"svc-31.4 probe is not contract-derived PRESENT/STALE: rc={r.returncode} {r.stdout.strip()}")
r = run("svc-40.1")
if r.returncode != 1 or not r.stdout.startswith("PRESENT/STALE svc-40.1") or "site.publish_page" not in r.stdout or "publish.start" in r.stdout or "PublishStartIn" in r.stdout:
    problems.append(f"svc-40.1 probe is not contract-derived PRESENT/STALE: rc={r.returncode} {r.stdout.strip()}")
r = run("--all")
if r.returncode != 0:
    problems.append(f"absence.py --all exited {r.returncode}: {(r.stdout + r.stderr).strip()[:300]}")
expected = sorted(s["verify"] for s in classification["scenarios"] if s["status"] == "unimplemented")
spec = importlib.util.spec_from_file_location("proof_absence", root / "scripts/proof/absence.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
if module.probe_list() != expected:
    problems.append(f"probe list {module.probe_list()} != classification unimplemented {expected}")
for p in problems:
    print(f"FAIL: {p}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then ok PBC-4; else bad PBC-4; fi
fi

if runs PBC-5; then
  if python3 -I - <<'PY'
from pathlib import Path
import json, sys

root = Path(".")
problems = []
contracts_doc = json.loads((root / "proof/contracts/contracts.json").read_text(encoding="utf-8"))
by_id = {c["verify"]: c for c in contracts_doc["contracts"]}
actions = json.loads((root / "docs/design/data/actions.json").read_text(encoding="utf-8"))["actions"]
evidence = json.loads((root / "proof/classification/evidence.json").read_text(encoding="utf-8"))
verdicts = {r["verify"]: r for r in json.loads((root / "proof/audit/verdicts.json").read_text(encoding="utf-8"))["verdicts"]}
conformance = {r["verify"]: r for r in json.loads((root / "proof/audit/conformance.json").read_text(encoding="utf-8"))["scenarios"]}
classification = {s["verify"]: s for s in json.loads((root / "proof/classification.json").read_text(encoding="utf-8"))["scenarios"]}
binding = (root / "proof/bindings/as-40-publication.toml").read_text(encoding="utf-8")

if "site.publish_page" not in actions:
    problems.append("site.publish_page is not in actions.json")
for verify in ("svc-40.1", "svc-40.2", "svc-40.3", "svc-40.4"):
    if by_id[verify]["actions"] != ["site.publish_page"]:
        problems.append(f"{verify}: actions {by_id[verify]['actions']} != ['site.publish_page']")
    if verify in evidence.get("unimplemented", {}):
        problems.append(f"{verify}: still declared unimplemented")
    if verify in evidence.get("extraction_wall", {}):
        if "site/page_spec.rs" not in evidence["extraction_wall"][verify].get("next_leaf", ""):
            problems.append(f"{verify}: extraction-wall evidence does not cite site/page_spec.rs")
    else:
        problems.append(f"{verify}: no extraction-wall evidence")
    if verdicts[verify]["classification"] != "extraction-wall" or conformance[verify]["kind"] != "extraction-wall":
        problems.append(f"{verify}: audit classification is not extraction-wall")
    if classification[verify]["status"] != "extraction-wall" or classification[verify]["action"] != "site.publish_page":
        problems.append(f"{verify}: pipeline classification is not extraction-wall over site.publish_page")
if 'action = "publish.start"' in binding:
    problems.append("AS-40 binding still names publish.start")
if "publish.start" not in binding or "design-pack" not in binding:
    problems.append("AS-40 binding does not record that design-pack publish.start is no longer the AS-40 binding")
if "publish.start" not in actions:
    problems.append("design-pack publish.start was removed from the action registry instead of kept off AS-40")
for p in problems:
    print(f"FAIL: {p}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then ok PBC-5; else bad PBC-5; fi
fi

exit "$fail"
