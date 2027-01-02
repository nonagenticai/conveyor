#!/usr/bin/env bash
# conveyor#4620 — `latest` follows the newest commit on main that has a built image.
# conveyor#4743 — a transient `manifest unknown` after a move is retried, a post-move failure
# names the move and the next step, and a service image's `latest` only moves forward.
#
# Runs scripts/ci/promote_latest.py against real git repositories and a fake `docker` that keeps
# a registry in a JSON file, so every ordering and failure is exercised without a network.
#   @verify=LATEST.1 — a newer build is promoted although main has already moved on
#   @verify=LATEST.2 — an older build never replaces a newer latest
#   @verify=LATEST.3 — an unrelated latest or a failed lookup withholds the move and fails the job
#   @verify=LATEST.4 — two builds finishing together converge on the newer one
#   @verify=LATEST.5 — the workflow pushes the immutable tags, then promotes only through the script
#   @verify=PROMOLATEST.1 — a transient manifest unknown after the move is retried and the step exits 0
#   @verify=PROMOLATEST.2 — a tag that stays missing or records another commit withholds honestly
#   @verify=PROMOLATEST.3 — a failure after a move names the moved commit, its digest and the next step
#   @verify=LATESTFWD.1 — an older service build finishing later never moves latest back
#   @verify=LATESTFWD.2 — a newer service build moves latest forward
#   @verify=LATESTFWD.3 — a legacy latest without a commit is migrated once; unrecorded images never move it
#   @verify=LATESTFWD.4 — latest is written only through promote_latest.py; release writes no latest
# Usage: bash scripts/ci/tests/promote_latest.sh [LATEST.n | PROMOLATEST.n | LATESTFWD.n ...]
set -uo pipefail
cd "$(cd "$(dirname "$0")/../../.." && pwd)" || exit 1
exec python3 -I - "$PWD" "$@" <<'PY'
import json, os, pathlib, re, subprocess, sys, tempfile

ROOT = pathlib.Path(sys.argv[1])
ALL = (
    [f"LATEST.{n}" for n in range(1, 6)]
    + [f"PROMOLATEST.{n}" for n in range(1, 4)]
    + [f"LATESTFWD.{n}" for n in range(1, 5)]
)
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
    calls = state.get("inspect_calls", {})
    calls[name] = calls.get(name, 0) + 1
    state["inspect_calls"] = calls
    plan = state.get("inspect_plan", {}).get(name)
    action = plan.pop(0) if plan else ""
    save()
    if action == "absent":
        sys.exit(f"ERROR: {args[3]}: manifest unknown")
    if action == "error":
        sys.exit("ERROR: unexpected status from HEAD request: 503 Service Unavailable")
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
        self.last = {}

    def git(self, cwd, *args):
        env = {**os.environ, "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_SYSTEM": os.devnull}
        for role in ("AUTHOR", "COMMITTER"):
            env[f"GIT_{role}_NAME"], env[f"GIT_{role}_EMAIL"] = "t", "t@example.test"
        return subprocess.run(["git", *args], cwd=cwd, env=env, check=True,
                              capture_output=True, text=True).stdout.strip()

    def commit(self, name):
        self.git(self.up, "commit", "-q", "--allow-empty", "-m", name)
        return self.git(self.up, "rev-parse", "HEAD")

    def run(self, built, latest, images, service=False, **extra):
        tags = {f"sha-{x[:7]}": x for x in images}
        if latest is not None:
            tags["latest"] = latest
        state = {"tags": {**tags, **extra.pop("tags", {})}, "writes": [],
                 "inspect_errors": {}, "inspect_plan": {}, "inspect_calls": {},
                 "create_errors": 0, "late_write": [], "rebuilt": {}, **extra}
        self.state.write_text(json.dumps(state))
        argv = [sys.executable, "-I", str(SCRIPT), "--image", REF, "--built", built,
                "--retry-delay", "0"]
        if service:
            argv.append("--service")
        done = subprocess.run(
            argv, cwd=self.work, capture_output=True, text=True, timeout=60,
            env={**os.environ, "FAKE_REGISTRY": str(self.state),
                 "PATH": f"{self.tmp / 'bin'}{os.pathsep}{os.environ['PATH']}"})
        after = json.loads(self.state.read_text())
        self.last = after
        return done.returncode, after["tags"].get("latest"), after["writes"], done.stdout + done.stderr


problems = []


def expect(name, got, code, latest, writes=None, says=""):
    rc, now, wrote, out = got
    if rc != code or now != latest or (writes is not None and wrote != writes) or says not in out:
        problems.append(f"{name}: exit {rc} (want {code}), latest {now} (want {latest}), "
                        f"writes {wrote}, output: {out.strip()[-300:]}")


def need(name, condition, detail=""):
    if not condition:
        problems.append(f"{name}: {detail}")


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
    expect("own image missing", w.run(c[2], c[0], [c[0]]), 1, c[0], [], "still missing after the retry window although this run pushed it")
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


def promolat_1(w):
    c = w.c
    tag = f"sha-{c[2][:7]}"
    run = w.run(c[2], c[0], [c[0], c[2]], inspect_plan={tag: ["ok", "absent", "ok"]})
    expect("transient manifest unknown after the move", run, 0, c[2], [c[2]], "latest moved:")
    need("PROMOLATEST.1 final line", f"latest is {c[2]}, this build" in run[3], run[3][-300:])
    calls = w.last["inspect_calls"]
    need("PROMOLATEST.1 retried the just-pushed tag",
         calls.get(tag) == 3, f"inspected {calls.get(tag)} times, want 3 (first read, absent, retry)")
    for older in (c[4], c[3]):
        otag = f"sha-{older[:7]}"
        need("PROMOLATEST.1 unbuilt candidate not retried",
             calls.get(otag) == 2, f"{otag} inspected {calls.get(otag)} times, want 2 (absent returns at once)")


def promolat_2(w):
    c = w.c
    tag = f"sha-{c[2][:7]}"
    run = w.run(c[2], c[0], [c[0]], inspect_plan={tag: ["absent"] * 10})
    expect("persistent manifest unknown", run, 1, c[0], [], tag)
    need("PROMOLATEST.2 persistent reason",
         "still missing after the retry window although this run pushed it" in run[3], run[3][-300:])
    need("PROMOLATEST.2 bounded attempts",
         w.last["inspect_calls"].get(tag) == 3,
         f"inspected {w.last['inspect_calls'].get(tag)} times, want the 3 bounded attempts")
    run = w.run(c[2], c[0], [c[0]], tags={tag: c[1]})
    expect("recorded commit differs", run, 1, c[0], [], "was built from the recorded commit")
    for needle in (tag, c[1], c[2], "not the candidate"):
        need("PROMOLATEST.2 wrong-commit error", needle in run[3], f"lacks {needle!r}: {run[3][-300:]}")


def promolat_3(w):
    c = w.c
    tag = f"sha-{c[2][:7]}"
    digest = f"sha256:{c[2]}"
    run = w.run(c[2], c[0], [c[0]], tags={tag: c[2]},
                inspect_plan={tag: ["ok"] + ["absent"] * 10})
    expect("sha tag unresolved after a move", run, 1, c[2], [c[2]],
           f"latest already moved to {c[2]} ({digest})")
    for needle in (f"latest moved: {c[0]} -> {c[2]} ({digest})",
                   "the next main image job re-reads main and repairs latest",
                   "re-run the promotion to verify"):
        need("PROMOLATEST.3 post-move error", needle in run[3], f"lacks {needle!r}: {run[3][-400:]}")
    for bad in ("no image built", "image-not-built", "built no image"):
        need("PROMOLATEST.3 not read as no image built", bad not in run[3], f"contains {bad!r}")
    need("PROMOLATEST.3 bounded re-reads",
         w.last["inspect_calls"].get(tag) == 4,
         f"inspected {w.last['inspect_calls'].get(tag)} times, want 4 (first read + 3 attempts)")

    c1 = c[1]
    run = w.run(c1, c[0], [c[0], c1],
                inspect_plan={f"sha-{c[4][:7]}": ["absent"] + ["error"] * 10})
    expect("registry error after a move", run, 1, c1, [c1],
           f"latest already moved to {c1} (sha256:{c1})")
    for needle in (f"latest moved: {c[0]} -> {c[1]} (sha256:{c[1]})",
                   "after 3 attempts", "next step:", "re-reads main and repairs latest"):
        need("PROMOLATEST.3 error after move", needle in run[3], f"lacks {needle!r}: {run[3][-400:]}")


def latestfwd_1(w):
    c = w.c
    run = w.run(c[1], c[3], [c[1], c[3]], service=True)
    expect("service older build finishes later", run, 0, c[3], [], "newer than this build")
    need("LATESTFWD.1 final line",
         f"latest is {c[3]}, newer than this build ({c[1]})" in run[3], run[3][-300:])


def latestfwd_2(w):
    c = w.c
    run = w.run(c[3], c[1], [c[1], c[3]], service=True)
    expect("service newer build moves latest", run, 0, c[3], [c[3]],
           f"latest moved: {c[1]} -> {c[3]} (sha256:{c[3]})")
    need("LATESTFWD.2 final line",
         f"latest is {c[3]}, this build" in run[3], run[3][-300:])
    need("LATESTFWD.2 compares the two commits directly",
         f"sha-{c[2][:7]}" not in w.last["inspect_calls"],
         "read a commit between latest and this build")


def latestfwd_3(w):
    c = w.c
    run = w.run(c[2], "", [c[2]], service=True)
    expect("legacy latest migrates once", run, 0, c[2], [c[2]],
           f"latest recorded no commit; moving once to {c[2]} (sha256:{c[2]})")
    need("LATESTFWD.3 moved line",
         f"latest moved: no recorded commit -> {c[2]} (sha256:{c[2]})" in run[3], run[3][-400:])
    run = w.run(c[3], c[2], [c[2]], service=True, tags={f"sha-{c[3][:7]}": ""})
    expect("an unrecorded image does not move latest", run, 1, c[2], [], "does not record the commit")
    dockerfile = (ROOT / "docker/Dockerfile.service").read_text()
    for needle in ("ARG GIT_SHA", "ENV CONVEYOR_GIT_SHA=${GIT_SHA}"):
        need("LATESTFWD.3 Dockerfile records the commit", needle in dockerfile,
             f"Dockerfile.service lacks {needle!r}")
    job = job_block((ROOT / ".github/workflows/ci-public.yml").read_text(), "publish-service-images")
    need("LATESTFWD.3 service build passes GIT_SHA",
         '--build-arg "GIT_SHA=$GITHUB_SHA"' in job,
         "publish-service-images does not pass GIT_SHA to the build")


def latestfwd_4(_):
    workflows = sorted((ROOT / ".github/workflows").glob("*.yml"))
    for path in workflows:
        for number, line in enumerate(path.read_text().splitlines(), 1):
            if line.lstrip().startswith("#"):
                continue
            for pattern, what in (
                (r"\bdocker\s+(?:push|tag)\b[^\n]*:latest\b", "docker push/tag latest"),
                (r"--tag\s+[^\n]*:latest\b", "imagetools create writing latest"),
                (r"\bfor\s+(?:tag|t)\s+in\s+[^\n]*\blatest\b", "tag loop writing latest"),
            ):
                if re.search(pattern, line):
                    problems.append(
                        f"LATESTFWD.4 {what} outside promote_latest.py: {path.name}:{number}: {line.strip()}")
    ci = (ROOT / ".github/workflows/ci-public.yml").read_text()
    for job_name, step_name, command in (
        ("image", "push to ghcr.io (main only)",
         'python3 -I scripts/ci/promote_latest.py --image "$ref" --built "$GITHUB_SHA"'),
        ("publish-service-images", "push to ghcr.io",
         'python3 -I scripts/ci/promote_latest.py --image "$ref" --built "$GITHUB_SHA" --service'),
    ):
        step = step_block(job_block(ci, job_name), step_name)
        need("LATESTFWD.4 promote call", command in step,
             f"{job_name} push step does not call {command!r}")
        need("LATESTFWD.4 latest not pushed", ":latest" not in step,
             f"{job_name} push step writes latest itself")
        loop = step.find('for tag in "$sha" "$run"; do')
        promote = step.find("scripts/ci/promote_latest.py --image")
        need("LATESTFWD.4 immutable tags before promotion", 0 <= loop < promote,
             f"{job_name} push step does not upload the immutable tags before promoting")
    job = job_block(ci, "publish-service-images")
    need("LATESTFWD.4 service checkout is deep", "fetch-depth: 0" in job,
         "publish-service-images checkout is shallow, so ancestry cannot be read")
    release = (ROOT / ".github/workflows/release.yml").read_text()
    need("LATESTFWD.4 release writes no latest", ":latest" not in release,
         "the release workflow writes latest")
    need("LATESTFWD.4 release does not promote", "promote_latest.py" not in release,
         "the release workflow runs promote_latest.py")
    for path in workflows:
        if "imagetools" in path.read_text():
            problems.append(f"LATESTFWD.4 a workflow writes a tag through imagetools: {path.name}")


failed = False
with tempfile.TemporaryDirectory(prefix="promote-latest-") as tmp:
    world = World(tmp)
    for case in IDS:
        problems.clear()
        {"LATEST.1": latest_1, "LATEST.2": latest_2, "LATEST.3": latest_3,
         "LATEST.4": latest_4, "LATEST.5": latest_5,
         "PROMOLATEST.1": promolat_1, "PROMOLATEST.2": promolat_2,
         "PROMOLATEST.3": promolat_3,
         "LATESTFWD.1": latestfwd_1, "LATESTFWD.2": latestfwd_2,
         "LATESTFWD.3": latestfwd_3, "LATESTFWD.4": latestfwd_4}[case](world)
        for problem in problems:
            print(f"FAIL: {case} {problem}")
        failed |= bool(problems)
        if not problems:
            print(f"ok: {case}")
print("promote_latest: " + ("failures above" if failed else "all cases passed"))
sys.exit(1 if failed else 0)
PY
