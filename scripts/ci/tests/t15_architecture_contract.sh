#!/usr/bin/env bash
# T15 WP0 (#4080, wp:9a034f8d) — the architecture contract's scope baseline against the tree.
# @verify=t15-wp0.1 every element the baseline claims as built is in the tree, and every
#   element it records as not built is absent
# Offline. The behavioural half (t15-wp0.2) is the Rust test the baseline names for acceptance 8.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../../.."
case "${1:-all}" in
  all | t15-wp0.1) ;;
  *) echo "usage: bash scripts/ci/tests/t15_architecture_contract.sh [t15-wp0.1]" >&2; exit 2 ;;
esac
exec python3 -I scripts/ci/tests/test_t15_architecture_contract.py
