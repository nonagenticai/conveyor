#!/usr/bin/env bash
# install-design-pack-pin.sh — install the pinned design-pack data snapshot (#3463, #3590).
#
# Resolves through resolve-design-pack-data.sh: first the snapshot-refresh pin at
# docs/evidence/design-pack-snapshot-pin.json when the branch carries one (the immutable bundle
# commit its records were generated from, manifest sha verified), else the immutable
# refs/tags/design-pack-data-at/<sha> tag at or below the PR base ($PACK_BASE_SHA, or the
# merge-base with origin/main), and installs that bundle commit. Neither a tag nor a pin commit
# moves, so a concurrent publish cannot change what an older base or a refresh PR resolves to.
# With no pin and no tag published yet at or below the base (bootstrap before the first
# publisher run), resolve the staging bundle refs/heads/design-pack-data to its tip commit and
# install that commit in pin mode (a commit, never a branch ref), so the snapshot and the
# branch's regenerated evidence describe the same live record; the first publish after merge
# tags its main sha and ends the bootstrap.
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
  # #3479 bootstrap: no immutable tag exists yet. Resolve the staging bundle tip to its commit
  # now and install that commit in pin mode (a commit, never a branch ref, so the pin-mode
  # branch-ref refusal in install-design-pack-data.sh stays in force). The first successful
  # publish on main tags its sha and ends this window.
  echo "install-design-pack-pin: no design-pack-data-at tag at or before the base — installing the staging bundle tip as bootstrap"
  if git fetch -q origin "+refs/heads/design-pack-data:refs/remotes/origin/design-pack-data" 2>/dev/null; then
    staging="$(git rev-parse --verify --quiet 'refs/remotes/origin/design-pack-data^{commit}' 2>/dev/null || true)"
  else
    # No reachable origin (e.g. the remote gate host): use the local refs/heads staging tip
    # the gate wrapper pushed, never a stale remote-tracking ref.
    staging="$(git rev-parse --verify --quiet 'refs/heads/design-pack-data^{commit}' 2>/dev/null || true)"
  fi
  if [ -z "$staging" ]; then
    echo "install-design-pack-pin: bootstrap needs refs/heads/design-pack-data on origin or this checkout; neither resolved" >&2
    exit 1
  fi
  PACK_DATA_PIN=1 bash scripts/ci/install-design-pack-data.sh "$staging"
  exit 0
fi
echo "install-design-pack-pin: resolve-design-pack-data.sh failed (exit $rc)" >&2
exit "$rc"
