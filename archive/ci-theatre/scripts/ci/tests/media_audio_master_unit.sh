#!/usr/bin/env bash
# @verify=AUD.P1.1 — the delivery pass applies the measured gain and a limiter at the ceiling.
#
# Runs the unit test through the sanctioned guarded runner: a bare compiling `cargo` is denied on
# this estate, so the test is executed via cargo-guard and its exit code is the verdict.
set -euo pipefail
python3 "$HOME/.claude/scripts/cargo-guard.py" test -p conveyor-media --lib \
  the_delivery_pass_applies_the_measured_gain
