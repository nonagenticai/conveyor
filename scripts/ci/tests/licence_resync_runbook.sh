#!/usr/bin/env bash
# licence_resync_runbook.sh — the stale-entitlement refusal names the sanctioned resync route,
# and the runbook documents the job, its schedule and the manual trigger (#2012).
#
#   bash scripts/ci/tests/licence_resync_runbook.sh
#
# @verify=LICROUTE.2  the runbook names licence.sync, its five-minute cron, the schedule and
#                     worker sources, jobs.retry and schedules.upsert; every repo path it cites
#                     in backticks exists; the refusal message's source names licence.sync and
#                     licence-resync.md.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

RUNBOOK="docs/runbooks/licence-resync.md"
SOURCE="crates/auth/src/licence.rs"
pass=0
fail=0
ok() { pass=$((pass + 1)); }
bad() { fail=$((fail + 1)); echo "FAIL [$1]"; }

if [ -f "$RUNBOOK" ]; then
  ok
else
  bad "the runbook $RUNBOOK is absent"
fi

# LICROUTE.2: the runbook names the job, its schedule and the manual actions.
for needle in \
  'licence.sync' \
  '*/5 * * * *' \
  'crates/store/src/schedule.rs' \
  'apps/server/src/worker.rs' \
  'jobs.retry' \
  'schedules.upsert' \
  'docs/runbooks/licence-resync.md'; do
  if grep -qF "$needle" "$RUNBOOK"; then
    ok
  else
    bad "the runbook does not name $needle"
  fi
done

# LICROUTE.2: every repo path the runbook cites in backticks still exists in the tree.
for path in \
  docs/runbooks/licence-resync.md \
  crates/auth/src/licence.rs \
  crates/store/src/licence.rs \
  crates/store/src/schedule.rs \
  apps/server/src/worker.rs \
  crates/api/src/routes/platform.rs \
  scripts/ci/tests/walk_game_e2e.sh; do
  if grep -qF "\`$path\`" "$RUNBOOK"; then
    ok
  else
    bad "the runbook does not cite \`$path\` in backticks"
  fi
  if [ -e "$path" ]; then
    ok
  else
    bad "the runbook cites $path, which does not exist"
  fi
done

# LICROUTE.2: the refusal message itself names the job and the runbook.
if grep -qF 'licence.sync' "$SOURCE"; then
  ok
else
  bad "$SOURCE does not name licence.sync"
fi
if grep -qF 'licence-resync.md' "$SOURCE"; then
  ok
else
  bad "$SOURCE does not name licence-resync.md"
fi

echo "licence_resync_runbook: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
