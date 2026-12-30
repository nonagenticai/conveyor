#!/usr/bin/env bash
# #1773: the workspace keeps serde_json at or above the patched floor for RUSTSEC-2026-0649 and
# RUSTSEC-2026-0650, and an ignore never replaces the fix. Offline: the requirement and the lock
# are read from the tree; cargo-audit runs only when the binary is installed (the CI's pinned
# `cargo audit` step is the authoritative verdict).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# @verify=SERDEJSON.1
req="$(awk -F'"' '/^serde_json = /{print $2; exit}' Cargo.toml)"
ver="$(awk '/^name = "serde_json"/{f=1; next} f&&/^version =/{gsub(/"/, "", $3); print $3; exit}' Cargo.lock)"
if [ "$req" = "1.0.157" ] && python3 -I - "$ver" <<'PY'
import sys

version = tuple(int(part) for part in sys.argv[1].split(".")[:3])
sys.exit(0 if version >= (1, 0, 157) else 1)
PY
then
  ok "Cargo.toml requires serde_json 1.0.157 and Cargo.lock resolves $ver"
else
  bad "serde_json requirement '$req' / lock '$ver' is below the patched floor 1.0.157"
fi

# @verify=SERDEJSON.2
if grep -qE 'RUSTSEC-2026-0649|RUSTSEC-2026-0650' .cargo/audit.toml; then
  bad "the audit allowlist must not ignore the serde_json advisories"
else
  ok "no audit ignore covers RUSTSEC-2026-0649 or RUSTSEC-2026-0650"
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
