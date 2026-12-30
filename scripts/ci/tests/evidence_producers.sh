#!/usr/bin/env bash
# conveyor#4288 — B3 live-probe producer, B4 CI-evidence pin producer and the merge-SHA
# comparison fix (close plan P1.2; status overview §2.1 B3/B4).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/evidence_producers.sh B3.1
#   bash scripts/ci/tests/evidence_producers.sh          # runs every scenario
#
# @verify=B3.1 scripts/ci/live_probe.py probes a local HTTP surface and writes a
#               live-probe/v1 receipt (proven, commit, snapshot sha, read_back, scenario
#               keys, scratch tenant) that verify-project.evaluate_live_probe and
#               claim_truth._live_probe_receipt_problem both accept.
# @verify=B3.2 a non-2xx, empty-body, unreachable or status-mismatched probe writes
#               proven: false and exits 1; the programme tenant and malformed inputs are
#               refused (exit 2) without writing a receipt.
# @verify=B4.1 scripts/ci/ci_evidence_pin.py turns a successful run document at the merge SHA
#               into a gate-evidence/v1 ci-evidence.json that verify-project
#               ci_evidence_pin_problems accepts, and verify-project --ci-evidence-pin
#               passes with --merge-sha and refuses the pin against another SHA. Its live-log
#               matcher maps a `.rs` file filter and a directory filter to nextest module paths
#               (`studio_media.rs` → `studio_media::…`), keeps a `::` node filter exact, and
#               never accepts an unrelated `ok:` line, a nested module, or the same test name in
#               another module, crate or test binary. The digests are those of the files at the
#               merge SHA, whatever the working tree holds.
# @verify=B4.2 a run at another commit, a failed conclusion, a missing passed filter, a
#               non-zero exit, output without the test's own PASS line, a merge SHA that git
#               does not hold, and a target or source file that is absent at that SHA are
#               refused (exit 1) and write no pin.
# @verify=B4.3 a manifest whose check command passes --merge-sha compares the CI pin to the
#               merge SHA in verify-project.run_project and in claim_truth's CI check (a
#               pin at the snapshot sha is refused naming the merge SHA); a manifest with no
#               --merge-sha keeps the snapshot git_sha comparison.
#
# Offline: a local 127.0.0.1 HTTP server, temporary trees and a run document; no network,
# no clock, no database, no compile. Prints one `ok: <id>` line per scenario and exits
# non-zero on failure; an unknown scenario exits 2.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

only="${1:-}"
case "$only" in
  "" | B3.1 | B3.2 | B4.1 | B4.2 | B4.3) ;;
  *)
    echo "usage: bash scripts/ci/tests/evidence_producers.sh [B3.1|B3.2|B4.1|B4.2|B4.3]" >&2
    exit 2
    ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

import hashlib
import http.server
import importlib.util
import json
import os
import pathlib
import socket
import subprocess
import sys
import tempfile
import threading
import tomllib

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
KEY = "FIXTURE"
OTHER_SHA = "c" * 40
TEST_REL = "crates/actions/tests/b4_fixture.rs"
SOURCE_REL = "crates/actions/src/b4_fixture.rs"
FILTER = TEST_REL + "::fixture_test_passes"
TEST_SOURCE = "#[test]\nfn fixture_test_passes() {\n    assert_eq!(2 + 2, 4);\n}\n"
SOURCE_SOURCE = "pub fn fixture_value() -> i32 {\n    42\n}\n"
PASS_LINE = "PASS [   0.010s] (1/1) conveyor-actions::integration b4_fixture::fixture_test_passes\n"
MANIFEST_SOURCE = """[package]
name = "conveyor-{crate}"
autotests = false

[[test]]
name = "integration"
path = "tests/all.rs"
"""
ACTIONS_MODULES = ("b4_fixture", "registry", "strategy_capability", "studio_media")
# The fixture repository: two crates whose test files are modules of one binary, as in this one.
TREE = {
    TEST_REL: TEST_SOURCE,
    SOURCE_REL: SOURCE_SOURCE,
    "crates/actions/Cargo.toml": MANIFEST_SOURCE.format(crate="actions"),
    "crates/actions/tests/all.rs": "".join(f'#[path = "{m}.rs"]\nmod {m};\n' for m in ACTIONS_MODULES),
    **{f"crates/actions/tests/{m}.rs": "// fixture\n" for m in ACTIONS_MODULES[1:]},
    "crates/produce/Cargo.toml": MANIFEST_SOURCE.format(crate="produce"),
    "crates/produce/tests/all.rs": '#[path = "manifest.rs"]\nmod manifest;\n',
    "crates/produce/tests/manifest.rs": "// fixture\n",
}
LIVE_PROBE = ROOT / "scripts" / "ci" / "live_probe.py"
CI_PIN = ROOT / "scripts" / "ci" / "ci_evidence_pin.py"
VERIFY = ROOT / "scripts" / "verify-project.py"


def load_module(name: str, path: pathlib.Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


VP = load_module("verify_project_ep", VERIFY)
CT = load_module("claim_truth_ep", ROOT / "scripts" / "ci" / "claim_truth.py")


def fail(message: str) -> None:
    print(f"FAIL: {message}")
    raise SystemExit(1)


def ok(identifier: str, reason: str) -> None:
    print(f"ok: {identifier} {reason}")


def run(argv: list[str], *, env=None) -> subprocess.CompletedProcess:
    return subprocess.run(
        [sys.executable, "-I", *argv],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        env=env,
    )


class Handler(http.server.BaseHTTPRequestHandler):
    def log_message(self, format, *args):  # noqa: A002 - silence the server
        return

    def do_GET(self):  # noqa: N802 - stdlib name
        if self.path == "/ok":
            body = b'{"status":"ok"}'
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
            return
        if self.path == "/fail":
            body = b"down"
            self.send_response(503)
            self.send_header("Content-Type", "text/plain")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
            return
        if self.path == "/empty":
            self.send_response(200)
            self.send_header("Content-Type", "text/plain")
            self.send_header("Content-Length", "0")
            self.end_headers()
            return
        self.send_response(404)
        self.send_header("Content-Length", "0")
        self.end_headers()


def start_server():
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    return server, server.server_address[1]


def probe(base: pathlib.Path, url: str, *extra: str, out: pathlib.Path | None = None):
    target = out if out is not None else base / "docs" / "evidence" / "rework" / KEY / "live-probe.json"
    argv = [
        str(LIVE_PROBE),
        "--project", KEY,
        "--url", url,
        "--scenario-key", "FIX.L1",
        "--tenant", "scratch-fixture",
        "--snapshot-sha", SNAP_SHA,
        "--tree-root", str(base),
        "--out", str(target),
        *extra,
    ]
    return run(argv), target


def scenario_b31() -> None:
    server, port = start_server()
    try:
        with tempfile.TemporaryDirectory(prefix="b31-") as tmp:
            base = pathlib.Path(tmp)
            proc, out = probe(base, f"http://127.0.0.1:{port}/ok")
            if proc.returncode != 0 or not out.is_file():
                fail(f"B3.1 producer failed: exit {proc.returncode}: {proc.stderr.strip()}")
            document = json.loads(out.read_text(encoding="utf-8"))
            for field, expected in (
                ("schema", "live-probe/v1"),
                ("project", KEY),
                ("commit", SNAP_SHA),
                ("proven", True),
                ("status", "passed"),
                ("tenant", "scratch-fixture"),
                ("scenario_keys", ["FIX.L1"]),
            ):
                if document.get(field) != expected:
                    fail(f"B3.1 receipt {field} is {document.get(field)!r}, expected {expected!r}")
            if (document.get("snapshot") or {}).get("git_sha") != SNAP_SHA:
                fail(f"B3.1 receipt snapshot is {document.get('snapshot')!r}")
            read_back = document.get("read_back") or {}
            if read_back.get("status") != 200 or "ok" not in str(read_back.get("body") or ""):
                fail(f"B3.1 receipt read_back is {read_back!r}")
            problems = VP.evaluate_live_probe(
                document, project_key=KEY, snapshot_sha=SNAP_SHA, required_keys={"FIX.L1"}
            )
            if problems:
                fail(f"B3.1 verify-project refused the produced receipt: {problems}")
            rel = f"docs/evidence/rework/{KEY}/live-probe.json"
            receipt_sha = hashlib.sha256(out.read_bytes()).hexdigest()
            problem = CT._live_probe_receipt_problem(
                base, {"id": "FIXTURE-probe", "receipt": rel, "sha256": receipt_sha}
            )
            if problem is not None:
                fail(f"B3.1 claim_truth refused the produced receipt: {problem}")
    finally:
        server.shutdown()
        server.server_close()
    ok(
        "B3.1",
        "live_probe.py wrote a live-probe/v1 receipt accepted by evaluate_live_probe and "
        "_live_probe_receipt_problem",
    )


def scenario_b32() -> None:
    server, port = start_server()
    closed = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    closed.bind(("127.0.0.1", 0))
    closed_port = closed.getsockname()[1]
    closed.close()
    try:
        with tempfile.TemporaryDirectory(prefix="b32-") as tmp:
            base = pathlib.Path(tmp)
            for label, path, extra in (
                ("non-2xx", "/fail", ()),
                ("empty body", "/empty", ()),
                ("unreachable", None, ()),
                ("status mismatch", "/ok", ("--expect-status", "201")),
            ):
                url = (
                    f"http://127.0.0.1:{port}{path}"
                    if path
                    else f"http://127.0.0.1:{closed_port}/closed"
                )
                proc, out = probe(base, url, *extra)
                if proc.returncode != 1:
                    fail(
                        f"B3.2 {label} probe exited {proc.returncode}, expected 1: "
                        f"{proc.stderr.strip()}"
                    )
                document = json.loads(out.read_text(encoding="utf-8"))
                if document.get("proven") is not False or document.get("status") != "failed":
                    fail(f"B3.2 {label} receipt was {document.get('proven')!r}/{document.get('status')!r}")
                problems = VP.evaluate_live_probe(
                    document, project_key=KEY, snapshot_sha=SNAP_SHA, required_keys={"FIX.L1"}
                )
                if not any("not proven" in problem for problem in problems):
                    fail(f"B3.2 {label} receipt was not refused as unproven: {problems}")
            refused_out = base / "refused" / "live-probe.json"
            proc, out = probe(
                base, f"http://127.0.0.1:{port}/ok", "--tenant", "nonagentic", out=refused_out
            )
            if proc.returncode != 2 or out.exists():
                fail(f"B3.2 the programme tenant was not refused cleanly: exit {proc.returncode}")
            if "programme tenant" not in proc.stderr:
                fail(f"B3.2 the tenant refusal does not name the programme tenant: {proc.stderr}")
            bad_out = base / "bad" / "live-probe.json"
            proc, out = probe(base, f"http://127.0.0.1:{port}/ok", "--snapshot-sha", "zz", out=bad_out)
            if proc.returncode != 2 or out.exists():
                fail(f"B3.2 a malformed snapshot sha was not refused cleanly: exit {proc.returncode}")
            proc, out = probe(base, "not-a-url", out=base / "badurl" / "live-probe.json")
            if proc.returncode != 2 or out.exists():
                fail(f"B3.2 a malformed url was not refused cleanly: exit {proc.returncode}")
    finally:
        server.shutdown()
        server.server_close()
    ok(
        "B3.2",
        "a non-2xx, empty-body, unreachable or status-mismatched probe records proven false "
        "and exits 1; the programme tenant and malformed inputs are refused without a receipt",
    )


def digest(text: str) -> str:
    return "sha256:" + hashlib.sha256(text.encode("utf-8")).hexdigest()


def write_tree(base: pathlib.Path) -> list[str]:
    """Write the fixture repository and return its two commits, which hold the same files."""
    for relative, body in TREE.items():
        target = base / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(body, encoding="utf-8")
    # Fixed names and dates, and no user configuration: every copy has the same commit ids.
    env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")} | {
        "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1",
        "GIT_AUTHOR_NAME": "fixture", "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
        "GIT_COMMITTER_NAME": "fixture", "GIT_COMMITTER_EMAIL": "fixture@example.invalid",
        "GIT_AUTHOR_DATE": "2026-12-27T00:00:00Z", "GIT_COMMITTER_DATE": "2026-12-27T00:00:00Z",
    }

    def git(*argv: str) -> str:
        done = subprocess.run(["git", *argv], cwd=base, env=env, capture_output=True, text=True)
        if done.returncode != 0:
            fail(f"the fixture repository: git {argv[0]} exited {done.returncode}: {done.stderr}")
        return done.stdout.strip()

    git("init", "-q", "-b", "main")
    commits = []
    for message in ("the merge", "the snapshot"):
        git("add", "crates")
        git("commit", "-q", "--allow-empty", "-m", message)
        commits.append(git("rev-parse", "HEAD"))
    return commits


with tempfile.TemporaryDirectory(prefix="ep-") as fixture_dir:
    MERGE_SHA, SNAP_SHA = write_tree(pathlib.Path(fixture_dir))


def run_document(**overrides) -> dict:
    doc = {
        "run_id": "777001",
        "head_sha": MERGE_SHA,
        "conclusion": "success",
        "status": "completed",
        "exit": 0,
        "filters": [FILTER],
        "tests_passed": [FILTER],
        "stdout": PASS_LINE,
        "stderr": "",
        "ran_at": "2026-12-27T00:00:00Z",
    }
    doc.update(overrides)
    return doc


def produce_pin(base: pathlib.Path, run_doc: dict, *extra: str, out: pathlib.Path | None = None):
    run_file = base / "run.json"
    run_file.write_text(json.dumps(run_doc, indent=2) + "\n", encoding="utf-8")
    target = out if out is not None else base / "docs" / "evidence" / "rework" / KEY / "ci-evidence.json"
    argv = [
        str(CI_PIN),
        "--project", KEY,
        "--merge-sha", MERGE_SHA,
        "--filter", FILTER,
        "--source-file", SOURCE_REL,
        "--check-id", "FIXTURE-ci",
        "--run-file", str(run_file),
        "--tree-root", str(base),
        "--out", str(target),
        *extra,
    ]
    return run(argv), target


def scenario_b41() -> None:
    with tempfile.TemporaryDirectory(prefix="b41-") as tmp:
        base = pathlib.Path(tmp)
        write_tree(base)
        proc, out = produce_pin(base, run_document())
        if proc.returncode != 0 or not out.is_file():
            fail(f"B4.1 producer failed: exit {proc.returncode}: {proc.stderr.strip()}")
        pin = json.loads(out.read_text(encoding="utf-8"))
        for field, expected in (
            ("schema", "gate-evidence/v1"),
            ("project", KEY),
            ("check_id", "FIXTURE-ci"),
            ("run_id", "777001"),
            ("commit", MERGE_SHA),
            ("head_sha", MERGE_SHA),
            ("exit", 0),
            ("conclusion", "success"),
            ("filters", [FILTER]),
            ("tests_passed", [FILTER]),
        ):
            if pin.get(field) != expected:
                fail(f"B4.1 pin {field} is {pin.get(field)!r}, expected {expected!r}")
        if pin.get("test_files") != {TEST_REL: digest(TEST_SOURCE)}:
            fail(f"B4.1 pin test_files is {pin.get('test_files')!r}")
        if pin.get("source_files") != {SOURCE_REL: digest(SOURCE_SOURCE)}:
            fail(f"B4.1 pin source_files is {pin.get('source_files')!r}")
        if pin.get("output_digest") != digest(pin["stdout"] + pin["stderr"]):
            fail(f"B4.1 pin output_digest is {pin.get('output_digest')!r}")
        problems = VP.ci_evidence_pin_problems(
            pin, out, root=base, required_filters=[FILTER], project_key=KEY,
            check_id="FIXTURE-ci", merge_sha=MERGE_SHA,
        )
        if problems:
            fail(f"B4.1 verify-project refused the produced pin: {problems}")
        # The digests are those of the merge SHA: a later edit of the working tree does not enter
        # the pin, and the reader then calls the pin stale.
        (base / TEST_REL).write_text(TEST_SOURCE + "// edited later\n", encoding="utf-8")
        proc, edited = produce_pin(base, run_document(), out=base / "edited" / "ci-evidence.json")
        if proc.returncode != 0 or json.loads(edited.read_text())["test_files"] != pin["test_files"]:
            fail(f"B4.1 the pin does not hold the digest at the merge SHA: {proc.stderr.strip()}")
        stale = VP.ci_evidence_pin_problems(
            pin, out, root=base, required_filters=[FILTER], project_key=KEY,
            check_id="FIXTURE-ci", merge_sha=MERGE_SHA,
        )
        if not any("a test file has changed" in problem for problem in stale):
            fail(f"B4.1 an edited test file did not make the pin stale: {stale}")
        (base / TEST_REL).write_text(TEST_SOURCE, encoding="utf-8")
        # A long log is cut to its end, but the PASS line that proves the filter is kept.
        proc, long = produce_pin(
            base, run_document(stdout=PASS_LINE + "x\n" * 150_000), out=base / "long" / "ci-evidence.json"
        )
        if proc.returncode != 0 or PASS_LINE not in json.loads(long.read_text())["stdout"]:
            fail(f"B4.1 a long log lost its PASS line: {proc.stderr.strip()}")
        wrong = VP.ci_evidence_pin_problems(
            pin, out, root=base, required_filters=[FILTER], project_key=KEY,
            check_id="FIXTURE-ci", merge_sha=OTHER_SHA,
        )
        if not any("merge SHA" in problem and OTHER_SHA in problem for problem in wrong):
            fail(f"B4.1 the pin was not refused against another merge SHA: {wrong}")
        # The CLI path: passes with --merge-sha, refuses when the snapshot env names another SHA.
        cli = run([
            str(VERIFY), "--ci-evidence-pin", KEY, "--check-id", "FIXTURE-ci",
            "--tree-root", str(base), "--filter", FILTER, "--merge-sha", MERGE_SHA,
        ])
        if cli.returncode != 0 or "CI-EVIDENCE-PIN: " not in cli.stdout:
            fail(f"B4.1 --ci-evidence-pin --merge-sha failed: {cli.returncode} {cli.stderr.strip()}")
        snapshot_dir = base / "docs" / "design" / "data"
        snapshot_dir.mkdir(parents=True, exist_ok=True)
        (snapshot_dir / "manifest.json").write_text(
            json.dumps({"git_sha": OTHER_SHA, "generated_at": "2026-12-27T00:00:00Z"}),
            encoding="utf-8",
        )
        env = dict(**__import__("os").environ, VERIFY_SNAPSHOT=str(snapshot_dir))
        cli_env = run([
            str(VERIFY), "--ci-evidence-pin", KEY, "--check-id", "FIXTURE-ci",
            "--tree-root", str(base), "--filter", FILTER,
        ], env=env)
        if cli_env.returncode != 1 or "merge SHA" not in cli_env.stderr or OTHER_SHA not in cli_env.stderr:
            fail(
                "B4.1 --ci-evidence-pin without --merge-sha did not refuse the snapshot "
                f"comparison: {cli_env.returncode} {cli_env.stderr.strip()}"
            )
        # The live-log filter matcher: a `.rs` file filter and a directory filter match nextest
        # module paths (`studio_media::…`, `manifest::…`), a `::` node filter stays exact, and
        # an unrelated `ok:` line or a nested module never proves a filter.
        pin_mod = load_module("ci_evidence_pin_ep", CI_PIN)
        tree = pin_mod.Tree(base, MERGE_SHA)
        log = "\n".join([
            "checks-shard (4)\tUNKNOWN STEP\t2026-12-28T03:26:29Z         PASS [   4.167s] ( 462/1228) conveyor-actions::integration studio_media::a_second_timeline_on_the_same_project_is_refused",
            "checks-shard (4)\tUNKNOWN STEP\t2026-12-28T03:27:32Z         PASS [   0.062s] ( 400/1228) conveyor-actions::integration registry::analyse_content_schema_requires_at_least_one_page",
            "checks-shard (4)\tUNKNOWN STEP\t2026-12-28T03:20:24Z         PASS [   0.013s] (  24/1228) conveyor-actions integrations::registry::tests::an_exact_body_is_accepted_after_trimming",
            "checks-shard (4)\tUNKNOWN STEP\t2026-12-28T03:26:29Z         PASS [   4.167s] ( 462/1228) conveyor-actions::integration strategy_capability::strategy_set_carries_elements",
            "checks-shard (6)\tUNKNOWN STEP\t2026-12-28T03:32:11Z         PASS [   0.074s] ( 894/1227) conveyor-produce::integration manifest::unknown_action_is_refused",
            "policy\tUNKNOWN STEP\t2026-12-28T03:03:10Z ok: the write reproduces crates/actions/tests/absent.rs",
        ])
        matched = pin_mod.passed_filters(
            log,
            [
                "crates/actions/tests/studio_media.rs",
                "crates/actions/tests/registry.rs",
                "crates/actions/tests/absent.rs",
                "crates/produce/tests/",
                "crates/actions/tests/strategy_capability.rs::strategy_set_carries_elements",
            ],
            tree,
        )
        expected = [
            "crates/actions/tests/studio_media.rs",
            "crates/actions/tests/registry.rs",
            "crates/produce/tests/",
            "crates/actions/tests/strategy_capability.rs::strategy_set_carries_elements",
        ]
        if matched != expected:
            fail(f"B4.1 the nextest matcher matched {matched!r}, expected {expected!r}")
        # Only a nested module passed and only an `ok:` policy line names the file: no match.
        log_nested = "\n".join([
            "checks-shard (4)\tUNKNOWN STEP\t2026-12-28T03:20:24Z         PASS [   0.013s] (  24/1228) conveyor-actions integrations::registry::tests::an_exact_body_is_accepted_after_trimming",
            "checks-shard (4)\tUNKNOWN STEP\t2026-12-28T03:26:29Z         PASS [   4.167s] ( 462/1228) conveyor-actions::integration strategy_capability::strategy_set_carries_elements_v2",
            "policy\tUNKNOWN STEP\t2026-12-28T03:03:10Z ok: the write reproduces crates/actions/tests/registry.rs",
            "checks-shard (4)\tUNKNOWN STEP\t2026-12-28T03:26:29Z         FAIL [   4.167s] ( 462/1228) conveyor-actions::integration studio_media::a_failed_test",
        ])
        refused = pin_mod.passed_filters(
            log_nested,
            [
                "crates/actions/tests/registry.rs",
                "crates/actions/tests/studio_media.rs",
                "crates/produce/tests/",
                "crates/actions/tests/strategy_capability.rs::strategy_set_carries_elements",
            ],
            tree,
        )
        if refused:
            fail(f"B4.1 the nextest matcher accepted unproven filters: {refused!r}")
        # The same test name elsewhere: another module, a nested one, another crate, another test
        # binary, the crate's own unit tests, a longer name, and a FAIL line.
        for elsewhere in (
            "PASS [ 0.1s] (1/9) conveyor-actions::integration some_other_module::fixture_test_passes",
            "PASS [ 0.1s] (1/9) conveyor-actions::integration outer::b4_fixture::fixture_test_passes",
            "PASS [ 0.1s] (1/9) conveyor-produce::integration b4_fixture::fixture_test_passes",
            "PASS [ 0.1s] (1/9) conveyor-actions::other b4_fixture::fixture_test_passes",
            "PASS [ 0.1s] (1/9) conveyor-actions b4_fixture::fixture_test_passes",
            "PASS [ 0.1s] (1/9) conveyor-actions::integration fixture_test_passes",
            "PASS [ 0.1s] (1/9) conveyor-actions::integration b4_fixture::fixture_test_passes_too",
            "FAIL [ 0.1s] (1/9) conveyor-actions::integration b4_fixture::fixture_test_passes",
        ):
            if pin_mod.passed_filters(elsewhere, [FILTER], tree):
                fail(f"B4.1 the matcher took this line for {FILTER}: {elsewhere}")
        if pin_mod.passed_filters(PASS_LINE, [FILTER], tree) != [FILTER]:
            fail("B4.1 the matcher refused the test's own PASS line")
        # Without a tree a Rust filter cannot be named exactly: no match.
        if pin_mod.passed_filters(log + "\n" + PASS_LINE, ["crates/produce/tests/", FILTER], None):
            fail("B4.1 a Rust filter matched without a tree")
    ok(
        "B4.1",
        "ci_evidence_pin.py wrote a gate-evidence/v1 pin at the merge SHA accepted by "
        "ci_evidence_pin_problems and by --ci-evidence-pin --merge-sha; another SHA is refused; "
        "the live-log matcher maps .rs/directory filters to nextest module paths, keeps :: exact "
        "and refuses the same name in another module, crate or binary; digests are those of the merge SHA",
    )


def scenario_b42() -> None:
    with tempfile.TemporaryDirectory(prefix="b42-") as tmp:
        base = pathlib.Path(tmp)
        write_tree(base)
        cases = [
            ("another commit", run_document(head_sha=OTHER_SHA), ()),
            ("failed conclusion", run_document(conclusion="failure"), ()),
            ("non-zero exit", run_document(exit=1), ()),
            ("missing passed filter", run_document(tests_passed=[]), ()),
            ("filter not run", run_document(filters=[]), ()),
            ("status in progress", run_document(status="in_progress"), ()),
            ("no source file", run_document(), ("--source-file", "missing.rs")),
            ("no test target", run_document(), ("--filter", "crates/actions/tests/absent.rs::x")),
            ("uncommitted source file", run_document(), ("--source-file", "uncommitted.rs")),
            ("output without the test", run_document(stdout="fixture_test_passes ... ok\n"), ()),
            ("the name in another module", run_document(
                stdout=PASS_LINE.replace("b4_fixture::", "some_other_module::")), ()),
        ]
        (base / "uncommitted.rs").write_text("// only in the working tree\n", encoding="utf-8")
        stderr_by_label: dict[str, str] = {}
        for index, (label, doc, extra) in enumerate(cases):
            out = base / f"refused-{index}" / "ci-evidence.json"
            proc, target = produce_pin(base, doc, *extra, out=out)
            if proc.returncode != 1 or target.exists():
                fail(
                    f"B4.2 {label} was not refused cleanly: exit {proc.returncode}, "
                    f"written {target.exists()}, stderr {proc.stderr.strip()}"
                )
            stderr_by_label[label] = proc.stderr
        if "merge SHA" not in stderr_by_label["another commit"]:
            fail(
                "B4.2 the another-commit refusal does not name the merge SHA: "
                f"{stderr_by_label['another commit'].strip()}"
            )
        for label, reason in (
            ("uncommitted source file", "does not exist at"),
            ("output without the test", "has no PASS line"),
            ("the name in another module", "has no PASS line"),
        ):
            if reason not in stderr_by_label[label]:
                fail(f"B4.2 {label} was not refused with `{reason}`: {stderr_by_label[label].strip()}")
        out = base / "refused-unknown" / "ci-evidence.json"
        proc, target = produce_pin(
            base, run_document(head_sha=OTHER_SHA), "--merge-sha", OTHER_SHA, out=out
        )
        if proc.returncode != 1 or target.exists() or "is not in this repository" not in proc.stderr:
            fail(f"B4.2 a merge sha git does not hold was not refused: {proc.returncode} {proc.stderr}")
        out = base / "refused-merge" / "ci-evidence.json"
        proc, target = produce_pin(base, run_document(), "--merge-sha", "nothex", out=out)
        if proc.returncode != 1 or target.exists():
            fail(f"B4.2 a non-hex merge sha was not refused cleanly: exit {proc.returncode}")
        no_source = run([
            str(CI_PIN), "--project", KEY, "--merge-sha", MERGE_SHA, "--filter", FILTER,
            "--run-file", str(base / "run.json"), "--tree-root", str(base),
            "--out", str(base / "refused-nosrc" / "ci-evidence.json"),
        ])
        if no_source.returncode != 1:
            fail(f"B4.2 a pin with no source file was not refused: exit {no_source.returncode}")
        usage = run([str(CI_PIN), "--project", KEY])
        if usage.returncode != 2:
            fail(f"B4.2 a producer call with no run source exited {usage.returncode}, expected 2")
    ok(
        "B4.2",
        "a run at another commit, a failed conclusion, a missing passed filter, a non-zero "
        "exit, output without the test's own PASS line, a target or source file absent at the merge "
        "sha, and an unknown or non-hex merge sha are refused without a pin",
    )


def build_ci_fixture(base: pathlib.Path, manifest: str, pin_doc: dict, snapshot_sha: str):
    subprocess.run(["git", "init", "-q"], cwd=base, check=False, capture_output=True)
    (base / "fixture-scenario.sh").write_bytes(b"#!/usr/bin/env bash\necho fixture scenario ok\n")
    data = base / "docs" / "design" / "data"
    data.mkdir(parents=True, exist_ok=True)
    (base / "docs" / "design" / "docs").mkdir(parents=True, exist_ok=True)
    (base / "docs" / "design" / "docs" / "outputs.js").write_text(
        'window.CONVEYOR_OUTPUTS = {"outputs": []};\n', encoding="utf-8"
    )
    for name, document in (
        ("programme.json", {"projects": [{"key": KEY, "id": "project-1", "programme_id": "prog-1", "status": "active", "meta": {"tranche": 0}}]}),
        ("architecture.json", {"contracts": [], "compliance_reviews": [], "waivers": []}),
        ("work.json", {"approvals": [], "approval_decisions": []}),
        ("artefacts.json", {"documents": []}),
        ("msp.json", {"project_baselines": [{"id": "baseline-1", "project_id": "project-1", "kind": "scope", "approved_by": "approver-1", "taken_by": "taker-1", "snapshot": {"frozen": True, "project_id": "project-1", "register": [{"id": "req-1", "code": "R1", "kind": "requirement", "title": "The gate refuses an unproved call"}, {"id": "benefit-1", "code": "B1", "kind": "benefit", "title": "Predictable delivery"}], "wbs": [{"id": "out-1", "code": "O1", "kind": "deliverable", "title": "The delivered behaviour"}]}}]}),
        ("manifest.json", {"git_sha": snapshot_sha, "generated_at": "2026-12-27T00:00:00Z"}),
    ):
        (data / name).write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")
    evidence = base / "docs" / "evidence" / "rework" / KEY
    evidence.mkdir(parents=True, exist_ok=True)
    (evidence / "ci-evidence.json").write_text(json.dumps(pin_doc, indent=2) + "\n", encoding="utf-8")
    manifest_path = base / "acceptance" / "programme" / f"{KEY}.toml"
    manifest_path.parent.mkdir(parents=True, exist_ok=True)
    manifest_path.write_text(manifest, encoding="utf-8")
    script = base / "scripts" / "verify-project.py"
    script.parent.mkdir(parents=True, exist_ok=True)
    verify_body = VERIFY.read_bytes()
    script.write_bytes(verify_body)
    runs = {
        "schema": "scenario-runs/v1",
        "project": KEY,
        "snapshot": {"git_sha": snapshot_sha},
        "source_sha": "d" * 40,
        "scenario_files": {
            "fixture-scenario.sh": digest("#!/usr/bin/env bash\necho fixture scenario ok\n"),
            f"acceptance/programme/{KEY}.toml": digest(manifest),
            "scripts/verify-project.py": "sha256:" + hashlib.sha256(verify_body).hexdigest(),
        },
        "runs": [
            {
                "id": "run-1",
                "command": "bash fixture-scenario.sh",
                "status": "passed",
                "scenario_keys": ["FIX.1"],
                "exit": 0,
            }
        ],
    }
    (evidence / "scenario-runs.json").write_text(json.dumps(runs, indent=2) + "\n", encoding="utf-8")
    return data, manifest_path, base / "evidence"


def ci_manifest(merge_arg: str) -> str:
    return f'''
[project]
key = "FIXTURE"
name = "CI evidence fixture"
gate = "the fixture behaviour is proved by CI at the merge SHA"
gate_checks = ["FIXTURE-ci", "FIXTURE-scope"]

[[check]]
id = "FIXTURE-ci"
kind = "command"
severity = "P0"
description = "the recorded CI evidence pin at the merge SHA discharges the check"
command = """python3 -I scripts/verify-project.py --ci-evidence-pin FIXTURE --check-id FIXTURE-ci --tree-root {{tree}} --filter '{FILTER}'{merge_arg}"""

[[check]]
id = "FIXTURE-scope"
check = "scope_coverage"
severity = "P0"

[[scenario]]
verify = "FIX.1"

[[scope]]
kind = "requirement"
id = "R1"
scenarios = ["FIX.1"]

[[scope]]
kind = "output"
id = "O1"
scenarios = ["FIX.1"]

[[scope]]
kind = "benefit"
id = "B1"
scenarios = ["FIX.1"]
'''


def pin_at(base: pathlib.Path, sha: str) -> dict:
    """Run the producer for a run at `sha`, returning the pin it wrote."""
    write_tree(base)
    out = base / "docs" / "evidence" / "rework" / KEY / "ci-evidence.json"
    run_file = base / "run-doc.json"
    run_file.write_text(
        json.dumps(run_document(head_sha=sha), indent=2) + "\n", encoding="utf-8"
    )
    proc = run([
        str(CI_PIN), "--project", KEY, "--merge-sha", sha, "--filter", FILTER,
        "--source-file", SOURCE_REL, "--check-id", "FIXTURE-ci",
        "--run-file", str(run_file), "--tree-root", str(base), "--out", str(out),
    ])
    if proc.returncode != 0:
        fail(f"B4.3 the producer refused a run at {sha}: {proc.stderr.strip()}")
    return json.loads(out.read_text(encoding="utf-8"))


def scenario_b43() -> None:
    def verify_run(label: str, *, manifest_merge: str | None, pin_sha: str, snapshot_sha: str, expect: str):
        with tempfile.TemporaryDirectory(prefix="b43-") as tmp:
            base = pathlib.Path(tmp)
            merge_arg = f" --merge-sha {manifest_merge}" if manifest_merge else ""
            manifest = ci_manifest(merge_arg).replace("{tree}", str(base))
            pin_doc = pin_at(base, pin_sha)
            data, manifest_path, evidence_dir = build_ci_fixture(base, manifest, pin_doc, snapshot_sha)
            result = VP.run_project(KEY, data, manifest_path, evidence_dir, quiet=True)
            if result["verdict"] != expect:
                fail(
                    f"B4.3 {label}: verdict {result['verdict']!r}, expected {expect!r}: "
                    f"{result.get('failures')}"
                )
            return result

    verify_run(
        "manifest --merge-sha and pin at the merge SHA",
        manifest_merge=MERGE_SHA, pin_sha=MERGE_SHA, snapshot_sha=SNAP_SHA, expect="green",
    )
    red = verify_run(
        "manifest --merge-sha but pin at the snapshot sha",
        manifest_merge=MERGE_SHA, pin_sha=SNAP_SHA, snapshot_sha=SNAP_SHA, expect="red",
    )
    text = " ".join(red.get("failures") or [])
    if "merge SHA" not in text or MERGE_SHA not in text or SNAP_SHA not in text:
        fail(f"B4.3 the merge-SHA mismatch was not named with both shas: {text}")
    red_fallback = verify_run(
        "manifest with no --merge-sha and pin at another sha",
        manifest_merge=None, pin_sha=MERGE_SHA, snapshot_sha=SNAP_SHA, expect="red",
    )
    text = " ".join(red_fallback.get("failures") or [])
    if "merge SHA" not in text or SNAP_SHA not in text or MERGE_SHA not in text:
        fail(f"B4.3 the snapshot fallback comparison was not kept: {text}")

    # claim_truth: the CI check compares to the manifest's --merge-sha when it names one.
    with tempfile.TemporaryDirectory(prefix="b43-ct-") as tmp:
        base = pathlib.Path(tmp)
        pin_doc = pin_at(base, MERGE_SHA)
        manifest_text = ci_manifest(f" --merge-sha {MERGE_SHA}").replace("{tree}", str(base))
        manifest = tomllib.loads(manifest_text)
        pin_path = base / "docs" / "evidence" / "rework" / KEY / "ci-evidence.json"
        pin_sha256 = hashlib.sha256(pin_path.read_bytes()).hexdigest()
        data_dir = base / "docs" / "design" / "data"
        data_dir.mkdir(parents=True, exist_ok=True)
        (data_dir / "manifest.json").write_text(
            json.dumps({"git_sha": SNAP_SHA, "generated_at": "2026-12-27T00:00:00Z"}),
            encoding="utf-8",
        )

        def ci_check(head: str) -> dict:
            return {
                "id": "FIXTURE-ci",
                "kind": "ci_evidence_pin",
                "result": "pass",
                "run_id": "777001",
                "head_sha": head,
                "conclusion": "success",
                "pin": f"docs/evidence/rework/{KEY}/ci-evidence.json",
                "sha256": pin_sha256,
            }

        problem = CT.behavioural_check_problem(
            ci_check(MERGE_SHA), manifest=manifest, root=base, project_key=KEY
        )
        if problem is not None:
            fail(f"B4.3 claim_truth refused a check at the manifest merge SHA: {problem}")
        mismatch = CT.behavioural_check_problem(
            ci_check(SNAP_SHA), manifest=manifest, root=base, project_key=KEY
        )
        if not mismatch or "merge SHA" not in mismatch or MERGE_SHA not in mismatch:
            fail(f"B4.3 claim_truth did not refuse the snapshot sha as a merge mismatch: {mismatch}")
        snapshot_manifest = tomllib.loads(ci_manifest("").replace("{tree}", str(base)))
        accepted = CT.behavioural_check_problem(
            ci_check(SNAP_SHA), manifest=snapshot_manifest, root=base, project_key=KEY
        )
        if accepted is not None:
            fail(f"B4.3 claim_truth broke the snapshot fallback comparison: {accepted}")
        refused = CT.behavioural_check_problem(
            ci_check(MERGE_SHA), manifest=snapshot_manifest, root=base, project_key=KEY
        )
        if not refused or "snapshot git_sha" not in refused:
            fail(f"B4.3 claim_truth accepted a pin at another commit without --merge-sha: {refused}")
    ok(
        "B4.3",
        "verify-project and claim_truth compare a CI pin to the manifest's --merge-sha when "
        "named (refusing the snapshot sha) and keep the snapshot comparison when none is named",
    )


SCENARIOS = {
    "B3.1": scenario_b31,
    "B3.2": scenario_b32,
    "B4.1": scenario_b41,
    "B4.2": scenario_b42,
    "B4.3": scenario_b43,
}

for identifier in ([ONLY] if ONLY else list(SCENARIOS)):
    SCENARIOS[identifier]()
PY
