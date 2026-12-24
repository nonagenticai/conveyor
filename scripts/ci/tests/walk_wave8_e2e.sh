#!/usr/bin/env bash
# The wave 8 e2e wiring contract (conveyor#2396): the acceptance route for the browser scenarios
# W8.2, W8.3 and W8.4.
#
# The scenarios' browser execution is the bevy workflow's interaction dispatch
# (`e2e_project=interaction`, `e2e_grep` matching the W8 titles; run ids recorded in the PR body
# and docs/evidence/walk-wave8-actions.md) — a job the runner executing an acceptance harness
# cannot reproduce: it holds no wasm artifact, no server and no browser. What this bounded,
# offline check proves at the PR head is the wiring that dispatch depends on: the spec exists,
# each tagged test is a real test (not skipped or focused), the interaction project selects the
# file, and each test carries the assertion its scenario names.
#
#   ok: W8.2 the wave8 spec's W8.2 test asserts the run row id, no If-Match and no approval id on runs.cancel
#   ok: W8.3 an ungranted settings action is not drawn and nothing is issued
#   ok: W8.4 the signed-out demo draws no execution control and stays off /api
#
# Usage: bash scripts/ci/tests/walk_wave8_e2e.sh [W8.2|W8.3|W8.4]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(W8.2 W8.3 W8.4)
fi

python3 - "${ids[@]}" <<'PY'
import sys
from pathlib import Path

SPEC = Path("crates/walk-game/e2e/wave8.spec.ts")
CONFIG = Path("crates/walk-game/e2e/playwright.config.ts")
TAG = "@verify="  # built once: no literal tag sits in this script

# Per scenario: the tokens its tagged test must carry.
#   W8.2: runs.cancel sends the run row's id ("r-1") and no If-Match (its header assertion is
#         toBeUndefined()); it is effect=write, so no approval-id field draws and the envelope
#         carries no approval_id (asserted toBeUndefined()).
#   W8.3: invites.revoke is ungranted — no control/cell drawn, no describe or invocation issued.
#   W8.4: the signed-out demo draws no execution control and makes no /api request.
NEEDS = {
    "W8.2": [
        "runs.cancel",
        "if-match",
        "toBeUndefined()",
        "input?.id",
        "r-1",
        "approval_id",
    ],
    "W8.3": [
        "invites-revoke",
        "invites.revoke",
        "toBeUndefined()",
        "toBe(false)",
    ],
    "W8.4": [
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
        bad(verify_id, f"the wave8 spec {SPEC} is missing")
    sys.exit(1)

spec = SPEC.read_text(encoding="utf-8")
config = CONFIG.read_text(encoding="utf-8")
interaction = next(
    (line for line in config.splitlines() if line.startswith("const INTERACTION")), ""
)
selected = "wave8" in interaction

for verify_id in want:
    block = block_for(spec, verify_id)
    if block is None:
        bad(verify_id, f"no test is tagged {verify_id} in {SPEC}")
        continue
    if block.lstrip().startswith(("test.skip(", "test.only(")):
        bad(verify_id, f"the {verify_id} test is skipped or focused")
        continue
    if not selected:
        bad(verify_id, "the interaction project's match does not select wave8.spec.ts")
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
