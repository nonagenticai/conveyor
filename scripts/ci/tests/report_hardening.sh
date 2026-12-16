#!/usr/bin/env bash
# CISCRIPT.6: an unwritable report path is an instrument failure (exit 2), not a traceback.
#
# Fixture for scripts/ci/conveyor_ci/report.py: `run()` must catch OSError writing the report
# path, name it on stderr, and return 2 (the instrument-failure verdict), matching ci_report.py.
# The tag literal lives in scripts/ci/conveyor_ci/tests/test_report.py (changed by this PR).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

PYTHONPATH="$PWD/scripts/ci" python3 scripts/ci/conveyor_ci/tests/test_report.py
echo "ok: CISCRIPT.6 an unwritable report path returns 2 as an instrument failure"
