#!/usr/bin/env bash
# @verify=GATE-STALE.1 the E0063 defining crate is extracted and mapped to its Cargo package
# @verify=GATE-STALE.2 the stale-artifact retry invalidates the failing and defining packages
# Self-test for scripts/ci/gate-affected.sh: the pure extractors only (no compile, no network).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
bash scripts/ci/gate-affected.sh --self-test
