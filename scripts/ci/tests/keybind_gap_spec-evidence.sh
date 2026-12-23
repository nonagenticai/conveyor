#!/usr/bin/env bash
# keybind_gap_spec-evidence.sh — verify-key gap unit #3418 (conveyor#3418).
#
# Binds every unbound closed-unit @verify key in the spec statements, architecture rework and
# evidence receipts area (#1994 #2104 #2221 #2227 #2235 #2240 #2241 #2244 #2565) to an executed,
# offline check in this harness (or an existing test/harness it runs or inspects). The strict
# owner ruling of 2026-12-22 forbids adding legacy tags to existing successor tests; this harness
# carries the literal tags itself and never edits a successor test.
#
# Offline and deterministic: no network, no gh, no database, no cargo compile, no Playwright.
# Historical PR/issue evidence that lives only on GitHub is captured in the keybind_gap_* fixture
# files beside this harness with its source and capture date.
#
# Usage: bash scripts/ci/tests/keybind_gap_spec-evidence.sh [KBR.SPECEVIDENCE.<issue>]
#        (no argument runs all nine parts)
#
# @verify=KBR.SPECEVIDENCE.1994
# @verify=KBR.SPECEVIDENCE.2104
# @verify=KBR.SPECEVIDENCE.2221
# @verify=KBR.SPECEVIDENCE.2227
# @verify=KBR.SPECEVIDENCE.2235
# @verify=KBR.SPECEVIDENCE.2240
# @verify=KBR.SPECEVIDENCE.2241
# @verify=KBR.SPECEVIDENCE.2244
# @verify=KBR.SPECEVIDENCE.2565
# @verify=SPEC.10.4.1
# @verify=M2.6
# @verify=M2.7
# @verify=SPEC.10.6.1
# @verify=RWG.1
# @verify=RCPT.1
# @verify=RCPT.2
# @verify=RCPT.3
# @verify=RCPT.4
# @verify=RCPT.5
# @verify=RWG2.1
# @verify=RWG2.2
# @verify=RWG2.3
# @verify=S13.PLAN.1
# @verify=S13.SPEC.1
# @verify=T12E.1
# @verify=T12E.2
# @verify=T12E.3
# @verify=seed-def-adm-phase-optional
# @verify=seed-def-adm-phase-present
# @verify=seed-def-embedded-parses
set -uo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
SELF="$SCRIPT_DIR/$(basename "$0")"
ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

only="${1:-}"
case "$only" in
  ""|KBR.SPECEVIDENCE.1994|KBR.SPECEVIDENCE.2104|KBR.SPECEVIDENCE.2221|KBR.SPECEVIDENCE.2227|KBR.SPECEVIDENCE.2235|KBR.SPECEVIDENCE.2240|KBR.SPECEVIDENCE.2241|KBR.SPECEVIDENCE.2244|KBR.SPECEVIDENCE.2565) ;;
  *) echo "keybind_gap_spec-evidence: unknown scenario: $only" >&2; exit 2 ;;
esac

fails=0
ok() { printf 'ok: %s %s\n' "$1" "$2"; }
bad() { fails=$((fails + 1)); printf 'FAIL: %s %s\n' "$1" "$2"; }

audit_all_emitted() {
  python3 scripts/ci/verify_id_audit.py "$SELF" --json 2>/dev/null | python3 -I -c '
import json, sys
data = json.load(sys.stdin)
bad = [(row["id"], row["class"]) for f in data["files"] for row in f["rows"] if row["class"] != "emitted"]
if bad:
    print("not emitted: " + ", ".join(f"{i}={c}" for i, c in bad), file=sys.stderr)
    sys.exit(1)
'
}

tags_present() {
  local missing=0 id
  for id in "$@"; do
    if ! grep -qF -- "# @verify=$id" "$SELF"; then
      echo "missing header tag: $id" >&2
      missing=1
    fi
  done
  return "$missing"
}

# ── #1994 standards: SPEC_V2 §10.4 names the two delivered analyse verbs ────────────────────

check_spec_10_4_1() {
  python3 -I - <<'PY'
import hashlib, importlib.util, re, subprocess, sys
from pathlib import Path
sys.dont_write_bytecode = True

# Executed production parser and measurements: build-v2-coverage reads SPEC_V2 §10.4, scans
# crates/actions for served actions, and verifies its committed coverage record against the tree.
for argv in (
    ["python3", "-I", "scripts/build-v2-coverage.py", "--self-test"],
    ["python3", "-I", "scripts/build-v2-coverage.py", "--check"],
    ["bash", "scripts/ci/tests/bpmn_model_language.sh"],
):
    completed = subprocess.run(argv, capture_output=True, text=True)
    assert completed.returncode == 0, (
        argv, completed.returncode, completed.stderr[-500:], completed.stdout[-500:])

spec_mod = importlib.util.spec_from_file_location(
    "build_v2_coverage", Path("scripts/build-v2-coverage.py"))
v2cov = importlib.util.module_from_spec(spec_mod)
sys.modules[spec_mod.name] = v2cov
spec_mod.loader.exec_module(v2cov)
spec = Path("docs/SPEC_V2.md").read_text()
section = v2cov.section(spec, "### 10.4 Action families", "### 10.5 UI additions")
rows = [cells for cells in v2cov.table_rows(section) if cells[0] == "analysis"]
assert len(rows) == 1, rows
cell = rows[0][1]
verbs = ["analyse.site", "analyse.app", "analyse.video", "analyse.brand",
         "analyse.content", "analyse.report", "analyse.assess", "analyse.extract_frames"]
names = v2cov.action_names()
requirements = v2cov.action_requirements(cell, set(names))
for verb in verbs:
    assert verb in cell, (verb, cell)
assert "analyse.inspect" in cell
assert "the last three arrived with the M5T delivery, #1725" in cell
for verb in verbs + ["analyse.inspect"]:
    assert ("action", verb) in requirements, (verb, requirements)
    assert verb in names, verb
verdict, evidence = v2cov.action_verdict(cell, names)
assert verdict == "exists", (verdict, evidence)

pin_src = Path("crates/actions/src/proof/programme.rs").read_text()
match = re.search(r'SPEC_V2_SHA256: &str = "([0-9a-f]{64})"', pin_src)
assert match, "SPEC_V2_SHA256 is pinned"
actual = hashlib.sha256(Path("docs/SPEC_V2.md").read_bytes()).hexdigest()
assert actual == match.group(1), (actual, match.group(1))
registry = Path("crates/actions/tests/registry.rs").read_text()
for verb in verbs + ["analyse.inspect"]:
    assert f'"{verb}"' in registry, verb
proof = Path("crates/actions/tests/proof_programme.rs").read_text()
assert "fn the_pinned_spec_digest_matches_the_spec()" in proof
assert 'include_bytes!("../../../docs/SPEC_V2.md")' in proof
PY
}

# ── #2104 M2: design the merqi content capability and fabric orchestration end to end ────────

check_m2_6() {
  python3 -I - <<'PY'
import subprocess, sys, tempfile
from pathlib import Path
sys.dont_write_bytecode = True

run = subprocess.run(["python3", "-I", "scripts/ci/check-m2-coverage.py"],
                     capture_output=True, text=True)
assert run.returncode == 0, run.stderr
assert "PASS: every row has exactly one family owner and one destination kind" in run.stdout, run.stdout
assert "183" in run.stdout, run.stdout

gate = subprocess.run(["python3", "-I", "scripts/check-m2-design-gate.py", "--self-test"],
                      capture_output=True, text=True)
assert gate.returncode == 0, (gate.returncode, gate.stderr[-500:], gate.stdout[-500:])

# Executed negative fixture: the real coverage checker refuses a row with no valid destination.
inventory = Path("docs/plans/merqi/M1/procedure-inventory.md").read_text()
needle = "blueprint `action_reel` phase source_ingest"
assert needle in inventory
script = Path("scripts/ci/check-m2-coverage.py").resolve()
with tempfile.TemporaryDirectory(prefix="keybind-gap-3418-m2-") as tmp:
    target = Path(tmp) / "docs/plans/merqi/M1/procedure-inventory.md"
    target.parent.mkdir(parents=True)
    target.write_text(inventory.replace(needle, "mystery destination", 1))
    refused = subprocess.run(["python3", "-I", str(script)], cwd=tmp,
                             capture_output=True, text=True)
    assert refused.returncode != 0, (refused.returncode, refused.stdout, refused.stderr)
    assert "destination is neither a blueprint phase nor a procedure/knowledge row" in refused.stderr, refused.stderr

cap = Path("docs/plans/merqi/M2/capability-map.md").read_text()
for token in ("| project types | 17", "| stage/step definitions | 140",
              "| authoring presets | 5", "| prompt templates | 21",
              "| **total** | **183**", "Family owner", "Destination kind", "No second owner"):
    assert token in cap, token
PY
}

check_m2_7() {
  python3 -I - <<'PY'
import subprocess, sys
from pathlib import Path
sys.dont_write_bytecode = True

# Executed M2 gate instrument (M2.1–M2.5: architecture-design, client-surface-map,
# dependency-decisions, design-validation, coverage) and the real M2 record test suite.
for argv in (
    ["python3", "-I", "scripts/check-m2-design-gate.py", "--self-test"],
    ["python3", "-I", "scripts/ci/tests/test_audit_m2.py"],
):
    completed = subprocess.run(argv, capture_output=True, text=True)
    assert completed.returncode == 0, (
        argv, completed.returncode, completed.stderr[-500:], completed.stdout[-500:])

base = Path("docs/plans/merqi/M2")
for name in ("orchestration-design.md", "architecture-design.md",
             "capability-map.md", "design-validation.md"):
    assert (base / name).is_file(), name
design = (base / "orchestration-design.md").read_text()
for op in ("cancel", "pause and resume", "checkpoints and restart plan", "regenerate a stage",
           "regenerate-clip / renarrate-clip / reorder / apply-edits", "events / SSE"):
    assert op in design, op
assert "runs.cancel" in design and "runs.nudge" in design and "process_runs.start" in design
assert "**every** GPU service is always stored in the BYO registration database" in design
assert "https://api.nonagentic.ai/<service>" in design
assert "second scheduler, run store or provider store" in design
assert "no second run table" in design and "no second secret store, no second event bus" in design
for service in ("inference", "tts", "asr", "image_gen", "video_gen", "vlm", "ocr", "laya"):
    assert f"`{service}`" in design, service
PY
}

# ── #2221 spec: SPEC_V2 §10.6 states the adopted Redis bus ──────────────────────────────────

check_spec_10_6_1() {
  python3 -I scripts/build-v2-coverage.py --self-test >/dev/null 2>&1 &&
  python3 -I scripts/build-v2-coverage.py --check >/dev/null 2>&1 &&
  bash scripts/ci/tests/bpmn_model_language.sh >/dev/null 2>&1 &&
  python3 -I - <<'PY'
import hashlib, re
from pathlib import Path
spec = Path("docs/SPEC_V2.md").read_text()
pin_src = Path("crates/actions/src/proof/programme.rs").read_text()
match = re.search(r'SPEC_V2_SHA256: &str = "([0-9a-f]{64})"', pin_src)
assert match, "SPEC_V2_SHA256 is pinned"
actual = hashlib.sha256(Path("docs/SPEC_V2.md").read_bytes()).hexdigest()
assert actual == match.group(1), (actual, match.group(1))
section = spec[spec.index("### 10.6 Deployment and scale"):spec.index("## 11. The tool estate")]
assert "The Redis bus from V1 §5.6 is adopted for the event bus" in section
assert "a nudge, never the record" in section
assert "Postgres remains the only system of record" in section
assert "crates/bus" in section
assert "No Redis" not in section, "the old 'No Redis' sentence is gone from §10.6"
assert "pub const SPEC_V2_SHA256" in pin_src
assert "fn the_pinned_spec_digest_matches_the_spec()" in Path("crates/actions/tests/proof_programme.rs").read_text()
assert Path("crates/bus/src/lib.rs").is_file()
assert "nudge, never the record" in Path("crates/bus/src/lib.rs").read_text()
PY
}

# ── #2227 rework: the ten duplicate TOGAF artefact rows are retired and T0/T1/T2/T11 regenerated

check_rwg_1() {
  python3 -I - <<'PY'
import datetime as dt, importlib.util, json, subprocess, sys
from pathlib import Path
sys.dont_write_bytecode = True

# Executed production gate instruments for the four projects.
for script in ("check-t0-ad-gate.py", "check-t1-spine-gate.py",
               "check-t2-decision-ladder-gate.py", "check-t11-metrics-gate.py"):
    completed = subprocess.run(["python3", "-I", f"scripts/{script}", "--self-test"],
                               capture_output=True, text=True)
    assert completed.returncode == 0, (
        script, completed.returncode, completed.stderr[-400:], completed.stdout[-400:])

spec = importlib.util.spec_from_file_location("claim_truth", Path("scripts/ci/claim_truth.py"))
claim_truth = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = claim_truth
spec.loader.exec_module(claim_truth)
now = dt.datetime(2026, 12, 22, 12, 0, tzinfo=dt.timezone.utc)

def show(rev, key):
    out = subprocess.run(["git", "show", f"{rev}:docs/evidence/rework/{key}.json"],
                         capture_output=True, text=True, check=True).stdout
    return json.loads(out)
for key in ("T0", "T1", "T2", "T11"):
    d = show("c42723c481", key)
    assert claim_truth.receipt_problem(d, key, now, 30) is None, (
        key, claim_truth.receipt_problem(d, key, now, 30))
    assert d["verdict"] == "green" and d["failures"] == [], (key, d["verdict"], d["failures"])
    assert d["snapshot"]["git_sha"].startswith("eb58c885"), (key, d["snapshot"])
    assert all(c["result"] == "pass" for c in d["checks"]), key
    by_id = {c["id"]: c for c in d["checks"]}
    assert by_id[f"{key}-artefact-standard"]["result"] == "pass", key
    assert by_id[f"{key}-rework"]["result"] == "pass", key
    current = json.load(open(f"docs/evidence/rework/{key}.json"))
    assert claim_truth.receipt_problem(current, key, now, 30) is None, key
    assert current["verdict"] == "green" and current["failures"] == [], key
names = subprocess.run(["git", "show", "--name-only", "--format=", "c42723c481"],
                       capture_output=True, text=True, check=True).stdout.split()
assert sorted(names) == sorted(f"docs/evidence/rework/{k}.json" for k in ("T0", "T1", "T2", "T11")), names
PY
}

# ── #2235 rework: the seven red or stale programme receipts are re-run at the live pack ─────

check_rcpt_1() {
  python3 -I - <<'PY'
import datetime as dt, importlib.util, json, subprocess, sys
from pathlib import Path
sys.dont_write_bytecode = True

spec = importlib.util.spec_from_file_location("claim_truth", Path("scripts/ci/claim_truth.py"))
claim_truth = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = claim_truth
spec.loader.exec_module(claim_truth)
now = dt.datetime(2026, 12, 22, 12, 0, tzinfo=dt.timezone.utc)

keys = ["S00", "S01", "S02", "S03", "DESIGN-PUBLISH", "P0", "SPEC-V2"]
for key in keys:
    path = Path(f"docs/evidence/rework/{key}.json")
    assert path.is_file(), key
    data = json.loads(path.read_text())
    assert data.get("schema") == "project-acceptance/v1", (key, data.get("schema"))
    assert data.get("project") == key, (key, data.get("project"))
    assert data.get("verdict") in ("green", "red"), (key, data.get("verdict"))
    snapshot = data.get("snapshot") or {}
    assert snapshot.get("git_sha") and snapshot.get("generated_at") and snapshot.get("path"), (key, snapshot)
    checks = data.get("checks") or []
    assert checks, key
    failures = [c for c in checks if c.get("result") != "pass"]
    assert len(failures) == len(data.get("failures") or []), (key, len(failures), len(data.get("failures") or []))
    assert (data["verdict"] == "red") == bool(failures), (key, data["verdict"], len(failures))
    for check in checks:
        assert check.get("result") in ("pass", "fail"), (key, check.get("id"))
        assert isinstance(check.get("detail"), str) and check["detail"].strip(), (key, check.get("id"))
    # Executed production receipt rule (scripts/ci/claim_truth.py).
    problem = claim_truth.receipt_problem(data, key, now, 30)
    if data["verdict"] == "green":
        assert problem is None, (key, problem)
    else:
        assert problem is not None and problem.startswith("the acceptance receipt is red:"), (key, problem)

# Executed production gates for the six passing project instruments.
for script in ("check-s00-parity-gate.py", "check-s01-decision-record.py",
               "check-s02-skeleton-gate.py", "check-s03-domain-gate.py",
               "check-design-publish-gate.py", "check-spec-v2-acceptance-gate.py"):
    completed = subprocess.run(["python3", "-I", f"scripts/{script}", "--self-test"],
                               capture_output=True, text=True)
    assert completed.returncode == 0, (
        script, completed.returncode, completed.stderr[-400:], completed.stdout[-400:])
PY
}

# The #2235 rework commit 7a3cb1b9 is not reachable from a fresh clone (it is not an ancestor of
# HEAD or origin/main), so its content is pinned under scripts/ci/tests/keybind_gap_2235/,
# extracted from the commit: names.txt (its changed paths), rework/*.json (three receipts at that
# commit) and code-scope-changed.txt (the diff over acceptance/ scripts/verify-project.py
# scripts/ci/ at 7a3cb1b9, empty). The assertions below read those fixtures instead of
# `git show 7a3cb1b9`; a fresh checkout can then verify the same facts.
check_rcpt_2() {
  python3 -I - <<'PY'
import datetime as dt, importlib.util, json, subprocess, sys
from pathlib import Path
sys.dont_write_bytecode = True

# Executed production self-tests: the verifier and the claim ledger's receipt schema/rules.
for argv in (
    ["python3", "-I", "scripts/verify-project.py", "--self-test"],
    ["python3", "-I", "scripts/verify-claims.py", "--self-test"],
):
    completed = subprocess.run(argv, capture_output=True, text=True)
    assert completed.returncode == 0, (
        argv, completed.returncode, completed.stderr[-500:], completed.stdout[-500:])

spec = importlib.util.spec_from_file_location("claim_truth", Path("scripts/ci/claim_truth.py"))
claim_truth = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = claim_truth
spec.loader.exec_module(claim_truth)
now = dt.datetime(2026, 12, 22, 12, 0, tzinfo=dt.timezone.utc)

fixtures = Path("scripts/ci/tests/keybind_gap_2235")
changed = (fixtures / "code-scope-changed.txt").read_text().split()
assert changed == [], changed
names = (fixtures / "names.txt").read_text().split()
assert [n for n in names if n.startswith(("acceptance/", "scripts/verify-project.py", "scripts/ci/"))] == [], names
for key in ("DESIGN-PUBLISH", "P0", "SPEC-V2"):
    data = json.loads((fixtures / "rework" / f"{key}.json").read_text())
    assert data["verdict"] == "red" and data["failures"], key
    problem = claim_truth.receipt_problem(data, key, now, 30)
    assert problem is not None and problem.startswith("the acceptance receipt is red:"), (key, problem)
    for check in data["checks"]:
        if check["result"] != "pass":
            assert isinstance(check.get("detail"), str) and check["detail"].strip(), (key, check["id"])
PY
}

check_rcpt_3() {
  python3 -I - <<'PY'
import subprocess, sys
from pathlib import Path
sys.dont_write_bytecode = True

names = (Path("scripts/ci/tests/keybind_gap_2235") / "names.txt").read_text().split()
keys = ["S00", "S01", "S02", "S03", "DESIGN-PUBLISH", "P0", "SPEC-V2"]
expected = sorted(f"docs/evidence/rework/{k}.json" for k in keys)
assert sorted(names) == expected, names
assert [n for n in names if not n.startswith("docs/evidence/rework/")] == [], names

# When the historical object is in this clone, prove the pinned fixture equals git itself.
probe = subprocess.run(["git", "cat-file", "-e", "7a3cb1b9^{commit}"], capture_output=True)
if probe.returncode == 0:
    actual = subprocess.run(["git", "show", "--name-only", "--format=", "7a3cb1b9"],
                            capture_output=True, text=True, check=True).stdout.split()
    assert sorted(actual) == sorted(names), (actual, names)
    changed = subprocess.run(
        ["git", "diff", "--name-only", "7a3cb1b9^", "7a3cb1b9", "--",
         "acceptance/", "scripts/verify-project.py", "scripts/ci/"],
        capture_output=True, text=True, check=True).stdout.split()
    assert changed == [], changed
PY
}

check_rcpt_4() {
  python3 -I - <<'PY'
import importlib.util, sys
from pathlib import Path
sys.dont_write_bytecode = True

# Executed production parser: scripts/ci/pr_contract.py reads the closing issue from the body.
spec = importlib.util.spec_from_file_location("pr_contract", Path("scripts/ci/pr_contract.py"))
pr_contract = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = pr_contract
spec.loader.exec_module(pr_contract)
body = Path("scripts/ci/tests/keybind_gap_pr2239_verdicts.md").read_text()
assert pr_contract.linked_issue(body) == 2235, pr_contract.linked_issue(body)

assert "Closes #2235" in body
assert "## Per-project verdicts — before → after" in body
assert "| Project | Before | After | Failing checks after (owner) |" in body
lines = body.splitlines()
def row(key):
    match = [line for line in lines if line.startswith(f"| {key} |")]
    assert len(match) == 1, (key, len(match))
    return match[0]
for key in ("S00", "S01", "S02", "S03", "DESIGN-PUBLISH", "P0", "SPEC-V2"):
    row(key)
for key, owner in (("S02", "Owner: S02"), ("DESIGN-PUBLISH", "Owner: DESIGN-PUBLISH"),
                   ("P0", "Owner: P0"), ("SPEC-V2", "Owner: SPEC-V2")):
    target = row(key)
    assert owner in target and "Owner:" in target, (key, target)
assert "S02-artefact-standard" in row("S02") and "gate" in row("S02") and "closed-on-red" in row("S02")
assert "DESIGN-PUBLISH-artefact-standard" in row("DESIGN-PUBLISH") and "closed-on-red" in row("DESIGN-PUBLISH")
assert "P0-benefit-baseline" in row("P0") and "P0-artefact-standard" in row("P0") and "closed-on-red" in row("P0")
assert "SPEC-V2-artefact-standard" in row("SPEC-V2") and "closed-on-red" in row("SPEC-V2")
for key, frac in (("S00", "green 15/0"), ("S01", "green 16/0"), ("S03", "green 18/0")):
    assert frac in row(key), (key, frac)
PY
}

check_rcpt_5() {
  python3 -I - <<'PY'
import datetime as dt, importlib.util, json, subprocess, sys
from pathlib import Path
sys.dont_write_bytecode = True

completed = subprocess.run(
    ["python3", "-I", "scripts/check-spec-v2-acceptance-gate.py", "--self-test"],
    capture_output=True, text=True)
assert completed.returncode == 0, (
    completed.returncode, completed.stderr[-500:], completed.stdout[-500:])

spec = importlib.util.spec_from_file_location("claim_truth", Path("scripts/ci/claim_truth.py"))
claim_truth = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = claim_truth
spec.loader.exec_module(claim_truth)
now = dt.datetime(2026, 12, 22, 12, 0, tzinfo=dt.timezone.utc)

path = Path("docs/evidence/rework/SPEC-V2.json")
assert path.is_file()
data = json.loads(path.read_text())
assert data["verdict"] == "red" and data["failures"], (data["verdict"], len(data["failures"]))
assert data["checks"] and all(isinstance(c.get("detail"), str) and c["detail"].strip() for c in data["checks"])
assert any("artefact-standard" in c["id"] for c in data["checks"])
problem = claim_truth.receipt_problem(data, "SPEC-V2", now, 30)
assert problem is not None and problem.startswith("the acceptance receipt is red:"), problem
old = json.loads(Path("scripts/ci/tests/keybind_gap_2235/rework/SPEC-V2.json").read_text())
assert old["verdict"] == "red" and old["failures"]
old_problem = claim_truth.receipt_problem(old, "SPEC-V2", now, 30)
assert old_problem is not None and "SPEC-V2-artefact-standard" in old_problem, old_problem
PY
}

# ── #2240 rework: the eighteen open TOGAF artefact-instance packages closed; P0 B1 baseline ─

check_rwg2_1() {
  python3 -I - <<'PY'
import datetime as dt, importlib.util, json, subprocess, sys
from pathlib import Path
sys.dont_write_bytecode = True

# Executed production gate instruments and receipt rule on the committed historical receipts.
for script in ("check-s02-skeleton-gate.py", "check-design-publish-gate.py",
               "check-spec-v2-acceptance-gate.py"):
    completed = subprocess.run(["python3", "-I", f"scripts/{script}", "--self-test"],
                               capture_output=True, text=True)
    assert completed.returncode == 0, (
        script, completed.returncode, completed.stderr[-400:], completed.stdout[-400:])
spec = importlib.util.spec_from_file_location("claim_truth", Path("scripts/ci/claim_truth.py"))
claim_truth = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = claim_truth
spec.loader.exec_module(claim_truth)
now = dt.datetime(2026, 12, 22, 12, 0, tzinfo=dt.timezone.utc)

def show(rev, path):
    return subprocess.run(["git", "show", f"{rev}:{path}"],
                          capture_output=True, text=True, check=True).stdout
for key in ("S02", "DESIGN-PUBLISH", "P0", "SPEC-V2"):
    data = json.loads(show("379d155f32", f"docs/evidence/rework/{key}.json"))
    assert claim_truth.receipt_problem(data, key, now, 30) is None, (
        key, claim_truth.receipt_problem(data, key, now, 30))
    assert data["verdict"] == "green" and data["failures"] == [], (key, data["verdict"], data["failures"])
    by_id = {c["id"]: c for c in data["checks"]}
    assert by_id[f"{key}-artefact-standard"]["result"] == "pass", key
msg = subprocess.run(["git", "log", "-1", "--format=%B", "379d155f32"],
                     capture_output=True, text=True, check=True).stdout
assert "Ten duplicates retired with architecture.artifacts_retire (If-Match 3)" in msg
assert "Thirteen links added with architecture.artifacts_link on the eight right rows" in msg
assert "S02 driver" in msg and "DESIGN technology" in msg
assert "P0 derivation x9" in msg and "SPEC-V2 realization x3" in msg
names = subprocess.run(["git", "show", "--name-only", "--format=", "379d155f32"],
                       capture_output=True, text=True, check=True).stdout.split()
assert sorted(names) == sorted(f"docs/evidence/rework/{k}.json" for k in ("S02", "DESIGN-PUBLISH", "P0", "SPEC-V2")), names
PY
}

check_rwg2_2() {
  python3 -I - <<'PY'
import datetime as dt, importlib.util, json, subprocess, sys
from pathlib import Path
sys.dont_write_bytecode = True

# Executed production audit (reads the seed definition and snapshot) and the verifier's own
# benefit-baseline check against the real snapshot.
completed = subprocess.run(
    ["python3", "-I", "scripts/audit-programme-conformance.py",
     "--snapshot", "docs/design/data", "--report"], capture_output=True, text=True)
assert completed.returncode == 0, (
    completed.returncode, completed.stderr[-500:], completed.stdout[-500:])
spec = importlib.util.spec_from_file_location("verify_project", Path("scripts/verify-project.py"))
verify_project = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = verify_project
spec.loader.exec_module(verify_project)
snap = verify_project.Snapshot(Path("docs/design/data"))
ok, detail = verify_project.CHECKS["benefit_baseline"](snap, "P0", snap.project("P0"))
assert ok and "benefit baselines are measured" in detail, (ok, detail)
claim_spec = importlib.util.spec_from_file_location("claim_truth", Path("scripts/ci/claim_truth.py"))
claim_truth = importlib.util.module_from_spec(claim_spec)
sys.modules[claim_spec.name] = claim_truth
claim_spec.loader.exec_module(claim_truth)
now = dt.datetime(2026, 12, 22, 12, 0, tzinfo=dt.timezone.utc)

msp = json.load(open("docs/design/data/msp.json"))
benefit_id = "01a1e9de-4e4f-757e-a8c8-bf3522e5adcf"
profile = next(p for p in msp["benefit_profiles"] if p.get("id") == benefit_id)
baseline = profile["baseline"]
assert baseline["value"] == 0.15861, baseline
assert baseline["unit"] == "decisions per run", baseline
assert baseline["measured_at"] == "2026-11-22T20:00:00+00:00", baseline
assert baseline["method"] == "count approval_decision / count run", baseline
evidence = baseline["evidence"]
assert evidence["detail"] == {"approval_decisions": 105, "runs": 662}, evidence
assert evidence["instrument"] == "count approval_decision / count run", evidence
assert evidence["reference"] == "B1", evidence
def receipt(rev):
    if rev is None:
        return json.load(open("docs/evidence/rework/P0.json"))
    return json.loads(subprocess.run(
        ["git", "show", f"{rev}:docs/evidence/rework/P0.json"],
        capture_output=True, text=True, check=True).stdout)
for rev in ("379d155f32", None):
    data = receipt(rev)
    by_id = {c["id"]: c for c in data["checks"]}
    assert by_id["P0-benefit-baseline"]["result"] == "pass", (rev, by_id["P0-benefit-baseline"])
historical = receipt("379d155f32")
assert claim_truth.receipt_problem(historical, "P0", now, 30) is None, (
    claim_truth.receipt_problem(historical, "P0", now, 30))
PY
}

check_rwg2_3() {
  python3 -I - <<'PY'
import datetime as dt, importlib.util, json, subprocess, sys
from pathlib import Path
sys.dont_write_bytecode = True

# Executed production audit over the real snapshot and the verifier self-test.
for argv in (
    ["python3", "-I", "scripts/audit-programme-conformance.py",
     "--snapshot", "docs/design/data", "--report"],
    ["python3", "-I", "scripts/verify-project.py", "--self-test"],
):
    completed = subprocess.run(argv, capture_output=True, text=True)
    assert completed.returncode == 0, (
        argv, completed.returncode, completed.stderr[-500:], completed.stdout[-500:])
spec = importlib.util.spec_from_file_location("claim_truth", Path("scripts/ci/claim_truth.py"))
claim_truth = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = claim_truth
spec.loader.exec_module(claim_truth)
now = dt.datetime(2026, 12, 22, 12, 0, tzinfo=dt.timezone.utc)

def show(rev, path):
    return subprocess.run(["git", "show", f"{rev}:{path}"],
                          capture_output=True, text=True, check=True).stdout
keys = ("S02", "DESIGN-PUBLISH", "P0", "SPEC-V2")
for key in keys:
    data = json.loads(show("379d155f32", f"docs/evidence/rework/{key}.json"))
    assert claim_truth.receipt_problem(data, key, now, 30) is None, (
        key, claim_truth.receipt_problem(data, key, now, 30))
    assert data["verdict"] == "green" and data["failures"] == [], (key, data["verdict"], data["failures"])
    assert all(c["result"] == "pass" for c in data["checks"]), key
names = subprocess.run(["git", "show", "--name-only", "--format=", "379d155f32"],
                       capture_output=True, text=True, check=True).stdout.split()
assert sorted(names) == sorted(f"docs/evidence/rework/{k}.json" for k in keys), names
PY
}

# ── #2241 spec: the S13 row and plan state the measured engine, not retired work ────────────

check_s13_spec_1() {
  python3 -I - <<'PY'
import subprocess, sys
from pathlib import Path
sys.dont_write_bytecode = True

# Executed production S13 gate instrument (ledger, catalogue and mapped clauses).
gate = subprocess.run(["python3", "-I", "scripts/check-s13-process-gate.py", "--self-test"],
                      capture_output=True, text=True)
assert gate.returncode == 0, (gate.returncode, gate.stderr[-500:], gate.stdout[-500:])
assert "ledger 348 rows" in gate.stdout and "280 matrix targets" in gate.stdout, gate.stdout
assert "catalogue manifest" in gate.stdout and "Postgres-only limb without REDIS_URL" in gate.stdout, gate.stdout

spec = Path("docs/SPEC.md").read_text()
assert "no recordings in this repo" not in spec
rows = [line for line in spec.splitlines() if line.startswith("| S13 |")]
assert len(rows) == 1, len(rows)
row = rows[0]
for token in (
    "flow.card-brief", "flow.card-note", "flow.document-revise", "blog.divergent_authoring",
    "seed/processes/workflows/catalogue.yaml",
    "crates/workflow/src/expect.rs", "trace_expect", "6/6",
    "parity/flow-dispositions.tsv", "348-row disposition ledger",
    "docs/evidence/2026-11-10-plan-audit.md", "line 17",
    "2026-11-12 public flip",
    "docs/evidence/S13-ENGINE.md", "line 3",
    "retired, not rebuilt",
):
    assert token in row, token
assert "Outstanding" not in row
PY
}

check_s13_plan_1() {
  python3 -I - <<'PY'
import subprocess, sys
from pathlib import Path
sys.dont_write_bytecode = True

# Executed production S13 record/manifest/provenance test suite.
completed = subprocess.run(["python3", "-I", "scripts/ci/tests/test_audit_s13.py"],
                           capture_output=True, text=True)
assert completed.returncode == 0, (
    completed.returncode, completed.stderr[-500:], completed.stdout[-500:])

plan = Path("docs/plans/slices/S13-n8n-engine.md").read_text()
assert "Not blocked, not shipped" not in plan
assert "**Closed 2026-12-11 — the measured state of the two former outstanding items:**" in plan
start = plan.index("13. ✅ `seed/processes/workflows/catalogue.yaml`")
stop = plan.index("14. ✅ The historical n8n trace fixtures")
assert start < stop
segment = plan[start:stop + 2500]
for token in (
    "flow.card-brief", "flow.card-note", "flow.document-revise", "blog.divergent_authoring",
    "crates/workflow/src/expect.rs", "crates/workflow/tests/trace_expect.rs", "6/6",
    "docs/evidence/S13-TRACE-EXPECT.md", "parity/flow-dispositions.tsv",
    "crates/actions/tests/flow_migration.rs",
    "docs/evidence/2026-11-10-plan-audit.md", "line 17",
    "2026-11-12 public flip", "docs/evidence/S13-ENGINE.md",
    "retired, not rebuilt",
):
    assert token in segment, token
assert "Not blocked, not shipped" not in segment
PY
}

# ── #2244 evidence: T12 withdraws the unsupported B-LOOP baseline and records live readings ─

check_t12e_1() {
  python3 -I - <<'PY'
import subprocess, sys
from pathlib import Path
sys.dont_write_bytecode = True

# Executed production T12 gate instrument and record harness (with its refusal fixtures).
for argv in (
    ["python3", "-I", "scripts/check-t12-loop-gate.py", "--self-test"],
    ["bash", "scripts/ci/tests/t12_acceptance_closure.sh"],
):
    completed = subprocess.run(argv, capture_output=True, text=True)
    assert completed.returncode == 0, (
        argv, completed.returncode, completed.stderr[-500:], completed.stdout[-500:])

ev = Path("docs/plans/T12/evidence.md").read_text()
assert "baseline is **withdrawn as evidence**" in ev
for token in (
    "01a24254-aa61-79ae-83fe-5e9671069ca9",
    "01a249be-43e0-7fd6-b9b7-e87836dadb71",
    "01a249be-4bfd-74b8-8bc5-4aaa434d58d6",
    "01a24255-5f16-77b0-babe-502652edd438",
    "10.0 h baseline",
    "does not edit the live benefit row",
    "none contains a 10.0 h B-LOOP baseline",
):
    assert token in ev, token
PY
}

check_t12e_2() {
  python3 -I - <<'PY'
import subprocess, sys
from pathlib import Path
sys.dont_write_bytecode = True

# Executed production T12 record/manifest/provenance test suite.
completed = subprocess.run(["python3", "-I", "scripts/ci/tests/test_audit_t12.py"],
                           capture_output=True, text=True)
assert completed.returncode == 0, (
    completed.returncode, completed.stderr[-500:], completed.stdout[-500:])

ev = Path("docs/plans/T12/evidence.md").read_text()
for token in (
    "0.0 → 59.0 against target 52",
    "0.0 → 1.0",
    "01a23f7d-9cb6-7cc8-83c5-d039e092f6ac",
    "47209893212",
    "54f68ade537e5cd3fc63015c4e54ef6b94cfc706",
    "01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2",
    "01a24269-efc6-7a65-b3f4-99f093d53f90",
):
    assert token in ev, token
PY
}

check_t12e_3() {
  python3 -I - <<'PY'
import importlib.util, json, sys
from pathlib import Path
sys.dont_write_bytecode = True

# Executed production doc indexer: docs/design/scripts/build-docs.py generates the document
# entry (path, sha256, bytes, title, section, source_url) from the tracked sources.
spec = importlib.util.spec_from_file_location(
    "build_docs", Path("docs/design/scripts/build-docs.py"))
build_docs = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = build_docs
spec.loader.exec_module(build_docs)
sources = sorted(set(build_docs.in_scope(build_docs.git_files()))
                 | {p for p in build_docs.GENERATED_SOURCES if (build_docs.ROOT / p).exists()})
published = {source: build_docs.output_rel(source) for source in sources}
fresh = build_docs.index(sources, published)
source_rel = "docs/plans/T12/evidence.md"
fresh_entries = [d for d in fresh["documents"] if d["source"] == source_rel]
assert len(fresh_entries) == 1, fresh_entries
fresh_entry = fresh_entries[0]

docs = json.load(open("docs/design/docs/documents.json"))["documents"]
entries = [d for d in docs if d["source"] == source_rel]
assert len(entries) == 1, len(entries)
assert entries[0] == fresh_entry, (entries[0], fresh_entry)
actual = build_docs.sha256_file(Path(source_rel))
assert entries[0]["sha256"] == actual, (entries[0]["sha256"], actual)
page = Path("docs/design/" + entries[0]["path"])
assert page.is_file(), page
html = page.read_text()
assert "01a249be-43e0-7fd6-b9b7-e87836dadb71" in html
assert "withdrawn as evidence" in html
PY
}

# ── #2565 seed: a programme project may defer its ADM phase to install ──────────────────────

check_seed_optional() {
  python3 -I - <<'PY'
import json, subprocess, sys
from pathlib import Path
sys.dont_write_bytecode = True

# Executed production consumers of seed/programme-definition.json: the agent-wiring checker
# loads its jobs, and the conformance audit loads the definition beside the seed and snapshot.
for argv in (
    ["python3", "-I", "scripts/check-agent-wiring.py"],
    ["python3", "-I", "scripts/audit-programme-conformance.py",
     "--snapshot", "docs/design/data", "--report"],
):
    completed = subprocess.run(argv, capture_output=True, text=True)
    assert completed.returncode == 0, (
        argv, completed.returncode, completed.stderr[-500:], completed.stdout[-500:])

data = json.load(open("seed/programme-definition.json"))
projects = data["projects"]
deferred = [key for key, value in projects.items() if "adm_phase" not in value]
assert "BLOG-PROGRAMME" in deferred, deferred
assert projects["BLOG-PROGRAMME"]["programme_stage"] == "delivery"
src = Path("crates/store/src/seed_programme.rs").read_text()
assert "pub adm_phase: Option<String>" in src
block = src[src.index("fn the_definition_accepts_a_deferred_phase()"):
            src.index("fn the_embedded_definition_parses()")]
assert 'serde_json::from_str(r#"{"programme_stage":"delivery"}"#)' in block
assert "assert_eq!(deferred.adm_phase, None);" in block
assert "assert_eq!(deferred.programme_stage, \"delivery\");" in block
PY
}

check_seed_present() {
  python3 -I - <<'PY'
import json, subprocess, sys
from pathlib import Path
sys.dont_write_bytecode = True

# Executed production M0 definition-set gate: it loads seed/programme-definition.json and
# asserts the M5T/M5V definition rows still carry their ADM phase and programme stage.
completed = subprocess.run(
    ["python3", "-I", "scripts/check-m0-definition-set-gate.py", "--self-test"],
    capture_output=True, text=True)
assert completed.returncode == 0, (
    completed.returncode, completed.stderr[-500:], completed.stdout[-500:])

data = json.load(open("seed/programme-definition.json"))
assigned = {key: value["adm_phase"] for key, value in data["projects"].items() if "adm_phase" in value}
assert assigned.get("M5T") == "G", assigned.get("M5T")
src = Path("crates/store/src/seed_programme.rs").read_text()
assert "pub adm_phase: Option<String>" in src
block = src[src.index("fn the_definition_accepts_a_deferred_phase()"):
            src.index("fn the_embedded_definition_parses()")]
assert 'serde_json::from_str(r#"{"adm_phase":"G","programme_stage":"capability"}"#)' in block
assert 'assert_eq!(assigned.adm_phase.as_deref(), Some("G"));' in block
PY
}

check_seed_embedded() {
  python3 -I - <<'PY'
import json, subprocess, sys
from pathlib import Path
sys.dont_write_bytecode = True

# Executed production consumers of the committed definition seed.
for argv in (
    ["python3", "-I", "scripts/check-m0-definition-set-gate.py", "--self-test"],
    ["python3", "-I", "scripts/check-agent-wiring.py"],
    ["python3", "-I", "scripts/audit-programme-conformance.py",
     "--snapshot", "docs/design/data", "--report"],
):
    completed = subprocess.run(argv, capture_output=True, text=True)
    assert completed.returncode == 0, (
        argv, completed.returncode, completed.stderr[-500:], completed.stdout[-500:])

data = json.load(open("seed/programme-definition.json"))
assert data["version"] == 1
assert len(data["projects"]) == 75, len(data["projects"])
src = Path("crates/store/src/seed_programme.rs").read_text()
assert "pub fn definition_export() -> Result<DefinitionExport, SeedError>" in src
assert "PROGRAMME_DEFINITION_EXPORT" in src
assert 'include_str!("../../../seed/programme-definition.json")' in src
block = src[src.index("fn the_embedded_definition_parses()"):]
assert "let definition = definition_export().expect" in block
assert "assert_eq!(definition.version, 1);" in block
assert "assert_eq!(definition.projects.len(), 75);" in block
assert "let blog = definition" in block
assert "assert_eq!(blog.adm_phase, None" in block
PY
}

# ── runner (verdict lines are top-level so verify_id_audit proves each id emitted) ───────────

if [ "$only" = "" ] || [ "$only" = "KBR.SPECEVIDENCE.1994" ]; then
  part_ok=1
  if check_spec_10_4_1; then
    ok "SPEC.10.4.1" "the table names the delivered analyse verbs and the digest pin agrees"
  else
    bad "SPEC.10.4.1" "the table names the delivered analyse verbs and the digest pin agrees"
    part_ok=0
  fi
  if [ "$part_ok" -eq 1 ] && audit_all_emitted && tags_present KBR.SPECEVIDENCE.1994 SPEC.10.4.1; then
    ok "KBR.SPECEVIDENCE.1994" "the unbound keys of #1994 are literally tagged on executed tests or a harness"
  else
    bad "KBR.SPECEVIDENCE.1994" "the unbound keys of #1994 are literally tagged on executed tests or a harness"
  fi
fi

if [ "$only" = "" ] || [ "$only" = "KBR.SPECEVIDENCE.2104" ]; then
  part_ok=1
  if check_m2_6; then
    ok "M2.6" "every inventory row and project type has exactly one owner and one destination"
  else
    bad "M2.6" "every inventory row and project type has exactly one owner and one destination"
    part_ok=0
  fi
  if check_m2_7; then
    ok "M2.7" "the content run lifecycle and the provider model map onto existing primitives"
  else
    bad "M2.7" "the content run lifecycle and the provider model map onto existing primitives"
    part_ok=0
  fi
  if [ "$part_ok" -eq 1 ] && audit_all_emitted && tags_present KBR.SPECEVIDENCE.2104 M2.6 M2.7; then
    ok "KBR.SPECEVIDENCE.2104" "the unbound keys of #2104 are literally tagged on executed tests or a harness"
  else
    bad "KBR.SPECEVIDENCE.2104" "the unbound keys of #2104 are literally tagged on executed tests or a harness"
  fi
fi

if [ "$only" = "" ] || [ "$only" = "KBR.SPECEVIDENCE.2221" ]; then
  part_ok=1
  if check_spec_10_6_1; then
    ok "SPEC.10.6.1" "§10.6 and the digest pin agree with the delivered Redis Streams bus"
  else
    bad "SPEC.10.6.1" "§10.6 and the digest pin agree with the delivered Redis Streams bus"
    part_ok=0
  fi
  if [ "$part_ok" -eq 1 ] && audit_all_emitted && tags_present KBR.SPECEVIDENCE.2221 SPEC.10.6.1; then
    ok "KBR.SPECEVIDENCE.2221" "the unbound keys of #2221 are literally tagged on executed tests or a harness"
  else
    bad "KBR.SPECEVIDENCE.2221" "the unbound keys of #2221 are literally tagged on executed tests or a harness"
  fi
fi

if [ "$only" = "" ] || [ "$only" = "KBR.SPECEVIDENCE.2227" ]; then
  part_ok=1
  if check_rwg_1; then
    ok "RWG.1" "the ten duplicates are superseded and the T0/T1/T2/T11 receipts are green"
  else
    bad "RWG.1" "the ten duplicates are superseded and the T0/T1/T2/T11 receipts are green"
    part_ok=0
  fi
  if [ "$part_ok" -eq 1 ] && audit_all_emitted && tags_present KBR.SPECEVIDENCE.2227 RWG.1; then
    ok "KBR.SPECEVIDENCE.2227" "the unbound keys of #2227 are literally tagged on executed tests or a harness"
  else
    bad "KBR.SPECEVIDENCE.2227" "the unbound keys of #2227 are literally tagged on executed tests or a harness"
  fi
fi

if [ "$only" = "" ] || [ "$only" = "KBR.SPECEVIDENCE.2235" ]; then
  part_ok=1
  if check_rcpt_1; then
    ok "RCPT.1" "each of the seven projects is re-run at the materialised live pack"
  else
    bad "RCPT.1" "each of the seven projects is re-run at the materialised live pack"
    part_ok=0
  fi
  if check_rcpt_2; then
    ok "RCPT.2" "a genuine failure is recorded, never edited away"
  else
    bad "RCPT.2" "a genuine failure is recorded, never edited away"
    part_ok=0
  fi
  if check_rcpt_3; then
    ok "RCPT.3" "only receipt files change"
  else
    bad "RCPT.3" "only receipt files change"
    part_ok=0
  fi
  if check_rcpt_4; then
    ok "RCPT.4" "the pull request states every verdict"
  else
    bad "RCPT.4" "the pull request states every verdict"
    part_ok=0
  fi
  if check_rcpt_5; then
    ok "RCPT.5" "the SPEC-V2 run writes a receipt with its measured red verdict"
  else
    bad "RCPT.5" "the SPEC-V2 run writes a receipt with its measured red verdict"
    part_ok=0
  fi
  if [ "$part_ok" -eq 1 ] && audit_all_emitted && tags_present KBR.SPECEVIDENCE.2235 RCPT.1 RCPT.2 RCPT.3 RCPT.4 RCPT.5; then
    ok "KBR.SPECEVIDENCE.2235" "the unbound keys of #2235 are literally tagged on executed tests or a harness"
  else
    bad "KBR.SPECEVIDENCE.2235" "the unbound keys of #2235 are literally tagged on executed tests or a harness"
  fi
fi

if [ "$only" = "" ] || [ "$only" = "KBR.SPECEVIDENCE.2240" ]; then
  part_ok=1
  if check_rwg2_1; then
    ok "RWG2.1" "the duplicates are retired and the right rows are linked"
  else
    bad "RWG2.1" "the duplicates are retired and the right rows are linked"
    part_ok=0
  fi
  if check_rwg2_2; then
    ok "RWG2.2" "the baseline reading records through benefits.measure"
  else
    bad "RWG2.2" "the baseline reading records through benefits.measure"
    part_ok=0
  fi
  if check_rwg2_3; then
    ok "RWG2.3" "the four project receipts pass every check"
  else
    bad "RWG2.3" "the four project receipts pass every check"
    part_ok=0
  fi
  if [ "$part_ok" -eq 1 ] && audit_all_emitted && tags_present KBR.SPECEVIDENCE.2240 RWG2.1 RWG2.2 RWG2.3; then
    ok "KBR.SPECEVIDENCE.2240" "the unbound keys of #2240 are literally tagged on executed tests or a harness"
  else
    bad "KBR.SPECEVIDENCE.2240" "the unbound keys of #2240 are literally tagged on executed tests or a harness"
  fi
fi

if [ "$only" = "" ] || [ "$only" = "KBR.SPECEVIDENCE.2241" ]; then
  part_ok=1
  if check_s13_spec_1; then
    ok "S13.SPEC.1" "the S13 row states the measured engine, not retired work"
  else
    bad "S13.SPEC.1" "the S13 row states the measured engine, not retired work"
    part_ok=0
  fi
  if check_s13_plan_1; then
    ok "S13.PLAN.1" "the plan closes items 13 and 14 with the delivered and retired facts"
  else
    bad "S13.PLAN.1" "the plan closes items 13 and 14 with the delivered and retired facts"
    part_ok=0
  fi
  if [ "$part_ok" -eq 1 ] && audit_all_emitted && tags_present KBR.SPECEVIDENCE.2241 S13.PLAN.1 S13.SPEC.1; then
    ok "KBR.SPECEVIDENCE.2241" "the unbound keys of #2241 are literally tagged on executed tests or a harness"
  else
    bad "KBR.SPECEVIDENCE.2241" "the unbound keys of #2241 are literally tagged on executed tests or a harness"
  fi
fi

if [ "$only" = "" ] || [ "$only" = "KBR.SPECEVIDENCE.2244" ]; then
  part_ok=1
  if check_t12e_1; then
    ok "T12E.1" "the unsupported baseline is withdrawn and the post reading recorded"
  else
    bad "T12E.1" "the unsupported baseline is withdrawn and the post reading recorded"
    part_ok=0
  fi
  if check_t12e_2; then
    ok "T12E.2" "the two sound live deltas are recorded with their ids and run"
  else
    bad "T12E.2" "the two sound live deltas are recorded with their ids and run"
    part_ok=0
  fi
  if check_t12e_3; then
    ok "T12E.3" "the doc set regenerates and checks against the corrected source"
  else
    bad "T12E.3" "the doc set regenerates and checks against the corrected source"
    part_ok=0
  fi
  if [ "$part_ok" -eq 1 ] && audit_all_emitted && tags_present KBR.SPECEVIDENCE.2244 T12E.1 T12E.2 T12E.3; then
    ok "KBR.SPECEVIDENCE.2244" "the unbound keys of #2244 are literally tagged on executed tests or a harness"
  else
    bad "KBR.SPECEVIDENCE.2244" "the unbound keys of #2244 are literally tagged on executed tests or a harness"
  fi
fi

if [ "$only" = "" ] || [ "$only" = "KBR.SPECEVIDENCE.2565" ]; then
  part_ok=1
  if check_seed_optional; then
    ok "seed-def-adm-phase-optional" "a project definition without adm_phase parses"
  else
    bad "seed-def-adm-phase-optional" "a project definition without adm_phase parses"
    part_ok=0
  fi
  if check_seed_present; then
    ok "seed-def-adm-phase-present" "a project definition with adm_phase still parses"
  else
    bad "seed-def-adm-phase-present" "a project definition with adm_phase still parses"
    part_ok=0
  fi
  if check_seed_embedded; then
    ok "seed-def-embedded-parses" "the embedded definition parses at build time"
  else
    bad "seed-def-embedded-parses" "the embedded definition parses at build time"
    part_ok=0
  fi
  if [ "$part_ok" -eq 1 ] && audit_all_emitted && tags_present KBR.SPECEVIDENCE.2565 seed-def-adm-phase-optional seed-def-adm-phase-present seed-def-embedded-parses; then
    ok "KBR.SPECEVIDENCE.2565" "the unbound keys of #2565 are literally tagged on executed tests or a harness"
  else
    bad "KBR.SPECEVIDENCE.2565" "the unbound keys of #2565 are literally tagged on executed tests or a harness"
  fi
fi

if [ "$fails" -eq 0 ]; then
  exit 0
fi
exit 1
