#!/usr/bin/env bash
# The GEMBA-WALK rollup verifier for issue #1923 (RUP-WALK.1..5).
#
# Each id prints an explicit PASS or FAIL line and exits non-zero on failure. The checks are
# offline and non-compiling: they drive the Python harness self-tests, the grounding/evidence
# fixture matrix, the executed-evidence coverage gate, the publication guard and the workflow
# publication wiring. A live deployed walk run is the deployment path, never claimed here.
#
# Usage: bash scripts/ci/tests/walk_rollup.sh RUP-WALK.{1,2,3,4,5}
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

ID="${1:-}"
if [ -z "$ID" ]; then
  echo "usage: $0 RUP-WALK.1|RUP-WALK.2|RUP-WALK.3|RUP-WALK.4|RUP-WALK.5" >&2
  exit 2
fi

base=$(mktemp -d "${TMPDIR:-/tmp}/walk-rollup.XXXXXX")
trap 'rm -rf "$base"' EXIT

fail() {
  echo "FAIL: $ID — $1"
  exit 1
}

run_ok() { # label, command...
  local label="$1"
  shift
  local out
  if ! out=$("$@" 2>&1); then
    echo "FAIL: $ID — $label exited non-zero:" >&2
    printf '%s\n' "$out" >&2
    exit 1
  fi
  printf '%s\n' "$out"
}

# Build a gate fixture: a Playwright report marking every census spec passing (the old spec
# proxy) and a job-backed walk-evidence record for every grounded scenario. Sets FIXTURE_DIR.
make_gate_fixture() {
  local dir="$1"
  local sha
  sha=$(git rev-parse HEAD)
  mkdir -p "$dir"
  python3 - "$dir" "$sha" <<'PY'
import json
import pathlib
import sys

root = pathlib.Path(".").resolve()
dir_ = pathlib.Path(sys.argv[1])
sha = sys.argv[2]
census = json.loads((root / "docs/evidence/walk-census.json").read_text())
specs = sorted({
    row["spec"]
    for row in census["routes"]
    if (root / "apps/walk" / row["spec"]).is_file()
})
report = {"suites": [{"file": spec, "specs": [{"ok": True}]} for spec in specs]}
(dir_ / "report.json").write_text(json.dumps(report, indent=2))

scenarios = []
for path in sorted((root / "apps/walk/features").glob("*.feature")):
    rel = path.relative_to(root).as_posix()
    for line in path.read_text().splitlines():
        line = line.strip()
        if line.startswith("Scenario:"):
            name = line.split(":", 1)[1].strip()
            scenarios.append({
                "scenario": f"{rel}::{name}",
                "run_id": "job-fixture-1",
                "result": "passed",
                "report": "artifacts/report.json",
            })
if not scenarios:
    raise SystemExit("the committed corpus carries no scenarios")
evidence_dir = dir_ / "walk-evidence"
evidence_dir.mkdir(parents=True, exist_ok=True)
record = {
    "schema": 1,
    "mode": "job",
    "baseline": {"git_sha": sha},
    "target": {
        "origin": "https://walk.example",
        "identity": "deployed Keycloak login",
        "login": True,
        "measured_at": "2026-12-17T00:00:00Z",
    },
    "features": [{"feature": "apps/walk/features", "job_id": "job-fixture-1",
                  "status": "succeeded"}],
    "scenarios": scenarios,
}
(evidence_dir / "walk-evidence.json").write_text(json.dumps(record, indent=2) + "\n")
print(f"fixture: {len(scenarios)} grounded scenarios, {len(specs)} spec files")
PY
}

case "$ID" in
  RUP-WALK.1)
    # @verify=RUP-WALK.1 — the grounded corpus executes through media.run_gherkin
    # P1: the grounded route and action corpus executes through media.run_gherkin and every
    # grounded scenario carries a job-backed run id and a recorded result. Offline: the harness
    # self-test plus the committed corpus driven through execute_job with a stubbed job transport
    # and read by walk-grounding-check --evidence --require-run.
    out=$(run_ok "run-walk-gherkin self-test" python3 scripts/ci/run-walk-gherkin.py --self-test)
    case "$out" in
      *"0 failing"*) ;;
      *) fail "run-walk-gherkin self-test reported failures: $out" ;;
    esac
    case "$out" in
      *"FAIL:"*) fail "run-walk-gherkin self-test printed a FAIL line: $out" ;;
    esac
    run_ok "route grounding check" \
      python3 -I scripts/ci/walk-grounding-check.py --routes --record docs/evidence/walk-census.json
    run_ok "action grounding check" \
      python3 -I scripts/ci/walk-grounding-check.py --actions --served served-spec.lock.json
    mkdir -p "$base/corpus"
    python3 - "$base/corpus" <<'PY'
import argparse
import importlib.util
import json
import pathlib
import sys

root = pathlib.Path(".").resolve()
tmp = pathlib.Path(sys.argv[1])
spec = importlib.util.spec_from_file_location(
    "run_walk_gherkin", root / "scripts/ci/run-walk-gherkin.py"
)
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)

corpus = mod.read_corpus(pathlib.Path("apps/walk/features"))


def stub_enqueue(args, ev, relative, text):
    (ev / "features").mkdir(parents=True, exist_ok=True)
    (ev / "features" / f"{pathlib.Path(relative).stem}.feature").write_text(text)
    return {"job_id": "job-corpus-1", "kind": "media.run_gherkin"}


def stub_wait(args, job_id):
    return (
        {
            "job": {"status": "succeeded"},
            "attempt": {"status": "succeeded"},
            "artefacts": [{"name": "report.json"}],
        },
        None,
    )


def stub_fetch(args, ev, stem, job_id, listed):
    directory = ev / "artefacts" / stem
    directory.mkdir(parents=True, exist_ok=True)
    feature = (ev / "features" / f"{stem}.feature").read_text()
    names = [
        line.strip().split(":", 1)[1].strip()
        for line in feature.splitlines()
        if line.strip().startswith("Scenario:")
    ]
    report = {
        "feature": stem,
        "target_url": args.origin.rstrip("/") + "/",
        "scenarios": [
            {"name": name, "status": "passed", "duration_ms": 1,
             "steps": [{"text": "step", "status": "passed", "detail": ""}]}
            for name in names
        ],
        "passed": len(names),
        "failed": 0,
        "exit_status": 0,
    }
    (directory / "report.json").write_text(json.dumps(report))
    return {"report.json": (directory / "report.json").relative_to(ev).as_posix()}, None


mod.enqueue_feature = stub_enqueue
mod.wait_for_job = stub_wait
mod.fetch_artefacts = stub_fetch
args = argparse.Namespace(
    origin="https://walk.example",
    mode="job",
    login={"url": "https://auth.example", "username": "u", "password": "p", "selectors": {}},
    timeout_per_test_ms=1000,
    programme_record="scripts/programme-record.py",
    transport_timeout=10,
    job_timeout=10,
    poll_seconds=0,
)
ev = tmp / "walk-evidence"
rows, entries, failures = mod.execute_job(args, ev, corpus)
if failures:
    raise SystemExit(f"the harness reported failed features: {failures}")
if len(entries) != len(corpus):
    raise SystemExit(f"recorded {len(entries)} scenarios, corpus has {len(corpus)}")
if not all(entry.get("run_id") == "job-corpus-1" and entry.get("result") == "passed"
           for entry in entries):
    raise SystemExit("a grounded scenario lacks a job-backed run id and passed result")
record = {
    "schema": 1,
    "mode": "job",
    "baseline": {"git_sha": "a" * 40},
    "target": {
        "origin": "https://walk.example",
        "identity": "deployed Keycloak login",
        "login": True,
        "measured_at": "2026-12-17T00:00:00Z",
    },
    "features": rows,
    "scenarios": sorted(entries, key=lambda entry: entry["scenario"]),
}
(ev / "walk-evidence.json").write_text(json.dumps(record, indent=2) + "\n")
print(f"corpus: {len(entries)} of {len(corpus)} grounded scenarios carry a job-backed run id and result")
PY
    run_ok "evidence reader over the corpus fixture" \
      python3 -I scripts/ci/walk-grounding-check.py --evidence --require-run "$base/corpus/walk-evidence" \
      --features apps/walk/features
    echo "ok: RUP-WALK.1 — the grounded corpus executes through the media.run_gherkin harness and every grounded scenario carries a job-backed run id and recorded result (offline harness fixture; live deployed run is the deployment path)"
    ;;

  RUP-WALK.2)
    # @verify=RUP-WALK.2 — every executed scenario records retrievable evidence
    # P2: every executed scenario records retrievable evidence — run id, result, report and the
    # failure trace; unavailable rows carry the exact reason and are not runs.
    out=$(run_ok "walk_grounding fixture matrix" bash scripts/ci/tests/walk_grounding.sh)
    case "$out" in
      *"walk_grounding: all cases passed"*) ;;
      *) fail "walk_grounding.sh did not report all cases passed" ;;
    esac
    case "$out" in
      *"FAIL:"*) fail "walk_grounding.sh printed a FAIL line" ;;
    esac
    echo "ok: RUP-WALK.2 — executed scenario evidence requires run id, result, report and failure trace retrieval and refuses unavailable rows under --require-run"
    ;;

  RUP-WALK.3)
    # @verify=RUP-WALK.3 — the coverage instrument requires executed evidence
    # P3: the coverage instrument and the P6 gate refuse a spec-file proxy with no executed
    # evidence and no approved exclusion, naming the route and action; executed evidence passes.
    out=$(run_ok "build-walk-coverage self-test" python3 scripts/build-walk-coverage.py --self-test)
    case "$out" in
      *"0 failing"*) ;;
      *) fail "build-walk-coverage self-test reported failures: $out" ;;
    esac
    case "$out" in
      *"FAIL:"*) fail "build-walk-coverage self-test printed a FAIL line" ;;
    esac
    make_gate_fixture "$base/gate"
    # Both --require-verified and --gate=P6 must refuse the proxy-only coverage.
    for mode in --require-verified --gate=P6; do
      set +e
      python3 scripts/build-walk-coverage.py --print --report "$base/gate/report.json" "$mode" \
        >"$base/gate/proxy.out" 2>"$base/gate/proxy.err"
      rc=$?
      set -e
      if [ "$rc" -eq 0 ]; then
        fail "the proxy-only coverage passed $mode"
      fi
      grep -q 'route /.*missing executed evidence' "$base/gate/proxy.err" \
        || fail "$mode refusal did not name a route missing executed evidence"
      grep -q 'action .*only source-seam proxy.*missing executed evidence' "$base/gate/proxy.err" \
        || fail "$mode refusal did not name an action missing executed evidence"
      grep -q 'only spec-file proxy, missing executed evidence' "$base/gate/proxy.err" \
        || fail "$mode refusal did not name the spec-file proxy"
    done
    # The executed-evidence record satisfies both gates with no gaps.
    python3 scripts/build-walk-coverage.py --print --report "$base/gate/report.json" \
      --evidence "$base/gate/walk-evidence/walk-evidence.json" --require-verified --gate=P6 \
      >"$base/gate/accepted.json" 2>"$base/gate/accepted.err" \
      || fail "the executed-evidence fixture was refused: $(cat "$base/gate/accepted.err")"
    echo "ok: RUP-WALK.3 — the coverage instrument and P6 gate refuse proxy-only routes/actions by name and accept executed-evidence coverage"
    ;;

  RUP-WALK.4)
    # @verify=RUP-WALK.4 — the published record carries counts, run ids and the baseline sha
    # P4: the published record carries counts, run ids and the baseline sha matching the run; the
    # publication guard and walk.yml enforce them before writing walk-live.
    out=$(run_ok "require-walk-verified self-test" python3 scripts/ci/require-walk-verified.py --self-test)
    case "$out" in
      *"0 failing"*) ;;
      *) fail "require-walk-verified self-test reported failures: $out" ;;
    esac
    case "$out" in
      *"FAIL:"*) fail "require-walk-verified self-test printed a FAIL line" ;;
    esac
    make_gate_fixture "$base/gate"
    sha=$(git rev-parse HEAD)
    python3 scripts/build-walk-coverage.py --print --report "$base/gate/report.json" \
      --evidence "$base/gate/walk-evidence/walk-evidence.json" --require-verified --gate=P6 \
      >"$base/gate/walk-coverage.json" 2>"$base/gate/build.err" \
      || fail "the coverage fixture was refused: $(cat "$base/gate/build.err")"
    out=$(run_ok "publish guard accepts the executed record" \
      python3 scripts/ci/require-walk-verified.py "$base/gate/walk-coverage.json" \
      --evidence "$base/gate/walk-evidence/walk-evidence.json" --expected-sha "$sha")
    case "$out" in
      *"verified-or-excluded from executed evidence"*"baseline $sha"*)
        ;;
      *) fail "the publish guard did not report counts, run ids and baseline: $out" ;;
    esac
    # The published record itself carries counts, run ids and the baseline sha matching the run.
    python3 - "$base/gate/walk-coverage.json" "$sha" <<'PY'
import json
import pathlib
import sys

record = json.loads(pathlib.Path(sys.argv[1]).read_text())
sha = sys.argv[2]
summary = record["summary"]
assert summary["routes_verified_or_excluded"] == summary["routes_total"] - summary["routes_absent"], summary
assert summary["actions_verified_or_excluded"] == summary["actions_total"], summary
assert "actions_schema_rendered" not in summary, "proxy count leaked into summary"
method = record["method"]
assert "proxy_baseline" in method, "proxy baseline missing from method block"
evidence = record["evidence"]
assert evidence["baseline_sha"] == sha, (evidence["baseline_sha"], sha)
assert record["baseline"]["git_sha"] == sha, (record["baseline"]["git_sha"], sha)
assert evidence["counts"]["scenarios_passed"] > 0, evidence["counts"]
run_ids = evidence["run_ids"]
assert run_ids, "no run ids in the published record"
for row in record["routes"] + record["actions"]:
    if row["status"] == "verified":
        assert row.get("run_id") in run_ids.values(), row
assert all(r["status"] in ("verified", "excluded") for r in record["routes"]), "unverified route"
assert all(a["status"] in ("verified", "excluded") for a in record["actions"]), "unverified action"
print(f"record: {len(run_ids)} run ids, baseline {sha}, "
      f"{len(record['routes'])} routes and {len(record['actions'])} actions covered")
PY
    # Refusals: mismatched baseline sha, missing evidence record, proxy record.
    set +e
    python3 scripts/ci/require-walk-verified.py "$base/gate/walk-coverage.json" \
      --evidence "$base/gate/walk-evidence/walk-evidence.json" \
      --expected-sha 1111111111111111111111111111111111111111 \
      >"$base/gate/wrong.out" 2>"$base/gate/wrong.err"
    rc=$?
    set -e
    [ "$rc" -ne 0 ] || fail "the guard accepted a mismatched baseline sha"
    grep -q 'baseline sha mismatch' "$base/gate/wrong.err" \
      || fail "the mismatched baseline refusal did not name the mismatch"
    set +e
    python3 scripts/ci/require-walk-verified.py "$base/gate/walk-coverage.json" \
      --evidence "$base/gate/none.json" --expected-sha "$sha" \
      >"$base/gate/noev.out" 2>"$base/gate/noev.err"
    rc=$?
    set -e
    [ "$rc" -ne 0 ] || fail "the guard accepted a missing executed-evidence record"
    grep -q 'missing executed-evidence record at' "$base/gate/noev.err" \
      || fail "the missing-evidence refusal did not name the missing record"
    # The workflow publication gate must require the evidence record and matching baseline sha
    # before build-walk-ref.sh writes walk-live, and the walk job must upload the evidence.
    python3 - <<'PY'
import pathlib
import re

workflow = pathlib.Path(".github/workflows/walk.yml").read_text()
corpus_start = workflow.index("\n  walk-corpus:\n")
gate_start = workflow.index("\n  walk-gate:\n")
publish_start = workflow.index("\n  publish:\n")
assert corpus_start < gate_start < publish_start, \
    "walk.yml must order walk-corpus, walk-gate, publish"
publish = workflow[publish_start:]
corpus_job = workflow[corpus_start:gate_start]
walk_job = workflow[gate_start:publish_start]
guard = publish.index("require-walk-verified.py docs/evidence/walk-coverage.json")
ref = publish.index("build-walk-ref.sh")
assert guard < ref, "the publish guard must run before build-walk-ref.sh"
assert "--expected-sha \"$GITHUB_SHA\"" in publish, "publish guard must check the expected run sha"
assert "--evidence docs/evidence/walk-evidence/walk-evidence.json" in publish, \
    "publish guard must read the executed-evidence record"
assert "name: walk-evidence" in publish, "publish job must download the walk-evidence artifact"
assert "name: walk-coverage" in publish, "publish job must download the walk-coverage artifact"
assert re.search(r"^\s+needs: \[walk-gate\]\s*$", publish, re.M), \
    "publish job must depend on the walk-gate job"
# The executed corpus runs on the in-cluster ARC runner (the tailnet transport is unreachable
# from GitHub-hosted ubuntu-24.04) ONLY for trusted refs: push, workflow_dispatch, or a
# same-repository pull_request. A fork PR (and merge_group, whose ref carries the PR workflow)
# resolves to ubuntu-latest and the job skips before a runner is allocated, so PR-controlled
# scripts and operator secrets never reach the self-hosted pool; walk-gate stays hosted and
# downloads the evidence.
runs_on = re.search(r"^\s+runs-on:\s*(.+?)\s*$", corpus_job, re.M)
assert runs_on, "the executed corpus must declare runs-on"
runs_expr = runs_on.group(1)
assert "github.event.pull_request.head.repo.full_name == github.repository" in runs_expr, \
    "the executed corpus runner must guard the self-hosted pool against fork PRs"
assert re.search(r"'arc-medium'\s*\|\|\s*'ubuntu-latest'", runs_expr), \
    "the executed corpus runner must fall back to ubuntu-latest for untrusted refs"
assert "github.event_name == 'push'" in runs_expr \
    and "github.event_name == 'workflow_dispatch'" in runs_expr, \
    "the executed corpus runner must allow the trusted push and workflow_dispatch refs"
if_line = re.search(r"^\s+if:\s*(.+?)\s*$", corpus_job, re.M)
assert if_line and "github.event.pull_request.head.repo.full_name == github.repository" in if_line.group(1), \
    "the corpus job must skip fork PRs before any runner is allocated"
assert "name: walk-evidence" in corpus_job, "the corpus job must upload the walk-evidence record"
assert "run-walk-gherkin.py" in corpus_job, "the corpus job must run the grounded corpus harness"
assert "--login-file" in corpus_job, "the corpus execution must use the deployed Keycloak login"
assert "--mode job" in corpus_job, "the corpus execution must be job-backed"
assert re.search(r"^\s+needs: \[walk-corpus\]\s*$", walk_job, re.M), \
    "walk-gate must depend on the walk-corpus job"
assert "run-walk-gherkin.py" not in walk_job, \
    "the GitHub-hosted walk-gate must not run the corpus itself"
assert "name: walk-evidence" in walk_job, "walk-gate must download/upload the walk-evidence record"
assert "download-artifact" in walk_job and "path: docs/evidence/walk-evidence/" in walk_job, \
    "walk-gate must download the corpus evidence into docs/evidence/walk-evidence/"
assert walk_job.count("--evidence ../../docs/evidence/walk-evidence/walk-evidence.json") >= 2, \
    "the walk instrument and write steps must consume the executed-evidence record"
print("workflow: publish guard requires executed evidence and matching baseline before build-walk-ref")
PY
    echo "ok: RUP-WALK.4 — the published record carries counts, run ids and the baseline sha matching the run; the guard and walk.yml refuse a missing or mismatched record before walk-live"
    ;;

  RUP-WALK.5)
    # @verify=RUP-WALK.5 — the wave-8 floor suites stay green
    # Wave 8 floor suites (#2396, PR #2940 folded into consolidated PR #2968). Honest blocked
    # state: absent files are a FAIL, never a silent pass.
    wave8_rust=crates/walk-game/tests/wave8_catalog.rs
    wave8_shell=scripts/ci/tests/walk_wave8_e2e.sh
    if [ ! -f "$wave8_rust" ] || [ ! -f "$wave8_shell" ]; then
      echo "FAIL: RUP-WALK.5 blocked — the wave-8 floor suites are absent on this branch ($wave8_rust, $wave8_shell); PR #2968 (folded #2940) is not merged"
      exit 1
    fi
    out=$(run_ok "wave-8 e2e wiring shell test" bash "$wave8_shell")
    case "$out" in
      *"FAIL:"*) fail "walk_wave8_e2e.sh printed a FAIL line" ;;
    esac
    echo "ok: RUP-WALK.5 — wave-8 e2e wiring shell test green; CI rust command: cargo test -p walk-game --test wave8_catalog --locked"
    ;;

  *)
    echo "FAIL: unknown rollup id ${ID}; expected RUP-WALK.1..5" >&2
    exit 2
    ;;
esac
