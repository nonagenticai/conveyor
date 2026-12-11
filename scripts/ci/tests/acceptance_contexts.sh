#!/usr/bin/env bash
# acceptance_contexts.sh — the acceptance harness judges each required context on its LATEST
# check run on the sha; an earlier success never masks a later failure.
#
# @verify=ACCTX.1 — a duplicate context is judged on its latest run: an earlier success cannot
#   mask a later failure.
# @verify=ACCTX.2 — an absent or unfinished context is red, never a pass.
#
# The behaviour lives in `scripts/acceptance.py context_verdict`; the self-test drives it with
# synthetic duplicate runs, because the live failure (2026-12-10 on main 75fd451e: the
# merge-queue run's successes masked the later push run's red `checks`, `image` and
# `design-pack`) is an input the test cannot manufacture on GitHub.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

if ! out="$(python3 -I scripts/acceptance.py --self-test)"; then
  echo "FAIL: the acceptance self-test did not pass" >&2
  exit 1
fi
status=0
if ! printf '%s\n' "$out" | grep -qF "a duplicate context is judged on its latest run: an earlier success cannot mask a later failure"; then
  echo "FAIL: ACCTX.1 a duplicate context is judged on its latest run" >&2
  status=1
fi
if ! printf '%s\n' "$out" | grep -qF "an unfinished latest run is pending, never a pass"; then
  echo "FAIL: ACCTX.2 a pending latest run is red" >&2
  status=1
fi
if ! printf '%s\n' "$out" | grep -qF "an absent context has no run and is red"; then
  echo "FAIL: ACCTX.2 an absent context is red" >&2
  status=1
fi
if [ "$status" -ne 0 ]; then
  exit 1
fi
echo "acceptance_contexts: ok — the latest run per context decides; absent and pending are red"
