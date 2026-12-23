#!/usr/bin/env bash
# install-design-pack-pin.sh — install the base-pinned design-pack data snapshot (#3463).
#
# Resolves the immutable refs/tags/design-pack-data-at/<sha> tag at or below the PR base
# ($PACK_BASE_SHA, or the merge-base with origin/main) through resolve-design-pack-data.sh and
# installs that bundle commit. The shared staging branch refs/heads/design-pack-data is never
# read here: it is publisher INPUT only, and a concurrent session moving it must not change
# what a PR gate validates against.
#
# With no tag published yet at or below the base (bootstrap before the first publisher run
# after this change lands), this exits 0 leaving the carried published ref's data half in
# place, naming that fallback on stderr.
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

sha=""
rc=0
sha="$(bash scripts/ci/resolve-design-pack-data.sh "$@")" || rc=$?
if [ "$rc" -eq 0 ] && [ -n "$sha" ]; then
  PACK_DATA_PIN=1 bash scripts/ci/install-design-pack-data.sh "$sha"
  exit 0
fi
if [ "$rc" -eq 3 ]; then
  echo "install-design-pack-pin: no design-pack-data-at tag at or before the base — carrying the published ref's data half"
  exit 0
fi
echo "install-design-pack-pin: resolve-design-pack-data.sh failed (exit $rc)" >&2
exit "$rc"
