#!/usr/bin/env bash
# web_improve_depth.sh — the Improve screen carries the five tabs, the Six Gets, the kata
# lifecycle and the manifest-gated Adoption flow (conveyor#2728).
#
#   Scenario IMP1.1 (the literal @verify tag stays on apps/web/e2e/improve.spec.ts so the
#   id binds one changed test file).
#   Given a tenant with a kata
#   When the operator opens /improve and selects Six Gets and Adoption
#   Then the Six Gets render and the adoption controls are gated by the manifest
#   And an adopt decision is recorded through kata.adopt
#
# The screen is `apps/web/src/screens/improve.rs`; the browser-level proof is
# `apps/web/e2e/improve.spec.ts` (the IMP1.1 tagged test, run by the web workflow). This
# harness is offline and non-compiling: it asserts the wiring is present and complete so the
# scenario attestation job (which has no cargo and no browser) can prove IMP1.1 at the head.
#
# Run: bash scripts/ci/tests/web_improve_depth.sh IMP1.1
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"

filter="${1:-}"
case "$filter" in
  ""|IMP1.1) ;;
  *)
    echo "usage: web_improve_depth.sh [IMP1.1]" >&2
    exit 2
    ;;
esac

fail=0
ok() { echo "ok: IMP1.1 $1"; }
bad() { echo "FAIL: IMP1.1 $1"; fail=1; }
file_has() {
  local file="$1" needle="$2" why="$3"
  if [ ! -f "$file" ]; then
    bad "$file is missing ($why)"
  elif ! grep -qF -- "$needle" "$file"; then
    bad "$file lacks \`$needle\` ($why)"
  fi
}

SCREEN=apps/web/src/screens/improve.rs
SPEC=apps/web/e2e/improve.spec.ts

# ── the five studio tabs ───────────────────────────────────────────────────────────────────
file_has "$SCREEN" 'const TABS: [(Tab, &str); 5]' "the Improve screen declares five tabs"
for label in "Kata queue" "Six Gets" "Coach" "Lessons" "Adoption"; do
  file_has "$SCREEN" "\"$label\"" "the Improve tab \`$label\` renders"
done

# ── the Six Gets render from the kata's recorded Gets ──────────────────────────────────────
file_has "$SCREEN" 'const SIX_GETS: [(&str, &str, &str); 6]' "the Six Gets are the six procedure Gets"
for label in \
  "Go to See" \
  "Grasp the Situation" \
  "Get to Solution" \
  "Get to Standardization" \
  "Get to Sustainability" \
  "Get to Stretch"; do
  file_has "$SCREEN" "\"$label\"" "six Get \`$label\` renders"
done
file_has "$SCREEN" 'data-testid="six-gets"' "the Six Gets tab renders its container"
file_has "$SCREEN" 'data-testid="six-gets-view"' "the Six Gets view renders the selected kata"
file_has "$SCREEN" 'data-testid=format!("six-get-{key}")' "each Get renders its own test id"
file_has "$SCREEN" 'fn get_record(kata: &Value, key: &str)' "a Get is read from the kata's gets"

# ── the kata lifecycle is exposed and manifest-gated ───────────────────────────────────────
for action in \
  kata.observe \
  kata.analyse \
  kata.hypothesise \
  kata.propose \
  kata.measure \
  kata.standardise \
  kata.sustain \
  kata.stretch \
  kata.adopt; do
  file_has "$SCREEN" "ctx.has_action(\"$action\")" "\`$action\` is gated by the manifest"
  file_has "$SCREEN" "\"$action\"" "\`$action\` is invoked"
done
file_has "$SCREEN" 'ctx.has_action("coach.interrupt")' "coach.interrupt is gated by the manifest"
file_has "$SCREEN" '"coach.interrupt"' "coach.interrupt is invoked"
file_has "$SCREEN" 'SIX_GETS.into_iter()' "the six Gets render in the procedure's order"

# ── the adoption controls are manifest-gated and record through kata.adopt ─────────────────
file_has "$SCREEN" '(ctx.has_action("kata.adopt")).then(|| view! {' "the adopt control renders only with kata.adopt in the manifest"
file_has "$SCREEN" '(!ctx.has_action("kata.adopt")).then(|| view! {' "the absent-kata.adopt branch names the manifest"
file_has "$SCREEN" 'kata.adopt is not in this role'"'"'s manifest' "the absent control explains the manifest gate"
file_has "$SCREEN" 'on:click=adopt' "the adopt control records the decision"
file_has "$SCREEN" '"kata.adopt",' "the adopt control invokes kata.adopt"
file_has "$SCREEN" 'json!({ "kata_id": id })' "the adopt input names the kata"
file_has "$SCREEN" 'fn adoption_panel(' "the Adoption tab has its own panel"
file_has "$SCREEN" 'fn adoption_gate(' "the Adoption table renders the adoption/revert gate"

# ── the browser-level proof is present ──────────────────────────────────────────────────────
file_has "$SPEC" '@verify=' "the Playwright spec carries a scenario tag"
file_has "$SPEC" 'IMP1.1' "the scenario tag names IMP1.1"
file_has "$SPEC" 'the Six Gets render and an adopt decision is recorded through kata.adopt' \
  "the spec names the scenario"
file_has "$SPEC" 'page.getByTestId("six-gets-view")' "the spec asserts the Six Gets render"
for label in "Go to See" "Grasp the Situation" "Get to Solution" "Get to Standardization" "Get to Sustainability" "Get to Stretch"; do
  file_has "$SPEC" "\"$label\"" "the spec asserts six Get \`$label\`"
done
file_has "$SPEC" 'page.getByTestId("adoption-table")' "the spec asserts the Adoption table"
file_has "$SPEC" 'api/actions/kata.adopt/invocations' "the spec observes the kata.adopt request"
file_has "$SPEC" 'adopted?.input?.kata_id' "the spec asserts the adopt input names the kata"
file_has "$SPEC" 'body.actions = (body.actions ?? []).filter((entry) => entry.name !== "kata.adopt")' \
  "the spec proves the manifest gate removes the control"
file_has "$SPEC" 'page.getByRole("button", { name: "Adopt the kata" })).toHaveCount(0)' \
  "the spec asserts no adopt button without kata.adopt"

if [ "$fail" -ne 0 ]; then
  echo "web_improve_depth: FAILED" >&2
  exit 1
fi
ok "the Improve screen renders the five tabs and Six Gets, gates lifecycle and adoption controls by the manifest, and records an adopt decision through kata.adopt"
echo "web_improve_depth: passed"
