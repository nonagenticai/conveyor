#!/usr/bin/env bash
# proof_trace.sh — attestation harness for the trace tier (#2580).
#
# The scenario attester only accepts a `path::test` nextest node or a bounded
# `scripts/ci/tests/<name>.sh` harness. This is the harness for `TRACE-SCHEMA` and
# `TRACE-CONTROLS`: it runs the real trace acceptance (`proof/tests/test_trace.sh`) and reports
# one `ok: <id>` / `FAIL: <id>` line per scenario id.
#
# The attestation job runs on ubuntu-latest with no Lean and no proof image. When no Lean is
# present via `$LEAN`, PATH, or `proof/.elan` (populated locally or by another job), this script
# bootstraps the pinned toolchain from `proof/lean-toolchain` into a temporary `ELAN_HOME`
# (removed on exit), using the pinned elan-init script whose SHA-256 is verified first.
# Nothing here writes to a tracked file.
# The scenario @verify tags live in proof/tests/test_trace.sh (one tag per changed test file;
# repeating them here would make the PR-contract binding ambiguous).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "${SCRIPT_DIR}/../../.." && pwd)"
cd "${ROOT}"

TMP_ROOT="$(mktemp -d "${TMPDIR:-/tmp}/conveyor-trace-attest.XXXXXX")"
cleanup() {
  rm -rf "${TMP_ROOT}"
}
trap cleanup EXIT

fail_all() {
  local reason="$1"
  printf 'FAIL: TRACE-SCHEMA %s\n' "${reason}" >&2
  printf 'FAIL: TRACE-CONTROLS %s\n' "${reason}" >&2
  exit 1
}

resolve_lean() {
  if [[ -n "${LEAN:-}" && -x "${LEAN}" ]]; then
    printf '%s\n' "${LEAN}"
    return 0
  fi
  local on_path=''
  on_path="$(command -v lean 2>/dev/null || true)"
  if [[ -n "${on_path}" && -x "${on_path}" ]]; then
    printf '%s\n' "${on_path}"
    return 0
  fi
  if [[ -d "${ROOT}/proof/.elan/toolchains" ]]; then
    find "${ROOT}/proof/.elan/toolchains" -path '*/bin/lean' -type f 2>/dev/null \
      | sort | head -n 1
  fi
  return 0
}

LEAN_BIN="$(resolve_lean)"
if [[ -z "${LEAN_BIN}" || ! -x "${LEAN_BIN}" ]]; then
  ELAN_URL='https://raw.githubusercontent.com/leanprover/elan/a39a93da45933cf1244b1cda1a300b5804366a15/elan-init.sh'
  ELAN_SHA256='4e745b036b1b79a11c88efd607032cf10bf81ed51eada7a8428078975cb26727'
  ELAN_INIT="${TMP_ROOT}/elan-init.sh"
  mkdir -p "${TMP_ROOT}/home" "${TMP_ROOT}/cache"
  if ! curl -sSfL --proto '=https' --tlsv1.2 --retry 5 --retry-delay 5 --retry-all-errors \
    --connect-timeout 20 "${ELAN_URL}" -o "${ELAN_INIT}"; then
    fail_all "could not download the pinned elan installer"
  fi
  if command -v sha256sum >/dev/null 2>&1; then
    if ! printf '%s  %s\n' "${ELAN_SHA256}" "${ELAN_INIT}" | sha256sum -c - >/dev/null 2>&1; then
      fail_all "elan installer checksum mismatch"
    fi
  else
    if ! printf '%s  %s\n' "${ELAN_SHA256}" "${ELAN_INIT}" | shasum -a 256 -c - >/dev/null 2>&1; then
      fail_all "elan installer checksum mismatch"
    fi
  fi
  TOOLCHAIN="$(tr -d '[:space:]' < "${ROOT}/proof/lean-toolchain")"
  if [[ -z "${TOOLCHAIN}" ]]; then
    fail_all "proof/lean-toolchain is empty"
  fi
  if ! ELAN_HOME="${TMP_ROOT}/elan" HOME="${TMP_ROOT}/home" XDG_CACHE_HOME="${TMP_ROOT}/cache" \
    sh "${ELAN_INIT}" -y --no-modify-path --default-toolchain "${TOOLCHAIN}" >/dev/null 2>&1; then
    fail_all "elan could not install the pinned toolchain"
  fi
  # elan installs the toolchain lazily; the first `lean` call materialises it.
  if ! ELAN_HOME="${TMP_ROOT}/elan" HOME="${TMP_ROOT}/home" XDG_CACHE_HOME="${TMP_ROOT}/cache" \
    "${TMP_ROOT}/elan/bin/lean" --version >/dev/null 2>&1; then
    fail_all "the pinned Lean toolchain did not start"
  fi
  LEAN_BIN="$(find "${TMP_ROOT}/elan/toolchains" -path '*/bin/lean' -type f 2>/dev/null \
    | sort | head -n 1 || true)"
  if [[ -z "${LEAN_BIN}" || ! -x "${LEAN_BIN}" ]]; then
    fail_all "the pinned Lean binary was not found after install"
  fi
fi

LOG="${TMP_ROOT}/test_trace.log"
status=0
if [[ -n "${LEAN_BIN}" && -x "${LEAN_BIN}" ]]; then
  LEAN="${LEAN_BIN}" bash "${ROOT}/proof/tests/test_trace.sh" >"${LOG}" 2>&1 || status=$?
else
  bash "${ROOT}/proof/tests/test_trace.sh" >"${LOG}" 2>&1 || status=$?
fi
cat "${LOG}"

if [[ "${status}" -eq 0 ]]; then
  echo "ok: TRACE-SCHEMA"
  echo "ok: TRACE-CONTROLS"
  exit 0
fi

# Granular failure: test_trace exits at the first failing section, so a PASS marker means that
# scenario's section completed.
if grep -q '^PASS TRACE-SCHEMA empty requirement strings refused$' "${LOG}"; then
  echo "ok: TRACE-SCHEMA"
else
  echo "FAIL: TRACE-SCHEMA proof_tests_test_trace exited ${status}"
fi
if grep -q '^PASS TRACE-CONTROLS wrong verify id refused$' "${LOG}"; then
  echo "ok: TRACE-CONTROLS"
else
  echo "FAIL: TRACE-CONTROLS proof_tests_test_trace exited ${status}"
fi
exit 1
