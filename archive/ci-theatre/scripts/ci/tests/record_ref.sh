#!/usr/bin/env bash
# #1022: the `record-live` tree must carry both nested record paths. The publisher's step never
# runs on a pull request, so this executes the production builder against the committed record.
# `git mktree` refused the same path (measured 2026-11-30); a green static lint could not see it.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
export GIT_AUTHOR_NAME="record-ref test"
export GIT_AUTHOR_EMAIL="record-ref@example.invalid"
export GIT_COMMITTER_NAME="record-ref test"
export GIT_COMMITTER_EMAIL="record-ref@example.invalid"
commit=$(bash scripts/build-record-ref.sh \
  docs/design/data/standards.json \
  docs/design/data/standards.js \
  "record-ref test")
paths=$(git ls-tree -r --name-only "$commit")
printf '%s\n' "$paths" | grep -qx 'docs/design/data/standards.json'
printf '%s\n' "$paths" | grep -qx 'docs/design/data/standards.js'
echo "record-ref: the tree carries docs/design/data/standards.{json,js}"
