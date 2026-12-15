#!/usr/bin/env bash
# conveyor#2083 — the governed publish path's own tests.
#
# The unit's scenarios and where this test witnesses them:
#   @verify=GATE.3  a batch re-versions each body as a new version in review and publishes
#                   nothing until the approver decides.
#   @verify=GATE.4  a batch whose requests were opened by the service actor cannot decide its
#                   own gate (requester-cannot-decide).
#   @verify=GATE.6  a published output whose meta.gate names no approval is FALSE and names the
#                   contradiction; a gate that resolves to a recorded approval is PROVEN.
#
# conveyor#2156 — the live re-authoring's mechanism witnesses (the LIVE witness for both is the
# `verify-claims --outputs --live` probe at the PR head; these bind the mechanism the probe
# depends on):
#   @verify=REAUTH.1  the output-gate classifier — a gate that resolves to a recorded approval
#                     is PROVEN, a gate naming no approval is FALSE — runs in the probe
#                     self-test below; and `rekey_rows` (the batch self-test) moves every
#                     output claim's subject to its successor, which is what lets the live
#                     probe read the re-authored row's gate at all.
#   @verify=REAUTH.2  the batch's own self-test asserts that a transport built with --actor-id
#                     carries the member on EVERY recorder call (write and read-back), so a
#                     governance output is authored by the named person — never the tenant's
#                     default first member (the live tenant's is a test identity).
#
# The cases run offline in the two scripts' own harnesses; this wrapper is the test the PR
# contract binds, so a tag with no execution cannot stand in for evidence.
set -euo pipefail
root="$(git rev-parse --show-toplevel)"
cd "$root"

batch="$(python3 -I scripts/reauthor-outputs.py --self-test 2>&1)"
printf '%s\n' "$batch"
grep -q "self-test GATE.3" <<<"$batch" || { echo "the GATE.3 case did not run" >&2; exit 1; }
grep -q "self-test GATE.4" <<<"$batch" || { echo "the GATE.4 case did not run" >&2; exit 1; }
grep -q "self-test OK" <<<"$batch" || { echo "the batch self-test did not pass" >&2; exit 1; }

probe="$(python3 -I scripts/verify-claims.py --self-test 2>&1)"
printf '%s\n' "$probe"
grep -q "the output gate rules" <<<"$probe" || { echo "the output gate rules did not run" >&2; exit 1; }

# #2156 — the approved-gate publish driver: it publishes under the recorded gate, skips a
# public row, refuses to decide, and surfaces a gate refusal.
driver="$(python3 -I scripts/publish-reauth.py --self-test 2>&1)"
printf '%s\n' "$driver"
grep -q "never decides" <<<"$driver" || { echo "the publish driver self-test did not run" >&2; exit 1; }

echo "reauthor_outputs: GATE.3, GATE.4 and GATE.6 pass; the publish driver passes"
