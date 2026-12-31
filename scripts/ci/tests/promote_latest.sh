#!/usr/bin/env bash
# conveyor#4620 — `latest` follows the newest commit on main that has a built image.
#
# Runs scripts/ci/promote_latest.py against real git repositories and a fake `docker` that keeps
# a registry in a JSON file, so every ordering and failure is exercised without a network.
#   @verify=LATEST.1 — a newer build is promoted although main has already moved on
#   @verify=LATEST.2 — an older build never replaces a newer latest
#   @verify=LATEST.3 — an unrelated latest or a failed lookup withholds the move and fails the job
#   @verify=LATEST.4 — two builds finishing together converge on the newer one
#   @verify=LATEST.5 — the workflow pushes the immutable tags, then promotes only through the script
# Usage: bash scripts/ci/tests/promote_latest.sh [LATEST.n ...]
set -uo pipefail
cd "$(cd "$(dirname "$0")/../../.." && pwd)" || exit 1
exec python3 -I - "$PWD" "$@" <<'PY'
import json, os, pathlib, subprocess, sys, tempfile

ROOT = pathlib.Path(sys.argv[1])
ALL = [f"LATEST.{n}" for n in range(1, 6)]
IDS = sys.argv[2:] or ALL
if any(i not in ALL for i in IDS):
    sys.exit(f"usage: promote_latest.sh [{' '.join(ALL)}]")
SCRIPT = ROOT / "scripts/ci/promote_latest.py"
REF = "registry.test/acme/app"

FAKE_DOCKER = r'''#!/usr/bin/env python3
import json, os, sys
path = os.environ["FAKE_REGISTRY"]
state = json.load(open(path))
args = sys.argv[1:]
assert args[:2] == ["buildx", "imagetools"], args
def save(): json.dump(state, open(path, "w"))
def tag(ref): return ref.rsplit(":", 1)[1]
if args[2] == "inspect":
    # The real tool was checked to answer exactly this template with exactly this JSON.
    assert args[4:] == ["--format", '{"digest":{{json .Manifest.Digest}},"image":{{json .Image}}}'], args
    name = tag(args[3])
    left = state["inspect_errors"].get(name, 0)
    if left:
        state["inspect_errors"][name] = left - 1; save()
        sys.exit("ERROR: unexpected status from HEAD request: 503 Service Unavailable")
    if name not in state["tags"]:
        sys.exit(f"ERROR: {args[3]}: not found")
    commit = state["tags"][name]
    digest = f"sha256:{commit}{state['rebuilt'].get(name, '')}"
    print(json.dumps({"digest": digest, "image": {"config": {
        "Env": ["PATH=/bin"] + ([f"CONVEYOR_GIT_SHA={commit}"] if commit else [])}}}))
elif args[2] == "create":
    assert "--prefer-index=false" in args, args
    target, source = tag(args[args.index("--tag") + 1]), tag(args[-1])
    if state["create_errors"]:
        state["create_errors"] -= 1; save(); sys.exit("ERROR: denied")
    state["tags"][target] = state["tags"][source]
    state["rebuilt"][target] = state["rebuilt"].get(source, "")
    state["writes"].append(state["tags"][source])
    if state["late_write"]:  # another run's write lands just after this one
        state["tags"][target] = state["late_write"].pop(0)
    save()
else:
    sys.exit(f"unexpected {args}")
'''


class World:
    """main with commits c[0]..c[4], a side commit that is not on main, and a registry."""

    def __init__(self, tmp):
        self.tmp = pathlib.Path(tmp)
        self.up, self.work = self.tmp / "up", self.tmp / "work"
        self.git(self.tmp, "init", "-q", "-b", "main", str(self.up))
        self.c = [self.commit(f"c{n}") for n in range(5)]
        self.git(self.up, "checkout", "-q", "--orphan", "side")
        self.side = self.commit("side")
        self.git(self.up, "checkout", "-q", "main")
        self.git(self.tmp, "clone", "-q", str(self.up), str(self.work))
        self.git(self.work, "fetch", "-q", "origin", "side")
        (self.tmp / "bin").mkdir()
        docker = self.tmp / "bin/docker"
        docker.write_text(FAKE_DOCKER)
        docker.chmod(0o755)
        self.state = self.tmp / "registry.json"

    def git(self, cwd, *args):
        env = {**os.environ, "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_SYSTEM": os.devnull}
        for role in ("AUTHOR", "COMMITTER"):
            env[f"GIT_{role}_NAME"], env[f"GIT_{role}_EMAIL"] = "t", "t@example.test"
        return subprocess.run(["git", *args], cwd=cwd, env=env, check=True,
                              capture_output=True, text=True).stdout.strip()

    def commit(self, name):
        self.git(self.up, "commit", "-q", "--allow-empty", "-m", name)
        return self.git(self.up, "rev-parse", "HEAD")

    def run(self, built, latest, images, **extra):
        tags = {f"sha-{x[:7]}": x for x in images}
        if latest is not None:
            tags["latest"] = latest
        state = {"tags": {**tags, **extra.pop("tags", {})}, "writes": [], "inspect_errors": {},
                 "create_errors": 0, "late_write": [], "rebuilt": {}, **extra}
        self.state.write_text(json.dumps(state))
        done = subprocess.run(
            [sys.executable, "-I", str(SCRIPT), "--image", REF, "--built", built, "--retry-delay", "0"],
            cwd=self.work, capture_output=True, text=True, timeout=60,
            env={**os.environ, "FAKE_REGISTRY": str(self.state),
                 "PATH": f"{self.tmp / 'bin'}{os.pathsep}{os.environ['PATH']}"})
        after = json.loads(self.state.read_text())
        return done.returncode, after["tags"].get("latest"), after["writes"], done.stdout + done.stderr


problems = []


def expect(name, got, code, latest, writes=None, says=""):
    rc, now, wrote, out = got
    if rc != code or now != latest or (writes is not None and wrote != writes) or says not in out:
        problems.append(f"{name}: exit {rc} (want {code}), latest {now} (want {latest}), "
                        f"writes {wrote}, output: {out.strip()[-300:]}")


def latest_1(w):
    c = w.c
    expect("main moved on, tip not built", w.run(c[2], c[0], [c[0], c[2]]), 0, c[2], [c[2]])
    expect("build is the tip", w.run(c[4], c[3], [c[3], c[4]]), 0, c[4], [c[4]])
    expect("a commit without an image is passed over", w.run(c[1], c[0], [c[0], c[1]]), 0, c[1], [c[1]])
    expect("a newer finished build wins", w.run(c[1], c[0], [c[0], c[1], c[3]]), 0, c[3], [c[3]], "newer than this build")
    expect("a rebuild of the current latest deploys",
           w.run(c[3], c[3], [c[3]], rebuilt={f"sha-{c[3][:7]}": "-rebuilt"}), 0, c[3], [c[3]], "this build")
    expect("no latest yet", w.run(c[2], None, [c[0], c[2]]), 0, c[2], [c[2]])


def latest_2(w):
    c = w.c
    expect("older build finishes late", w.run(c[1], c[3], [c[1], c[3]]), 0, c[3], [], "newer than this build")
    expect("rerun of the current latest", w.run(c[3], c[3], [c[3]]), 0, c[3], [], "this build")


def latest_3(w):
    c = w.c
    expect("latest from an unrelated history", w.run(c[2], w.side, [c[2]]), 1, w.side, [], "is not on main")
    expect("latest from an unknown commit", w.run(c[2], "f" * 40, [c[2]]), 1, "f" * 40, [], "is not on main")
    expect("latest records no commit", w.run(c[2], "", [c[2]]), 1, "", [], "retag it by hand")
    out = w.run(c[2], c[0], [c[0]], tags={f"sha-{c[2][:7]}": ""})
    expect("a sha- tag records no commit", out, 1, c[0], [], "does not record the commit")
    if "retag it by hand" in out[3]:
        problems.append("advises retagging latest for a faulty sha- tag")
    expect("latest unreadable", w.run(c[2], c[0], [c[0], c[2]], inspect_errors={"latest": 9}), 1, c[0], [], "after 3 attempts")
    expect("a transient registry error is retried", w.run(c[2], c[0], [c[0], c[2]], inspect_errors={"latest": 2}), 0, c[2], [c[2]])
    tip = f"sha-{c[4][:7]}"
    expect("a candidate lookup fails", w.run(c[2], c[0], [c[0], c[2]], inspect_errors={tip: 9}), 1, c[0], [], tip)
    expect("a tag built from another commit", w.run(c[2], c[0], [c[0]], tags={f"sha-{c[2][:7]}": c[1]}), 1, c[0], [], "was built from")
    expect("own image missing", w.run(c[2], c[0], [c[0]]), 1, c[0], [], "is missing although")
    expect("this build is not on main", w.run(w.side, c[0], [c[0], w.side]), 1, c[0], [], "is not on main")
    expect("the move is refused", w.run(c[2], c[0], [c[0], c[2]], create_errors=9), 1, c[0], [], "after 3 attempts")
    w.git(w.work, "remote", "set-url", "origin", str(w.tmp / "gone"))
    expect("main cannot be fetched", w.run(c[2], c[0], [c[0], c[2]]), 1, c[0], [], "fetching main failed")
    w.git(w.work, "remote", "set-url", "origin", str(w.up))


def latest_4(w):
    c = w.c
    expect("an older write lands after ours", w.run(c[3], c[0], [c[0], c[1], c[3]], late_write=[c[1]]), 0, c[3], [c[3], c[3]])
    expect("two older writes land after ours", w.run(c[3], c[0], [c[0], c[1], c[2], c[3]], late_write=[c[1], c[2]]), 0, c[3], [c[3]] * 3)
    expect("writes that never settle are reported", w.run(c[3], c[0], [c[0], c[3]], late_write=[c[0]] * 99), 1, c[0], None, "did not settle")


def latest_5(_):
    text = (ROOT / ".github/workflows/ci-public.yml").read_text()
    start = text.index("- name: push to ghcr.io (main only)")
    step = text[start:text.index("\n  # Proves the generic service template", start)] + "\n"
    tags = step.find('for tag in "$sha" "$run"; do')
    line = '\n          python3 -I scripts/ci/promote_latest.py --image "$ref" --built "$GITHUB_SHA"\n'
    promote = step.find(line)  # the whole line: a commented-out or masked call must not count
    if not 0 <= tags < promote:
        problems.append("the push step does not push the immutable tags and then promote")
    if ":latest" in step:
        problems.append("the push step writes latest itself")
    job = text[text.rindex("\n  image:\n", 0, start):start]
    if "fetch-depth: 0" not in job:
        problems.append("the image job checkout is shallow, so ancestry cannot be read")


failed = False
with tempfile.TemporaryDirectory(prefix="promote-latest-") as tmp:
    world = World(tmp)
    for case in IDS:
        problems.clear()
        {"LATEST.1": latest_1, "LATEST.2": latest_2, "LATEST.3": latest_3,
         "LATEST.4": latest_4, "LATEST.5": latest_5}[case](world)
        for problem in problems:
            print(f"FAIL: {case} {problem}")
        failed |= bool(problems)
        if not problems:
            print(f"ok: {case}")
print("promote_latest: " + ("failures above" if failed else "all cases passed"))
sys.exit(1 if failed else 0)
PY
