#!/usr/bin/env bash
# conveyor#1737 — a stale process artefact is not current, and a retired journal row never
# shadows the live published procedure pair.
#
# @verify=STALEPROC.1 — a process-backed head whose entries are not the live process's steps is
#   not current, an exact head is, and a head whose procedure is retired is not.
# @verify=STALEPROC.2 — a cumulative journal row whose procedure is retired is not resumed; the
#   live published procedure/process pair for the same source wins.
#
# The path and its fixtures live in `scripts/model-artefacts.py --self-test`; this pins the
# evidence lines the issue counts.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

if ! out="$(python3 -I scripts/model-artefacts.py --self-test)"; then
  echo "FAIL: the model-artefacts self-test did not pass" >&2
  exit 1
fi
status=0
if ! printf '%s\n' "$out" | grep -qF "STALEPROC.1 a drifted process head is not current and a matching head is"; then
  echo "FAIL: STALEPROC.1 a drifted process head is not current and a matching head is" >&2
  status=1
fi
if ! printf '%s\n' "$out" | grep -qF "STALEPROC.2 a retired journal row does not shadow the live published pair"; then
  echo "FAIL: STALEPROC.2 a retired journal row does not shadow the live published pair" >&2
  status=1
fi
if [ "$status" -ne 0 ]; then
  exit 1
fi
echo "ok: a drifted process head is not current; a retired journal row does not shadow the live pair"
