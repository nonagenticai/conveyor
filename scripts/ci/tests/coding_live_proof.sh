#!/usr/bin/env bash
# @verify=LIVE.2 — the multi-repository rewrite scenario runs through the conveyor broker.
# @verify=CONV.COD.5 — the #2785 live wiring and no-bash broker proof harness is present.
#
# Drives the deployed conveyor (`tools.call` only) through a workspace with protected Python
# source roots and a writable Rust target: protected edits refused path_protected, analysis,
# multi-slice evaluation, repo_create, delivery, PR feedback; then asserts the run's
# `external_ref` is a coding job id and `tool_call` rows exist. Evidence:
# docs/evidence/coding-live-proof.json.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
exec python3 -I scripts/ci/tests/coding_live_proof.py "$@"
