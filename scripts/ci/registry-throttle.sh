#!/usr/bin/env bash
# registry-throttle.sh — decide whether an issue-registry trigger is a no-op.
#
# usage: registry-throttle.sh <event_name> <now_epoch> <updated_epoch|empty> [window_seconds]
#                              [created_epoch|empty] [max_age_seconds]
#                              [checks_failing|empty] [registry_age|empty] [push_threshold|empty]
#
# Prints "skip" when the open generated PR was updated inside the window and the trigger is not
# a manual dispatch; otherwise "run". The optional hard-age pair (#3674) returns "run" when the
# open refresh PR is older than max_age_seconds even if updatedAt is recent: an open PR that is
# red or stale must not block every later refresh forever. checks_failing=1 (#3775) returns
# "run" regardless of the updatedAt window so a red open refresh PR is superseded immediately.
# On the `push` event, registry_age below push_threshold (#3775) returns "skip": a merged fresh
# registry must never spawn the next refresh (#3344). Kept out of the workflow so the decision
# is self-tested without a runner: scripts/ci/tests/registry_throttle.sh.
#
# A burst of label events used to force-push the one automation branch five times in 20 minutes,
# restarting the required suite each time and starving the shared runner pool (measured on PR
# #942, 2026-11-28). This gate makes the burst one push.
set -euo pipefail

event="${1:?usage: registry-throttle.sh <event> <now_epoch> <updated_epoch|empty> [window_seconds]}"
now="${2:?the current epoch is required}"
updated="${3:-}"
window="${4:-1800}"
created="${5:-}"
max_age="${6:-}"
checks_failing="${7:-}"
registry_age="${8:-}"
push_threshold="${9:-}"

case "$now" in ''|*[!0-9]*) echo "registry-throttle: now must be an epoch, got '$now'" >&2; exit 2 ;; esac
case "$window" in ''|*[!0-9]*) echo "registry-throttle: window must be seconds, got '$window'" >&2; exit 2 ;; esac
if [ -n "$updated" ]; then
  case "$updated" in *[!0-9]*) echo "registry-throttle: updated must be an epoch or empty, got '$updated'" >&2; exit 2 ;; esac
fi
if [ -n "$created" ]; then
  case "$created" in *[!0-9]*) echo "registry-throttle: created must be an epoch or empty, got '$created'" >&2; exit 2 ;; esac
fi
if [ -n "$max_age" ]; then
  case "$max_age" in *[!0-9]*) echo "registry-throttle: max_age must be seconds, got '$max_age'" >&2; exit 2 ;; esac
fi
case "$checks_failing" in ''|0|1) ;; *)
  echo "registry-throttle: checks_failing must be 0, 1 or empty, got '$checks_failing'" >&2
  exit 2 ;;
esac
if [ -n "$registry_age" ]; then
  case "$registry_age" in *[!0-9]*) echo "registry-throttle: registry_age must be seconds or empty, got '$registry_age'" >&2; exit 2 ;; esac
fi
if [ -n "$push_threshold" ]; then
  case "$push_threshold" in *[!0-9]*) echo "registry-throttle: push_threshold must be seconds or empty, got '$push_threshold'" >&2; exit 2 ;; esac
fi

# A manual dispatch is the operator's explicit "refresh now"; never throttle it.
if [ "$event" = "workflow_dispatch" ]; then
  echo run
  exit 0
fi
# Push age gate (#3775): on push: main a committed registry younger than the threshold is a
# no-op, so a merged refresh PR (fresh registry) cannot spawn the next refresh (#3344).
if [ "$event" = "push" ] && [ -n "$registry_age" ] && [ -n "$push_threshold" ] \
  && [ "$registry_age" -lt "$push_threshold" ]; then
  echo skip
  exit 0
fi
# No open generated PR: there is nothing whose checks a push would restart.
if [ -z "$updated" ]; then
  echo run
  exit 0
fi
# Red override (#3775): a failing open refresh PR is superseded now, not after the burst window.
if [ "$checks_failing" = "1" ]; then
  echo run
  exit 0
fi
# Hard-age override (#3674): a refresh PR older than max_age is stale whatever its updatedAt.
if [ -n "$created" ] && [ -n "$max_age" ] && [ $((now - created)) -ge "$max_age" ]; then
  echo run
  exit 0
fi
# Strictly younger than the window is a skip; exactly the window is due.
if [ $((now - updated)) -lt "$window" ]; then
  echo skip
else
  echo run
fi
