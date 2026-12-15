#!/usr/bin/env bash
# The wave 7 e2e wiring contract (conveyor#2395): the acceptance route for the browser scenarios
# W7.2, W7.3, W7.4 and W7.5.
#
# The scenarios' browser execution is the bevy workflow's interaction dispatch
# (`e2e_project=interaction`, `e2e_grep` matching the W7 titles; run id 49389451186 recorded in
# the PR body and docs/evidence/walk-wave7-actions.md) — a job the runner executing an acceptance
# harness cannot reproduce: it holds no wasm artifact, no server and no browser. What this
# bounded, offline check proves at the PR head is the wiring that dispatch depends on: the spec
# exists, each tagged test is a real test (not skipped or focused), the interaction project
# selects the file, and each test carries the assertion its scenario names.
#
#   ok: W7.2 the wave7 spec's W7.2 test asserts the row's approval_id and no If-Match
#   ok: W7.3 an ungranted plan action is not drawn and nothing is issued
#   ok: W7.4 the signed-out demo draws no portfolio action and stays off /api
#   ok: W7.5 cards.update sends the card record's version as If-Match and prefills card fields
#
# Usage: bash scripts/ci/tests/walk_wave7_e2e.sh [W7.2|W7.3|W7.4|W7.5]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(W7.2 W7.3 W7.4 W7.5)
fi

python3 - "${ids[@]}" <<'PY'
import sys
from pathlib import Path

SPEC = Path("crates/walk-game/e2e/wave7.spec.ts")
CONFIG = Path("crates/walk-game/e2e/playwright.config.ts")
TAG = "@verify="  # built once: no literal tag sits in this script

# Per scenario: the tokens its tagged test must carry.
#   W7.2: approvals.decide sends the row's approval_id ("apr-1") and decision ("approve") in the
#         input, with no If-Match header (toBeUndefined()).
#   W7.3: wbs.create is withheld — no control for it is drawn, nothing issued, the three granted
#         controls draw and no request reaches the withheld action.
#   W7.4: the signed-out demo draws no portfolio action control and makes no /api request.
#   W7.5: cards.update sends If-Match "7" from card.version and prefills input.id "c-1" and
#         input.name "Fix" from CardView.card.
NEEDS = {
    "W7.2": [
        "approvals.decide",
        'headers["if-match"]',
        "toBeUndefined()",
        "apr-1",
        "approval_id",
        "approve",
    ],
    "W7.3": [
        "WITHHELD_ACTION",
        "actionSlug(WITHHELD_ACTION)",
        "toBeUndefined()",
        "ungranted action draws no control",
        "ungranted action issues no describe/invoke",
        "toBe(false)",
    ],
    "W7.4": [
        "dest.demo.label",
        "signed-out",
        "toHaveLength(0)",
        'pathname.startsWith("/api/")',
    ],
    "W7.5": [
        "cards.update",
        'headers["if-match"]',
        'toBe("7")',
        '"c-1"',
        '"Fix"',
        "body.input?.id",
        "body.input?.name",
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
        bad(verify_id, f"the wave7 spec {SPEC} is missing")
    sys.exit(1)

spec = SPEC.read_text(encoding="utf-8")
config = CONFIG.read_text(encoding="utf-8")
interaction = next(
    (line for line in config.splitlines() if line.startswith("const INTERACTION")), ""
)
selected = "wave7" in interaction

for verify_id in want:
    if verify_id not in NEEDS:
        bad(verify_id, "is not a wave7 browser scenario")
        continue
    block = block_for(spec, verify_id)
    if block is None:
        bad(verify_id, f"no test is tagged {verify_id} in {SPEC}")
        continue
    if block.lstrip().startswith(("test.skip(", "test.only(")):
        bad(verify_id, f"the {verify_id} test is skipped or focused")
        continue
    if not selected:
        bad(verify_id, "the interaction project's match does not select wave7.spec.ts")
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
