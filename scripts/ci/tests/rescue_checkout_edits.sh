#!/usr/bin/env bash
# conveyor#2650 — the shared checkout rescue stays verbatim.
# @verify=RESCUE-1.1
# @verify=RESCUE-1.2
# @verify=RESCUE-2.1
# @verify=RESCUE-3.1
#
# The owner scope statement and four GEMBA-WALK planning documents existed only as
# uncommitted/untracked files in a stale shared checkout; this test pins their exact bytes and
# the re-pinned SPEC_V2 digest, and proves the already-identical evidence page is untouched.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
ok() { echo "ok: $*"; }
bad() { echo "FAIL: $*"; fail=1; }
sha_file() {
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    sha256sum "$1" | awk '{print $1}'
  fi
}

SPEC="docs/SPEC_V2.md"
TITLE='# SPEC V2 — conveyor: the organisational operating model'
BLOCK_SHA="f2a9b245cc2e18df62e5b83e79e820056fb2d751923b7bbe842a1a62ccc61048"

# RESCUE-1.1 — the owner scope statement is present verbatim after the title.
if [ "$(sed -n '1p' "$SPEC")" = "$TITLE" ]; then
  ok "RESCUE-1.1 title line stays first"
else
  bad "RESCUE-1.1 title line changed"
fi
if [ -z "$(sed -n '2p' "$SPEC")" ]; then
  ok "RESCUE-1.1 blank line follows the title"
else
  bad "RESCUE-1.1 title is not followed by the expected blank line"
fi
block_sha="$(sed -n '3,17p' "$SPEC" | { shasum -a 256 2>/dev/null || sha256sum; } | awk '{print $1}')"
if [ "$block_sha" = "$BLOCK_SHA" ]; then
  ok "RESCUE-1.1 owner scope statement is verbatim (15 lines, sha256 $block_sha)"
else
  bad "RESCUE-1.1 owner scope statement differs: got $block_sha, want $BLOCK_SHA"
fi
if sed -n '18p' "$SPEC" | grep -q '^\*\*Repo:\*\*'; then
  ok "RESCUE-1.1 metadata still follows the statement"
else
  bad "RESCUE-1.1 metadata is not on line 18 after the statement"
fi
if grep -qF 'Movies/nogenticai/agent/' "$SPEC" && grep -qF 'level 5 (continuously improve based on measurements) by design from day 1.' "$SPEC"; then
  ok "RESCUE-1.1 owner statement markers are present"
else
  bad "RESCUE-1.1 owner statement markers are missing"
fi

# RESCUE-1.2 — the spec digest pin equals sha256(docs/SPEC_V2.md).
digest="$(sha_file "$SPEC")"
pin="$(sed -nE 's/.*pub const SPEC_V2_SHA256: &str = "([0-9a-f]+)".*/\1/p' crates/actions/src/proof/programme.rs | head -1)"
if [ -n "$pin" ] && [ "$digest" = "$pin" ]; then
  ok "RESCUE-1.2 SPEC_V2_SHA256 matches sha256(docs/SPEC_V2.md) ($digest)"
else
  bad "RESCUE-1.2 spec digest pin $pin does not match $digest"
fi
if bash scripts/ci/tests/bpmn_model_language.sh >/dev/null 2>&1; then
  ok "RESCUE-1.2 the spec digest-pin check passes"
else
  bad "RESCUE-1.2 scripts/ci/tests/bpmn_model_language.sh failed"
fi

# RESCUE-2.1 — the four GEMBA-WALK planning documents exist verbatim.
while IFS='|' read -r path want; do
  if [ ! -f "$path" ]; then
    bad "RESCUE-2.1 $path is missing"
    continue
  fi
  got="$(sha_file "$path")"
  if [ "$got" = "$want" ]; then
    ok "RESCUE-2.1 $path preserved verbatim ($got)"
  else
    bad "RESCUE-2.1 $path differs: got $got, want $want"
  fi
done <<'EOF'
docs/plans/inception/GEMBA-WALK/bevy-demo-pr-plan.md|e637e90a8a831f9e025e5d23c0315da7ed768ebb90bb3e570f39d38e384d4b93
docs/plans/inception/GEMBA-WALK/bevy-next-session-plan.md|3d51abb104b6725cc5bc981e9681656bd4c7d0e4ef673ed90d8b23bb9f23391e
docs/plans/inception/GEMBA-WALK/bevy-visual-and-interaction-plan.md|acecb32abdbe05781612948fa8ca4ce0658e3dbae08a3eef9105d00618acc912
docs/plans/inception/GEMBA-WALK/bevy-native-sync-decisions-plan.md|07ba5f1e5d45388834cf13e9741e8b041cc7c27e38abd1cbf5e8916f6c1722e8
EOF

# RESCUE-3.1 — the evidence page needs no rescue and is untouched.
EVIDENCE="docs/design/docs/evidence/2026-11-28-p31-yield.html"
EXPECTED_EVIDENCE="f48ff0f8bb94eb61a588f386a2c8acb59bd99892c8f3df79dba144e501bbeeab"
if git rev-parse --verify --quiet origin/main >/dev/null 2>&1; then
  head_blob="$(git rev-parse "HEAD:$EVIDENCE" 2>/dev/null || true)"
  main_blob="$(git rev-parse "origin/main:$EVIDENCE" 2>/dev/null || true)"
  if [ -n "$head_blob" ] && [ "$head_blob" = "$main_blob" ]; then
    ok "RESCUE-3.1 $EVIDENCE blob equals origin/main ($head_blob)"
  else
    bad "RESCUE-3.1 $EVIDENCE blob differs from origin/main (head=$head_blob main=$main_blob)"
  fi
else
  if [ -f "$EVIDENCE" ] && [ "$(sha_file "$EVIDENCE")" = "$EXPECTED_EVIDENCE" ]; then
    ok "RESCUE-3.1 $EVIDENCE is byte-identical to the recorded origin/main sha256"
  else
    bad "RESCUE-3.1 $EVIDENCE is missing or differs from $EXPECTED_EVIDENCE"
  fi
fi
if [ -f "$EVIDENCE" ]; then
  work_sha="$(sha_file "$EVIDENCE")"
  if [ "$work_sha" = "$EXPECTED_EVIDENCE" ]; then
    ok "RESCUE-3.1 $EVIDENCE working copy is unchanged ($work_sha)"
  else
    bad "RESCUE-3.1 $EVIDENCE working copy differs: $work_sha"
  fi
fi

if [ "$fail" -ne 0 ]; then
  echo "rescue_checkout_edits: FAILED"
  exit 1
fi
echo "rescue_checkout_edits: ok (RESCUE-1.1, RESCUE-1.2, RESCUE-2.1, RESCUE-3.1)"
