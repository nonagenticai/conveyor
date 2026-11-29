#!/usr/bin/env bash
# Self-test for scripts/ci/gate-affected.sh: the pure extractors only (no compile, no network).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
bash scripts/ci/gate-affected.sh --self-test
