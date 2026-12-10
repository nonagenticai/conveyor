#!/usr/bin/env bash
# s09_acceptance.sh — validates a recorded S09 acceptance receipt (REL.6, #2115 P3.2).
#
#   bash scripts/ci/tests/s09_acceptance.sh [--self-test | <receipt.md>]
#
# With no argument the newest receipt matching `docs/evidence/*s09*acceptance*.md` is validated.
# The live run is deployment-gated: it needs the deployed MinIO instance. With no receipt
# recorded the gate prints that prerequisite and exits 2 (residual) — never 0. A receipt that
# exists but is short exits 1, naming the missing section.
#
# A complete receipt records, from the conveyor-e2e run against `acceptance/programme/S09.toml`:
#   ## Properties     — a–g, each PASS;
#   ## MinIO          — the deployed endpoint, the credentials' provisioning (by reference, never
#                       plaintext) and the bucket policy;
#   ## Linked issues  — the nine linked closed issues re-verified.
#
# @verify=REL.6 — S09's properties a–g, its MinIO backing (endpoint, credentials, bucket policy)
# and its nine linked closed issues are proven on a recorded run against S09.toml.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

section() { # section FILE HEADING-REGEX — body lines until the next '## ' heading
  awk -v h="$2" '$0 ~ h { on = 1; next } /^## / { if (on) exit } on { print }' "$1"
}

fail=0
bad() { echo "FAIL: $1" >&2; fail=1; }

validate() { # validate FILE — exit 0 when the receipt is complete, 1 otherwise
  local file=$1 rc=0 body n

  # the harness the run was bound to
  if [ ! -f acceptance/programme/S09.toml ] || ! grep -qx 'key = "S09"' acceptance/programme/S09.toml; then
    echo "FAIL: acceptance harness acceptance/programme/S09.toml is missing or not key = \"S09\"" >&2
    rc=1
  fi

  if [ ! -s "$file" ]; then
    echo "FAIL: S09 acceptance receipt missing or empty: $file" >&2
    return 1
  fi

  if ! grep -qF 'acceptance/programme/S09.toml' "$file"; then
    echo "FAIL: receipt does not name the harness acceptance/programme/S09.toml" >&2
    rc=1
  fi

  # properties a–g, each PASS
  if ! grep -qE '^## Properties' "$file"; then
    echo "FAIL: missing section: Properties" >&2
    rc=1
  else
    body=$(section "$file" '^## Properties')
    n=$(printf '%s\n' "$body" | grep -cE '^\| [a-g] \|.*PASS' || true)
    if [ "${n:-0}" -lt 7 ]; then
      echo "FAIL: section Properties records ${n:-0} of the seven properties a–g as PASS" >&2
      rc=1
    fi
  fi

  # the deployed MinIO endpoint, credentials and bucket policy
  if ! grep -qE '^## MinIO' "$file"; then
    echo "FAIL: missing section: MinIO" >&2
    rc=1
  else
    body=$(section "$file" '^## MinIO')
    if ! printf '%s\n' "$body" | grep -qiE 'Endpoint:.*minio'; then
      echo "FAIL: section MinIO records no deployed endpoint" >&2
      rc=1
    fi
    if ! printf '%s\n' "$body" | grep -qE 'Credentials:.*(SOPS|secret|Secret)'; then
      echo "FAIL: section MinIO records no credential provisioning by reference" >&2
      rc=1
    fi
    if ! printf '%s\n' "$body" | grep -qE 'Bucket policy:.+'; then
      echo "FAIL: section MinIO records no bucket policy" >&2
      rc=1
    fi
  fi

  # the nine linked closed issues re-verified
  if ! grep -qE '^## Linked issues' "$file"; then
    echo "FAIL: missing section: Linked issues" >&2
    rc=1
  else
    body=$(section "$file" '^## Linked issues')
    n=$(printf '%s\n' "$body" | grep -cE '^\| #[0-9]+ \|.*re-verified' || true)
    if [ "${n:-0}" -lt 9 ]; then
      echo "FAIL: section Linked issues re-verifies ${n:-0} of the nine linked closed issues" >&2
      rc=1
    fi
  fi

  return "$rc"
}

if [ "${1:-}" = "--self-test" ]; then
  fix=scripts/ci/tests/fixtures/s09_acceptance
  st=0
  out=""; rc=0
  out=$(validate "$fix/complete.md" 2>&1) || rc=$?
  if [ "$rc" -ne 0 ]; then
    echo "FAIL: self-test: the complete fixture was refused: $out" >&2
    st=1
  else
    echo "ok: self-test: a complete receipt passes"
  fi
  out=""; rc=0
  out=$(validate "$fix/short.md" 2>&1) || rc=$?
  if [ "$rc" -ne 1 ]; then
    echo "FAIL: self-test: the short receipt must be refused with exit 1 (got $rc)" >&2
    st=1
  elif ! printf '%s\n' "$out" | grep -q 'missing section: MinIO'; then
    echo "FAIL: self-test: the short receipt is refused for the wrong reason: $out" >&2
    st=1
  else
    echo "ok: self-test: a short receipt is refused, naming its missing section"
  fi
  if [ "$st" -ne 0 ]; then
    exit 1
  fi
  echo "s09_acceptance: self-test ok"
  exit 0
fi

receipt="${1:-}"
if [ -z "$receipt" ]; then
  matches=$(find docs/evidence -maxdepth 1 -type f -iname '*s09*acceptance*.md' 2>/dev/null || true)
  if [ -n "$matches" ]; then
    # shellcheck disable=SC2086
    receipt=$(ls -1t $matches | head -1)
  fi
fi

if [ -z "$receipt" ]; then
  cat >&2 <<'EOF'
RESIDUAL (exit 2): no S09 acceptance receipt is recorded.
Deployment prerequisite: the S09 acceptance run executes conveyor-e2e against
acceptance/programme/S09.toml on the deployed MinIO instance; it records properties a-g, the
MinIO endpoint, the credentials' provisioning and the bucket policy, and the nine linked closed
issues re-verified. Record the receipt under docs/evidence/ (name it *S09*acceptance*.md) and
re-run this gate.
EOF
  exit 2
fi

if validate "$receipt"; then
  echo "s09_acceptance: ok ($receipt)"
else
  exit 1
fi
