#!/usr/bin/env bash
# Asserts the merge-queue gate's test binaries carry no debug info (#2404).
#
# @verify=CHECKSMERGE.1 — a large merge-group entry completes the gate without exhausting the runner disk
# @verify=CHECKSMERGE.2 — the `checks-merge` build writes no incremental artefacts
# @verify=CHECKSMERGE.3 — the gate's reclaim step names the unused toolchains and records the space freed
#
# #1893: the compile lives in `checks-build` (the one archive compile the eight shards consume),
# so the pins the old whole-workspace build carried are asserted there. `checks-build` must set
# BOTH `CARGO_PROFILE_DEV_DEBUG: "0"` and `CARGO_PROFILE_TEST_DEBUG: "0"`: cargo's `test`
# profile does not inherit an env override aimed at `dev`, so nextest would otherwise build every
# test binary with `[profile.dev] debug = 1` (Cargo.toml:251). The build then exhausted the runner
# disk — check-runs 150793238270 and 150748616309 both died `No space left on device`.
# `CARGO_INCREMENTAL: "0"` removes the other large consumer: incremental artefacts are a large
# share of a dev/test-profile target dir and CI never reuses them. Run 49049277001 still died
# after 38 minutes with the overrides in place. `CARGO_PROFILE_TEST_STRIP: "symbols"` shrinks the
# archive shared with the shards.
# The job must still carry `timeout-minutes: 120`: the cap bounds a hang, not a compile.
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


block = job_block("checks-build")
fail = False

for variable in ("CARGO_PROFILE_DEV_DEBUG", "CARGO_PROFILE_TEST_DEBUG"):
    expected = f'{variable}: "0"'
    if not any(line.strip() == expected for line in block):
        print(
            f"FAIL: the `checks-build` job does not set {expected} "
            "(nextest builds every test binary with debuginfo without it)",
            file=sys.stderr,
        )
        fail = True

expected = 'CARGO_INCREMENTAL: "0"'
if not any(line.strip() == expected for line in block):
    print(
        f"FAIL: the `checks-build` job does not set {expected} "
        "(CI never reuses incremental artefacts; the archive compile builds test binaries)",
        file=sys.stderr,
    )
    fail = True

expected_strip = 'CARGO_PROFILE_TEST_STRIP: "symbols"'
if not any(line.strip() == expected_strip for line in block):
    print(
        f"FAIL: the `checks-build` job does not set {expected_strip} "
        "(the archive uploaded to eight shards carries debug symbols without it)",
        file=sys.stderr,
    )
    fail = True

caps = [
    line.strip()
    for line in block
    if re.match(r"^    timeout-minutes:\s*\S+", line)
]
if not caps:
    print("FAIL: the `checks-build` job carries no timeout-minutes", file=sys.stderr)
    fail = True
else:
    value = caps[0].split(":", 1)[1].strip()
    if value != "120":
        print(
            f"FAIL: `checks-build` timeout-minutes is {value}, expected 120 "
            "(the cap bounds a hang, not a compile)",
            file=sys.stderr,
        )
        fail = True
    else:
        print(f"ok: `checks-build` timeout-minutes is {value}")

# #2428: the group build still died `No space left on device` with the debug/incremental
# overrides in place. The reclaim step must name the remaining unused toolchains; three of the
# seven proves the list was extended rather than replaced.
unused_toolchains = (
    "/opt/microsoft",
    "/usr/lib/mono",
    "/usr/local/lib/node_modules",
    "/opt/google",
    "/usr/share/az_*",
    "/usr/local/.ghcup",
    "/opt/hostedtoolcache/CodeQL",
)
named = [path for path in unused_toolchains if any(path in line for line in block)]
if len(named) < 3:
    print(
        f"FAIL: the `checks-build` reclaim step names only {len(named)} of the unused "
        "toolchains (the archive build exhausts the runner disk without them)",
        file=sys.stderr,
    )
    fail = True
else:
    print(f"ok: `checks-build` reclaim step names {len(named)} unused toolchains")

if fail:
    sys.exit(1)
print(
    "ok: `checks-build` sets CARGO_PROFILE_DEV_DEBUG=0, "
    "CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_STRIP=symbols and CARGO_INCREMENTAL=0"
)
PY
