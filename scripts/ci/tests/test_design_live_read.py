#!/usr/bin/env python3
"""CI never reads the live design site; the reader itself is tested on the pinned bundle (#4451).

`programme_design_live_read.sh` proves P0.4 and DESIGN-PUBLISH.4 on https://conveyor.nonagentic.ai.
A visit can make that site rebuild a page for 40-80 s, so CI must not make one. This file has:

  * `BundleServer`: a loopback server over the pinned design-pack bundle commit, read from git. The
    bundle has no `/design/` index page, and neither does the image: the app answers that path with
    its own shell (`crates/api/src/web.rs`), so the server answers it with `apps/web/index.html`.
  * `HostRecorder`: the negative control. It puts a `python3` first on PATH whose socket module
    records and refuses every host that is not this machine, also under `python3 -I` and in the
    stripped environment of scenario_attest.py and scenario_runs.py, and a `curl` whose proxy is a
    local recorder. `git` is untouched, because P0.2 fetches the pinned pack in a clean checkout.
    Other clients (node, an interpreter called by its full path) are not seen. With `serve` the
    guard stands in for every host instead, so that a base which only looks live can be tested
    with pages that are all correct.

t9_closure_batch.sh T9CL.2 uses both. Loopback only, except that resolve-design-pack-data.sh fetches
the pinned bundle commit when the checkout lacks it.
"""

from __future__ import annotations

import http.server
import importlib.util
import json
import os
import shlex
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import tomllib
import unittest
import unittest.mock
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
READER = "scripts/ci/tests/programme_design_live_read.sh"
LIVE_HOST = "conveyor.nonagentic.ai"
OPT_IN = "CONVEYOR_LIVE_READ"
LIVE_BASE = f"https://{LIVE_HOST}"
ON_BUNDLE = "reader tested on the bundle at http://127.0.0.1:"
LIVE_SCENARIOS = {"P0": "P0.4", "DESIGN-PUBLISH": "DESIGN-PUBLISH.4"}


# Runs at the start of every python3 under HostRecorder, from the site-packages of its venv.
GUARD = '''
import ipaddress, json, socket, ssl
CONFIG = json.load(open({config!r}, encoding="utf-8"))
lookup, connect = socket.getaddrinfo, socket.socket.connect

def local(host):
    host = host.decode() if isinstance(host, bytes) else str(host or "localhost")
    if host.rstrip(".").lower() in ("localhost", "::1"):
        return True
    try:
        address = ipaddress.ip_address(socket.inet_aton(host))
    except OSError:
        return False
    return address.is_loopback or address.is_unspecified

def seen(host):
    with open(CONFIG["log"], "a", encoding="utf-8") as log:
        log.write(str(host) + "\\n")

def guarded_lookup(host, port, *args, **kwargs):
    if local(host):
        return lookup(host, port, *args, **kwargs)
    seen(host)
    if CONFIG["serve"]:
        return lookup("127.0.0.1", CONFIG["serve"], *args, **kwargs)
    raise socket.gaierror("host guard: " + str(host) + " is not this machine")

def guarded_connect(self, address):
    if self.family in (socket.AF_INET, socket.AF_INET6) and not local(address[0]):
        seen(address[0])
        raise OSError("host guard: " + str(address[0]) + " is not this machine")
    return connect(self, address)

socket.getaddrinfo, socket.socket.connect = guarded_lookup, guarded_connect
if CONFIG["serve"]:
    ssl.SSLContext.wrap_socket = lambda self, sock, *args, **kwargs: sock
'''


def pinned_bundle() -> str:
    """The pin's bundle commit, fetched and verified by the resolver the installer uses."""
    done = subprocess.run(
        ["bash", "scripts/ci/resolve-design-pack-data.sh"], cwd=ROOT, capture_output=True, text=True
    )
    commit = done.stdout.strip()
    pin = json.loads((ROOT / "docs/evidence/design-pack-snapshot-pin.json").read_text("utf-8"))
    if done.returncode != 0 or commit != pin["bundle_commit"]:
        raise RuntimeError(f"the pinned bundle is not available: {commit!r} {done.stderr.strip()}")
    return commit


class _Server:
    """A threaded loopback HTTP server on a free port, as a context manager."""

    def __init__(self) -> None:
        owner = self

        class Handler(http.server.BaseHTTPRequestHandler):
            def do_GET(self) -> None:
                owner.answer(self)

            do_CONNECT = do_POST = do_HEAD = do_GET

            def log_message(self, *_args) -> None:
                pass

        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.url = f"http://127.0.0.1:{self.server.server_port}"

    def __enter__(self):
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        return self

    def __exit__(self, *_exc) -> None:
        self.server.shutdown()
        self.server.server_close()


class BundleServer(_Server):
    """Serves the pinned bundle's own files under /design/ and counts what is asked."""

    def __init__(self) -> None:
        super().__init__()
        self.bundle = pinned_bundle()
        self.requests: list[str] = []
        self.override: dict[str, tuple[int, bytes] | None] = {}  # None drops the connection
        self.busy = self.most_busy = 0
        self.lock = threading.Lock()

    def expected_reviews(self, key: str) -> list[str]:
        """The closure-review pages of a project, from the bundle's database export of documents.

        The reader takes them from docs/outputs.js, so this list is not made by the code under test.
        """
        export = subprocess.run(
            ["git", "cat-file", "blob", f"{self.bundle}:docs/design/data/artefacts.json"],
            cwd=ROOT, capture_output=True, check=True,
        )
        seed = json.loads((ROOT / "seed/programme.json").read_text("utf-8"))
        project = next(row["id"] for row in seed["projects"] if row["key"] == key)
        return [
            f"/design/docs/output-{row['id']}.html"
            for row in json.loads(export.stdout)["documents"]
            if row["project_id"] == project and row["category"] == "closure-review" and row["published_at"]
        ]

    def page(self, path: str) -> tuple[int, bytes] | None:
        if path in self.override:
            return self.override[path]
        if path == "/design/":
            return 200, (ROOT / "apps/web/index.html").read_bytes()
        blob = subprocess.run(
            ["git", "cat-file", "blob", f"{self.bundle}:docs{path}"], cwd=ROOT, capture_output=True
        )
        return (200, blob.stdout) if blob.returncode == 0 else (404, b"not in the bundle")

    def answer(self, request) -> None:
        with self.lock:
            self.requests.append(request.path)
            self.busy += 1
            self.most_busy = max(self.most_busy, self.busy)
        page = self.page(request.path)
        time.sleep(0.05)  # long enough for a parallel request to overlap
        with self.lock:
            self.busy -= 1
        if page is None:
            request.close_connection = True
            return
        request.send_response(page[0])
        if 300 <= page[0] < 400:
            request.send_header("Location", "/design/elsewhere")
        request.send_header("Content-Length", str(len(page[1])))
        request.end_headers()
        request.wfile.write(page[1])


class HostRecorder(_Server):
    """Records every host that python3 or curl asks for in a command run with `env()`.

    A host that is not this machine is refused, or, with `serve`, answered by that local port.
    """

    def __init__(self, serve: int | None = None) -> None:
        super().__init__()
        self.dir = Path(tempfile.mkdtemp(prefix="host-recorder-"))
        self.log = self.dir / "hosts"
        self.log.touch()
        config = self.dir / "config.json"
        config.write_text(json.dumps({"log": str(self.log), "serve": serve}), encoding="utf-8")
        subprocess.run(
            ["python3", "-I", "-m", "venv", "--without-pip", "--system-site-packages", str(self.dir / "venv")],
            check=True, capture_output=True,
        )
        self.bin = self.dir / "venv" / "bin"
        site = next((self.dir / "venv" / "lib").glob("python3*/site-packages"))
        (site / "host_guard.py").write_text(GUARD.format(config=str(config)), encoding="utf-8")
        (site / "host_guard.pth").write_text("import host_guard\n", encoding="utf-8")
        curl = self.bin / "curl"
        curl.write_text(
            f'#!/bin/sh\nexec {shlex.quote(shutil.which("curl") or "curl")} -q '
            f'--proxy {self.url} --noproxy 127.0.0.1,localhost "$@"\n',
            encoding="utf-8",
        )
        curl.chmod(0o755)

    def __exit__(self, *exc) -> None:
        super().__exit__(*exc)
        shutil.rmtree(self.dir, ignore_errors=True)

    def answer(self, request) -> None:
        with self.log.open("a", encoding="utf-8") as log:
            log.write(request.path + "\n")
        request.send_response(502)
        request.send_header("Content-Length", "0")
        request.end_headers()

    @property
    def hosts(self) -> list[str]:
        return self.log.read_text(encoding="utf-8").splitlines()

    def env(self, **extra: str) -> dict[str, str]:
        drop = {OPT_IN, "CONVEYOR_LIVE_BASE"}
        env = {k: v for k, v in os.environ.items() if k not in drop and not k.lower().endswith("_proxy")}
        env["PATH"] = f"{self.bin}{os.pathsep}{env.get('PATH', '')}"
        return env | extra

    def live_contacts(self) -> list[str]:
        return [host for host in self.hosts if LIVE_HOST in host.lower()]


def run(argv: list[str], env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(argv, cwd=ROOT, env=env, capture_output=True, text=True, timeout=300)


def live_read_problems(scenario: str, command: list[str], server: BundleServer, recorder: HostRecorder):
    """Why `scenario`'s reader is wrong on the bundle, or its manifest command is not refused."""
    problems = []
    read = run(["bash", READER, scenario], recorder.env(CONVEYOR_LIVE_BASE=server.url))
    if read.returncode != 4 or ON_BUNDLE not in read.stdout:
        problems.append(f"{scenario} reader on the bundle exited {read.returncode}: {read.stdout}{read.stderr}")
    refused = run(command, recorder.env())
    if refused.returncode == 0 or "REFUSED" not in refused.stdout + refused.stderr:
        problems.append(f"{scenario} command is not refused without {OPT_IN}: {refused.stdout}{refused.stderr}")
    return problems


def load(name: str, relative: str):
    sys.path.insert(0, str(ROOT / "scripts" / "ci"))
    spec = importlib.util.spec_from_file_location(name, ROOT / relative)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def manifest(key: str) -> dict:
    return tomllib.loads((ROOT / f"acceptance/programme/{key}.toml").read_text("utf-8"))


class Case(unittest.TestCase):
    def setUp(self) -> None:
        self.recorder = self.enterContext(HostRecorder())


class NoLiveContactTests(Case):
    """Each way CI, or a person without the opt-in, can start the reader sends nothing out."""

    def tearDown(self) -> None:
        self.assertEqual(self.recorder.live_contacts(), [], "the live design host was contacted")

    def refused(self, code: int, text: str) -> None:
        self.assertNotEqual(code, 0, text)
        self.assertIn("REFUSED", text)
        self.assertNotRegex(text, r"(?m)^ok: (P0|DESIGN-PUBLISH)\.4\b")

    def test_live_scenarios_are_the_ones_covered_here(self) -> None:
        declared = {
            path.stem: row["id"]
            for path in (ROOT / "acceptance/programme").glob("*.toml")
            for row in tomllib.loads(path.read_text("utf-8")).get("scenario") or []
            if row.get("surface") == "live"
        }
        self.assertEqual(declared, LIVE_SCENARIOS)

    def test_scenario_command(self) -> None:
        for key, scenario in LIVE_SCENARIOS.items():
            row = next(r for r in manifest(key)["scenario"] if r["id"] == scenario)
            done = run(row["command"].split(), self.recorder.env())
            self.refused(done.returncode, done.stdout + done.stderr)

    def test_non_loopback_base_needs_the_opt_in(self) -> None:
        for value in ("", "0", "true"):
            env = self.recorder.env(CONVEYOR_LIVE_BASE=f"https://{LIVE_HOST}", CONVEYOR_LIVE_READ=value)
            done = run(["bash", READER, "P0.4"], env)
            self.assertEqual(done.returncode, 3)
            self.refused(done.returncode, done.stderr)

    def test_an_id_cannot_carry_an_ok_line(self) -> None:
        done = run(["bash", READER, "P0.4\nok: P0.4 x"], self.recorder.env())
        self.assertEqual(done.returncode, 2)
        self.assertNotRegex(done.stdout + done.stderr, r"(?m)^\s*ok:")

    def test_scenario_attest_and_scenario_runs(self) -> None:
        attest = load("scenario_attest", "scripts/ci/scenario_attest.py")
        runs = load("scenario_runs", "scripts/ci/scenario_runs.py")
        with unittest.mock.patch.dict(os.environ, self.recorder.env(), clear=True):
            for key, scenario in LIVE_SCENARIOS.items():
                command = next(r["command"] for r in manifest(key)["scenario"] if r["id"] == scenario)
                passed, detail = attest.run_harness(command, [scenario], 300)[scenario]
                self.refused(int(not passed), detail)
                row = runs._execute(scenario, command, ROOT, 300)
                self.refused(int(row["status"] != "passed"), row["detail"])

    def test_verify_project_command_check(self) -> None:
        verify = load("verify_project_dlr", "scripts/verify-project.py")
        with unittest.mock.patch.dict(os.environ, self.recorder.env(), clear=True):
            for key, scenario in LIVE_SCENARIOS.items():
                command = next(r["command"] for r in manifest(key)["scenario"] if r["id"] == scenario)
                passed, _detail, _code, stdout, stderr = verify.run_command(command, key, ROOT)
                self.refused(int(not passed), stdout + stderr)

    def test_no_ci_file_uses_the_opt_in(self) -> None:
        """Outside comments, only the reader, its forwarder and this test name the variable."""
        lines = run(
            ["git", "grep", "--untracked", "-n", OPT_IN, "--", ".github", ".githooks", "Makefile", "scripts", "docs/design/scripts"],
            dict(os.environ),
        ).stdout.splitlines()
        used = {
            line.split(":", 2)[0] for line in lines if not line.split(":", 2)[2].lstrip().startswith("#")
        }
        self.assertEqual(used, {READER, "scripts/ci/scenario_runs.py", "scripts/ci/tests/test_design_live_read.py"})


class RecorderTests(Case):
    """The control is worth something: an opted-in read does reach the recorder, exactly once."""

    def test_opted_in_read_is_recorded_and_not_retried(self) -> None:
        proxy = {name: self.recorder.url for name in ("http_proxy", "https_proxy", "ALL_PROXY")}
        done = run(["bash", READER, "P0.4"], self.recorder.env(CONVEYOR_LIVE_READ="1", **proxy))
        self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
        self.assertEqual(self.recorder.hosts, [LIVE_HOST], "one direct request, none to the proxy")

    def test_python_and_curl_are_recorded_and_git_is_not_touched(self) -> None:
        fetch = "import urllib.request as u; u.urlopen('https://python.invalid/')"
        for argv in (["python3", "-I", "-c", fetch], ["curl", "-sS", "https://curl.invalid/"]):
            self.assertNotEqual(run(argv, {"PATH": self.recorder.env()["PATH"]}).returncode, 0)
        self.assertEqual(self.recorder.hosts, ["python.invalid", "curl.invalid:443"])
        self.assertEqual(shutil.which("git", path=self.recorder.env()["PATH"]), shutil.which("git"))

    def test_scenario_runs_forwards_only_the_opt_in(self) -> None:
        runs = load("scenario_runs", "scripts/ci/scenario_runs.py")
        env = self.recorder.env(CONVEYOR_LIVE_READ="1", CONVEYOR_LIVE_BASE="http://127.0.0.1:1")
        with unittest.mock.patch.dict(os.environ, env, clear=True):
            _code, stdout, _note = runs._run(["env"], ROOT, 60)
        self.assertIn(f"{OPT_IN}=1", stdout.splitlines())
        self.assertNotIn("CONVEYOR_LIVE_BASE", stdout)


class ReaderOnTheBundleTests(Case):
    def setUp(self) -> None:
        super().setUp()
        self.server = self.enterContext(BundleServer())

    def read(self, scenario: str) -> subprocess.CompletedProcess[str]:
        return run(["bash", READER, scenario], self.recorder.env(CONVEYOR_LIVE_BASE=self.server.url))

    def test_both_projects_pass_with_one_request_per_page(self) -> None:
        for key, scenario in LIVE_SCENARIOS.items():
            self.server.requests.clear()
            done = self.read(scenario)
            self.assertEqual(done.returncode, 4, done.stdout + done.stderr)
            self.assertIn(ON_BUNDLE, done.stdout)
            self.assertNotIn("ok:", done.stdout)
            reviews = self.server.expected_reviews(key)
            self.assertGreater(len(reviews), 0)
            asked = self.server.requests
            self.assertEqual(asked[:2], ["/design/", "/design/docs/outputs.js"])
            self.assertEqual(sorted(asked[2:]), sorted(reviews))
        self.assertEqual(self.server.most_busy, 1, "requests overlapped")
        self.assertEqual(self.recorder.hosts, [])

    def test_a_bundle_read_never_passes_the_scenario(self) -> None:
        for key, scenario in LIVE_SCENARIOS.items():
            command = next(r["command"] for r in manifest(key)["scenario"] if r["id"] == scenario)
            done = run(command.split(), self.recorder.env(CONVEYOR_LIVE_BASE=self.server.url))
            self.assertNotEqual(done.returncode, 0)
            self.assertIn(ON_BUNDLE, done.stdout)
            self.assertNotRegex(done.stdout, rf"(?m)^ok: {scenario}\b")

    def test_a_bad_page_fails_after_one_request(self) -> None:
        self.read("P0.4")
        review = self.server.requests[2]
        body = self.server.page(review)[1]
        stale = body.replace(b'data-provenance-commit="', b'data-provenance-commit="0')
        self.assertNotEqual(stale, body)
        for path, page, clause in (
            ("/design/", None, "failed"),
            ("/design/", (307, b""), "HTTP 307"),
            ("/design/docs/outputs.js", (503, b""), "HTTP 503"),
            (review, (404, b""), "HTTP 404"),
            (review, (200, stale), "data-provenance-commit"),
        ):
            with self.subTest(path=path, clause=clause):
                self.server.requests.clear()
                self.server.override = {path: page}
                done = self.read("P0.4")
                self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
                self.assertIn(clause, done.stdout)
                self.assertEqual(self.server.requests.count(path), 1)
                self.assertEqual(self.server.requests[-1], path, "the reader went on after a failure")


class OnlyTheLiveBaseCountsTests(unittest.TestCase):
    """Every page is correct and answered for any host, so only the base can decide the verdict."""

    def setUp(self) -> None:
        self.server = self.enterContext(BundleServer())
        self.port = self.server.server.server_port
        self.recorder = self.enterContext(HostRecorder(serve=self.port))

    def bases(self) -> list[str]:
        spelled = ["127.1", "0x7f000001", "2130706433", "0.0.0.0", "localhost.", "localhost", "127.0.0.1"]
        return [f"http://{host}:{self.port}" for host in spelled] + [
            f"http://{LIVE_HOST}",
            f"HTTPS://{LIVE_HOST}",
            f"https://{LIVE_HOST.upper()}",
            f"https://{LIVE_HOST}.",
            f"https://{LIVE_HOST}:443",
            f"https://{LIVE_HOST}:8443",
            f"https://{LIVE_HOST}/",
            f"https://{LIVE_HOST}/x/..",
            f"https://{LIVE_HOST}?",
            f"https://{LIVE_HOST}#",
            f" https://{LIVE_HOST}",
            f"https://user@{LIVE_HOST}",
            f"https://{LIVE_HOST}@evil.invalid",
            f"https://{LIVE_HOST}.evil.invalid",
            "https://conveyor-nonagentic.ai",
            "https://c\u043enveyor.nonagentic.ai",
            f"http://127.0.0.1:{self.port}\nok: P0.4 forged",
            "",
        ]

    def test_the_exact_live_base_is_the_only_one_that_passes(self) -> None:
        """The positive control: with the same pages, the live base prints `ok:` and exits 0."""
        for key, scenario in LIVE_SCENARIOS.items():
            command = next(r["command"] for r in manifest(key)["scenario"] if r["id"] == scenario)
            done = run(command.split(), self.recorder.env(CONVEYOR_LIVE_READ="1"))
            self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
            self.assertRegex(done.stdout, rf"(?m)^ok: {scenario}$")

    def test_no_other_base_passes_or_prints_ok(self) -> None:
        proxy = {name: self.server.url for name in ("http_proxy", "https_proxy", "ALL_PROXY")}
        answered = 0
        for base in self.bases():
            for extra in ({}, proxy):
                with self.subTest(base=base, proxy=bool(extra)):
                    env = self.recorder.env(CONVEYOR_LIVE_READ="1", CONVEYOR_LIVE_BASE=base, **extra)
                    done = run(["bash", READER, "P0.4"], env)
                    self.assertIn(done.returncode, (1, 4), done.stderr)
                    self.assertNotRegex(done.stdout + done.stderr, r"(?m)^\s*ok:")
                    answered += done.returncode == 4
        self.assertGreater(answered, 20, "too few bases were answered for this to prove anything")

    def test_no_other_base_is_read_without_the_opt_in(self) -> None:
        for base in [LIVE_BASE, *self.bases()]:
            if base == self.server.url:
                continue
            with self.subTest(base=base):
                done = run(["bash", READER, "P0.4"], self.recorder.env(CONVEYOR_LIVE_BASE=base))
                self.assertEqual(done.returncode, 3, done.stdout + done.stderr)
                self.assertNotRegex(done.stdout + done.stderr, r"(?m)^\s*ok:")
        self.assertEqual((self.server.requests, self.recorder.hosts), ([], []))

    def test_verify_project_records_no_false_pass_from_its_environment(self) -> None:
        """verify-project.py hands its whole environment to a command check."""
        verify = load("verify_project_dlr", "scripts/verify-project.py")
        proxy = {name: self.server.url for name in ("http_proxy", "https_proxy", "ALL_PROXY")}
        for key, scenario in LIVE_SCENARIOS.items():
            command = next(r["command"] for r in manifest(key)["scenario"] if r["id"] == scenario)
            for check in (command, f"bash {READER} {scenario}"):
                for base in (self.server.url, f"http://127.1:{self.port}", f"http://{LIVE_HOST}"):
                    for opt_in in ({}, {OPT_IN: "1"}):
                        with self.subTest(check=check, base=base, opt_in=opt_in):
                            env = self.recorder.env(CONVEYOR_LIVE_BASE=base, **proxy, **opt_in)
                            with unittest.mock.patch.dict(os.environ, env, clear=True):
                                passed, _detail, code, stdout, _err = verify.run_command(check, key, ROOT)
                            self.assertFalse(passed)
                            self.assertNotEqual(code, 0)
                            self.assertNotRegex(stdout, r"(?m)^\s*ok:")


class VerifyProjectProxyTests(Case):
    def test_a_proxy_cannot_answer_for_the_live_site(self) -> None:
        """With the opt-in and the default base, the proxy is not asked and the check fails."""
        verify = load("verify_project_dlr", "scripts/verify-project.py")
        with BundleServer() as server:
            proxy = {name: server.url for name in ("http_proxy", "https_proxy", "ALL_PROXY")}
            env = self.recorder.env(CONVEYOR_LIVE_READ="1", **proxy)
            with unittest.mock.patch.dict(os.environ, env, clear=True):
                passed = verify.run_command(f"bash {READER} P0.4", "P0", ROOT)[0]
            self.assertFalse(passed)
            self.assertEqual((server.requests, self.recorder.hosts), ([], [LIVE_HOST]))


if __name__ == "__main__":
    unittest.main()
