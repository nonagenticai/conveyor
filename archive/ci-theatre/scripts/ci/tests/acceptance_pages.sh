#!/usr/bin/env bash
# acceptance_pages.sh — the acceptance harness reads every page of a commit's check runs (#1850).
#
# @verify=PAGED.1 — a check run beyond the first page is read, never reported missing.
# @verify=PAGED.2 — a short page ends the read.
#
# The behaviour lives in `scripts/acceptance.py paginate_check_runs`; the self-test proves both
# cases against synthetic pages, because the live failure (a 127-check-run commit whose gate
# contexts sat on page 2) is an input the test cannot manufacture on GitHub.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

if ! out="$(python3 -I scripts/acceptance.py --self-test)"; then
  echo "FAIL: the acceptance self-test did not pass" >&2
  exit 1
fi
status=0
if ! printf '%s\n' "$out" | grep -qF "a check run beyond the first page is read, never reported missing"; then
  echo "FAIL: PAGED.1 a check run beyond the first page is read" >&2
  status=1
fi
if ! printf '%s\n' "$out" | grep -qF "a short page ends the read"; then
  echo "FAIL: PAGED.2 a short page ends the read" >&2
  status=1
fi
if [ "$status" -ne 0 ]; then
  exit 1
fi
echo "acceptance_pages: ok — every check-run page is read; a short page ends the read"
