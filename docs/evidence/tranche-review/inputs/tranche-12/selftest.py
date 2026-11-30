#!/usr/bin/env python3
"""Self-test for the tranche-12 evidence deriver and the review runner's dry path.

    python3 selftest.py            # every case, then the runner DRY path
    python3 selftest.py --emit DIR # write the positive fixture to DIR and stop

Cases: the positive path (three validated classes, zero-open member count, exit detail); a
stale exit sha, a wrong tranche, a non-ready exit, an open member package, an empty class and a
non-40-hex manifest sha each exit 2. The runner case proves `DRY=1` assembles the five payloads
with the four headings and never invokes the record binary (BIN=/bin/false would fail loudly).
"""
import argparse
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
EVIDENCE = HERE / "evidence.py"
RUNNER = HERE / "run-review.sh"
SHA = "d23efc0e854d0a0c643dc590155035be4fdc33df"
T15 = "00000000-0000-4000-8000-000000000002"
T12 = "00000000-0000-4000-8000-000000000003"
PROGRAMME = "00000000-0000-4000-8000-000000000001"
APPROVED_BY = "00000000-0000-4000-8000-000000000099"


def write_fixture(root: Path) -> dict:
    data = root / "data"
    data.mkdir(parents=True)
    programme = {
        "programme": [{"id": PROGRAMME}],
        "projects": [{"id": T15, "key": "T15"}, {"id": T12, "key": "T12"}],
    }
    msp = {
        "programme_baselines": [
            {"id": "00000000-0000-4000-8000-000000000010", "programme_id": PROGRAMME,
             "kind": "management", "approved_by": APPROVED_BY},
        ],
        "benefit_profiles": [
            {"id": "00000000-0000-4000-8000-000000000020", "programme_id": PROGRAMME,
             "reference": "B1", "status": "active"},
        ],
        "register_items": [
            {"id": "00000000-0000-4000-8000-000000000030", "kind": "risk",
             "project_id": T15, "status": "open"},
        ],
        "project_baselines": [
            {"id": "00000000-0000-4000-8000-000000000040", "project_id": T15,
             "kind": "scope", "approved_by": APPROVED_BY},
        ],
        "benefit_realisation": [],
        "tranches": [
            {"id": "tr-12", "number": 12, "state": "authorised"},
            {"id": "tr-13", "number": 13, "state": "planned"},
        ],
        "cadences": [
            {"id": "00000000-0000-4000-8000-000000000050", "kind": "demo",
             "state": "materialised", "period": "tranche-12"},
        ],
    }
    manifest = {"git_sha": SHA, "migration": {"version": 116, "description": "self-test"}}
    (data / "programme.json").write_text(json.dumps(programme))
    (data / "msp.json").write_text(json.dumps(msp))
    (data / "manifest.json").write_text(json.dumps(manifest))
    exit_doc = {
        "schema": "tranche-exit/v1", "tranche": 12, "snapshot_sha": SHA,
        "members": [{"key": "T15", "state": "green", "reason": "16 checks"}],
        "ready": True, "blocking": [],
    }
    (root / "exit.json").write_text(json.dumps(exit_doc))
    # A gap on T12 (not a tranche-12 member) proves the zero-open filter is member-scoped.
    audit = {"snapshot": {"git_sha": SHA}, "counts": {"P0": 1, "P1": 2, "P2": 0},
             "gaps": [{"rule": "mandatory_artefacts", "severity": "P1", "subject": "T12"}]}
    (root / "audit.json").write_text(json.dumps(audit))
    return {"data": data, "exit": root / "exit.json", "audit": root / "audit.json"}


def run_evidence(fixture: dict, extra=()) -> subprocess.CompletedProcess:
    return subprocess.run(
        [sys.executable, "-I", str(EVIDENCE), str(fixture["data"]),
         "--tranche", "12", "--members", "T15",
         "--exit", str(fixture["exit"]), "--audit", str(fixture["audit"]), *extra],
        capture_output=True, text=True,
    )


def edit_json(path: Path, **changes) -> None:
    doc = json.loads(path.read_text())
    doc.update(changes)
    path.write_text(json.dumps(doc))


def case(name, mutate=None, expect_rc=0, expect_stderr=None, check=None):
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        fixture = write_fixture(root)
        if mutate:
            mutate(fixture)
        proc = run_evidence(fixture)
    ok = proc.returncode == expect_rc
    if ok and expect_stderr:
        ok = expect_stderr in proc.stderr
    if ok and check:
        ok = check(proc)
    if ok:
        print("PASS %s" % name)
    else:
        print("FAIL %s (rc=%s)\n  stdout: %s\n  stderr: %s"
              % (name, proc.returncode, proc.stdout[-400:], proc.stderr[-400:]))
    return ok


def positive_check(proc) -> bool:
    doc = json.loads(proc.stdout)
    return (
        doc["snapshot_sha"] == SHA
        and len(doc["baselines"]) == 1
        and len(doc["benefit_status"]) == 1
        and len(doc["risk_register"]) == 1
        and doc["detail"]["zero_open"]["T15"] == 0
        and doc["detail"]["zero_open"]["programme_counts"] == {"P0": 1, "P1": 2, "P2": 0}
        and doc["detail"]["exit"]["ready"] is True
        and doc["detail"]["exit"]["members"]["T15"]["state"] == "green"
    )


def runner_dry_case() -> bool:
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        fixture = write_fixture(root)
        env = dict(os.environ)
        env.update({
            "BIN": "/bin/false", "SNAP": str(fixture["data"]),
            "EXIT": str(fixture["exit"]), "AUDIT": str(fixture["audit"]),
            "OUT": str(root / "out.json"), "DRY": "1",
        })
        proc = subprocess.run(["bash", str(RUNNER)], capture_output=True, text=True,
                              env=env, cwd=str(HERE))
    headings = ("## Evidence", "## Benefit status", "## Risk and issue register", "## Decision")
    acts = ("approvals.request", "approvals.decide", "tranches.review",
            "documents.compose", "documents.publish")
    ok = (proc.returncode == 0 and all(h in proc.stdout for h in headings)
          and all(a in proc.stdout for a in acts) and "REFUSED" not in proc.stdout)
    if not ok:
        print("FAIL runner DRY (rc=%s)\n  stdout: %s\n  stderr: %s"
              % (proc.returncode, proc.stdout[-1200:], proc.stderr[-800:]))
    else:
        print("PASS runner DRY (five payloads, four headings, no invocation)")
    return ok


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--emit", default=None,
                        help="write the positive fixture to this directory and stop")
    args = parser.parse_args()
    if args.emit:
        root = Path(args.emit)
        root.mkdir(parents=True, exist_ok=True)
        fixture = write_fixture(root)
        print(json.dumps({k: str(v) for k, v in fixture.items()}, indent=1))
        return 0

    results = [
        case("positive path", check=positive_check),
        case("stale exit sha", mutate=lambda f: edit_json(f["exit"], snapshot_sha="f" * 40),
             expect_rc=2, expect_stderr="one snapshot"),
        case("wrong tranche", mutate=lambda f: edit_json(f["exit"], tranche=11),
             expect_rc=2, expect_stderr="not 12"),
        case("non-ready exit", mutate=lambda f: edit_json(f["exit"], ready=False),
             expect_rc=2, expect_stderr="not ready"),
        case("open member package",
             mutate=lambda f: edit_json(
                 f["audit"], gaps=[{"rule": "contract_missing", "severity": "P1",
                                    "subject": "T15"}]),
             expect_rc=2, expect_stderr="open audit packages"),
        case("empty class",
             mutate=lambda f: edit_json(f["data"] / "msp.json", programme_baselines=[]),
             expect_rc=2, expect_stderr="empty"),
        case("non-40-hex manifest sha",
             mutate=lambda f: edit_json(f["data"] / "manifest.json", git_sha="abc123"),
             expect_rc=2, expect_stderr="40-hex"),
        runner_dry_case(),
    ]
    print("%d/%d PASS" % (sum(results), len(results)))
    return 0 if all(results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
