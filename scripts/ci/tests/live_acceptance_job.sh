#!/usr/bin/env bash
# live_acceptance_job.sh — offline harness for the #2954 post-merge live acceptance command.
#
# @verify=LIVEJOB.1 — a missing operator transport secret is a named refusal (exit 2), never a
#   silent pass.
# @verify=LIVEJOB.2 — a deployed CONVEYOR_GIT_SHA that differs from the merge commit is a named
#   refusal (exit 3).
# @verify=LIVEJOB.3 — the command runs both live proofs (apply-agent-wiring.py and
#   coding_live_proof.sh), and the preflight passes when the deployed sha equals the merge commit.
# @verify=cikey.3 — it stays an operator's command: no workflow runs it (conveyor#4637).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

pass=0
fail=0
ok() { echo "ok: $1"; pass=$((pass + 1)); }
bad() { echo "FAIL: $1" >&2; fail=$((fail + 1)); }

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# A stub kubectl-like command: prints the fake deployed sha for the printenv call.
fake_kubectl="$tmp/fake-kubectl"
cat > "$fake_kubectl" <<'EOF'
#!/usr/bin/env bash
case "$*" in
  *"printenv CONVEYOR_GIT_SHA"*) printf '%s\n' "${FAKE_DEPLOYED_SHA:-}" ;;
  *) exit 0 ;;
esac
EOF
chmod +x "$fake_kubectl"

# LIVEJOB.1 — missing secret is named, exit 2.
set +e
out="$(env -u CONVEYOR_SSH_KEY -u CONVEYOR_HOST EXPECTED_SHA=abc TENANT=nonagentic ACTOR_ID=x \
  RUNNER_TEMP="$tmp" PATH="$PATH" bash scripts/ci/live_acceptance.sh --preflight 2>&1)"
rc=$?
set -e
if [ "$rc" -eq 2 ] && grep -q "missing required secret CONVEYOR_SSH_KEY" <<<"$out"; then
  ok "LIVEJOB.1 missing transport secret is a named refusal"
else
  bad "LIVEJOB.1 expected exit 2 naming CONVEYOR_SSH_KEY; got exit $rc: $out"
fi

# LIVEJOB.2 — deployed sha mismatch is named, exit 3.
set +e
out="$(CONVEYOR_SSH_KEY=dummy CONVEYOR_HOST=test@example.invalid EXPECTED_SHA=abc TENANT=nonagentic \
  ACTOR_ID=x RUNNER_TEMP="$tmp" LIVE_ACCEPTANCE_KUBECTL_CMD="$fake_kubectl" \
  FAKE_DEPLOYED_SHA=def bash scripts/ci/live_acceptance.sh --preflight 2>&1)"
rc=$?
set -e
if [ "$rc" -eq 3 ] && grep -q "def" <<<"$out" && grep -q "abc" <<<"$out"; then
  ok "LIVEJOB.2 deployed sha mismatch is a named refusal"
else
  bad "LIVEJOB.2 expected exit 3 naming both shas; got exit $rc: $out"
fi

# LIVEJOB.3 — matching deployed sha passes preflight; the command runs both proofs.
set +e
out="$(CONVEYOR_SSH_KEY=dummy CONVEYOR_HOST=test@example.invalid EXPECTED_SHA=abc TENANT=nonagentic \
  ACTOR_ID=x RUNNER_TEMP="$tmp" LIVE_ACCEPTANCE_KUBECTL_CMD="$fake_kubectl" \
  FAKE_DEPLOYED_SHA=abc bash scripts/ci/live_acceptance.sh --preflight 2>&1)"
rc=$?
set -e
proofs=1
grep -q "apply-agent-wiring.py" scripts/ci/live_acceptance.sh || proofs=0
grep -q "coding_live_proof.sh" scripts/ci/live_acceptance.sh || proofs=0
if [ "$rc" -eq 0 ] && grep -q "ok: LIVE.ACCEPT.PREFLIGHT" <<<"$out" && [ "$proofs" -eq 1 ]; then
  ok "LIVEJOB.3 preflight passes and the command runs both proofs"
else
  bad "LIVEJOB.3 rc=$rc proofs=$proofs out=$out"
fi

# cikey.3 — no workflow runs the command.
if grep -rq "live_acceptance" .github/workflows; then
  bad "cikey.3 a workflow runs the live acceptance, which needs an administrator key"
else
  ok "cikey.3 the live acceptance is an operator's command; no workflow runs it"
fi

if [ "$fail" -ne 0 ]; then
  echo "live_acceptance_job: $pass passed, $fail failed" >&2
  exit 1
fi
echo "live_acceptance_job: $pass passed"
