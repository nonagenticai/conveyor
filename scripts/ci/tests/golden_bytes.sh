#!/usr/bin/env bash
# @verify=VER9.2.1 @verify=VER9.2.2 — the golden-byte tool, proved offline.
#
# The live acceptance is recorded on the PR: generate + verify against the deployed revision.
# What CI can run on every pull request is this test, and it needs no network: the tool's own
# self-test serves a fixture on 127.0.0.1 (a fresh request_id per problem response, a mutable
# design body) and asserts that generate writes the manifest, verify passes across the changing
# request ids, and a one-byte mutation exits 1 naming the drifted target. The checked-in manifest
# is then checked offline against its body files.
#
#   bash scripts/ci/tests/golden_bytes.sh
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 -I scripts/golden-bytes.py selftest
python3 -I scripts/golden-bytes.py manifest-check --manifest golden/served/manifest.json
