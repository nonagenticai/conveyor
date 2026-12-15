#!/usr/bin/env bash
# The wave 6 e2e wiring contract (conveyor#2394): the acceptance route for the browser scenarios
# W6.2, W6.3 and W6.4.
#
# The scenarios' browser execution is the bevy workflow's interaction dispatch
# (`e2e_project=interaction`, `e2e_grep` matching the W6 titles; run ids recorded in the PR body
# and docs/evidence/walk-wave6-actions.md) — a job the runner executing an acceptance harness cannot
# reproduce: it holds no wasm artifact, no server and no browser. What this bounded, offline
# check proves at the PR head is the wiring that dispatch depends on: the spec exists, each
# tagged test is a real test (not skipped or focused), the interaction project selects the file,
# and each test carries the assertion its scenario names.
#
#   ok: W6.2 the wave6 spec's W6.2 test asserts the draft's lock_version If-Match and no publish If-Match
#   ok: W6.3 an ungranted procedural action is not drawn and nothing is issued
#   ok: W6.4 the signed-out demo draws no procedural control and stays off /api
#
# Usage: bash scripts/ci/tests/walk_wave6_e2e.sh [W6.2|W6.3|W6.4]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(W6.2 W6.3 W6.4)
fi

python3 - "${ids[@]}" <<'PY'
import sys
from pathlib import Path

SPEC = Path("crates/walk-game/e2e/wave6.spec.ts")
CONFIG = Path("crates/walk-game/e2e/playwright.config.ts")
TAG = "@verify="  # built once: no literal tag sits in this script

# Per scenario: the tokens its tagged test must carry.
#   W6.2: processes.update sends the record's lock_version ("5") as If-Match; the publish row
#         action sends none (its If-Match assertion is toBeUndefined()).
#   W6.3: processes.retire is ungranted — no control/cell drawn, no describe or invocation issued.
#   W6.4: the signed-out demo draws no procedural control and makes no /api request.
NEEDS = {
    "W6.2": [
        "processes.update",
        "if-match",
        '"5"',
        "process_id",
        "processes.publish",
        "toBeUndefined()",
    ],
    "W6.3": [
        "processes-retire",
        "processes.retire",
        "toBeUndefined()",
        "toBe(false)",
    ],
    "W6.4": [
        "apiRequests",
        "toHaveLength(0)",
    ],
}

want = sys.argv[1:] or list(NEEDS)
failures = 0


def ok(verify_id: str, detail: str) -> None:
    print(f"ok: {verify_id} {detail}")


def bad(verify_id: str, detail: str) -> None:
    global failures
    failures += 1
    print(f"FAIL: {verify_id} {detail}")


def block_for(text: str, verify_id: str) -> str | None:
    """The tagged test's source block: its top-level `test(` line to the next top-level one."""
    marker = TAG + verify_id
    lines = text.splitlines()
    starts = [
        index
        for index, line in enumerate(lines)
        if line.startswith(("test(", "test.skip(", "test.only("))
    ]
    for number, start in enumerate(starts):
        end = starts[number + 1] if number + 1 < len(starts) else len(lines)
        if marker in lines[start]:
            return "\n".join(lines[start:end])
    return None


if not SPEC.is_file():
    for verify_id in want:
        bad(verify_id, f"the wave6 spec {SPEC} is missing")
    sys.exit(1)

spec = SPEC.read_text(encoding="utf-8")
config = CONFIG.read_text(encoding="utf-8")
interaction = next(
    (line for line in config.splitlines() if line.startswith("const INTERACTION")), ""
)
selected = "wave6" in interaction

for verify_id in want:
    block = block_for(spec, verify_id)
    if block is None:
        bad(verify_id, f"no test is tagged {verify_id} in {SPEC}")
        continue
    if block.lstrip().startswith(("test.skip(", "test.only(")):
        bad(verify_id, f"the {verify_id} test is skipped or focused")
        continue
    if not selected:
        bad(verify_id, "the interaction project's match does not select wave6.spec.ts")
        continue
    missing = [token for token in NEEDS[verify_id] if token not in block]
    if missing:
        bad(verify_id, f"the {verify_id} test lacks its assertion tokens: {missing}")
        continue
    ok(
        verify_id,
        f"the {verify_id} test is wired and asserts its scenario ({', '.join(NEEDS[verify_id])})",
    )

sys.exit(1 if failures else 0)
PY
