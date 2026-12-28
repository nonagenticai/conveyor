#!/usr/bin/env bash
# Claims proof rule — the 2026-12-25 remediation U3.3 unit (conveyor#3737).
#
# @verify=CLAIMPROOF.1 a page-only observation never earns PROVEN and the gate refuses a PROVEN output without a hash-bound behavioural proof
# @verify=CLAIMPROOF.2 each behavioural proof kind proves a claim only when bound to a hashed receipt and real evidence; fabricated proofs are refused
# @verify=CLAIMPROOF.3 a project claim is PROVEN only on the authoritative snapshot with real behavioural evidence, scenarios run and closure true
# @verify=CLAIMPROOF.4 the regenerated ledger carries no page-existence PROVEN claim and passes the gate
#
# Offline only: no network, no gh, no live transport. Each scenario runs over pure rules and
# fixtures or reads the committed ledger and evidence. When the design-pack snapshot is
# installed, CLAIMPROOF.3 also re-probes the committed ledger against it.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  "" | CLAIMPROOF.1 | CLAIMPROOF.2 | CLAIMPROOF.3 | CLAIMPROOF.4) ;;
  *)
    echo "FAIL: unknown scenario $only (expected CLAIMPROOF.1|CLAIMPROOF.2|CLAIMPROOF.3|CLAIMPROOF.4)" >&2
    exit 2
    ;;
esac
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

runs() {
  [ -z "$only" ] && return 0
  [ "$1" = "$only" ] && return 0
  return 1
}

# ---------------------------------------------------------------- CLAIMPROOF.1
if runs CLAIMPROOF.1; then
  if python3 -I - <<'PY'
import importlib.util
import json
import pathlib

spec = importlib.util.spec_from_file_location("verify_claims", "scripts/verify-claims.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

page_row = {
    "id": "output:page-only",
    "kind": "output",
    "subject": "page-only",
    "verdict": "PROVEN",
    "verified_by": "verify-claims --outputs",
    "evidence": {
        "probe_id": "outputs-live",
        "sha256": "0" * 64,
        "recorded_at": "2026-12-09T10:00:00+00:00",
        "detail": {
            "status": 200,
            "gate": "ap-1",
            "gate_resolved": True,
            "page_proven": True,
            "author": "georgiedekker",
            "skeleton": False,
        },
    },
    "reason": "the gate names a recorded approval",
    "remediation_issue": None,
}
problem = module.output_proof_problem(page_row) or ""
assert "page existence proves the page" in problem, problem
refused = module.check_rows(
    {"schema": module.SCHEMA, "rows": [page_row]}, staleness=False
)
assert any("PROVEN output rests on page existence" in failure for failure in refused), refused
module.derive_output_claim(page_row)
assert page_row["verdict"] == "UNPROVEN", page_row["verdict"]
assert "page existence proves the page" in page_row["reason"], page_row["reason"]
assert page_row["remediation_issue"] == "#2997", page_row["remediation_issue"]
assert page_row["evidence"]["detail"]["gate_resolved"] is True

# The regenerated committed ledger carries no PROVEN output claim on page existence.
ledger = json.loads(pathlib.Path("docs/evidence/claims.json").read_text(encoding="utf-8"))
outputs = [row for row in ledger["rows"] if row.get("kind") == "output"]
assert outputs, "the ledger carries no output rows"
proven = [row["id"] for row in outputs if row.get("verdict") == "PROVEN"]
assert not proven, f"PROVEN output rows without a behavioural proof: {proven[:5]}"
page_only = [
    row
    for row in outputs
    if ((row.get("evidence") or {}).get("detail") or {}).get("gate_resolved") is True
]
assert page_only, "no page observation is recorded in the ledger"
for row in page_only:
    assert "page existence proves the page" in (row.get("reason") or ""), row["id"]
print(f"page-only rows {len(page_only)} remain UNPROVEN; 0 output rows are PROVEN on page existence")
PY
  then ok "CLAIMPROOF.1"; else bad "CLAIMPROOF.1"; fi
fi

# ---------------------------------------------------------------- CLAIMPROOF.2
if runs CLAIMPROOF.2; then
  if python3 -I - <<'PY'
import hashlib
import importlib.util
import json
import pathlib
import tempfile

spec = importlib.util.spec_from_file_location("verify_claims", "scripts/verify-claims.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
CARGO_TEST = "car" + "go test"

with tempfile.TemporaryDirectory() as tmp:
    root = pathlib.Path(tmp)
    script = root / "scripts" / "ci" / "tests" / "verify_claims_proof.sh"
    script.parent.mkdir(parents=True)
    script.write_text("#!/usr/bin/env bash\nexit 0\n", encoding="utf-8")
    receipt = root / "proof-receipt.json"
    receipt.write_text(json.dumps({"proof": "fixture", "read_back": {"ok": True}}), encoding="utf-8")
    digest = hashlib.sha256(receipt.read_bytes()).hexdigest()
    work_dir = root / "docs" / "design" / "data"
    work_dir.mkdir(parents=True)
    (work_dir / "work.json").write_text(
        json.dumps(
            {
                "runs": [
                    {
                        "id": "run-1",
                        "status": "succeeded",
                        "scenario_keys": ["P1.1", "a-scenario"],
                    },
                    {"id": "run-2", "status": "failed", "scenario_keys": ["P1.1"]},
                ]
            }
        ),
        encoding="utf-8",
    )
    proofs = {
        "scenario_run": {
            "kind": "scenario_run",
            "run_id": "run-1",
            "verify": "P1.1",
            "scenario_key": "a-scenario",
            "scenario_keys": ["P1.1", "a-scenario"],
            "status": "succeeded",
            "commit": "c" * 40,
        },
        "live_probe": {
            "kind": "live_probe",
            "command": "POST /api/actions/x/invocations",
            "exit": 200,
            "output_sha256": "0" * 64,
            "revision": "etag:e; manifest:2026-12-09T09:00:00Z",
            "verified_by": "verifier",
            "commit": "c" * 40,
        },
        "command_receipt": {
            "kind": "command_receipt",
            "command": "bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2",
            "exit": 0,
            "revision": "a" * 40,
            "output_sha256": "0" * 64,
            "verified_by": "verifier",
        },
        "ci_merge_sha": {
            "kind": "ci_merge_sha",
            "run_id": "12345",
            "head_sha": "b" * 40,
            "conclusion": "success",
            "check": "checks",
        },
    }

    def proof_commit(proof):
        kind = proof.get("kind")
        if kind == "command_receipt":
            return str(proof.get("revision") or "")
        if kind == "ci_merge_sha":
            return str(proof.get("head_sha") or "")
        return str(proof.get("commit") or "")

    def claimed_row(proof, *, file="proof-receipt.json", sha=None, commit=None, category="cat"):
        if sha is None and file == "proof-receipt.json":
            receipt.write_text(
                json.dumps(
                    {
                        "schema": "proof-receipt/v1",
                        "commit": proof_commit(proof),
                        "result": "pass",
                        "proof": proof,
                    }
                ),
                encoding="utf-8",
            )
            sha = hashlib.sha256(receipt.read_bytes()).hexdigest()
        if commit is None:
            commit = proof_commit(proof)
        evidence = {
            "probe_id": "outputs-live",
            "sha256": sha or digest,
            "recorded_at": "2026-12-09T10:00:00+00:00",
            "detail": {
                "status": 200,
                "gate": "ap-1",
                "gate_resolved": True,
                "page_proven": True,
                "author": "georgiedekker",
                "skeleton": False,
            },
            "proof": proof,
            "commit": commit,
        }
        if file is not None:
            evidence["file"] = file
        return {
            "id": f"output:{proof.get('kind', 'unknown')}",
            "kind": "output",
            "subject": f"{proof.get('kind', 'unknown')}",
            "category": category,
            "verdict": "PROVEN",
            "verified_by": "harness",
            "evidence": evidence,
            "reason": "behavioural proof recorded",
            "remediation_issue": None,
        }

    proven_rows = []
    for kind, proof in proofs.items():
        assert module.behavioural_proof_problem(proof, kind, root=root) is None, kind
        row = claimed_row(proof)
        assert module.output_proof_problem(row, root=root) is None, kind
        failures = module.check_rows(
            {"schema": module.SCHEMA, "rows": [row]}, staleness=False, root=root
        )
        assert failures == [], (kind, failures)
        proven_rows.append(row)

    prefixed = {
        **proofs["command_receipt"],
        "command": "T20_CI_EVIDENCE='123@abc 456@def' "
        + proofs["command_receipt"]["command"],
    }
    assert module.behavioural_proof_problem(prefixed, "command_receipt", root=root) is None

    # Malformed / fabricated proofs are refused by name: missing scenario_keys, an unknown or
    # failed run, `true`, a self-test, a record read, missing commit, bad CI conclusion, etc.
    malformed = (
        (
            "scenario_run",
            {k: v for k, v in proofs["scenario_run"].items() if k != "scenario_keys"},
            "scenario_keys",
        ),
        ("scenario_run", {**proofs["scenario_run"], "run_id": "run-404"}, "not recorded"),
        ("scenario_run", {**proofs["scenario_run"], "run_id": "run-2"}, "not succeeded"),
        (
            "scenario_run",
            {**proofs["scenario_run"], "verify": "P9.9", "scenario_key": ""},
            "do not carry",
        ),
        ("scenario_run", {**proofs["scenario_run"], "commit": ""}, "40-hex commit"),
        ("live_probe", {**proofs["live_probe"], "exit": 500}, "2xx"),
        ("live_probe", {**proofs["live_probe"], "revision": ""}, "revision"),
        ("command_receipt", {**proofs["command_receipt"], "command": "true"}, "trivial"),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": "python3 -I scripts/check-t15-tool-gate.py --self-test"},
            "self-test",
        ),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": "python3 scripts/programme-record.py --check --action pm.get"},
            "record read",
        ),
        ("command_receipt", {**proofs["command_receipt"], "exit": 1}, "not 0"),
        ("command_receipt", {**proofs["command_receipt"], "revision": "abc123"}, "40-hex"),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": "bash scripts/ci/tests/does_not_exist.sh"},
            "does not exist",
        ),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": "python3 -I scripts/ci/tests/does_not_exist.py"},
            "does not exist",
        ),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": "cargo test || true"},
            "shell control operator",
        ),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": "curl http://127.0.0.1:1 || true"},
            "shell control operator",
        ),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": "pytest -k ^$"},
            "matches no test",
        ),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": "pytest --collect-only"},
            "collect",
        ),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": "pytest -n 0"},
            "-n 0",
        ),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": CARGO_TEST + " | true"},
            "shell control operator",
        ),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": "(" + CARGO_TEST + ")"},
            "shell control operator",
        ),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": "env bash scripts/ci/tests/does_not_exist.sh"},
            "does not exist",
        ),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": "FOO=1 bash scripts/ci/tests/does_not_exist.sh"},
            "does not exist",
        ),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": "timeout 10 bash scripts/ci/tests/does_not_exist.sh"},
            "does not exist",
        ),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": "env python3 -I scripts/ci/tests/does_not_exist.py"},
            "does not exist",
        ),
        (
            "command_receipt",
            {
                **proofs["command_receipt"],
                "command": "env bash -c 'bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2'",
            },
            "resolvable behaviour target",
        ),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": f"env bash -c '({CARGO_TEST})'"},
            "resolvable behaviour target",
        ),
        ("command_receipt", {**proofs["command_receipt"], "command": "env pytest"}, "no test target file"),
        ("command_receipt", {**proofs["command_receipt"], "command": "go test ./..."}, "go.mod"),
        ("command_receipt", {**proofs["command_receipt"], "command": "bun test"}, "package.json"),
        ("command_receipt", {**proofs["command_receipt"], "command": "vitest run"}, "package.json"),
        ("command_receipt", {**proofs["command_receipt"], "command": "jest"}, "package.json"),
        ("command_receipt", {**proofs["command_receipt"], "command": "rspec"}, "Gemfile"),
        ("command_receipt", {**proofs["command_receipt"], "command": "mix test"}, "mix.exs"),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": "eval " + proofs["command_receipt"]["command"]},
            "shell wrapper",
        ),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": "sudo " + proofs["command_receipt"]["command"]},
            "shell wrapper",
        ),
        (
            "command_receipt",
            {**proofs["command_receipt"], "command": "xargs " + proofs["command_receipt"]["command"]},
            "shell wrapper",
        ),
        ("ci_merge_sha", {**proofs["ci_merge_sha"], "head_sha": "abc"}, "40-hex"),
        ("ci_merge_sha", {**proofs["ci_merge_sha"], "conclusion": "failure"}, "success"),
    )
    for kind, proof, needle in malformed:
        problem = module.behavioural_proof_problem(proof, kind, root=root) or ""
        assert needle in problem, (kind, needle, problem)
        row = claimed_row(proof)
        assert module.output_proof_problem(row, root=root) is not None, (kind, proof)
        failures = module.check_rows(
            {"schema": module.SCHEMA, "rows": [row]}, staleness=False, root=root
        )
        assert any("PROVEN output rests on page existence" in f for f in failures), (kind, failures)
    assert "not one of" in (
        module.behavioural_proof_problem({"kind": "page"}, "page") or ""
    )

    # A self-asserted JSON proof proves nothing: the hashed receipt file must exist and match.
    command_proof = proofs["command_receipt"]
    for change, needle in (
        ({"file": None}, "evidence.file is absent"),
        ({"file": "missing.json"}, "does not exist"),
        ({"sha256": "f" * 64}, "does not hash"),
    ):
        row = claimed_row(command_proof)
        if "file" in change:
            if change["file"] is None:
                row["evidence"].pop("file", None)
            else:
                row["evidence"]["file"] = change["file"]
        if "sha256" in change:
            row["evidence"]["sha256"] = change["sha256"]
        problem = module.output_proof_problem(row, root=root) or ""
        assert needle in problem, (change, problem)
        failures = module.check_rows(
            {"schema": module.SCHEMA, "rows": [row]}, staleness=False, root=root
        )
        assert any("PROVEN output rests on page existence" in f for f in failures), failures
    row = claimed_row(command_proof)
    row["evidence"].pop("commit", None)
    assert "evidence.commit is absent" in (module.output_proof_problem(row, root=root) or "")
    empty = root / "empty.json"
    empty.write_text("{}", encoding="utf-8")
    row = claimed_row(
        command_proof,
        file="empty.json",
        sha=hashlib.sha256(empty.read_bytes()).hexdigest(),
    )
    problem = module.output_proof_problem(row, root=root) or ""
    assert "carries no proof object" in problem, problem

    # Category rows are validated against their member rows, not recorded counters.
    category_row = {
        "id": "output-category:cat",
        "kind": "output-category",
        "subject": "cat",
        "category": "cat",
        "verdict": "PROVEN",
        "verified_by": "verify-claims --outputs --recategorize",
        "evidence": {
            "probe_id": "outputs-category",
            "sha256": "0" * 64,
            "recorded_at": "2026-12-09T10:00:00+00:00",
            "detail": {
                "sample": 1,
                "served": 1,
                "skeletons": 0,
                "unprovenance": 0,
                "false_sample": 0,
                "not_proven": 0,
            },
        },
        "reason": "1 sampled page(s) served, no skeleton, provenance recorded",
    }
    unproven_member = {
        "id": "output:member",
        "kind": "output",
        "evidence": {
            "probe_id": "outputs-live",
            "sha256": "0" * 64,
            "recorded_at": "2026-12-09T10:00:00+00:00",
            "detail": {
                "status": 200,
                "gate": "ap-1",
                "gate_resolved": True,
                "page_proven": True,
                "author": "georgiedekker",
                "skeleton": False,
            },
        },
        "subject": "member",
        "category": "cat",
        "verdict": "UNPROVEN",
        "reason": "page existence proves the page",
        "remediation_issue": "#2997",
    }
    assert "sampled member" in (
        module.category_proof_problem(category_row, [unproven_member], root=root) or ""
    )
    assert any(
        "outruns its sample" in f
        for f in module.check_rows(
            {"schema": module.SCHEMA, "rows": [category_row, unproven_member]},
            staleness=False,
            root=root,
        )
    )
    proven_member = {**proven_rows[2], "category": "cat", "subject": "member"}
    assert module.category_proof_problem(category_row, [proven_member], root=root) is None
    assert module.check_rows(
        {"schema": module.SCHEMA, "rows": [category_row, proven_member]},
        staleness=False,
        root=root,
    ) == []
print("all four behavioural proof kinds prove when hash-bound; each fabricated or malformed proof is refused")
PY
  then ok "CLAIMPROOF.2"; else bad "CLAIMPROOF.2"; fi
fi

# ---------------------------------------------------------------- CLAIMPROOF.3
if runs CLAIMPROOF.3; then
  if python3 -I - <<'PY'
import datetime as dt
import hashlib
import importlib.util
import json
import pathlib
import shutil
import tempfile
import tomllib

spec = importlib.util.spec_from_file_location("verify_claims", "scripts/verify-claims.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
truth = module.load_claim_truth()
NOW = dt.datetime(2026, 12, 11, 12, 0, tzinfo=dt.timezone.utc)
SNAP = "a" * 40
COMMAND = "bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2"
CARGO_TEST = "car" + "go test"


def build_root(
    tmp: pathlib.Path,
    *,
    command: str | None = COMMAND,
    snapshot: bool = True,
) -> pathlib.Path:
    script = tmp / "scripts" / "ci" / "tests" / "verify_claims_proof.sh"
    script.parent.mkdir(parents=True, exist_ok=True)
    script.write_text("#!/usr/bin/env bash\nexit 0\n", encoding="utf-8")
    manifest = tmp / "acceptance" / "programme" / "FIXTURE.toml"
    manifest.parent.mkdir(parents=True, exist_ok=True)
    gate_checks = ["FIXTURE-project"]
    checks = [
        {
            "id": "FIXTURE-project",
            "check": "project",
            "kind": "snapshot",
            "severity": "P0",
            "description": "the fixture project row",
            "result": "pass",
            "detail": "project row",
        }
    ]
    if command is not None:
        gate_checks.append("FIXTURE-gate")
        checks.append(
            {
                "id": "FIXTURE-gate",
                "kind": "command",
                "severity": "P0",
                "description": "the fixture behavioural gate",
                "command": command,
                "exit": 0,
                "result": "pass",
                "detail": "exit 0",
            }
        )
        manifest.write_text(
            '[project]\nkey = "FIXTURE"\nname = "FIXTURE"\ngate = "the fixture gate"\n'
            + "gate_checks = " + json.dumps(gate_checks) + "\n\n"
            + '[[check]]\nid = "FIXTURE-project"\ncheck = "project"\nseverity = "P0"\n\n'
            + '[[check]]\nid = "FIXTURE-gate"\nkind = "command"\nseverity = "P0"\n'
            + "command = " + json.dumps(command) + "\n",
            encoding="utf-8",
        )
    else:
        manifest.write_text(
            '[project]\nkey = "FIXTURE"\nname = "FIXTURE"\ngate = "the fixture gate"\n'
            + "gate_checks = " + json.dumps(gate_checks) + "\n\n"
            + '[[check]]\nid = "FIXTURE-project"\ncheck = "project"\nseverity = "P0"\n',
            encoding="utf-8",
        )
    receipt = tmp / "docs" / "evidence" / "rework" / "FIXTURE.json"
    receipt.parent.mkdir(parents=True, exist_ok=True)
    receipt.write_text(
        json.dumps(
            {
                "schema": "project-acceptance/v1",
                "project": "FIXTURE",
                "name": "FIXTURE",
                "gate": "the fixture gate",
                "generated_at": "2026-12-08T10:00:00+00:00",
                "snapshot": {
                    "path": "docs/design/data",
                    "git_sha": SNAP,
                    "generated_at": "2026-12-08T10:00:00+00:00",
                },
                "manifest": "acceptance/programme/FIXTURE.toml",
                "kind": "all",
                "checks": checks,
                "failures": [],
                "warnings": [],
                "verdict": "green",
            },
            indent=2,
            sort_keys=True,
        ),
        encoding="utf-8",
    )
    data = tmp / "docs" / "design" / "data"
    data.mkdir(parents=True, exist_ok=True)
    row = {
        "key": "FIXTURE",
        "id": "pid-FIXTURE",
        "status": "closed",
        "meta": {"measured_status": "built", "closure_outputs": ["closure-review"]},
    }
    (data / "programme.json").write_text(json.dumps({"projects": [row]}), encoding="utf-8")
    (data / "work.json").write_text(
        json.dumps(
            {
                "approvals": [
                    {
                        "id": "gate-closure-1",
                        "project_id": "pid-FIXTURE",
                        "gate": "closure",
                        "status": "approved",
                        "requested_by": "requester-1",
                        "created_at": "2026-12-01T00:00:00+00:00",
                    }
                ],
                "approval_decisions": [
                    {
                        "approval_id": "gate-closure-1",
                        "decision": "approve",
                        "approver_id": "approver-1",
                    }
                ],
                "boards": [],
                "cards": [],
                "runs": [],
                "run_steps": [],
            }
        ),
        encoding="utf-8",
    )
    (data / "manifest.json").write_text(
        json.dumps({"schema": "design-snapshot/v1", "git_sha": SNAP}), encoding="utf-8"
    )
    docs = tmp / "docs" / "design" / "docs"
    docs.mkdir(parents=True, exist_ok=True)
    (docs / "outputs.js").write_text(
        "window.CONVEYOR_OUTPUTS = "
        + json.dumps(
            {
                "outputs": [
                    {
                        "id": "review-FIXTURE",
                        "category": "closure-review",
                        "project_key": "FIXTURE",
                        "project_id": "pid-FIXTURE",
                        "title": "FIXTURE closure review",
                        "published_at": "2026-12-02T00:00:00+00:00",
                        "path": "docs/output-review.html",
                    }
                ]
            }
        )
        + ";\n",
        encoding="utf-8",
    )
    (docs / "output-review.html").write_text(
        '<main><h2>Open items</h2><p>None.</p>'
        "<h2>Decision</h2><p>Close on the recorded evidence.</p></main>",
        encoding="utf-8",
    )
    seed = tmp / "seed"
    seed.mkdir(parents=True, exist_ok=True)
    (seed / "programme.json").write_text(json.dumps({"projects": [row]}), encoding="utf-8")
    return tmp


def ledger_row() -> dict:
    return {
        "schema": "claims/v1",
        "evidence_window_days": 30,
        "rows": [
            {
                "id": "project:FIXTURE",
                "kind": "project",
                "subject": "FIXTURE",
                "title": "FIXTURE",
                "source": "seed/programme.json",
                "claim": "the project FIXTURE is delivered to its acceptance row",
                "probe": "fixture",
                "claimed_status": "built",
                "verdict": "UNPROVEN",
                "reason": "no probe recorded",
                "evidence": None,
                "verified_by": None,
                "remediation_issue": None,
            }
        ],
    }


def probe(root: pathlib.Path) -> tuple[dict, int]:
    ledger = ledger_row()
    unproven = module.probe_projects(ledger, root, now=NOW)
    return ledger["rows"][0], unproven


with tempfile.TemporaryDirectory() as tmp:
    base = pathlib.Path(tmp)
    # Positive: a manifest-declared behavioural command at the snapshot commit with clean
    # closure truth proves the fixture project.
    root = build_root(base / "good")
    row, unproven = probe(root)
    assert (unproven, row["verdict"]) == (0, "PROVEN"), (unproven, row["verdict"], row["reason"])

    # Snapshot checks only (no behavioural evidence) are not proof.
    root = build_root(base / "page-only", command=None)
    row, unproven = probe(root)
    assert row["verdict"] == "UNPROVEN" and "no qualifying behavioural evidence" in row["reason"], row["reason"]

    # A file-shape check and a `true` command are refused.
    root = build_root(base / "trivial-command", command="true")
    row, unproven = probe(root)
    assert row["verdict"] == "UNPROVEN" and "trivial" in row["reason"], row["reason"]

    for label, command, needle in (
        ("missing-bash", "bash scripts/ci/tests/does_not_exist.sh", "does not exist"),
        ("missing-python", "python3 -I scripts/ci/tests/does_not_exist.py", "does not exist"),
        (
            "masked-or",
            "bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2 || true",
            "shell control operator",
        ),
        ("masked-cargo", "cargo test || true", "shell control operator"),
        ("masked-curl", "curl http://127.0.0.1:1 || true", "shell control operator"),
        ("vacuous-k", "pytest -k ^$", "matches no test"),
        ("collect-only", "pytest --collect-only", "collect"),
        ("zero-workers", "pytest -n 0", "-n 0"),
        ("env-bash-missing", "env bash scripts/ci/tests/does_not_exist.sh", "does not exist"),
        ("assign-bash-missing", "FOO=1 bash scripts/ci/tests/does_not_exist.sh", "does not exist"),
        (
            "timeout-bash-missing",
            "timeout 10 bash scripts/ci/tests/does_not_exist.sh",
            "does not exist",
        ),
        (
            "env-python-missing",
            "env python3 -I scripts/ci/tests/does_not_exist.py",
            "does not exist",
        ),
        (
            "env-bash-c",
            "env bash -c 'bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2'",
            "resolvable behaviour target",
        ),
        (
            "env-bash-c-subshell",
            f"env bash -c '({CARGO_TEST})'",
            "resolvable behaviour target",
        ),
        ("env-pytest", "env pytest", "no test target file"),
        ("go-test-no-project", "go test ./...", "go.mod"),
        ("bun-test-no-project", "bun test", "package.json"),
        ("vitest-no-project", "vitest run", "package.json"),
        ("jest-no-project", "jest", "package.json"),
        ("rspec-no-project", "rspec", "Gemfile"),
        ("mix-test-no-project", "mix test", "mix.exs"),
        ("eval-wrapper", "eval " + COMMAND, "shell wrapper"),
        ("sudo-wrapper", "sudo " + COMMAND, "shell wrapper"),
        ("xargs-wrapper", "xargs " + COMMAND, "shell wrapper"),
    ):
        root = build_root(base / f"bad-{label}", command=command)
        row, unproven = probe(root)
        assert row["verdict"] == "UNPROVEN" and needle in row["reason"], (label, row["reason"])

    # Safe prefixes are stripped: a variable-assignment prefix (as the T20 manifests use)
    # still resolves the actual command and its existing target.
    root = build_root(base / "prefixed", command="T20_CI_EVIDENCE='123@abc 456@def' " + COMMAND)
    row, unproven = probe(root)
    assert (unproven, row["verdict"]) == (0, "PROVEN"), (row["verdict"], row["reason"])

    root = build_root(base / "file-shape", command=None)
    receipt_path = root / "docs" / "evidence" / "rework" / "FIXTURE.json"
    receipt_doc = json.loads(receipt_path.read_text(encoding="utf-8"))
    receipt_doc["checks"].append(
        {"id": "FIXTURE-file", "check": "file_exists", "kind": "file_exists", "result": "pass"}
    )
    receipt_path.write_text(json.dumps(receipt_doc), encoding="utf-8")
    row, unproven = probe(root)
    assert row["verdict"] == "UNPROVEN" and "file-shape/file-existence" in row["reason"], row["reason"]

    # A receipt at an older snapshot is stale, not green.
    root = build_root(base / "stale")
    manifest = root / "docs" / "design" / "data" / "manifest.json"
    manifest.write_text(json.dumps({"schema": "design-snapshot/v1", "git_sha": "b" * 40}), encoding="utf-8")
    row, unproven = probe(root)
    assert row["verdict"] == "UNPROVEN" and "stale" in row["reason"], row["reason"]

    # Absent snapshot fails closed: the stale S05 receipt cannot be PROVEN without the pack.
    root = build_root(base / "no-snapshot")
    for rel in (
        "docs/design/data/manifest.json",
        "docs/design/data/programme.json",
        "docs/design/data/work.json",
        "docs/design/docs/outputs.js",
    ):
        (root / rel).unlink()
    row, unproven = probe(root)
    assert row["verdict"] == "UNPROVEN", row
    assert "snapshot is absent" in row["reason"].lower(), row["reason"]
    # And the committed stale S05 receipt is refused by the same fail-closed rule with no pack.
    bare = build_root(base / "bare-s05")
    for rel in (
        "docs/design/data/manifest.json",
        "docs/design/data/programme.json",
        "docs/design/data/work.json",
        "docs/design/docs/outputs.js",
    ):
        (bare / rel).unlink()
    shutil.copy(
        pathlib.Path("acceptance/programme/S05.toml"),
        bare / "acceptance" / "programme" / "S05.toml",
    )
    (bare / "docs" / "evidence" / "rework" / "S05.json").write_bytes(
        pathlib.Path("docs/evidence/rework/S05.json").read_bytes()
    )
    s05 = json.loads((bare / "docs" / "evidence" / "rework" / "S05.json").read_text(encoding="utf-8"))
    s05_problems = truth.project_proof_problems(
        bare, "S05", s05, dt.datetime(2026, 12, 25, 12, 0, tzinfo=dt.timezone.utc), 30
    )
    assert s05_problems and "snapshot is absent" in s05_problems[0].lower(), s05_problems

    # A declared work package scenario needs a succeeded scenario run keyed by its @verify id.
    root = build_root(base / "scenario")
    work_path = root / "docs" / "design" / "data" / "work.json"
    work = json.loads(work_path.read_text(encoding="utf-8"))
    work["boards"] = [{"id": "b1", "project_id": "pid-FIXTURE"}]
    work["cards"] = [
        {
            "id": "c1",
            "board_id": "b1",
            "spec": {"scenarios": [{"key": "a-scenario", "verify": "FX.1"}]},
        }
    ]
    work_path.write_text(json.dumps(work), encoding="utf-8")
    row, unproven = probe(root)
    assert row["verdict"] == "UNPROVEN", row
    assert "FX.1" in row["reason"] and "no succeeded scenario run" in row["reason"], row["reason"]
    work["runs"] = [
        {"id": "r1", "project_id": "pid-FIXTURE", "status": "failed", "scenario_keys": ["FX.1"]}
    ]
    work_path.write_text(json.dumps(work), encoding="utf-8")
    row, unproven = probe(root)
    assert row["verdict"] == "UNPROVEN" and "recorded attempts are failed" in row["reason"], row["reason"]
    for keys in (["FX.1"], ["a-scenario"]):
        work["runs"] = [
            {"id": "r2", "project_id": "pid-FIXTURE", "status": "succeeded", "scenario_keys": keys}
        ]
        work_path.write_text(json.dumps(work), encoding="utf-8")
        row, unproven = probe(root)
        assert (unproven, row["verdict"]) == (0, "PROVEN"), (keys, row["reason"])

    # Open closure truth blocks PROVEN.
    root = build_root(base / "closure")
    review = root / "docs" / "design" / "docs" / "output-review.html"
    review.write_text(
        "<main><h2>Open items</h2><ul><li>an open item</li></ul>"
        "<h2>Decision</h2><p>Close.</p></main>",
        encoding="utf-8",
    )
    row, unproven = probe(root)
    assert row["verdict"] == "UNPROVEN" and "open item" in row["reason"], row["reason"]

    # Project CI commits bind to the snapshot git_sha; live-probe receipts carry the commit
    # and URL/action they were taken at. Fabricated `"b"*40` and bare `{status, read_back}`
    # receipts are refused.
    root = build_root(base / "ci-probe")
    ci_manifest = {
        "project": {"gate_checks": ["FIXTURE-ci"]},
        "check": [{"id": "FIXTURE-ci", "kind": "ci"}],
    }
    bad_ci = {
        "id": "FIXTURE-ci",
        "kind": "ci",
        "run_id": "12345",
        "head_sha": "b" * 40,
        "conclusion": "success",
        "result": "pass",
    }
    problem = truth.behavioural_check_problem(
        bad_ci, manifest=ci_manifest, root=root, project_key="FIXTURE"
    ) or ""
    assert "snapshot git_sha" in problem, problem
    good_ci = {**bad_ci, "head_sha": SNAP}
    assert truth.behavioural_check_problem(
        good_ci, manifest=ci_manifest, root=root, project_key="FIXTURE"
    ) is None
    live_manifest = {
        "project": {"gate_checks": ["FIXTURE-probe"]},
        "check": [{"id": "FIXTURE-probe", "kind": "live_probe"}],
    }
    probe_file = root / "probe.json"
    probe_file.write_text(json.dumps({"status": 200, "read_back": {}}), encoding="utf-8")
    bare_probe_check = {
        "id": "FIXTURE-probe",
        "kind": "live_probe",
        "receipt": "probe.json",
        "sha256": hashlib.sha256(probe_file.read_bytes()).hexdigest(),
        "result": "pass",
    }
    problem = truth.behavioural_check_problem(
        bare_probe_check, manifest=live_manifest, root=root, project_key="FIXTURE"
    ) or ""
    assert "commit it was taken at" in problem, problem
    probe_file.write_text(
        json.dumps(
            {
                "status": 200,
                "commit": SNAP,
                "url": "https://example.invalid/api/health",
                "read_back": {"ok": True},
            }
        ),
        encoding="utf-8",
    )
    good_probe_check = {
        **bare_probe_check,
        "sha256": hashlib.sha256(probe_file.read_bytes()).hexdigest(),
    }
    assert truth.behavioural_check_problem(
        good_probe_check, manifest=live_manifest, root=root, project_key="FIXTURE"
    ) is None

# The committed ledger on the accepted-baseline snapshot (3d38a377cf): T1, T2, T3 and T10 are
# PROVEN on qualifying behavioural evidence (their manifest-declared harnesses plus scope
# coverage and keyed scenario runs); T15's green receipt rests on a record read and a self-test
# and is honestly UNPROVEN; T20 lacks a succeeded scenario run; S05 is stale (72c77c5a27) and
# carries no qualifying behavioural evidence.
ledger = json.loads(pathlib.Path("docs/evidence/claims.json").read_text(encoding="utf-8"))
rows = {row["id"]: row for row in ledger["rows"]}
t15 = rows.get("project:T15") or {}
assert t15.get("verdict") == "UNPROVEN", (t15.get("verdict"), t15.get("reason"))
reason15 = str(t15.get("reason") or "")
assert "no qualifying behavioural evidence" in reason15, reason15
assert "record read" in reason15 or "self-test" in reason15, reason15
manifest15 = tomllib.loads(pathlib.Path("acceptance/programme/T15.toml").read_text(encoding="utf-8"))
assert "T15-wsjf" in manifest15["project"]["gate_checks"], manifest15["project"]["gate_checks"]
receipt = json.loads(pathlib.Path("docs/evidence/rework/T15.json").read_text(encoding="utf-8"))
assert receipt.get("verdict") == "green", receipt.get("verdict")
assert receipt.get("failures") == [], receipt.get("failures")
assert receipt.get("snapshot", {}).get("git_sha") == "3d38a377cf71c0afb8c06846e83e67f083e7143f", receipt.get("snapshot")
t20 = rows.get("project:T20") or {}
assert t20.get("verdict") == "UNPROVEN" and "has no succeeded scenario run" in str(t20.get("reason") or ""), t20.get("reason")
s05 = rows.get("project:S05") or {}
reason05 = str(s05.get("reason") or "")
assert s05.get("verdict") == "UNPROVEN" and "stale" in reason05, reason05
assert "no qualifying behavioural evidence" in reason05, reason05
manifest05 = tomllib.loads(pathlib.Path("acceptance/programme/S05.toml").read_text(encoding="utf-8"))
assert "S05-wsjf" in manifest05["project"]["gate_checks"], manifest05["project"]["gate_checks"]
proven_projects = sorted(key for key, row in rows.items() if key.startswith("project:") and row.get("verdict") == "PROVEN")
assert proven_projects == ["project:T1", "project:T10", "project:T2", "project:T3"], proven_projects

# When the design-pack snapshot is installed, re-probe the committed ledger against it: no
# project is PROVEN and no red receipt flips back.
manifest_path = pathlib.Path("docs/design/data/manifest.json")
if manifest_path.is_file():
    NOW_REPO = dt.datetime(2026, 12, 25, 12, 0, tzinfo=dt.timezone.utc)
    copy = json.loads(json.dumps(ledger))
    unproven = module.probe_projects(copy, pathlib.Path("."), now=NOW_REPO)
    reprobed = {row["id"]: row for row in copy["rows"]}
    assert reprobed["project:T15"]["verdict"] == "UNPROVEN", reprobed["project:T15"]["reason"]
    assert reprobed["project:S05"]["verdict"] == "UNPROVEN", reprobed["project:S05"]["reason"]
    assert sorted(
        row["id"]
        for row in copy["rows"]
        if row.get("kind") == "project" and row.get("verdict") == "PROVEN"
    ) == ["project:T1", "project:T10", "project:T2", "project:T3"]
    print(f"project proof rule: T1/T2/T3/T10 PROVEN; T15/T20/S05 honestly UNPROVEN; re-probe live {unproven} unproven")
else:
    print("project proof rule: T15/T20/S05 honestly UNPROVEN, T1/T2/T3/T10 PROVEN; pack absent, committed record checked")
PY
  then ok "CLAIMPROOF.3"; else bad "CLAIMPROOF.3"; fi
fi

# ---------------------------------------------------------------- CLAIMPROOF.4
if runs CLAIMPROOF.4; then
  # A bare checkout has no design-pack snapshot (it is gitignored); opt in to skipping ONLY
  # the snapshot-absent refusal there. With the snapshot installed the strict default stands.
  check_args=(--check)
  [ -f docs/design/data/manifest.json ] || check_args+=(--allow-absent-snapshot)
  out="$(python3 -I scripts/verify-claims.py "${check_args[@]}" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    printf '%s\n' "$out" | tail -20 >&2
    bad "CLAIMPROOF.4 — verify-claims --check exited $rc"
  elif python3 -I - <<'PY'
import json
import pathlib

ledger = json.loads(pathlib.Path("docs/evidence/claims.json").read_text(encoding="utf-8"))
assert ledger.get("schema") == "claims/v1"
rows = ledger["rows"]
outputs = [row for row in rows if row.get("kind") == "output"]
categories = [row for row in rows if row.get("kind") == "output-category"]
projects = {row["subject"]: row for row in rows if row.get("kind") == "project"}
assert len(outputs) == 2227, f"output rows {len(outputs)}"
assert not [row for row in outputs if row.get("verdict") == "PROVEN"], "a PROVEN output remains"
assert not [row for row in categories if row.get("verdict") == "PROVEN"], "a PROVEN category remains"
proven_projects = sorted(key for key, row in projects.items() if row.get("verdict") == "PROVEN")
assert proven_projects == ["T1", "T10", "T2", "T3"], f"unexpected PROVEN projects: {proven_projects}"
assert projects["T15"]["verdict"] == "UNPROVEN"
assert all(row.get("remediation_issue") == "#2997" for row in outputs), "an output row lacks its owner"
assert all(row.get("remediation_issue") == "#2997" for row in categories), "a category row lacks its owner"
assert all(
    row.get("remediation_issue") == "#2997"
    for row in projects.values()
    if row.get("verdict") != "PROVEN"
), "a non-PROVEN project row lacks its owner"
# Every PROVEN row carries evidence and a verifier; the gate has already validated its proof.
for row in rows:
    if row.get("verdict") != "PROVEN":
        continue
    assert row.get("verified_by"), row["id"]
    assert isinstance(row.get("evidence"), dict) and row["evidence"], row["id"]
print(
    f"ledger: 0 PROVEN outputs, 0 PROVEN categories, PROVEN projects: {proven_projects}; "
    f"{sum(1 for row in rows if row.get('verdict') == 'PROVEN')} PROVEN rows carry evidence"
)
PY
  then ok "CLAIMPROOF.4"; else bad "CLAIMPROOF.4 — ledger invariants failed"; fi
fi

[ "$fail" -eq 0 ] && echo "ok: all"
exit "$fail"
