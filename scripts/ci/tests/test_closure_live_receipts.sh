#!/usr/bin/env bash
# The closure reopen-debt live receipts are in the tree and name the executed evidence (#2237).
#
# One check per scenario id the issue carries: the receipt file exists and holds the marker the
# scenario's Verify command produced. This is the binding that keeps a clean closure review from
# outliving its proof.
#
# A receipt line is evidence only when it records an exercised outcome: `scripts/ci/receipt_status.py`
# refuses a line that records GATED/NOT-RUN/UNPROVEN/NEEDS-LIVE. The earlier grep accepted the P8
# GATED row ("REL.5, REL.6: GATED") as `ok: REL.5`; that is now a failure. A later measured row
# for the same id (the 2026-12-15 strata re-measurement) supersedes an earlier GATED row.
# A GATED row passes only through `docs/evidence/gated-receipt-waivers.json`, and only when the
# waiver's issue is OPEN in the snapshot's embedded issue_registry (`docs/design/data/programme.json`);
# closed or unknown issues fail closed, and an unwaived GATED row still fails.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
fail() { printf 'FAIL: %s\n' "$*" >&2; exit 1; }
ok() { printf 'ok: %s\n' "$*"; }
need_file() { [ -s "$ROOT/$1" ] || fail "missing receipt $1"; }
# need_grep FILE MARKER — the marker is present on a line that does not record a blocked status.
need_grep() {
  [ -s "$ROOT/$1" ] || fail "missing receipt $1"
  local out rc=0
  out="$(python3 -I "$ROOT/scripts/ci/receipt_status.py" --receipt "$ROOT/$1" --marker "$2" 2>&1)" || rc=$?
  [ "$rc" -eq 0 ] || fail "$1 lacks an exercised $2 ($out)"
}
# need_exercised FILE ID — the receipt records ID as exercised, or as GATED waived to an OPEN
# issue in the offline issue registry (closed/unknown/unwaived GATED fails).
need_exercised() {
  [ -s "$ROOT/$1" ] || fail "missing receipt $1"
  local out rc=0
  out="$(python3 -I "$ROOT/scripts/ci/receipt_status.py" --receipt "$ROOT/$1" --id "$2" 2>&1)" || rc=$?
  [ "$rc" -eq 0 ] || fail "$1 does not prove $2: $out"
}

# @verify=RESL.1 — the superseded T19 approval read-back is recorded.
need_grep docs/evidence/receipts/2237/RESL.md 't19_live_gate_web'
ok "RESL.1"
# @verify=RESL.2 — the homepage mirror is not owed (redirect recorded).
need_grep docs/evidence/receipts/2237/RESL.md 'NOT OWED'
ok "RESL.2"
# @verify=RESL.3 — the S07 artefact standard re-run is recorded.
need_grep docs/evidence/receipts/2237/RESL.md 'S07'
ok "RESL.3"
# @verify=RESL.4 — native acceptance, health/auth, andon and coexistence receipts.
need_grep docs/evidence/receipts/2237/RESL.md '01a277f9-1b6a-7260-8cce-def0592d8cc5'
need_grep docs/evidence/receipts/2237/RESL.md 'PASS — contexts, probes all proved'
ok "RESL.4"
# @verify=RESL.5 — the two licence-gated live legs are recorded.
need_file docs/evidence/receipts/2237/S21-live-legs.md
need_grep docs/evidence/receipts/2237/S21-live-legs.md '2 passed; 0 failed'
ok "RESL.5"
# @verify=RESL.6 — the T12 P7/budget/benefit prerequisites are recorded.
need_exercised docs/evidence/receipts/2237/RESL.md 'RESL.6'
ok "RESL.6"
# @verify=RESL.7 — the T7a cluster proof's andon lifecycle is recorded.
need_grep docs/evidence/receipts/2237/RESL.md 'mitigated'
need_grep docs/evidence/receipts/2237/RESL.md '01a27804-5490-738e-8cc9-889f63f47609'
ok "RESL.7"
# @verify=REL.1 — the V4 release receipt validates at the deployed revision.
python3 -I "$ROOT/scripts/release-receipt.py" check \
  --receipt "$ROOT/docs/evidence/v4-release-receipt.json" >/dev/null
ok "REL.1"
# @verify=REL.3 — both licence-gated legs are recorded for the claim.
need_file docs/evidence/rel3-model-leg.json
need_file docs/evidence/rel3-router-laya-leg.json
ok "REL.3"
# @verify=REL.5 — programme acceptance's recorded run is carried by the receipt.
need_exercised docs/evidence/receipts/2237/RESL.md 'REL.5'
ok "REL.5"
# @verify=REL.6 — S09 acceptance's prerequisite is carried by the receipt.
need_exercised docs/evidence/receipts/2237/RESL.md 'REL.6'
ok "REL.6"
# @verify=REL.7 — the ops live proof ran on the carrying deployment.
need_exercised docs/evidence/receipts/2237/RESL.md 'REL.7'
ok "REL.7"
# @verify=REL.8 — the rollback drill receipt is in the tree and timed.
need_file docs/evidence/S14-rollback-2026-11-27.md
grep -qE '^minutes: ([0-9]|1[0-5])$' "$ROOT/docs/evidence/S14-rollback-2026-11-27.md" \
  || fail "rollback receipt has no minutes within 15"
ok "REL.8"
# @verify=UI.16 — the load receipt's fixture prerequisite is recorded.
need_exercised docs/evidence/receipts/2237/RESL.md 'UI.16'
ok "UI.16"
# @verify=SEED.3 — the live laya call receipt is recorded.
need_file docs/evidence/receipts/2237/S21-live-legs.md
need_grep docs/evidence/receipts/2237/S21-live-legs.md '0.8159'
ok "SEED.3"
# the live strata pinned-version leg is measured and recorded.
need_exercised docs/evidence/receipts/2237/RESL.md 'STRATA.1'
ok "STRATA.1"
# the live strata two-card dedupe leg is measured and recorded.
need_exercised docs/evidence/receipts/2237/RESL.md 'STRATA.2'
ok "STRATA.2"
# the documents.ingest live leg is measured and recorded.
need_exercised docs/evidence/receipts/2237/RESL.md 'STRATA.5'
ok "STRATA.5"
# the deployed-registry live leg is measured and recorded.
need_exercised docs/evidence/receipts/2237/RESL.md 'STRATA.6'
ok "STRATA.6"
printf 'closure live receipts: pass\n'
