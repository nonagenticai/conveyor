#!/usr/bin/env bash
# standards_coverage.sh — a declared standards category cannot silently lose its population
# (conveyor#1776 P1). Thin wrapper around scripts/ci/standards_coverage.py.
#
#   bash scripts/ci/tests/standards_coverage.sh             # the committed record; exits its status
#   bash scripts/ci/tests/standards_coverage.sh --self-test # the four verdicts on temp fixtures
#
# The #1776 P1 ids bind here:
#   @verify=coverage-zero-category  an in-scope zero with no exemption exits 1 naming it
#   @verify=coverage-exempt         an exempt zero exits 0 printing its reason and owner
#
# The conveyor#1925 + #1928 ids bind here (the --self-test half proves them):
#   @verify=DEC.3.1  decision is in scope and covered by the record's card decisions — never an
#       exempt zero.
#   @verify=DEC.3.2  the embedded exemption table names only the epic bridge (#1950, dated);
#       every other declared category is supplied or scheduled by its standard, and an exempt
#       zero prints its reason, owner and review date.
# The #1928 P3 ids bind here (the date half; the GitHub-backed owner half is
# check-exemptions.sh, run by the record-agreement workflow):
#   @verify=STD5B.P3.1 a dated exemption passes and prints its review date
#   @verify=STD5B.P3.2 an expired or undated exemption fails and is named
#
# The conveyor#1982 ids bind here:
#   @verify=CHOICE.4  a declared category at zero fails the gate even when its template is
#       scheduled out (mandatory:false / due:false), a supplied one passes, and the live seed
#       declares the five covered categories (the declared-category cases in the --self-test half).
#
# The coverage check's exit codes are the contract: 0 covered (exempt zeros printed), 1 an
# in-scope zero with no exemption, 2 unreadable/malformed input. An absent record is exit 2 with
# a named remedy — the pack is a build output, and a fresh checkout legitimately has none, so it
# is never a pass and never a silent skip.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

record="docs/design/data/standards.json"
check="scripts/ci/standards_coverage.py"

if [ "${1:-}" = "--self-test" ]; then
  exec python3 -I "$check" --self-test
fi

if [ "$#" -eq 0 ]; then
  if [ ! -f "$record" ]; then
    echo "standards_coverage: $record is absent; category coverage cannot be measured." >&2
    echo "standards_coverage: materialise the build output with 'bash scripts/ci/fetch-design-pack.sh'," >&2
    echo "standards_coverage: then re-run. Exiting 2 — never a pass." >&2
    exit 2
  fi
  exec python3 -I "$check"
fi

# Any other flag (--json, an explicit --record) is the Python CLI's to validate.
exec python3 -I "$check" "$@"
