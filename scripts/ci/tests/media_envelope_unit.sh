#!/usr/bin/env bash
# @verify=DSO.P1.1 — a two-output media envelope declares a total-output cap covering its outputs.
#
# Runs the unit test through the sanctioned guarded runner: a bare compiling `cargo` is denied on
# this estate, so the test is executed via cargo-guard and its exit code is the verdict.
set -euo pipefail
python3 "$HOME/.claude/scripts/cargo-guard.py" test -p conveyor-actions --lib \
  media::tests::a_multi_output_envelope_declares_its_total
