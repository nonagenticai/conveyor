#!/usr/bin/env bash
# Acceptance harness for proof bridge S4 (#2912): declared links, generated rules, the
# non-Rust consumer and the approvals decision kernel.
#
# @verify=BRIDGE-LINKS-1 — extraction items come from proof/links descriptors; absent item is named
# @verify=BRIDGE-RULES-1 — one total decision table compiles to Lean and the Python runtime
# @verify=BRIDGE-RULES-2 — verify_route is emitted from the generated rules table and certified
# @verify=BRIDGE-KERNEL-2 — decide_separation moves to proof-core, svc-08.2 is proved and certified
# @verify=BRIDGE-CLASS-5 — the classification shows svc-08.2 proved and the new links bound
#
# No network, no compile: the stateful extraction, lake build and verifier runs are proof.yml's
# job. This harness runs the committed artefacts, the offline controls and the certificate checker.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
runs() { [ -z "$only" ] && return 0; [ "$1" = "$only" ]; }

# ── BRIDGE-LINKS-1 ──────────────────────────────────────────────────────────────────────────
if runs BRIDGE-LINKS-1; then
  if python3 -I - <<'PY'
import subprocess, sys, tempfile
from pathlib import Path

problems = []

# Every committed descriptor validates against its declared source.
check = subprocess.run(["python3", "-I", "scripts/proof/links.py", "--check"],
                       capture_output=True, text=True)
if check.returncode != 0:
    problems.append("links.py --check failed: " + (check.stderr or check.stdout).strip())

# extract.sh drives Charon from links.py and keeps no hand-edited item list.
extract = Path("proof/scripts/extract.sh").read_text(encoding="utf-8")
if "links.py" not in extract or "--start-from" not in extract:
    problems.append("extract.sh does not build its start-from list from links.py")
for needle in ("add_items(", "Step::requires", "board::decide_move"):
    if needle in extract:
        problems.append(f"extract.sh still hardcodes `{needle}`")
if "skipping its --start-from" in extract:
    problems.append("extract.sh still skips absent items instead of failing")

# An absent item in a descriptor is a named error naming descriptor, item and source.
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    (root / "proof/links").mkdir(parents=True)
    (root / "crates/proof-core/src").mkdir(parents=True)
    (root / "crates/proof-core/src/lib.rs").write_text("pub fn present() {}\n", encoding="utf-8")
    (root / "proof/links/bad.toml").write_text(
        'schema = "conveyor-extraction-link/v1"\n'
        'kind = "legacy"\n'
        'source = "crates/proof-core/src/lib.rs"\n'
        'items = ["conveyor_proof_core::renamed"]\n',
        encoding="utf-8",
    )
    bad_run = subprocess.run(
        ["python3", "-I", "scripts/proof/links.py", "--root", str(root), "--check"],
        capture_output=True, text=True,
    )
    output = (bad_run.stderr or "") + (bad_run.stdout or "")
    if bad_run.returncode == 0:
        problems.append("a descriptor naming an absent item passed links.py --check")
    for needle in ("bad.toml", "conveyor_proof_core::renamed", "is absent from",
                   "crates/proof-core/src/lib.rs"):
        if needle not in output:
            problems.append(f"absent-item error does not name `{needle}`: {output.strip()!r}")

for p in problems:
    print(f"FAIL: {p}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then ok BRIDGE-LINKS-1; else bad BRIDGE-LINKS-1; fi
fi

# ── BRIDGE-RULES-1 ──────────────────────────────────────────────────────────────────────────
if runs BRIDGE-RULES-1; then
  if python3 -I - <<'PY'
import importlib.util, json, shutil, subprocess, sys, tempfile, tomllib
from pathlib import Path

sys.path.insert(0, "scripts/proof")
import rules_runtime  # noqa: E402

problems = []

for rel in ("proof/rules/verify_route.toml", "proof/rules/verify_route.json",
            "proof/rules/verify_route.vectors.json",
            "proof/lean/Conveyor/Rules/VerifyRoute.lean",
            "scripts/ci/verify_route_rules.py"):
    if not Path(rel).is_file():
        problems.append(f"generated artefact is missing: {rel}")

# The runtime JSON, vectors and generated Python decide agree on every combination.
errors = rules_runtime.check("verify_route", Path("."))
problems.extend(f"rules_runtime: {e}" for e in errors)

# The declared TOML table and the canonical runtime JSON are the same table.
table = tomllib.loads(Path("proof/rules/verify_route.toml").read_text(encoding="utf-8"))
runtime = json.loads(Path("proof/rules/verify_route.json").read_text(encoding="utf-8"))
inputs = []
for name in sorted(table.get("inputs", {})):
    spec = table["inputs"][name]
    row = {"name": name, "kind": spec.get("kind")}
    if spec.get("kind") == "enum":
        row["values"] = list(spec.get("values", []))
    inputs.append(row)
expected = {
    "schema": rules_runtime.RUNTIME_SCHEMA,
    "name": table.get("name"),
    "inputs": inputs,
    "outcomes": list(table.get("outcomes", {}).get("values", [])),
    "default": table.get("default"),
    "rules": [{"when": dict(r.get("when", {})), "outcome": r.get("outcome")}
              for r in table.get("rule", [])],
}
if runtime != expected:
    problems.append("proof/rules/verify_route.toml and verify_route.json disagree")

# Drift control: a tampered generated module or vector is refused.
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    for rel in ("proof/rules/verify_route.json", "proof/rules/verify_route.vectors.json",
                "scripts/ci/verify_route_rules.py"):
        dst = root / rel
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(rel, dst)
    module = root / "scripts/ci/verify_route_rules.py"
    module.write_text(module.read_text(encoding="utf-8").replace("RefusedInline", "Produced", 1),
                      encoding="utf-8")
    if not rules_runtime.check("verify_route", root):
        problems.append("tampered generated Python module was not refused")
    shutil.copyfile("scripts/ci/verify_route_rules.py", module)
    vectors = root / "proof/rules/verify_route.vectors.json"
    doc = json.loads(vectors.read_text(encoding="utf-8"))
    doc["vectors"][0]["outcome"] = "Produced"
    vectors.write_text(json.dumps(doc), encoding="utf-8")
    if not rules_runtime.check("verify_route", root):
        problems.append("tampered vectors file was not refused")

for p in problems:
    print(f"FAIL: {p}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then ok BRIDGE-RULES-1; else bad BRIDGE-RULES-1; fi
fi

# ── BRIDGE-RULES-2 ──────────────────────────────────────────────────────────────────────────
if runs BRIDGE-RULES-2; then
  if bash scripts/ci/tests/acceptance_routes.sh >/tmp/proof_rules_routes.$$ 2>&1; then
    routes_ok=1
  else
    routes_ok=0
    tail -20 /tmp/proof_rules_routes.$$
  fi
  rm -f /tmp/proof_rules_routes.$$
  if [ "${routes_ok:-0}" -eq 1 ] && python3 -I - <<'PY'
import re, sys
from pathlib import Path

problems = []
source = Path("scripts/ci/issue_contract.py").read_text(encoding="utf-8")
if "verify_route_rules" not in source:
    problems.append("issue_contract.py does not import the generated verify_route_rules module")
# The hand-written decision chain is gone: the old branch-level returns must not remain.
chain = source.split("def verify_route(", 1)[-1].split("\ndef ", 1)[0]
for needle in ("if PRODUCED_RE.match(cmd)", "if HARNESS_RE.match(cmd)",
               "if CARGO_TEST_RE.match(cmd)", "if SCRIPT_RE.match(cmd)"):
    if needle in chain:
        problems.append(f"verify_route still carries the hand-written branch `{needle}`")
if re.search(r"\bimport\s+json\b|open\s*\(", chain):
    problems.append("verify_route performs file I/O (the parser module is pure)")
module = Path("scripts/ci/verify_route_rules.py").read_text(encoding="utf-8")
if "def decide(" not in module or "TABLE =" not in module:
    problems.append("scripts/ci/verify_route_rules.py is not the generated table module")
for p in problems:
    print(f"FAIL: {p}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then
    if python3 -I scripts/proof/certificate.py --certificate proof/certificates/verify_route.json --check >/dev/null 2>&1; then
      ok BRIDGE-RULES-2
    else
      python3 -I scripts/proof/certificate.py --certificate proof/certificates/verify_route.json --check || true
      bad BRIDGE-RULES-2
    fi
  else
    bad BRIDGE-RULES-2
  fi
fi

# ── BRIDGE-KERNEL-2 ─────────────────────────────────────────────────────────────────────────
if runs BRIDGE-KERNEL-2; then
  if python3 -I - <<'PY'
import sys
from pathlib import Path

problems = []
kernel = Path("crates/proof-core/src/approval.rs")
if not kernel.is_file():
    problems.append("crates/proof-core/src/approval.rs is missing")
else:
    text = kernel.read_text(encoding="utf-8")
    for needle in ("pub enum Separation", "pub fn decide_separation",
                   "ImplementerCannotDecide", "RequesterCannotDecide"):
        if needle not in text:
            problems.append(f"approval kernel is missing `{needle}`")
store = Path("crates/store/src/approval.rs").read_text(encoding="utf-8")
body = store.split("pub async fn record_decision_tx", 1)[-1].split("\npub async fn", 1)[0]
if "decide_separation(" not in body:
    problems.append("record_decision_tx does not call decide_separation")
if body.count("decide_separation(") != 1:
    problems.append("record_decision_tx calls decide_separation more than once")
for needle in ("!sole_holder_waiver", "ApprovalError::RequesterCannotDecide"):
    if needle == "!sole_holder_waiver" and needle in body:
        problems.append("record_decision_tx still carries the inline waiver condition")
proof = Path("proof/Proof.lean").read_text(encoding="utf-8")
if "conveyor_proof_core.approval.decide_separation" not in proof:
    problems.append("Proof.lean has no link to the extracted decide_separation")
if "theorem svc_08_2_holds" not in proof:
    problems.append("Proof.lean does not declare theorem svc_08_2_holds")
contracts = Path("crates/spec-ir/src/contracts.rs").read_text(encoding="utf-8")
if "approval_acceptance" not in contracts:
    problems.append("contracts.rs does not lower svc-08.2 to the Approval theory")
for p in problems:
    print(f"FAIL: {p}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then
    if python3 -I scripts/proof/certificate.py --certificate proof/certificates/svc-08.2.json --check >/dev/null 2>&1 \
      && bash scripts/ci/tests/proof_bridge.sh BRIDGE-S1-CERT-1 >/dev/null 2>&1; then
      ok BRIDGE-KERNEL-2
    else
      python3 -I scripts/proof/certificate.py --certificate proof/certificates/svc-08.2.json --check || true
      bash scripts/ci/tests/proof_bridge.sh BRIDGE-S1-CERT-1 || true
      bad BRIDGE-KERNEL-2
    fi
  else
    bad BRIDGE-KERNEL-2
  fi
fi

# ── BRIDGE-CLASS-5 ──────────────────────────────────────────────────────────────────────────
if runs BRIDGE-CLASS-5; then
  if python3 -I - <<'PY'
import json, sys
from pathlib import Path

problems = []
classification = json.loads(Path("proof/classification.json").read_text(encoding="utf-8"))
row = next((r for r in classification["scenarios"] if r.get("verify") == "svc-08.2"), None)
if row is None:
    problems.append("classification has no svc-08.2 row")
elif row.get("status") != "proved":
    problems.append(f"svc-08.2 classification is {row.get('status')!r}, not 'proved'")
verdicts = json.loads(Path("proof/audit/verdicts.json").read_text(encoding="utf-8"))
vrow = next((r for r in verdicts["verdicts"] if r.get("verify") == "svc-08.2"), None)
if vrow is None or vrow.get("classification") != "proven" or not vrow.get("theorem"):
    problems.append("audit verdict for svc-08.2 is not proven with a theorem")
if not Path("proof/links/svc-08.2.toml").is_file():
    problems.append("proof/links/svc-08.2.toml is missing")
for p in problems:
    print(f"FAIL: {p}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
  then
    if python3 -I scripts/proof/bridge-report.py --check >/dev/null 2>&1 \
      && bash scripts/ci/tests/proof_bridge.sh >/dev/null 2>&1; then
      ok BRIDGE-CLASS-5
    else
      python3 -I scripts/proof/bridge-report.py --check || true
      bash scripts/ci/tests/proof_bridge.sh || true
      bad BRIDGE-CLASS-5
    fi
  else
    bad BRIDGE-CLASS-5
  fi
fi

exit "$fail"
