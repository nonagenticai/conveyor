#!/usr/bin/env bash
# #1769: the YAML swap keeps serde_yaml and unsafe-libyaml (RUSTSEC-2024-0449) out of the lock,
# and the audit allowlist never replaces the fix with an ignore. Offline: the lock and the
# allowlist are read from the tree; cargo-audit runs only when installed (CI's pinned `cargo audit`
# step is the authoritative verdict).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# @verify=YAMLFIX.1
if grep -qE '^name = "(unsafe-libyaml|serde_yaml)"$' Cargo.lock \
  || grep -qE '"(unsafe-libyaml|serde_yaml)"' Cargo.lock; then
  bad "Cargo.lock still carries serde_yaml or unsafe-libyaml, or an edge to one"
else
  ok "Cargo.lock has no serde_yaml or unsafe-libyaml"
fi

# @verify=YAMLFIX.5
if grep -qE 'RUSTSEC-2024-0449' .cargo/audit.toml; then
  bad "the audit allowlist must not ignore RUSTSEC-2024-0449"
else
  ok "no audit ignore covers RUSTSEC-2024-0449"
fi
if command -v cargo-audit >/dev/null 2>&1; then
  if cargo-audit audit >/dev/null 2>&1; then
    ok "cargo-audit reports no vulnerability"
  else
    bad "cargo-audit reports a vulnerability"
  fi
else
  echo "skip: cargo-audit is not installed here (the CI's pinned step is the verdict)"
fi

exit "$fail"
