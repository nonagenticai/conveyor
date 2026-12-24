#!/usr/bin/env bash
# acceptance_contexts.sh — the acceptance harness judges each required context on its LATEST
# check run on the sha; an earlier success never masks a later failure.
#
# @verify=ACCTX.1 — a duplicate context is judged on its latest run: an earlier success cannot
#   mask a later failure.
# @verify=ACCTX.2 — an absent or unfinished context is red, never a pass.
# @verify=ACCTX.3 — an intentional path-filter or event skip is accepted only on evidence; a skip
#   that should have run and a genuinely missing context stay red.
# @verify=ACCTX.4 — a service-image push skip is accepted when the changed paths select a
#   non-empty publish-service-images matrix via scripts/ci/service-images-affected.py.
# @verify=ACCTX.5 — a service-image push skip is red when the changed paths select an empty
#   service matrix (the job should have run).
# @verify=ACCTX.6 — the acceptance self-test and these harness assertions pass for both cases.
#
# The behaviour lives in `scripts/acceptance.py context_verdict`; the self-test drives it with
# synthetic duplicate runs, because the live failure (2026-12-10 on main 75fd451e: the
# merge-queue run's successes masked the later push run's red `checks`, `image` and
# `design-pack`) is an input the test cannot manufacture on GitHub. ACCTX.3 covers the 2026-12-16
# scheduled failure (run 49857741208 on 4c00efab90a7): `service-image` and `design-pack` were
# `skipped` because the workflow excludes merge_group and the commit changed no design input —
# not because a required context was missing or failed. ACCTX.4/ACCTX.5 cover the 2026-12-17
# scheduled failure (run 50061915107 on 62564aa6791f): `service-image` was skipped on a main
# push by design because the publish matrix was non-empty (#2938).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

if ! out="$(python3 -I scripts/acceptance.py --self-test)"; then
  echo "FAIL: the acceptance self-test did not pass" >&2
  exit 1
fi
status=0
if ! grep -qF "a duplicate context is judged on its latest run: an earlier success cannot mask a later failure" <<<"$out"; then
  echo "FAIL: ACCTX.1 a duplicate context is judged on its latest run" >&2
  status=1
fi
if ! grep -qF "an unfinished latest run is pending, never a pass" <<<"$out"; then
  echo "FAIL: ACCTX.2 a pending latest run is red" >&2
  status=1
fi
if ! grep -qF "an absent context has no run and is red" <<<"$out"; then
  echo "FAIL: ACCTX.2 an absent context is red" >&2
  status=1
fi
if ! grep -qF "an intentional path-filter skip is accepted when no design input changed" <<<"$out"; then
  echo "FAIL: ACCTX.3 an intentional path-filter skip is accepted" >&2
  status=1
fi
if ! grep -qF "a skipped path-gated context is red when its inputs changed and it should have run" <<<"$out"; then
  echo "FAIL: ACCTX.3 a skipped context that should have run is red" >&2
  status=1
fi
if ! grep -qF "a path-gated skip is red when the workflow event is unreadable" <<<"$out"; then
  echo "FAIL: ACCTX.3 an unreadable workflow event cannot justify a path skip" >&2
  status=1
fi
if ! grep -qF "a path-gated skip is red on workflow_dispatch" <<<"$out"; then
  echo "FAIL: ACCTX.3 workflow_dispatch cannot justify a path skip" >&2
  status=1
fi
if ! grep -qF "a failed merge-queue run never justifies a push skip" <<<"$out"; then
  echo "FAIL: ACCTX.3 a failed merge-queue run cannot justify a push skip" >&2
  status=1
fi
if ! grep -qF "a pending merge-queue run never justifies a push skip" <<<"$out"; then
  echo "FAIL: ACCTX.3 a pending merge-queue run cannot justify a push skip" >&2
  status=1
fi
if ! grep -qF "an event-level designed skip is accepted on its declared event" <<<"$out"; then
  echo "FAIL: ACCTX.3 a declared event skip is accepted only on its event" >&2
  status=1
fi
if ! grep -qF "an event-level designed skip is red on an event where the context should have run" <<<"$out"; then
  echo "FAIL: ACCTX.3 a skip on an applying event is red" >&2
  status=1
fi
if ! grep -qF "a missing context is still red when skip rules are declared" <<<"$out"; then
  echo "FAIL: ACCTX.3 a missing context is still red" >&2
  status=1
fi
if grep -qF "a service-image push skip is accepted when the changed paths select a service matrix" <<<"$out" \
   && grep -qF "the push skip matrix predicate follows the workflow service-images classifier" <<<"$out" \
   && grep -qF "a service-image push skip is accepted after an earlier success on the same commit" <<<"$out"; then
  echo "ok: ACCTX.4 a service-image push skip with a non-empty publish matrix is accepted"
else
  echo "FAIL: ACCTX.4 a service-image push skip with a non-empty publish matrix must be accepted" >&2
  status=1
fi
if grep -qF "a service-image push skip is red when the changed paths select no service images" <<<"$out" \
   && grep -qF "a service-image push skip is red when the changed paths cannot be read" <<<"$out" \
   && grep -qF "a service-image skip on workflow_dispatch is red even with a service matrix" <<<"$out" \
   && grep -qF "a service-image failure is red even with a service matrix" <<<"$out"; then
  echo "ok: ACCTX.5 a service-image push skip with an empty publish matrix is red"
else
  echo "FAIL: ACCTX.5 a service-image push skip with an empty publish matrix must be red" >&2
  status=1
fi
if [ "$status" -ne 0 ]; then
  exit 1
fi
echo "ok: ACCTX.6 the acceptance self-test and harness assertions pass"
echo "acceptance_contexts: ok — the latest run per context decides; absent and pending are red; intentional skips must be proven"
