#!/usr/bin/env bash
# generate_standards.sh — the standards generator's #1928 acceptance cases.
#
#   bash scripts/ci/tests/generate_standards.sh
#
# The assertions live in the generator's --self-test; this runner is the test the PR contract
# binds the ids to (the generator itself is not a test file).
#
#   @verify=STD5B.P1.1 a card with a terminal run is evidenced, naming its status and pointer
#   @verify=STD5B.P1.2 a card whose only run is running or queued proves nothing
#   @verify=STD5B.P1.3 a card with no runs has no evidence subject
#   @verify=STD5B.P2.1 an in-flight project carrying an epic document is instanced
#   @verify=STD5B.P2.2 a closed or archived project is not instanced
#   @verify=STD5B.P2.3 the existing epic document evidences the subject
#   @verify=E1 an in-flight project with no epic document is instanced absent (#1950)
#   @verify=E2 an in-flight project whose epic document is published is evidenced (#1950)
#   @verify=E3 a closed project carrying an epic document is not instanced (#1950)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

exec python3 scripts/generate-standards.py --self-test
