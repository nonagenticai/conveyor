#!/usr/bin/env bash
# Fixture for scripts/ci/pmo-review.py (#1944): the render lists exactly the due cohort and none of
# the rows due later or closed; a later apply updates the one card instead of opening another; and
# the only GitHub surface is the card. No network, no database. Case 6 (#1986) covers the renewal
# act's other homes: the pmo-lead procedure and the unchanged ratchet backstop. Case 7 (#2029)
# covers the stale-claim section and the --gate exit codes.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
count() { grep -c "$1" "$GH_LOG" 2>/dev/null || true; }

TMP="$(mktemp -d "${TMPDIR:-/tmp}/pmo-review.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT
mkdir -p "$TMP/data" "$TMP/bin"

# Due by 2026-12-16 from 2026-12-09: S01-ISSUE (overdue), S02-ISSUE, R-DUE. Not due: S03-ISSUE
# (2027), S04-ISSUE (closed), R-LATER (2026-12-30).
cat > "$TMP/data/msp.json" <<'EOF'
{
  "generated_at": "2026-12-08T20:55:00Z",
  "register_items": [
    {"id": "i1", "kind": "issue", "status": "open", "code": "S01-ISSUE", "title": "due now", "review_at": "2026-12-08"},
    {"id": "i2", "kind": "issue", "status": "open", "code": "S02-ISSUE", "title": "due in three", "review_at": "2026-12-12"},
    {"id": "i3", "kind": "issue", "status": "open", "code": "S03-ISSUE", "title": "later", "review_at": "2027-01-31"},
    {"id": "i4", "kind": "issue", "status": "closed", "code": "S04-ISSUE", "title": "closed but overdue", "review_at": "2026-01-01"},
    {"id": "r1", "kind": "risk", "status": "mitigating", "code": "R-DUE", "title": "risk due", "review_at": "2026-12-10"},
    {"id": "r2", "kind": "risk", "status": "accepted", "code": "R-LATER", "title": "risk later", "review_at": "2026-12-30"}
  ]
}
EOF

# A `gh` stub: records every call, captures the card's title/body, and serves a controllable
# open-card list. Any call beyond issue list/create/edit fails the run.
cat > "$TMP/bin/gh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
printf '%s\n' "$*" >> "$GH_LOG"
args=("$@")
body=""; title=""
for ((i = 0; i < ${#args[@]}; i++)); do
  case "${args[$i]}" in
    --body-file) body="${args[$((i + 1))]}" ;;
    --title) title="${args[$((i + 1))]}" ;;
  esac
done
[ -n "$body" ] && cp "$body" "$GH_BODY"
if [ -n "$title" ]; then printf '%s' "$title" > "$GH_TITLE"; fi
case "${args[0]:-} ${args[1]:-}" in
  "issue list") if [ -s "$CARD_STATE" ]; then cat "$CARD_STATE"; else echo '[]'; fi ;;
  "issue create") echo "https://example.invalid/issues/1" ;;
  "issue edit") : ;;
  *) echo "gh stub: unexpected call: ${args[*]}" >&2; exit 9 ;;
esac
EOF
chmod +x "$TMP/bin/gh"

export PATH="$TMP/bin:$PATH"
export GH_LOG="$TMP/gh.log" GH_BODY="$TMP/body.md" GH_TITLE="$TMP/title.txt" CARD_STATE="$TMP/card.json"
: > "$GH_LOG"; : > "$CARD_STATE"

# Case 1 — render-only: exactly the due cohort, and no gh call at all.
# @verify=PMOREVIEW.1
python3 -I scripts/ci/pmo-review.py --data "$TMP/data" --today 2026-12-09 --horizon-days 7 > "$TMP/render.md"
for ref in S01-ISSUE S02-ISSUE R-DUE; do
  if grep -q "$ref" "$TMP/render.md"; then ok "render lists $ref"; else bad "render omits $ref"; fi
done
for ref in S03-ISSUE S04-ISSUE R-LATER; do
  if grep -q "$ref" "$TMP/render.md"; then bad "render lists non-due $ref"; else ok "render omits non-due $ref"; fi
done
if grep -q "PMO register review — rows due by 2026-12-16" "$TMP/render.md"; then
  ok "render names the horizon end"
else
  bad "render does not name the horizon end"
fi
# The renewal act (#1986): the render names the exact command, its look-ahead and its evidence
# path beside the due cohort; it is text only (the no-gh and call-surface cases prove read-only).
# @verify=SCHED.1
if grep -qF 'scripts/complete-risk-register.py --renew --apply' "$TMP/render.md" \
  && grep -qF -- '--lookahead-days' "$TMP/render.md" \
  && grep -qF 'docs/evidence/register/<date>/risk-renewal.jsonl' "$TMP/render.md"; then
  ok "render names the renewal act, its look-ahead and its evidence path"
else
  bad "render does not name the renewal act beside the due cohort"
fi
if [ -s "$GH_LOG" ]; then bad "render-only called gh: $(tr '\n' ';' < "$GH_LOG")"; else ok "render-only made no gh call"; fi

# Case 2 — no card yet: one read, one create, no edit; the body carries the due cohort.
# @verify=PMOREVIEW.2
rm -f "$GH_BODY" "$GH_TITLE"; : > "$GH_LOG"
python3 -I scripts/ci/pmo-review.py --data "$TMP/data" --today 2026-12-09 --horizon-days 7 --repo fixture/repo --apply >/dev/null
[ "$(count '^issue list')" = 1 ] && ok "one card read" || bad "expected one issue list: $(tr '\n' ';' < "$GH_LOG")"
[ "$(count '^issue create')" = 1 ] && ok "one card created" || bad "expected one issue create"
[ "$(count '^issue edit')" = 0 ] && ok "no edit on a first run" || bad "edited on a first run"
if grep -q "S01-ISSUE" "$GH_BODY" && grep -q "R-DUE" "$GH_BODY"; then
  ok "card body carries the due cohort"
else
  bad "card body omits due rows"
fi
if grep -qF 'scripts/complete-risk-register.py --renew --apply' "$GH_BODY" \
  && grep -qF 'docs/evidence/register/<date>/risk-renewal.jsonl' "$GH_BODY"; then
  ok "the created card names the renewal act"
else
  bad "the created card omits the renewal act"
fi
[ "$(cat "$GH_TITLE")" = "PMO register review — due by 2026-12-16" ] \
  && ok "card title names the horizon end" || bad "card title: $(cat "$GH_TITLE")"

# Case 3 — a card exists: one read, one edit of that card, no second create.
printf '%s\n' '[{"number": 7, "title": "PMO register review — due by 2026-12-16"}]' > "$CARD_STATE"
: > "$GH_LOG"
python3 -I scripts/ci/pmo-review.py --data "$TMP/data" --today 2026-12-09 --horizon-days 7 --repo fixture/repo --apply >/dev/null
[ "$(count '^issue edit 7 ')" = 1 ] && ok "the one card is edited in place" || bad "expected one edit of #7: $(tr '\n' ';' < "$GH_LOG")"
[ "$(count '^issue create')" = 0 ] && ok "no second card" || bad "a second card was opened"

# Case 4 — the call surface and the source: the card is the only write, and the script carries no
# @verify=PMOREVIEW.3
# other network or database path.
total=$(grep -c '' "$GH_LOG" 2>/dev/null || true)
allowed=$(grep -Ec '^issue (list|create|edit)( |$)' "$GH_LOG" 2>/dev/null || true)
[ "$total" = "$allowed" ] && ok "every gh call is a card read or card write" \
  || bad "unexpected gh call: $(tr '\n' ';' < "$GH_LOG")"
if grep -Eq 'urllib|requests|psql|DATABASE_URL|/api/actions|curl ' scripts/ci/pmo-review.py; then
  bad "the script carries a non-card network/database path"
else
  ok "the script carries no non-card network/database path"
fi

# Case 5 — the workflow the first live run uses (#1944 P4): a daily schedule and a dispatch, the
# apply against the published pack, and the card as its only write. The live half (the first
# fired run's card) is recorded on the issue after the merge.
# @verify=PMOREVIEW.4
WF=.github/workflows/pmo-review.yml
if [ -f "$WF" ] && grep -q 'cron: "30 5 \* \* \*"' "$WF" && grep -q "workflow_dispatch:" "$WF"; then
  ok "the review is scheduled daily and dispatchable"
else
  bad "the workflow lacks its schedule or dispatch"
fi
if grep -q "fetch-design-pack.sh" "$WF" && grep -q "pmo-review.py --data docs/design/data" "$WF" && grep -q -- "--apply" "$WF"; then
  ok "the workflow renders the published pack and applies the card"
else
  bad "the workflow does not render the published pack"
fi
if grep -q "issues: write" "$WF" && ! grep -q "contents: write" "$WF"; then
  ok "the only write permission is the card"
else
  bad "the workflow's permissions are not the card's alone"
fi
# #2029: the job measures a fresh claims-only snapshot first and gates the card on it.
if grep -qF 'control_snapshot.py --claims-only' "$WF" \
  && grep -qF -- '--control "$RUNNER_TEMP/control.json"' "$WF" \
  && grep -qF -- '--gate' "$WF"; then
  ok "the workflow measures a fresh control snapshot and gates on it"
else
  bad "the workflow does not measure and gate on a fresh control snapshot"
fi
if grep -q "pull-requests: read" "$WF"; then
  ok "the workflow may read the open pull request heads"
else
  bad "the workflow lacks pull-requests: read"
fi

# Case 6 — the renewal act's other homes (#1986): the pmo-lead assurance-calendar procedure names
# the command, the due-cohort card as its trigger and the evidence path; the ratchet backstop stays
# and is executed unchanged (its RISKREV.4 positive control reds an unrenewed cohort).
# @verify=SCHED.2
# @verify=SCHED.3
SKILL=.claude/skills/pmo-lead/SKILL.md
if grep -qF 'scripts/complete-risk-register.py --renew --apply' "$SKILL" \
  && grep -qF 'docs/evidence/register/<date>/risk-renewal.jsonl' "$SKILL" \
  && grep -qF 'due-cohort card' "$SKILL" && grep -qF 'is the trigger' "$SKILL"; then
  ok "Procedure 5 names the renewal command, its evidence path and the card as its trigger"
else
  bad "Procedure 5 does not name the renewal act and its evidence path"
fi
# @verify=SCHED.4
if bash scripts/ci/tests/risk_review_renewal.sh > "$TMP/riskrev.log" 2>&1; then
  ok "the ratchet backstop reds the unrenewed cohort (risk_review_renewal.sh)"
else
  bad "risk_review_renewal.sh failed: $(tail -2 "$TMP/riskrev.log")"
fi

# Case 7 — the stale-claim surface and its gate (#2029): the card names the one proven-stale
# claim and not the fresh or open-PR branches; --gate exits 1 after writing the card; a control
# file older than stale_after_seconds and a missing file both exit 2.
# @verify=WIPSURF.3
NOW="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
cat > "$TMP/control-fresh.json" <<EOF
{
  "schema": "conveyor-control/v1",
  "measured_at": "$NOW",
  "stale_after_seconds": 21600,
  "wip": {
    "claim_branches": 3,
    "stale_claims": {"count": 1, "items": [
      {"issue": 2029, "ref": "issue/2029-stale-claim-surface",
       "last_commit_at": "2026-12-01T00:00:00Z", "age_days": 9}
    ]}
  },
  "claims": {
    "branch_count": 3,
    "branches": [
      {"issue": 2029, "ref": "issue/2029-stale-claim-surface", "head_sha": "aaa"},
      {"issue": 2030, "ref": "issue/2030-fresh-claim", "head_sha": "bbb"},
      {"issue": 2031, "ref": "issue/2031-open-pr", "head_sha": "ccc"}
    ],
    "stale": [
      {"issue": 2029, "ref": "issue/2029-stale-claim-surface",
       "last_commit_at": "2026-12-01T00:00:00Z", "age_days": 9}
    ]
  },
  "errors": []
}
EOF
sed 's/"measured_at": "[^"]*"/"measured_at": "2020-01-01T00:00:00Z"/' \
  "$TMP/control-fresh.json" > "$TMP/control-old.json"

rm -f "$GH_BODY" "$GH_TITLE"; : > "$GH_LOG"; : > "$CARD_STATE"
set +e
python3 -I scripts/ci/pmo-review.py --data "$TMP/data" --today 2026-12-09 --horizon-days 7 \
  --control "$TMP/control-fresh.json" --repo fixture/repo --apply --gate > "$TMP/gate.log" 2>&1
rc=$?
set -e
[ "$rc" = 1 ] && ok "the stale gate exits 1" \
  || bad "the stale gate exited $rc (expected 1): $(cat "$TMP/gate.log")"
if grep -qF '## Stale claims' "$GH_BODY" && grep -qF 'issue/2029-stale-claim-surface' "$GH_BODY"; then
  ok "the card carries a Stale claims section naming the stale claim"
else
  bad "the card omits the Stale claims section or the stale claim"
fi
for ref in issue/2030-fresh-claim issue/2031-open-pr; do
  if grep -qF "$ref" "$GH_BODY"; then
    bad "the card names non-stale $ref"
  else
    ok "the card omits non-stale $ref"
  fi
done
[ "$(count '^issue create')" = 1 ] && ok "the card was written before the gate exited" \
  || bad "the gate exited before the card was written: $(tr '\n' ';' < "$GH_LOG")"

set +e
python3 -I scripts/ci/pmo-review.py --data "$TMP/data" --today 2026-12-09 --horizon-days 7 \
  --control "$TMP/control-old.json" --repo fixture/repo --apply --gate > "$TMP/old.log" 2>&1
rc_old=$?
python3 -I scripts/ci/pmo-review.py --data "$TMP/data" --today 2026-12-09 --horizon-days 7 \
  --control "$TMP/absent.json" --repo fixture/repo --apply --gate > "$TMP/absent.log" 2>&1
rc_absent=$?
set -e
[ "$rc_old" = 2 ] && ok "a control file older than stale_after_seconds exits 2" \
  || bad "an old control file exited $rc_old (expected 2): $(cat "$TMP/old.log")"
[ "$rc_absent" = 2 ] && ok "a missing control file exits 2" \
  || bad "a missing control file exited $rc_absent (expected 2): $(cat "$TMP/absent.log")"

# Case 8 — conveyor#2961 (RUP-SHORTCUT.1, RUP-SHORTCUT.7): the named acceptance artifacts exist,
# both cited self-tests pass, the one CI command list invokes them, and CI calls that list.
for artifact in \
  scripts/ci/tests/no_timers_gate.sh \
  crates/domain/tests/inference_report.rs \
  crates/api/tests/meetings_authoring.rs \
  crates/store/tests/inference_.rs; do
  if [ -e "$artifact" ]; then ok "artifact present: $artifact"; else bad "missing artifact: $artifact"; fi
done
if bash scripts/ci/tests/no_timers_gate.sh > "$TMP/no-timers.log" 2>&1; then
  ok "no_timers_gate.sh exits 0"
  if grep -Fq 'scanned set' "$TMP/no-timers.log" && grep -Fq 'crates/*/src' "$TMP/no-timers.log"; then
    ok "no_timers_gate.sh records the scanned set"
  else
    bad "no_timers_gate.sh does not record the scanned set: $(tail -2 "$TMP/no-timers.log")"
  fi
else
  bad "no_timers_gate.sh failed: $(tail -2 "$TMP/no-timers.log")"
fi
if grep -Fq 'no_timers_scan' scripts/ci/tests/gate_text.sh \
  && grep -Fq 'scripts/ci/tests/no_timers_gate.sh' scripts/ci/tests/gate_text.sh; then
  ok "gate_text.sh shares the no-timers scan from no_timers_gate.sh"
else
  bad "gate_text.sh does not share the no-timers scan from no_timers_gate.sh"
fi
if grep -Fq 'an_unknown_bucket_is_separate_in_every_aggregate' crates/domain/tests/inference_report.rs \
  && grep -Fq '@verify=RESC.2' crates/domain/tests/inference_report.rs; then
  ok "the domain inference report test is present and tagged RESC.2"
else
  bad "the domain inference report test is absent or untagged"
fi
for selftest in "scripts/ci/pmo-review.py --self-test" "scripts/programme-record.py --self-test"; do
  if python3 -I $selftest > "$TMP/selftest.log" 2>&1; then
    ok "self-test passes: $selftest"
  else
    bad "self-test failed: $selftest: $(tail -2 "$TMP/selftest.log")"
  fi
  if grep -Fq "python3 -I $selftest" scripts/ci/design-pack.sh; then
    ok "design-pack lists: $selftest"
  else
    bad "design-pack omits: $selftest"
  fi
done
ci_yaml="$(grep -v '^[[:space:]]*#' .github/workflows/ci-public.yml || true)"
case "$ci_yaml" in
  *"scripts/ci/design-pack.sh --data"*) ok "ci-public runs the design-pack data list" ;;
  *) bad "ci-public does not run the design-pack data list" ;;
esac

echo
if [ "$fail" = 0 ]; then echo "pmo_review_card: all checks passed"; else echo "pmo_review_card: FAILED"; fi
exit "$fail"
