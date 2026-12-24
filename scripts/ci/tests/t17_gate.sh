#!/usr/bin/env bash
# T17's one reproducing gate command (#2592 / T17 closure item 1).
#
# @verify=T17.GATE.1 — one command runs the five T17 clauses and names the tests that prove them.
# @verify=T17.LEDGER.1 — the authored T17 review and the published closure review agree on the
# remaining open item, and the carrier ledger's check passes.
#
# The gate is the offline half: it asserts the five clause test targets exist in the tree, that
# the evidence document carries a `## Gate` section naming this script, and that the publish-time
# dependency check exists. The web e2e clause runs in `web.yml`; the test binaries run in
# `ci-public`; this command reproduces the clause map and fails if a target disappears.
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"
# #3332: exempt the automated issue-registry refresh PR (head ref automation/issue-registry-*)
# from the carrier-ledger check; the refreshed registry snapshot is not closure evidence.
if bash scripts/ci/registry-pr-exempt.sh; then
  echo "t17_gate: exempt automation/issue-registry-* registry refresh PR (#3332)"
  exit 0
fi

fail() { printf 'FAIL: %s\n' "$*" >&2; exit 1; }
ok() { printf 'ok: %s\n' "$*"; }

EV="docs/plans/T17/evidence.md"
[ -f "$EV" ] || fail "missing $EV"
gate="$(awk '/^## Gate$/{f=1;next} f&&/^## /{exit} f' "$EV")"
[ -n "$gate" ] || fail "$EV has no '## Gate' section"
printf '%s\n' "$gate" | grep -Fq 'bash scripts/ci/tests/t17_gate.sh' \
  || fail "T17 Gate does not name this reproducing command"
ok "T17 Gate section names one command"

have() { grep -Fq -- "$2" "$1" || fail "missing $2 in $1"; }

# Clause 1 — briefing and drafting
have crates/actions/tests/authoring.rs 'a_chat_brief_drafts_the_org_and_job_catalogue'
have crates/actions/tests/authoring.rs 'documents_yield_linked_procedure_and_policy_drafts'
have crates/actions/tests/authoring.rs 'a_draft_that_references_an_unpublished_asset_is_refused'
ok "clause 1 (brief + drafts) targets exist"

# Clause 2 — reviewed catalogue publishes with its decisions
have crates/actions/tests/authoring.rs 'a_reviewed_catalogue_publishes_with_its_decisions'
[ -f crates/actions/tests/authoring_standard.rs ] || fail "missing authoring_standard.rs"
[ -f apps/web/e2e/authoring.spec.ts ] || fail "missing apps/web/e2e/authoring.spec.ts"
ok "clause 2 (reviewed catalogue) targets exist"

# Clause 3 — no asset publishes itself
have crates/actions/tests/asset_review.rs 'the_authoring_job_cannot_publish_its_own_asset'
have crates/actions/tests/asset_review.rs 'a_non_human_decision_cannot_complete_an_asset_gate'
ok "clause 3 (no self-publish) targets exist"

# Clause 4 — no asset widens a tool grant
have crates/actions/tests/asset_review.rs 'an_asset_never_widens_a_tool_grant'
ok "clause 4 (no grant widening) target exists"

# Clause 5 — publish-time dependency check
have crates/store/src/authoring.rs 'ensure_dependencies_published'
have scripts/check-claims.py '--publish-order'
ok "clause 5 (publish-time dependency check) code exists"

# The authored review and the published closure review are clean (the tranche-5 authorisation is
# recorded live, #2237): every delivered item is an evidence line, not an open item.
authored="$(awk '/^## Open items/{f=1;next} f&&/^## /{exit} f' docs/evidence/standards-authoring/closure-review/T17.md)"
published="$(awk '/^## Open items/{f=1;next} f&&/^## /{exit} f' docs/plans/T17/closure-review.md)"
printf '%s\n' "$authored" | grep -qiE '^None[.]?$' \
  || fail "the authored T17 review must read Open items: None."
[ "$(printf '%s\n' "$authored" | grep -cE '^[0-9]+\.')" -eq 0 ] \
  || fail "the authored T17 review still lists a numbered open item"
printf '%s\n' "$published" | grep -qiE '^None[.]?$' \
  || fail "the published T17 closure review must read Open items: None."
[ "$(printf '%s\n' "$published" | grep -cE '^- ')" -eq 0 ] \
  || fail "the published T17 closure review still lists an open bullet"
python3 -I scripts/closure-open-items.py --check --seed docs/evidence/closure-open-items.json >/dev/null \
  || fail "the carrier ledger check failed"
echo "ok: T17.LEDGER.1 T17 authored review, published review and carrier ledger agree"
ok "T17 authored review, published review and carrier ledger agree"

echo "ok: T17.GATE.1 the five T17 clauses and the one reproducing command exist"
echo "t17 gate: pass (five clauses; tests run in ci-public and web.yml)"
