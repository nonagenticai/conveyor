#!/usr/bin/env bash
# T15 WP1 (#4081, wp:88e3dd3b) — a supporting guard for CON-07 in tool authoring.
# It matches source text only and proves no scenario. t15-wp1.1 to t15-wp1.5 are the Rust tests the
# T15 project brief names. Guards: `sole-owner`, `no-own-connection`, `names-only`.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../../.."
exec python3 -I scripts/ci/tests/test_t15_one_database.py "${1:-all}"
