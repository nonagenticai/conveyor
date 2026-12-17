#!/usr/bin/env bash
# signup_rollup.sh — acceptance checks for the signup / Telegram / provisioning slice (#2987).
#
# Usage: bash scripts/ci/tests/signup_rollup.sh RUP-SIGNUP.<n>   (or no id to run all)
# Each id prints PASS/FAIL and the script exits non-zero if any requested check fails.
#
# The checks are offline and non-compiling (house rule: the Rust compile/test verdict is
# preflight/CI). They prove the slice's files, routes, guards, token-once provisioning and
# reject path are present and wired; the live Telegram round-trip evidence is recorded in the
# delivery issue's Definition of Done.
set -uo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

fail=0
pass() { printf 'PASS %s %s\n' "$1" "$2"; }
bad() { printf 'FAIL %s %s\n' "$1" "$2"; fail=1; }
need() { # id description pattern file
  if grep -qE "$3" "$4" 2>/dev/null; then pass "$1" "$2"; else bad "$1" "$2"; fi
}

check_1() {
  local id="RUP-SIGNUP.1"
  [ -s migrations/0202_signup_approvals.sql ] && pass "$id" "migration 0202 exists" || bad "$id" "migration 0202 exists"
  need "$id" "signup_approvals table" 'CREATE TABLE.*signup_approvals' migrations/0202_signup_approvals.sql
  need "$id" "intake handler" 'pub async fn intake' crates/api/src/routes/signup.rs
  need "$id" "intake route registered" 'routes::signup::intake' crates/api/src/lib.rs
  need "$id" "intake path declared" '/api/signup-approvals/intake' crates/api/src/routes/signup.rs
  need "$id" "Telegram Approve/Reject callback keys" 'ea1:fr:' crates/api/src/routes/signup.rs
  need "$id" "Telegram chat/thread config" 'CONVEYOR_SIGNUP_TELEGRAM_THREAD_ID' crates/api/src/config.rs
  need "$id" "payload/button unit test" 'fn new_signup_payload|fn signup_callback_data|buttons' crates/api/src/routes/signup.rs
}

check_2() {
  local id="RUP-SIGNUP.2"
  need "$id" "service-token verifier (azp/aud/role)" 'azp' crates/auth/src/service_token.rs
  need "$id" "intake door client" 'fr-signup-intake' crates/api/src/routes/signup.rs
  need "$id" "decider door client" 'chat-bridge-signup-decider-fr' crates/api/src/routes/signup.rs
  need "$id" "telegram-decision handler" 'pub async fn telegram_decision' crates/api/src/routes/signup.rs
  need "$id" "decision route registered" 'routes::signup::telegram_decision' crates/api/src/lib.rs
  need "$id" "decision path declared" '/api/signup-approvals/\{id\}/telegram-decision' crates/api/src/routes/signup.rs
  need "$id" "approver binding check" 'approver' crates/api/src/routes/signup.rs
  need "$id" "approver test or refusal" 'approver_required|approver_ids' crates/api/src/routes/signup.rs
}

check_3() {
  local id="RUP-SIGNUP.3"
  need "$id" "shared provisioning sequence" 'pub\(crate\) async fn provision_tenant' crates/api/src/provisioning.rs
  need "$id" "signup approve uses provisioning" 'provision_tenant' crates/api/src/routes/signup.rs
  need "$id" "one-time licence token sealed" 'seal_licence_token' crates/api/src/provisioning.rs
  need "$id" "licence token secret name" 'licence\.token' crates/api/src/provisioning.rs
  need "$id" "approve handler" 'pub async fn approve' crates/api/src/routes/signup.rs
  need "$id" "idempotent approve/retry core" 'approve_claimed|approve_signup_core|already_decided' crates/api/src/routes/signup.rs
}

check_4() {
  local id="RUP-SIGNUP.4"
  need "$id" "reject handler" 'pub async fn reject' crates/api/src/routes/signup.rs
  need "$id" "reject decision core" 'reject_signup_core' crates/api/src/routes/signup.rs
  need "$id" "store reject update" 'rejected' crates/store/src/signup.rs
  need "$id" "reject route registered" 'routes::signup::reject' crates/api/src/lib.rs
}

run_one() {
  case "$1" in
    RUP-SIGNUP.1) check_1 ;;
    RUP-SIGNUP.2) check_2 ;;
    RUP-SIGNUP.3) check_3 ;;
    RUP-SIGNUP.4) check_4 ;;
    *) printf 'FAIL %s unknown verify id\n' "$1"; fail=1 ;;
  esac
}

if [ "$#" -eq 0 ]; then
  for id in RUP-SIGNUP.1 RUP-SIGNUP.2 RUP-SIGNUP.3 RUP-SIGNUP.4; do run_one "$id"; done
else
  for id in "$@"; do run_one "$id"; done
fi

exit "$fail"
