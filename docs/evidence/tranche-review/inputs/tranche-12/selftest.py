#!/usr/bin/env python3
"""Self-test for the tranche-12 evidence deriver and the review runner's dry path.

    python3 selftest.py            # every case, then the runner DRY path
    python3 selftest.py --emit DIR # write the positive fixture to DIR and stop

Cases: the positive path (three validated classes, zero-open member count, exit detail); a
stale exit sha, a wrong tranche, a non-ready exit, an open member package, an empty class and a
non-40-hex manifest sha each exit 2. The DRY runner case proves `DRY=1` assembles the five
payloads with the four headings and never invokes the record binary (BIN=/bin/false would fail
loudly). The end-to-end case runs the runner's live path against a stub CLI with the tr8 response
shapes, proving the pre-state, the five acts, every read-back and OUT without the live record.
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

# A stub record CLI with the tr8 response shapes. It answers by --name, counts tranches.list
# calls (the runner calls it once before and once after the review), and echoes the composed
# body back from documents.get so the read-back is real. __TR12__ is replaced with the fixed id.
STUB = """#!/bin/bash
set -euo pipefail
STATE="$STUB_STATE"
action=""
args=("$@")
for ((i=0; i<${#args[@]}; i++)); do
  [ "${args[i]}" = "--name" ] && action="${args[i+1]}"
done
payload=$(cat)
case "$action" in
  tranches.list)
    n=$(cat "$STATE/list-count" 2>/dev/null || echo 0)
    if [ "$n" = "0" ]; then
      echo 1 > "$STATE/list-count"
      cat "$STATE/tranches-before.json"
    else
      cat "$STATE/tranches-after.json"
    fi ;;
  approvals.request)
    printf '%s' "$payload" > "$STATE/request.json"
    printf '{"id":"AP1","target":"tranche/__TR12__/review"}\\n' ;;
  approvals.decide) printf '{"status":"approved"}\\n' ;;
  tranches.review)
    printf '{"id":"__TR12__","number":12,"state":"closed",'
    printf '"review_at":"2026-11-30T10:00:00.000000Z"}\\n' ;;
  tranches.review_list)
    printf '{"items":[{"id":"RV1","tranche_id":"__TR12__","decision":"continue",'
    printf '"reviewed_at":"2026-11-30T10:00:00.000000Z"}]}\\n' ;;
  documents.compose)
    printf '%s' "$payload" > "$STATE/compose-input.json"
    printf '{"id":"DOC1","version":1,"status":"active",'
    printf '"published_at":"2026-11-30T10:00:01.000000Z"}\\n' ;;
  documents.list) printf '{"items":[{"id":"DOC1","version":1}]}\\n' ;;
  documents.publish)
    printf '{"id":"DOC1","version":1,"published_at":"2026-11-30T10:00:02.000000Z"}\\n' ;;
  documents.get)
    python3 - "$STATE/compose-input.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))["body"]
print(json.dumps({"id": "DOC1", "version": 1,
                  "published_at": "2026-11-30T10:00:02.000000Z", "body": body}))
PY
    ;;
  *) printf 'stub: unknown action %s\\n' "$action" >&2; exit 2 ;;
esac
"""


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


def e2e_case() -> bool:
    tr12 = "01a1e9e1-3c15-7bd6-9249-1327c195635d"
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        fixture = write_fixture(root)
        before = {"items": [
            {"id": tr12, "number": 12, "state": "authorised", "review_at": None},
            {"id": "TR13", "number": 13, "state": "planned",
             "authorisation_review_id": None},
        ]}
        after = {"items": [
            {"id": tr12, "number": 12, "state": "closed",
             "review_at": "2026-11-30T10:00:00.000000Z"},
            {"id": "TR13", "number": 13, "state": "authorised",
             "authorisation_review_id": "RV1"},
        ]}
        (root / "tranches-before.json").write_text(json.dumps(before))
        (root / "tranches-after.json").write_text(json.dumps(after))
        stub = root / "stub-bin.sh"
        stub.write_text(STUB.replace("__TR12__", tr12))
        stub.chmod(0o755)
        out = root / "out.json"
        env = dict(os.environ)
        env.update({"BIN": str(stub), "SNAP": str(fixture["data"]),
                    "EXIT": str(fixture["exit"]), "AUDIT": str(fixture["audit"]),
                    "OUT": str(out), "STUB_STATE": str(root), "DRY": "0"})
        proc = subprocess.run(["bash", str(RUNNER)], capture_output=True, text=True,
                              env=env, cwd=str(HERE))
        # Read OUT inside the temporary directory: it is deleted when the block exits.
        result = json.loads(out.read_text()) if out.exists() else None
    ok = proc.returncode == 0 and result is not None
    if ok:
        ok = (result.get("review") == "RV1"
              and result.get("tr13_authorisation_review_id") == "RV1"
              and result.get("document") == "DOC1"
              and result.get("published_at") == "2026-11-30T10:00:02.000000Z"
              and result.get("approval") == "AP1"
              and result.get("zero_open", {}).get("T15") == 0)
    if not ok:
        print("FAIL runner e2e (rc=%s)\n  stdout: %s\n  stderr: %s"
              % (proc.returncode, proc.stdout[-1500:], proc.stderr[-1000:]))
    else:
        print("PASS runner e2e (stub CLI: pre-state, five acts, read-backs, OUT)")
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
        e2e_case(),
    ]
    print("%d/%d PASS" % (sum(results), len(results)))
    return 0 if all(results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
