#!/usr/bin/env bash
# #1291: the image job authenticates before the buildx registry cache export, and a cache
# failure cannot fail the deploy.
#
# Static assertions only: the real proof is the post-merge main push (the PR's image job skips).
# The failure this guards is measured: run 46865376704, `error writing layer blob … 403`, because
# the cache export ran before the ghcr login and the build never reached the push step.
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

python3 - <<'PY'
from pathlib import Path

lines = Path(".github/workflows/ci-public.yml").read_text(encoding="utf-8").splitlines()


def find(predicate: str) -> int:
    for index, line in enumerate(lines):
        if predicate in line:
            return index
    return -1


login = find("- name: log in to ghcr.io for the cache export (main only)")
# Exact, not a prefix: `- name: build the conveyor binary for the served-spec lock` (#2201)
# precedes the image job's step and would otherwise capture the finder.
build = next((i for i, line in enumerate(lines) if line.strip() == "- name: build"), -1)
if login < 0:
    raise SystemExit("FAIL: the image job has no ghcr login step")
if build < 0:
    raise SystemExit("FAIL: the image job has no build step")
if login > build:
    raise SystemExit(f"FAIL: the login step is at line {login + 1}, after the build at {build + 1}")

step = "\n".join(lines[login:build])
if "github.ref == 'refs/heads/main'" not in step:
    raise SystemExit("FAIL: the login step is not gated to main")
if "github.event_name == 'push'" not in step or "github.event_name == 'workflow_dispatch'" not in step:
    raise SystemExit("FAIL: the login step is not gated to push/workflow_dispatch")

cache_to = next((line for line in lines if "--cache-to" in line), "")
if "type=registry" not in cache_to:
    raise SystemExit("FAIL: the cache-to is not the registry exporter")
if "ignore-error=true" not in cache_to:
    raise SystemExit("FAIL: the cache-to line is not non-fatal")

print("image cache auth: the ghcr login precedes the build on main; the cache export is non-fatal")
PY
