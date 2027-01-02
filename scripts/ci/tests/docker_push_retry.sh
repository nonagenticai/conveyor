#!/usr/bin/env bash
# conveyor#4743 — an image upload survives a passing registry error, and latest never goes back.
#
# Drives scripts/ci/docker_push_retry.sh against a fake `docker` that keeps its calls and errors
# in a JSON file; no network, Docker daemon or registry is needed.
#   @verify=PUSHRETRY.1 — a passing error is retried after a growing wait and the upload succeeds
#   @verify=PUSHRETRY.2 — a non-passing error is tried once and fails with the registry's message
#   @verify=PUSHRETRY.3 — a persistent passing error fails after the fixed attempts, latest not moved
#   @verify=PUSHRETRY.4 — the three upload places use the script; no docker push anywhere else
# Usage: bash scripts/ci/tests/docker_push_retry.sh [PUSHRETRY.n ...]
set -uo pipefail
cd "$(cd "$(dirname "$0")/../../.." && pwd)" || exit 1
exec python3 -I - "$PWD" "$@" <<'PY'
import json, os, pathlib, re, subprocess, sys, tempfile

ROOT = pathlib.Path(sys.argv[1])
ALL = [f"PUSHRETRY.{n}" for n in range(1, 5)]
IDS = sys.argv[2:] or ALL
if any(i not in ALL for i in IDS):
    sys.exit(f"usage: docker_push_retry.sh [{' '.join(ALL)}]")
SCRIPT = ROOT / "scripts/ci/docker_push_retry.sh"

FAKE_DOCKER = r'''#!/usr/bin/env python3
import json, os, sys
path = os.environ["FAKE_DOCKER_STATE"]
state = json.load(open(path))
args = sys.argv[1:]
def save(): json.dump(state, open(path, "w"))
if args[:1] == ["push"]:
    ref = args[1]
    state["push_calls"].append(ref)
    seq = state["push_errors"]
    err = seq.pop(0) if seq else ""
    save()
    if err:
        print(err, file=sys.stderr)
        sys.exit(1)
    print(f"pushed {ref}")
elif args[:1] == ["login"]:
    token = sys.stdin.read().strip()
    state["login_calls"].append({"args": args[1:], "token": token})
    seq = state["login_errors"]
    err = seq.pop(0) if seq else ""
    save()
    if err:
        print(err, file=sys.stderr)
        sys.exit(1)
    print("Login Succeeded")
else:
    sys.exit(f"unexpected docker call: {args}")
'''


class Fixture:
    def __init__(self, tmp):
        self.tmp = pathlib.Path(tmp)
        (self.tmp / "bin").mkdir()
        docker = self.tmp / "bin/docker"
        docker.write_text(FAKE_DOCKER)
        docker.chmod(0o755)
        self.state = self.tmp / "state.json"

    def write_state(self, push_errors=(), login_errors=()):
        self.state.write_text(json.dumps({
            "push_calls": [], "login_calls": [],
            "push_errors": list(push_errors), "login_errors": list(login_errors),
        }))

    def env(self, extra=None):
        return {
            **os.environ,
            "FAKE_DOCKER_STATE": str(self.state),
            "PATH": f"{self.tmp / 'bin'}{os.pathsep}{os.environ['PATH']}",
            "DOCKER_PUSH_BASE_DELAY": "0.05",
            "DOCKER_PUSH_MAX_DELAY": "1",
            **(extra or {}),
        }

    def run(self, args, push_errors=(), login_errors=(), stdin="", env=None):
        self.write_state(push_errors, login_errors)
        done = subprocess.run(
            ["bash", str(SCRIPT), *args], cwd=ROOT, input=stdin, capture_output=True,
            text=True, timeout=60, env=self.env(env))
        after = json.loads(self.state.read_text())
        return done.returncode, after, done.stdout + done.stderr

    def run_state(self, cmd, push_errors=(), login_errors=(), env=None):
        self.write_state(push_errors, login_errors)
        return subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, timeout=60,
                              env=self.env(env))


problems = []


def check(case, name, ok, detail=""):
    if not ok:
        problems.append(f"{case} {name}: {detail}")


def pushretry_1(w):
    ref = "ghcr.io/acme/app:sha-abc1234"
    errors = [
        "received unexpected HTTP status: 500 Internal Server Error",
        "429 Too Many Requests",
        "net/http: Client.Timeout exceeded while awaiting headers",
        "read tcp 127.0.0.1:443->127.0.0.2:443: connection reset by peer",
    ]
    rc, after, out = w.run([ref], push_errors=errors, env={"DOCKER_PUSH_ATTEMPTS": "5"})
    check("PUSHRETRY.1", "exit", rc == 0, f"exit {rc}: {out[-300:]}")
    check("PUSHRETRY.1", "calls", after["push_calls"] == [ref] * 5, after["push_calls"])
    for needle in (ref, "attempt 1/5", "attempt 2/5", "attempt 3/5", "attempt 4/5",
                   "500 Internal Server Error", "429 Too Many Requests", "Timeout",
                   "connection reset", "succeeded on attempt 5/5"):
        check("PUSHRETRY.1", f"log names {needle!r}", needle in out, out[-500:])
    waits = [float(x) for x in re.findall(r"retrying in ([0-9.]+)s", out)]
    check("PUSHRETRY.1", "growing wait",
          len(waits) == 4 and all(a < b for a, b in zip(waits, waits[1:])), waits)

    rc, after, out = w.run(["login", "ghcr.io", "actor"], login_errors=["503 Service Unavailable"],
                           stdin="secret-token\n", env={"DOCKER_PUSH_BASE_DELAY": "0.01"})
    check("PUSHRETRY.1", "login exit", rc == 0, f"exit {rc}: {out[-300:]}")
    check("PUSHRETRY.1", "login tried again", len(after["login_calls"]) == 2, after["login_calls"])
    if after["login_calls"]:
        last = after["login_calls"][-1]
        check("PUSHRETRY.1", "login args", last["args"] == ["ghcr.io", "-u", "actor", "--password-stdin"], last)
        check("PUSHRETRY.1", "login token on stdin", last["token"] == "secret-token", last)
    check("PUSHRETRY.1", "login log", "attempt 1/5" in out and "503 Service Unavailable" in out, out[-400:])
    check("PUSHRETRY.1", "token not logged", "secret-token" not in out, "the token appeared in the log")


def pushretry_2(w):
    ref = "ghcr.io/acme/app:sha-abc1234"
    denied = "denied: requested access to the resource is denied"
    rc, after, out = w.run([ref], push_errors=[denied])
    check("PUSHRETRY.2", "denied fails", rc != 0, f"exit {rc}")
    check("PUSHRETRY.2", "denied tried once", len(after["push_calls"]) == 1, after["push_calls"])
    check("PUSHRETRY.2", "denied message", denied in out, out[-300:])
    check("PUSHRETRY.2", "denied not retried", "retrying in" not in out, out[-300:])

    other = "invalid reference format: repository name must be lowercase"
    rc, after, out = w.run([ref], push_errors=[other])
    check("PUSHRETRY.2", "unknown fails", rc != 0, f"exit {rc}")
    check("PUSHRETRY.2", "unknown tried once", len(after["push_calls"]) == 1, after["push_calls"])
    check("PUSHRETRY.2", "unknown message", other in out, out[-300:])
    check("PUSHRETRY.2", "unknown not retried", "retrying in" not in out, out[-300:])

    rc, after, out = w.run(["login", "ghcr.io", "actor"],
                           login_errors=["unauthorized: authentication required"], stdin="t\n")
    check("PUSHRETRY.2", "login unauthorized fails", rc != 0, f"exit {rc}")
    check("PUSHRETRY.2", "login unauthorized tried once", len(after["login_calls"]) == 1, after["login_calls"])
    check("PUSHRETRY.2", "login unauthorized message", "unauthorized: authentication required" in out, out[-300:])


def pushretry_3(w):
    ref = "ghcr.io/acme/app:sha-abc1234"
    persistent = ["503 Service Unavailable"] * 20
    rc, after, out = w.run([ref], push_errors=persistent, env={"DOCKER_PUSH_BASE_DELAY": "0"})
    check("PUSHRETRY.3", "exit", rc != 0, f"exit {rc}")
    check("PUSHRETRY.3", "fixed attempts", len(after["push_calls"]) == 5, after["push_calls"])
    check("PUSHRETRY.3", "names tag", ref in out, out[-400:])
    check("PUSHRETRY.3", "names attempts", "failed after 5 attempts" in out, out[-400:])
    check("PUSHRETRY.3", "names error", "503 Service Unavailable" in out, out[-400:])

    marker = w.tmp / "latest-moved"
    if marker.exists():
        marker.unlink()
    done = w.run_state(
        ["bash", "-c", 'set -euo pipefail; bash "$1" "$2" >/dev/null 2>&1; touch "$3"',
         "_", str(SCRIPT), ref, str(marker)],
        push_errors=persistent, env={"DOCKER_PUSH_BASE_DELAY": "0"})
    check("PUSHRETRY.3", "step fails", done.returncode != 0, f"exit {done.returncode}")
    check("PUSHRETRY.3", "latest not moved", not marker.exists(),
          "the command after the failed upload ran")


def job_block(text, job):
    marker = f"\n  {job}:\n"
    start = text.index(marker) + 1
    rest = text[start + len(f"  {job}:\n"):]
    match = re.search(r"\n  [A-Za-z0-9_-]+:\n", rest)
    return text[start:start + len(f"  {job}:\n") + (match.start() if match else len(rest))]


def step_block(job_text, name):
    marker = f"\n      - name: {name}\n"
    start = job_text.index(marker) + 1
    rest = job_text[start + len(f"      - name: {name}\n"):]
    match = re.search(r"\n      - ", rest)
    return job_text[start:start + len(f"      - name: {name}\n") + (match.start() if match else len(rest))]


def pushretry_4(w):
    ci = (ROOT / ".github/workflows/ci-public.yml").read_text()
    release = (ROOT / ".github/workflows/release.yml").read_text()
    steps = {
        "server image": step_block(job_block(ci, "image"), "push to ghcr.io (main only)"),
        "service images": step_block(job_block(ci, "publish-service-images"), "push to ghcr.io"),
        "release image": step_block(release, "push the image to ghcr.io"),
    }
    for name, step in steps.items():
        check("PUSHRETRY.4", f"{name} login through script",
              '| bash scripts/ci/docker_push_retry.sh login ghcr.io "$GH_ACTOR"' in step, step)
        check("PUSHRETRY.4", f"{name} push through script",
              'bash scripts/ci/docker_push_retry.sh "$ref:' in step, step)
        check("PUSHRETRY.4", f"{name} no raw docker push",
              not re.search(r"(?m)^\s*docker\s+push\b", step), step)
    check("PUSHRETRY.4", "same script in all three",
          len({re.search(r"scripts/ci/docker_push_retry\.sh", s).group(0) for s in steps.values()}) == 1)
    for path in sorted((ROOT / ".github/workflows").glob("*.yml")):
        for number, line in enumerate(path.read_text().splitlines(), 1):
            if line.lstrip().startswith("#"):
                continue
            if re.search(r"\bdocker\s+push\b", line):
                problems.append(f"PUSHRETRY.4 a docker push outside the script: {path.name}:{number}: {line.strip()}")
    if not SCRIPT.is_file():
        problems.append("PUSHRETRY.4 scripts/ci/docker_push_retry.sh is missing")


failed = False
with tempfile.TemporaryDirectory(prefix="docker-push-retry-") as tmp:
    fixture = Fixture(tmp)
    for case in IDS:
        problems.clear()
        {"PUSHRETRY.1": pushretry_1, "PUSHRETRY.2": pushretry_2,
         "PUSHRETRY.3": pushretry_3, "PUSHRETRY.4": pushretry_4}[case](fixture)
        for problem in problems:
            print(f"FAIL: {problem}")
        failed |= bool(problems)
        if not problems:
            print(f"ok: {case}")
print("docker_push_retry: " + ("failures above" if failed else "all cases passed"))
sys.exit(1 if failed else 0)
PY
