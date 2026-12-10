#!/usr/bin/env bash
# @verify=sr.1 the review instrument reproduces its tables on a fixture
#
# `scripts/session-review.py` is the answer to three hand-written reviews over 7.6 GB: one
# command, the same tables, and a fixture that proves the counts rather than a prose claim. This
# fixture runs the self-test and pins the failure mode that matters -- an empty corpus must say so
# (exit 1), never print a clean report of zero sessions.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

out="$(python3 -I scripts/session-review.py --self-test)"
case "$out" in
  *"self-test OK"*) echo "ok: $out" ;;
  *) echo "FAIL: the instrument self-test did not pass: $out"; exit 1 ;;
esac

empty="$(mktemp -d "${TMPDIR:-/tmp}/session-review.XXXXXX")"
trap 'rm -rf "$empty"' EXIT
if python3 -I scripts/session-review.py --root "$empty" >/dev/null 2>&1; then
  echo "FAIL: an empty corpus must exit 1, not report zero sessions"
  exit 1
fi
echo "ok: an empty corpus exits 1 instead of reporting a clean zero"
echo "session_review: OK"
