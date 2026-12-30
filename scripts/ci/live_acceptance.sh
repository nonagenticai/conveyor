#!/usr/bin/env bash
# live_acceptance.sh — the post-merge live acceptance for conveyor#2954 (#2785).
#
# Runs the two live proofs against the deployed conveyor at the merge commit:
#   - scripts/ci/apply-agent-wiring.py   (the tenant's role-agent wiring)
#   - scripts/ci/tests/coding_live_proof.sh (the no-bash coding broker proof, LIVE.2)
#
# An operator runs it from a machine that reaches the host, with the operator's own key in
# CONVEYOR_SSH_KEY (the key's content) and CONVEYOR_HOST. No workflow runs it: it writes tenant
# wiring and reads the database, which needs an administrator key that CI does not hold
# (conveyor#4637). A missing value or a deployed CONVEYOR_GIT_SHA that differs from the merge
# commit is a named refusal, never a silent pass.
#
# Usage:
#   EXPECTED_SHA=<sha> TENANT=nonagentic ACTOR_ID=<uuid> \
#   CONVEYOR_SSH_KEY=... CONVEYOR_HOST=user@host \
#     bash scripts/ci/live_acceptance.sh [--preflight]
#
# `--preflight` runs only the secret and deployed-identity guards and exits 0.
# `LIVE_ACCEPTANCE_KUBECTL_CMD` / `LIVE_ACCEPTANCE_SSH_CMD` override the transport commands
# (used by the offline harness scripts/ci/tests/live_acceptance_job.sh).
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

preflight_only=0
if [ "${1:-}" = "--preflight" ]; then
  preflight_only=1
  shift
fi
if [ "$#" -ne 0 ]; then
  echo "usage: $0 [--preflight]" >&2
  exit 2
fi

missing=0
for name in CONVEYOR_SSH_KEY CONVEYOR_HOST EXPECTED_SHA TENANT ACTOR_ID; do
  if [ -z "${!name:-}" ]; then
    echo "live-acceptance: missing required secret $name (owner-provisioned; see #2954)" >&2
    missing=1
  fi
done
[ "$missing" -eq 0 ] || exit 2

runner_tmp="${RUNNER_TEMP:-${TMPDIR:-/tmp}}"
key="$runner_tmp/conveyor-live-acceptance-key"
umask 077
printf '%s\n' "$CONVEYOR_SSH_KEY" > "$key"
chmod 600 "$key"

if [ -n "${LIVE_ACCEPTANCE_KUBECTL_CMD:-}" ]; then
  kubectl_cmd="$LIVE_ACCEPTANCE_KUBECTL_CMD"
else
  kubectl_cmd="ssh -i $key -o StrictHostKeyChecking=accept-new -o IdentitiesOnly=yes $CONVEYOR_HOST sudo KUBECONFIG=${CONVEYOR_KUBECONFIG:-/etc/rancher/k3s/k3s.yaml} kubectl"
fi
if [ -n "${LIVE_ACCEPTANCE_SSH_CMD:-}" ]; then
  ssh_cmd="$LIVE_ACCEPTANCE_SSH_CMD"
else
  ssh_cmd="ssh -i $key -o StrictHostKeyChecking=accept-new -o IdentitiesOnly=yes $CONVEYOR_HOST"
fi

# The deployed conveyor must serve the commit under test; a lagging pod is a named refusal.
# shellcheck disable=SC2086
deployed="$($kubectl_cmd -n conveyor exec deploy/conveyor -c conveyor -- printenv CONVEYOR_GIT_SHA 2>/dev/null | tr -d '[:space:]' || true)"
if [ -z "$deployed" ]; then
  echo "live-acceptance: deployed conveyor did not report CONVEYOR_GIT_SHA (cannot prove $EXPECTED_SHA is deployed)" >&2
  exit 3
fi
if [ "$deployed" != "$EXPECTED_SHA" ]; then
  echo "live-acceptance: deployed CONVEYOR_GIT_SHA=$deployed != merge commit $EXPECTED_SHA — live proof BLOCKED" >&2
  exit 3
fi
echo "ok: deployed conveyor serves CONVEYOR_GIT_SHA=$EXPECTED_SHA"

if [ "$preflight_only" -eq 1 ]; then
  echo "ok: LIVE.ACCEPT.PREFLIGHT"
  exit 0
fi

evidence_dir="${LIVE_ACCEPTANCE_EVIDENCE_DIR:-$root/live-acceptance-evidence}"
mkdir -p "$evidence_dir/agent-wiring"

# shellcheck disable=SC2086
EVIDENCE_DIR="$evidence_dir/agent-wiring" \
CONVEYOR_KUBECTL="$kubectl_cmd" \
  python3 -I scripts/ci/apply-agent-wiring.py

# shellcheck disable=SC2086
CONVEYOR_KUBECTL="$kubectl_cmd" \
CONVEYOR_SSH="$ssh_cmd" \
  bash scripts/ci/tests/coding_live_proof.sh --evidence "$evidence_dir/coding-live-proof.json"

echo "ok: LIVE.ACCEPT"
