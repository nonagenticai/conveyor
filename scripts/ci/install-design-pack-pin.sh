#!/usr/bin/env bash
# install-design-pack-pin.sh — install the base-pinned design-pack data snapshot (#3463).
#
# Resolves the immutable refs/tags/design-pack-data-at/<sha> tag at or below the PR base
# ($PACK_BASE_SHA, or the merge-base with origin/main) through resolve-design-pack-data.sh and
# installs that bundle commit. A tag never moves, so a concurrent publish cannot change what an
# older base resolves to. With no tag published yet at or below the base (bootstrap before the
# first publisher run), install the staging bundle refs/heads/design-pack-data as the pre-#3463
# gates did, so the pinned snapshot and the branch's regenerated evidence describe the same
# live record; the first publish after merge tags its main sha and ends the bootstrap.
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
  echo "install-design-pack-pin: no design-pack-data-at tag at or before the base — installing the staging bundle refs/heads/design-pack-data as bootstrap"
  PACK_DATA_PIN=0 bash scripts/ci/install-design-pack-data.sh refs/heads/design-pack-data
  exit 0
fi
echo "install-design-pack-pin: resolve-design-pack-data.sh failed (exit $rc)" >&2
exit "$rc"
