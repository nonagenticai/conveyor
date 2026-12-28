#!/usr/bin/env bash
# The service-image matrix names every research binary, and a change under
# apps/research selects all three. This is the static half of #1743's scenario:
# the image is built and published on the merge; the live half (the deployed pod
# answering GET /api/discovery/sources with nine adapters) is measured on
# gitops-production#5602 and recorded on the issue.
#
# @verify=discovery-image-published
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

out="$(python3 scripts/ci/service-images-affected.py --self-test)"
grep -qx 'ok svc-per-app-research: 3 row(s)' <<<"$out"
grep -qx 'ok svc-shared-docker: 8 row(s)' <<<"$out"
grep -qx 'ok svc-failsafe: 8 row(s)' <<<"$out"
