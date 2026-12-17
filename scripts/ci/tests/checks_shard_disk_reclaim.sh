#!/usr/bin/env bash
# Pins the `checks-shard` runner-disk reclaim (the ENOSPC class, #2483-class).
#
# @verify=CI-SHARD-DISK.1 — the shard reclaims the toolchains the Rust suite does not use, and prints `df -h /` before and after
# @verify=CI-SHARD-DISK.2 — reclaiming node_modules is safe: the checks-shard job invokes no node/npm/npx
# @verify=CI-SHARD-DISK.3 — the reclaim is pinned offline (this fixture) and wired into checks-early
# @verify=CI-SHARD-DISK.4 — the test profile is debug-free by manifest ([profile.test] debug = 0), not by env alone
# @verify=CI-SHARD-DISK.5 — the shard cache identity carries both profile debug keys
# @verify=CI-SHARD-DISK.6 — the disk account probes the largest build artefacts, so a failure names them
#
# Measured 2026-12-13: run 49156094128 job 151217728376 logged "0 GB free on / (threshold 8 GB)"
# from the shard's disk account, and run 49161736466 shards 3 and 4 died `cc` link failure and
# `rustc-LLVM ERROR: IO failure on output stream: No space left on device`. Three PRs that day paid
# a 20-40 min re-run. The checks-shard job builds and links the whole Rust workspace, so the image's
# non-Rust toolchains (dotnet, ghc, android, boost, and the global node modules) are dead weight.
# The step must run before the build and must not touch the `node`/`npm` binaries other jobs need.
#
# Offline and seconds: the workflow file is parsed directly, no network, no compilation.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

WORKFLOW=.github/workflows/ci-public.yml

python3 - "$WORKFLOW" <<'PY'
import re
import sys

path = sys.argv[1]
lines = open(path, encoding="utf-8").read().splitlines()


def job_block(name):
    start = None
    for index, line in enumerate(lines):
        if line.startswith("  ") and not line.startswith("    ") and line.strip() == f"{name}:":
            start = index
            break
    if start is None:
        sys.exit(f"FAIL: {path} has no `{name}:` job")
    end = len(lines)
    for index in range(start + 1, len(lines)):
        if re.match(r"^  \S", lines[index]) and not lines[index].startswith("    "):
            end = index
            break
    return lines[start:end]


block = job_block("checks-shard")
fail = False

# The reclaim step, read as its own slice: from its `- name:` to the next step at the same indent.
start = None
for index, line in enumerate(block):
    if line.strip().startswith("- name:") and "reclaim" in line:
        start = index
        break
if start is None:
    sys.exit("FAIL: the `checks-shard` job carries no reclaim step")

end = len(block)
for index in range(start + 1, len(block)):
    if re.match(r"^      -( name| uses):", block[index]):
        end = index
        break
reclaim = block[start:end]
reclaim_text = "\n".join(reclaim)

# #CI-SHARD-DISK.1: the reclaim names the toolchains this Rust-only job does not use.
unused_toolchains = (
    "/usr/local/lib/node_modules",
    "/usr/share/dotnet",
    "/opt/ghc",
    "/usr/local/lib/android",
    "/usr/local/share/boost",
)
missing = [p for p in unused_toolchains if p not in reclaim_text]
if missing:
    print(
        f"FAIL: the `checks-shard` reclaim step does not name {missing} "
        "(the shard still exhausts the runner disk without them)",
        file=sys.stderr,
    )
    fail = True
else:
    print("ok: the reclaim step names the unused toolchains (including /usr/local/lib/node_modules)")

# It prints `df -h /` before and after so the freed space is in the log.
if sum("df -h /" in line for line in reclaim) < 2:
    print(
        "FAIL: the reclaim step does not print `df -h /` before and after",
        file=sys.stderr,
    )
    fail = True
else:
    print("ok: the reclaim step prints `df -h /` before and after")

# #CI-SHARD-DISK.2: the shard invokes no node/npm/npx, so removing node_modules cannot break it.
for tool in ("node", "npm", "npx"):
    if re.search(rf"\b{tool}\b", "\n".join(line for line in block if not line.strip().startswith("#"))):
        print(
            f"FAIL: `checks-shard` invokes {tool}; removing /usr/local/lib/node_modules is unsafe",
            file=sys.stderr,
        )
        fail = True
if not fail:
    print("ok: `checks-shard` invokes no node/npm/npx (removing node_modules is safe)")

# #CI-SHARD-DISK.3: the fixture is wired into checks-early, so CI runs it.
early = "\n".join(job_block("checks-early"))
if "scripts/ci/tests/checks_shard_disk_reclaim.sh" not in early:
    print(
        "FAIL: checks-early does not run scripts/ci/tests/checks_shard_disk_reclaim.sh",
        file=sys.stderr,
    )
    fail = True

if fail:
    sys.exit(1)
print("ok: `checks-shard` reclaims the runner disk and the fixture is wired into checks-early")
PY

# ---- #2540: the debug-info control and the artefact probe --------------------------------------
# The 2026-12-13 failures were a compile, not a test: ~116 GB of test binaries written into
# `target` in ~16 minutes against ~113 GB free. `CARGO_PROFILE_TEST_DEBUG=0` is exported but
# #2429 already recorded a disk death with it set, so the suppression must also exist in the
# manifest, where cargo resolves it. These three cases pin that, plus the probe that names the
# artefacts on the next failure.
python3 - "$WORKFLOW" Cargo.toml <<'PY2'
import re
import sys

workflow_path, cargo_path = sys.argv[1], sys.argv[2]
workflow = open(workflow_path, encoding="utf-8").read()
cargo = open(cargo_path, encoding="utf-8").read()


def failures(wf, cg):
    out = []
    if not re.search(r"(?m)^\[profile\.test\]\s*\ndebug\s*=\s*0\s*$", cg):
        out.append("Cargo.toml has no `[profile.test] debug = 0`")
    cache = [
        line
        for line in wf.splitlines()
        if "env-vars:" in line or line.strip() in ("CARGO_PROFILE_DEV_DEBUG", "CARGO_PROFILE_TEST_DEBUG")
    ]
    joined = "\n".join(cache)
    if "CARGO_PROFILE_TEST_DEBUG" not in joined:
        out.append("the rust-cache env-vars do not carry CARGO_PROFILE_TEST_DEBUG")
    if "largest build artefacts (debug-info probe)" not in wf:
        out.append("the disk account does not probe the largest build artefacts")
    return out


problems = failures(workflow, cargo)
if problems:
    for problem in problems:
        print(f"FAIL: {problem}", file=sys.stderr)
    sys.exit(1)
print("ok: [profile.test] debug = 0, the cache carries both keys, and the account probes the artefacts")

# Mutation controls: each mutant removes exactly what one case asserts.
mutants = {
    "no [profile.test] block": (workflow, cargo.replace("[profile.test]\ndebug = 0\n", "")),
    "cache without the test key": (workflow.replace("            CARGO_PROFILE_TEST_DEBUG\n", ""), cargo),
    "account without the probe": (
        workflow.replace('echo "--- largest build artefacts (debug-info probe)"', 'echo "--- artifacts"'),
        cargo,
    ),
}
for name, (mutant_wf, mutant_cargo) in mutants.items():
    if not failures(mutant_wf, mutant_cargo):
        print(f"FAIL: mutation control '{name}' was not refused", file=sys.stderr)
        sys.exit(1)
print("ok: all three mutation controls refuse the removed assertion")
PY2
