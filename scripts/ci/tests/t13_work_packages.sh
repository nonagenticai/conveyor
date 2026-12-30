#!/usr/bin/env bash
# The T13 work packages' own offline scenarios, run by ci_wiring.sh (one line there per project).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

bash scripts/ci/tests/t13_no_local_rust_compile.sh
python3 -I scripts/ci/tests/t13_architecture_contract.py
python3 -I scripts/ci/wp_test_evidence.py --self-test
