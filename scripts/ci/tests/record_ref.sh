#!/usr/bin/env bash
# #1022: the `record-live` tree must carry both nested record paths. The publisher's step never
# runs on a pull request, so this executes the production builder on two fixture record files.
# `git mktree` refused the same path (measured 2026-11-30); a green static lint could not see it.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
export GIT_AUTHOR_NAME="record-ref test"
export GIT_AUTHOR_EMAIL="record-ref@example.invalid"
export GIT_COMMITTER_NAME="record-ref test"
export GIT_COMMITTER_EMAIL="record-ref@example.invalid"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/record-ref.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
printf '{"schema":"fixture"}\n' >"$tmp/standards.json"
printf 'window.FIXTURE = {};\n' >"$tmp/standards.js"
commit=$(bash scripts/build-record-ref.sh "$tmp/standards.json" "$tmp/standards.js" "record-ref test")
for name in standards.json standards.js; do
  git show "$commit:docs/design/data/$name" | cmp -s - "$tmp/$name" \
    || { echo "FAIL: the record ref does not carry docs/design/data/$name" >&2; exit 1; }
done
echo "record_ref: the ref carries both record files at their nested paths"
