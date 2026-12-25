#!/usr/bin/env bash
# Claims proof rule — the 2026-12-25 remediation U3.3 unit (conveyor#3737).
#
# @verify=CLAIMPROOF.1 a page-only observation never earns PROVEN and the gate refuses a PROVEN output without a behavioural proof
# @verify=CLAIMPROOF.2 each behavioural proof kind proves a claim and a malformed proof is refused
# @verify=CLAIMPROOF.3 a project claim is PROVEN only on a fresh behavioural receipt with its scenarios run and closure true
# @verify=CLAIMPROOF.4 the regenerated ledger carries no page-existence PROVEN claim and passes the gate
#
# Offline only: no network, no gh, no live transport. Each scenario runs over pure rules and
# fixtures or reads the committed ledger and evidence. When the design-pack snapshot is
# installed, CLAIMPROOF.3 also re-probes the committed ledger against it.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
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
import importlib.util

spec = importlib.util.spec_from_file_location("verify_claims", "scripts/verify-claims.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

proofs = {
    "scenario_run": {
        "kind": "scenario_run",
        "run_id": "run-1",
        "verify": "P1.1",
        "scenario_key": "a-scenario",
        "scenario_keys": ["P1.1", "a-scenario"],
        "status": "succeeded",
    },
    "live_probe": {
        "kind": "live_probe",
        "command": "POST /api/actions/x/invocations",
        "exit": 200,
        "output_sha256": "0" * 64,
        "revision": "etag:e; manifest:2026-12-09T09:00:00Z",
        "verified_by": "verifier",
    },
    "command_receipt": {
        "kind": "command_receipt",
        "command": "python3 scripts/check-example.py",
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
for kind, proof in proofs.items():
    problem = module.behavioural_proof_problem(proof, kind)
    assert problem is None, (kind, problem)
    row = {
        "id": f"output:{kind}",
        "kind": "output",
        "subject": kind,
        "verdict": "PROVEN",
        "verified_by": "harness",
        "evidence": {
            "probe_id": "outputs-live",
            "sha256": "0" * 64,
            "recorded_at": "2026-12-09T10:00:00+00:00",
            "detail": {"status": 200, "gate": "ap-1", "gate_resolved": True},
            "proof": proof,
        },
        "reason": f"behavioural proof recorded ({kind})",
        "remediation_issue": None,
    }
    assert module.output_proof_problem(row) is None, kind
    failures = module.check_rows(
        {"schema": module.SCHEMA, "rows": [row]}, staleness=False
    )
    assert failures == [], (kind, failures)

malformed = (
    ({**proofs["scenario_run"], "status": "failed"}, "not succeeded"),
    ({**proofs["scenario_run"], "run_id": ""}, "run_id"),
    ({**proofs["scenario_run"], "verify": "", "scenario_key": ""}, "@verify"),
    ({**proofs["live_probe"], "exit": 500}, "2xx"),
    ({**proofs["live_probe"], "output_sha256": "nope"}, "sha256"),
    ({**proofs["live_probe"], "revision": ""}, "revision"),
    ({**proofs["command_receipt"], "exit": 1}, "not 0"),
    ({**proofs["command_receipt"], "revision": "abc123"}, "40-hex"),
    ({**proofs["command_receipt"], "output_sha256": ""}, "sha256"),
    ({**proofs["ci_merge_sha"], "head_sha": "abc"}, "40-hex"),
    ({**proofs["ci_merge_sha"], "conclusion": "failure"}, "success"),
    ({**proofs["ci_merge_sha"], "run_id": ""}, "run_id"),
)
for proof, needle in malformed:
    kind = proof["kind"]
    problem = module.behavioural_proof_problem(proof, kind) or ""
    assert needle in problem, (proof, needle, problem)
    row = {
        "id": f"output:bad-{kind}",
        "kind": "output",
        "subject": f"bad-{kind}",
        "verdict": "PROVEN",
        "verified_by": "harness",
        "evidence": {
            "probe_id": "outputs-live",
            "sha256": "0" * 64,
            "recorded_at": "2026-12-09T10:00:00+00:00",
            "detail": {"status": 200, "gate": "ap-1", "gate_resolved": True},
            "proof": proof,
        },
        "reason": "bad proof",
        "remediation_issue": None,
    }
    failures = module.check_rows(
        {"schema": module.SCHEMA, "rows": [row]}, staleness=False
    )
    assert any("PROVEN output rests on page existence" in f for f in failures), (proof, failures)
assert "not one of" in (
    module.behavioural_proof_problem({"kind": "page"}, "page") or ""
)
print("all four behavioural proof kinds prove; each malformed proof is refused by name")
PY
  then ok "CLAIMPROOF.2"; else bad "CLAIMPROOF.2"; fi
fi

# ---------------------------------------------------------------- CLAIMPROOF.3
if runs CLAIMPROOF.3; then
  if python3 -I - <<'PY'
import datetime as dt
import importlib.util
import json
import pathlib
import tempfile

spec = importlib.util.spec_from_file_location("verify_claims", "scripts/verify-claims.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
NOW = dt.datetime(2026, 12, 11, 12, 0, tzinfo=dt.timezone.utc)
SNAP = "a" * 40


def build_root(tmp: pathlib.Path, *, behavioural: bool = True, checks=None) -> pathlib.Path:
    manifest = tmp / "acceptance" / "programme" / "FIXTURE.toml"
    manifest.parent.mkdir(parents=True, exist_ok=True)
    manifest.write_text(
        '[project]\nkey = "FIXTURE"\nname = "FIXTURE"\ngate = "the fixture gate"\n'
        'gate_checks = ["FIXTURE-project"]\n\n'
        '[[check]]\nid = "FIXTURE-project"\ncheck = "project"\nseverity = "P0"\n',
        encoding="utf-8",
    )
    receipt = tmp / "docs" / "evidence" / "rework" / "FIXTURE.json"
    receipt.parent.mkdir(parents=True, exist_ok=True)
    default_checks = [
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
    if behavioural:
        default_checks.append(
            {
                "id": "FIXTURE-gate",
                "kind": "command",
                "severity": "P0",
                "description": "the fixture behavioural gate",
                "command": "true",
                "exit": 0,
                "result": "pass",
                "detail": "exit 0",
            }
        )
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
                "checks": checks if checks is not None else default_checks,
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
    (data / "programme.json").write_text(
        json.dumps({"projects": [row]}), encoding="utf-8"
    )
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
        json.dumps({"schema": "design-snapshot/v1", "git_sha": SNAP}),
        encoding="utf-8",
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
    (seed / "programme.json").write_text(
        json.dumps({"projects": [row]}), encoding="utf-8"
    )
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
    root = build_root(pathlib.Path(tmp))
    row, unproven = probe(root)
    assert (unproven, row["verdict"]) == (0, "PROVEN"), (unproven, row["verdict"], row["reason"])

    # A page-only receipt (snapshot checks, no behavioural check) is not proof.
    root = build_root(pathlib.Path(tmp) / "page-only", behavioural=False)
    row, unproven = probe(root)
    assert row["verdict"] == "UNPROVEN" and "no behavioural check" in row["reason"], row["reason"]

    # A file-shape check is not behavioural proof.
    file_checks = [
        {
            "id": "FIXTURE-file",
            "check": "file_exists",
            "kind": "file_exists",
            "result": "pass",
            "detail": "exists",
        },
        {
            "id": "FIXTURE-gate",
            "kind": "command",
            "command": "true",
            "exit": 0,
            "result": "pass",
        },
    ]
    root = build_root(pathlib.Path(tmp) / "file-shape", checks=file_checks)
    row, unproven = probe(root)
    assert row["verdict"] == "UNPROVEN" and "file-shape/file-existence" in row["reason"], row["reason"]

    # A receipt at an older snapshot is stale, not green.
    root = build_root(pathlib.Path(tmp) / "stale")
    manifest = root / "docs" / "design" / "data" / "manifest.json"
    manifest.write_text(json.dumps({"schema": "design-snapshot/v1", "git_sha": "b" * 40}), encoding="utf-8")
    row, unproven = probe(root)
    assert row["verdict"] == "UNPROVEN" and "stale" in row["reason"], row["reason"]

    # A declared work package scenario needs a succeeded scenario run keyed by its @verify id.
    root = build_root(pathlib.Path(tmp) / "scenario")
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
    assert row["verdict"] == "UNPROVEN" and "FX.1" in row["reason"], row["reason"]
    assert "no succeeded scenario run" in row["reason"], row["reason"]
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
    root = build_root(pathlib.Path(tmp) / "closure")
    review = root / "docs" / "design" / "docs" / "output-review.html"
    review.write_text(
        "<main><h2>Open items</h2><ul><li>an open item</li></ul>"
        "<h2>Decision</h2><p>Close.</p></main>",
        encoding="utf-8",
    )
    row, unproven = probe(root)
    assert row["verdict"] == "UNPROVEN" and "open item" in row["reason"], row["reason"]

# The committed ledger and receipts: T15 is PROVEN on a behavioural receipt at its snapshot;
# S05 is UNPROVEN because its receipt names an older snapshot.
ledger = json.loads(pathlib.Path("docs/evidence/claims.json").read_text(encoding="utf-8"))
rows = {row["id"]: row for row in ledger["rows"]}
t15 = rows.get("project:T15") or {}
assert t15.get("verdict") == "PROVEN", (t15.get("verdict"), t15.get("reason"))
receipt = json.loads(pathlib.Path("docs/evidence/rework/T15.json").read_text(encoding="utf-8"))
assert receipt.get("verdict") == "green", receipt.get("verdict")
behavioural = [
    check
    for check in receipt.get("checks", [])
    if check.get("kind") == "command" and check.get("result") == "pass" and check.get("exit") == 0
]
assert behavioural, "T15 receipt carries no command receipt at its snapshot commit"
assert t15["evidence"]["detail"]["snapshot_sha"] == receipt["snapshot"]["git_sha"]
s05 = rows.get("project:S05") or {}
assert s05.get("verdict") == "UNPROVEN" and "stale" in (s05.get("reason") or ""), s05.get("reason")

# When the design-pack snapshot is installed, re-probe the committed ledger against it.
manifest_path = pathlib.Path("docs/design/data/manifest.json")
if manifest_path.is_file():
    t15_root = pathlib.Path(".")
    NOW_REPO = dt.datetime(2026, 12, 25, 12, 0, tzinfo=dt.timezone.utc)
    copy = json.loads(json.dumps(ledger))
    unproven = module.probe_projects(copy, t15_root, now=NOW_REPO)
    reprobed = {row["id"]: row for row in copy["rows"]}
    assert reprobed["project:T15"]["verdict"] == "PROVEN", reprobed["project:T15"]["reason"]
    assert reprobed["project:S05"]["verdict"] == "UNPROVEN", reprobed["project:S05"]["reason"]
    print(
        f"project proof rule: T15 PROVEN; stale/page-only/unrun-scenario refused; "
        f"re-probe live {unproven} unproven"
    )
else:
    print("project proof rule: T15 PROVEN and stale S05 refused; pack absent, committed record checked")
PY
  then ok "CLAIMPROOF.3"; else bad "CLAIMPROOF.3"; fi
fi

# ---------------------------------------------------------------- CLAIMPROOF.4
if runs CLAIMPROOF.4; then
  out="$(python3 -I scripts/verify-claims.py --check 2>&1)"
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
assert len(outputs) == 2220, f"output rows {len(outputs)}"
assert not [row for row in outputs if row.get("verdict") == "PROVEN"], "a PROVEN output remains"
assert not [row for row in categories if row.get("verdict") == "PROVEN"], "a PROVEN category remains"
assert all(row.get("remediation_issue") == "#2997" for row in outputs), "an output row lacks its owner"
assert all(row.get("remediation_issue") == "#2997" for row in categories), "a category row lacks its owner"
projects = {row["subject"]: row for row in rows if row.get("kind") == "project"}
proven_projects = sorted(key for key, row in projects.items() if row.get("verdict") == "PROVEN")
assert proven_projects == ["T13", "T14", "T15", "T16", "T6", "T7"], proven_projects
assert projects["T15"]["verdict"] == "PROVEN"
# Every PROVEN row carries evidence and a verifier; the gate has already validated its proof.
for row in rows:
    if row.get("verdict") != "PROVEN":
        continue
    assert row.get("verified_by"), row["id"]
    assert isinstance(row.get("evidence"), dict) and row["evidence"], row["id"]
print(
    f"ledger: 0 PROVEN outputs, 0 PROVEN categories, {len(proven_projects)} PROVEN projects "
    f"({', '.join(proven_projects)}); every PROVEN row carries evidence"
)
PY
  then ok "CLAIMPROOF.4"; else bad "CLAIMPROOF.4 — ledger invariants failed"; fi
fi

[ "$fail" -eq 0 ] && echo "ok: all"
exit "$fail"
