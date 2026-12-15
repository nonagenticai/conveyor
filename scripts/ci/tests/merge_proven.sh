#!/usr/bin/env bash
# merge_proven.sh — acceptance for #2684 P1: the fail-closed merge-queue proof lookup.
# @verify=ci-flow.push-proof.1
# @verify=ci-flow.push-proof.2
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

python3 scripts/ci/merge_proven.py --self-test >/dev/null
tmp="$(mktemp -d "${TMPDIR:-/tmp}/merge-proven.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

python3 - "$tmp" <<'PY'
import json, subprocess, sys
from pathlib import Path

tmp = Path(sys.argv[1])
sha = "a" * 40
jobs = [
    {"name": n, "conclusion": "success"}
    for n in ("checks", "policy", "secret-scan", "no-private-refs", "checks-fast",
              "checks-merge", "design-pack", "design-precheck")
] + [{"name": f"checks-shard ({i})", "conclusion": "success"} for i in range(1, 5)]
green = {"id": 1, "head_sha": sha, "status": "completed", "conclusion": "success", "jobs": jobs}
(tmp / "green.json").write_text(json.dumps(green))
red = {**green, "conclusion": "failure"}
(tmp / "red.json").write_text(json.dumps(red))
other = {**green, "head_sha": "b" * 40}
(tmp / "other.json").write_text(json.dumps(other))
bad_fast = {**green, "jobs": [{**j, "conclusion": "failure"} if j["name"] == "checks-fast" else j
                              for j in jobs]}
(tmp / "badfast.json").write_text(json.dumps(bad_fast))

def run(path):
    cp = subprocess.run(
        [sys.executable, "scripts/ci/merge_proven.py", "--run-json", str(path), "--sha", sha],
        capture_output=True, text=True, check=False)
    return cp.returncode, cp.stdout.strip()

rc, out = run(tmp / "green.json")
assert rc == 0 and out == "true", (rc, out)
print("ok: ci-flow.push-proof.1 a green queue run at the SHA returns true")

for path in ("red.json", "other.json", "badfast.json"):
    rc, out = run(tmp / path)
    assert rc == 0 and out == "false", (path, rc, out)
print("ok: ci-flow.push-proof.2 a red, wrong-SHA or missing-checks-fast run returns false")
PY
