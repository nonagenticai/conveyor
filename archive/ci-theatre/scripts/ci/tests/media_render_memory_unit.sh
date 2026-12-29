#!/usr/bin/env bash
# @verify=MEM.P1.1 — the render kinds declare the memory their ffmpeg run needs.
#
# Runs the unit test through the sanctioned guarded runner: a bare compiling `cargo` is denied on
# this estate, so the test is executed via cargo-guard and its exit code is the verdict.
set -euo pipefail
python3 "$HOME/.claude/scripts/cargo-guard.py" test -p conveyor-actions --lib \
  media::tests::the_render_kinds_declare_their_memory
