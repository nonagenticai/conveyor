#!/usr/bin/env bash
# T15 WP0 (#4080, wp:9a034f8d) — a supporting guard over the design's scope baseline.
# It matches source text only and proves no scenario. t15-wp0.1 is the Rust test
# crates/actions/tests/tool_scope_baseline.rs, which asks a migrated database and a running server.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../../.."
exec python3 -I scripts/ci/tests/test_t15_architecture_contract.py
