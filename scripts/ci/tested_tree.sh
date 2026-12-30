#!/usr/bin/env bash
# tested_tree.sh — name the file tree that this run tests (#4596).
#
# A pull request's run tests a trial merge with the base branch of that moment. A merge into a
# project branch has no merge queue, so its proof needs to know that the run tested the same files.
# The caller uploads the file as an artifact with the tree in its name.
#
# conveyor accepts a project branch only when the main commit it holds has this file, so keep its
# name.
#
# Usage: bash scripts/ci/tested_tree.sh <file>   (in a workflow step; sets the output `tree`)
set -euo pipefail
tree=$(git rev-parse --verify 'HEAD^{tree}')
printf '%s\n' "$tree" > "$1"
echo "tree=$tree" >> "$GITHUB_OUTPUT"
