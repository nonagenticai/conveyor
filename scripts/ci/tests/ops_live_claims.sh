#!/usr/bin/env bash
# ops_live_claims.sh — the T9 live-claim surface of scripts/ops-live-proof.sh.
#
#   bash scripts/ci/tests/ops_live_claims.sh
#
# Offline only: it parses the script, exercises every `--claim <mode> --plan` path with the SSH
# environment unset, and asserts the plan names the calls the acceptance criteria promise. A plan
# invokes nothing and writes no receipt, so CI can run this without the estate.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

script=scripts/ops-live-proof.sh

# @verify=ART.13
# @verify=ART.14
# @verify=ART.17

bash -n "$script"

fail() {
  printf 'FAILED: %s\n' "$*" >&2
  exit 1
}

expect() {
  local output="$1" needle="$2" mode="$3"
  grep -qF -- "$needle" <<<"$output" || fail "$mode plan does not name: $needle"
}

# The @verify tags each live claim carries, and ART.15's carrier in the closure-items test.
for id in ART.13 ART.14 ART.17; do
  grep -qF "@verify=$id" "$script" || [ "$id" = ART.15 ] || fail "$script carries no @verify=$id"
done

receipts=$(mktemp -d)
trap 'rm -rf "$receipts"' EXIT

plan() {
  env -u CONVEYOR_SSH_KEY -u CONVEYOR_HOST -u OPS_CLAIM_APPROVAL_ID \
    RECEIPT_DIR="$receipts" bash "$script" --claim "$1" --plan
}

reads=$(plan architecture-reads)
expect "$reads" "architecture.profile_get" architecture-reads
expect "$reads" "architecture.skills_list" architecture-reads
expect "$reads" "architecture.maturity_list" architecture-reads
expect "$reads" "/design/data/snapshot.js" architecture-reads

advance=$(plan phase-advance)
expect "$advance" "current phase < h" phase-advance
expect "$advance" "architecture.phases_advance" phase-advance
expect "$advance" "approvals.request" phase-advance
expect "$advance" "wbs.list" phase-advance

# The create-and-prove path: with OPS_CLAIM_CREATE_PROJECT=1 the plan prints the whole chain and
# invokes nothing. The project is created, the two documents composed, the three preliminary
# artefacts created and approved, preliminary advanced, then the projects.close gate requested.
create=$(env -u CONVEYOR_SSH_KEY -u CONVEYOR_HOST -u OPS_CLAIM_APPROVAL_ID \
  OPS_CLAIM_CREATE_PROJECT=1 RECEIPT_DIR="$receipts" bash "$script" --claim phase-advance --plan)
expect "$create" "projects.create" phase-advance-create
expect "$create" "architecture.profile_get" phase-advance-create
expect "$create" "documents.compose" phase-advance-create
expect "$create" "architecture.artifacts_create" phase-advance-create
expect "$create" "architecture.artifacts_approve" phase-advance-create
expect "$create" "--if-match 1" phase-advance-create
expect "$create" "architecture.phases_advance" phase-advance-create
expect "$create" "closed_phase == preliminary" phase-advance-create
expect "$create" "approvals.request" phase-advance-create
expect "$create" "projects.close" phase-advance-create
expect "$create" "projects.archive" phase-advance-create
expect "$create" "awaiting-approval" phase-advance-create

pf1=$(plan pf1)
expect "$pf1" "architecture.artifacts_supersede" pf1
expect "$pf1" "architecture.artifacts_update" pf1
expect "$pf1" "architecture.board_decide" pf1
expect "$pf1" "document_id" pf1

duplicate=$(plan duplicate-group)
expect "$duplicate" "01a1f2ca-fdf6-7698-b685-e1e94dd454be" duplicate-group
expect "$duplicate" "architecture.assessments_remove" duplicate-group
expect "$duplicate" "architecture.maturity_list" duplicate-group

# A plan invokes nothing and writes no receipt.
[ -z "$(ls -A "$receipts")" ] || fail "a --plan run wrote a receipt: $(ls -A "$receipts")"

# The existing mode surface is preserved: an unknown mode refuses, and an existing mode still
# demands the operator transport (the check moved out of load time so --plan can run offline).
if env -u CONVEYOR_SSH_KEY -u CONVEYOR_HOST bash "$script" --claim no-such-claim --plan >/dev/null 2>&1; then
  fail "an unknown claim mode was accepted"
fi
if env -u CONVEYOR_SSH_KEY -u CONVEYOR_HOST bash "$script" inject >/dev/null 2>&1; then
  fail "inject ran without CONVEYOR_SSH_KEY / CONVEYOR_HOST"
fi

printf 'OK: the four T9 live claims plan offline and the existing modes are preserved\n'
