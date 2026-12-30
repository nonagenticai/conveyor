#!/usr/bin/env bash
# gate-queue.sh — FIFO ticket queue for gate scripts (conveyor#3332).
#
# Replaces poll-race locks with an explicit ordered queue. Portable to bash 3.2 (macOS
# /bin/bash) and needs no flock: ordering and mutual exclusion rest on mkdir/mv atomicity.
#
# Usage:
#   gate-queue.sh acquire <queue-dir> --name <name> [--wait-seconds N] [--poll SECONDS]
#   gate-queue.sh release <queue-dir> --name <name>
#   gate-queue.sh status  <queue-dir>
#   gate-queue.sh --self-test
#
# acquire:
#   Creates <queue-dir>/tickets/<19-digit-epoch-nanos>-<name>.ticket with mkdir (atomic),
#   writes name/pid inside, then waits until it is the lexicographically-first live ticket
#   AND <queue-dir>/holder does not exist. It then atomically claims the slot with
#   mkdir <queue-dir>/holder and writes holder/{name,ticket,pid}.
#   Success prints:  gate-queue: acquired <name> ticket <ticket-id> waited <N>s   (stdout, 0)
#   Timeout prints:  GATE BUSY: gate queue held by <holder>; waited <N>s           (stderr, 75)
#                    and removes its own ticket.
#   --wait-seconds defaults to 600; --poll defaults to 0.5 (fractional sleeps allowed).
#
# release:
#   Removes <queue-dir>/holder only when it belongs to <name>/the caller's ticket, and
#   removes the caller's ticket(s). Idempotent. Prints: gate-queue: released <name> (exit 0).
#
# status:
#   Prints the current holder and the queued tickets in FIFO (lexicographic) order.
#
# Ownership and stale reclaim:
#   holder/pid is the pid of the caller, i.e. the long-lived gate script that invoked
#   `acquire` and will invoke `release` (normally $PPID). Bash forks a transient shell around
#   a captured/redirected command (`out=$(gate-queue.sh acquire ... 2>&1)`); the helper walks
#   up past ancestors running the exact same command line so that wrapper's pid, which dies
#   as soon as acquire returns, is never recorded. Override with GATE_QUEUE_OWNER_PID if the
#   gate is launched through a short-lived wrapper. If
#   holder/pid names a dead process (kill -0 fails), a waiter moves holder aside atomically
#   (holder.reap.<pid>), verifies the reaped pid is still the dead one, and removes it; a
#   live holder is never deleted and a raced live holder is restored. Tickets whose owner
#   pid is dead are pruned the same way so they cannot block the queue head.
#
# Layout:
#   <queue-dir>/tickets/<ticket-id>.ticket/{name,pid}
#   <queue-dir>/holder/{name,ticket,pid}
#
# Exit codes: 0 ok; 2 usage; 69 queue unusable; 75 GATE BUSY (acquire timeout).
set -uo pipefail

usage() {
  cat <<'EOF'
Usage:
  gate-queue.sh acquire <queue-dir> --name <name> [--wait-seconds N] [--poll SECONDS]
  gate-queue.sh release <queue-dir> --name <name>
  gate-queue.sh status  <queue-dir>
  gate-queue.sh --self-test

FIFO ticket queue for gate scripts (bash 3.2 compatible; mkdir/mv atomic primitives).
  acquire  take a ticket and wait for the lexicographically-first turn and a free holder;
           exit 0 on acquisition, 75 (GATE BUSY) on wait timeout, ticket removed.
  release  release the holder if it belongs to <name>/this caller; idempotent.
  status   show the current holder and queued tickets in order.
EOF
}

valid_name() {
  case "${1:-}" in
    ''|*[!A-Za-z0-9._-]*) return 1 ;;
  esac
  return 0
}

# Monotonic-ish (epoch nanoseconds) ticket prefix, zero-padded to 19 digits so plain
# lexicographic ordering is chronological. BSD date lacks %N; fall back to python3, perl,
# then whole seconds (still correctly ordered, just coarser).
now_ns() {
  local n
  n="$(date +%s%N 2>/dev/null || true)"
  case "$n" in ''|*[!0-9]*) n="" ;; esac
  if [ -z "$n" ] && command -v python3 >/dev/null 2>&1; then
    n="$(python3 -c 'import time; print(time.time_ns())' 2>/dev/null || true)"
    case "$n" in ''|*[!0-9]*) n="" ;; esac
  fi
  if [ -z "$n" ] && command -v perl >/dev/null 2>&1; then
    n="$(perl -MTime::HiRes=time -e 'printf "%d", time*1000000000' 2>/dev/null || true)"
    case "$n" in ''|*[!0-9]*) n="" ;; esac
  fi
  if [ -z "$n" ]; then
    n="$(date +%s)000000000"
  fi
  while [ "${#n}" -lt 19 ]; do
    n="0$n"
  done
  printf '%s\n' "$n"
}

# All ticket directory names, lexicographically sorted (LC_ALL=C).
sorted_tickets() {
  local tickets_dir="$1"
  ls -1 "$tickets_dir" 2>/dev/null | LC_ALL=C sort
}

# Print the lexicographically-first live ticket basename and prune tickets whose owner pid
# is known-dead. A ticket without a pid file yet (being created) is treated as live.
first_live_ticket() {
  local tickets_dir="$1" entry tdir tpid
  for entry in $(sorted_tickets "$tickets_dir"); do
    tdir="$tickets_dir/$entry"
    tpid="$(cat "$tdir/pid" 2>/dev/null || true)"
    if [ -n "$tpid" ] && ! kill -0 "$tpid" 2>/dev/null; then
      rm -rf "$tdir" 2>/dev/null || true
      continue
    fi
    printf '%s\n' "$entry"
    return 0
  done
  return 1
}

# Move a holder whose pid is dead aside atomically. Only the holder naming the observed
# dead pid is deleted; if a newer live owner raced in, put it back when the slot is free.
reclaim_stale_holder() {
  local queue="$1" dead_pid="$2"
  local tickets_dir="$queue/tickets" holder="$queue/holder"
  local reap n reaped_pid stale_ticket
  reap="$queue/holder.reap.$$"
  n=0
  while [ -e "$reap" ]; do
    n=$((n + 1))
    reap="$queue/holder.reap.$$.$n"
  done
  mv "$holder" "$reap" 2>/dev/null || return 1
  reaped_pid="$(cat "$reap/pid" 2>/dev/null || true)"
  if [ "$reaped_pid" = "$dead_pid" ]; then
    stale_ticket="$(cat "$reap/ticket" 2>/dev/null || true)"
    rm -rf "$reap"
    # Drop the dead holder's ticket so the queue advances; only the named ticket is touched.
    case "$stale_ticket" in
      ''|*/*|*..*) ;;
      *) rm -rf "$tickets_dir/$stale_ticket.ticket" "$tickets_dir/$stale_ticket" 2>/dev/null || true ;;
    esac
    return 0
  fi
  if [ ! -e "$holder" ]; then
    mv "$reap" "$holder" 2>/dev/null || true
  fi
  return 1
}

holder_label() {
  local queue="$1" hname hticket first
  if [ -d "$queue/holder" ]; then
    hname="$(cat "$queue/holder/name" 2>/dev/null || true)"
    if [ -n "$hname" ]; then
      printf '%s\n' "$hname"
      return 0
    fi
    hticket="$(cat "$queue/holder/ticket" 2>/dev/null || true)"
    if [ -n "$hticket" ]; then
      printf '%s\n' "$hticket"
      return 0
    fi
    printf 'unknown\n'
    return 0
  fi
  first="$(first_live_ticket "$queue/tickets" 2>/dev/null || true)"
  if [ -n "$first" ]; then
    printf 'queue head %s\n' "$first"
  else
    printf 'none\n'
  fi
}

process_args() {
  local p="$1" s
  s="$(ps -o args= -p "$p" 2>/dev/null || true)"
  if [ -z "$s" ]; then
    s="$(ps -o command= -p "$p" 2>/dev/null || true)"
  fi
  printf '%s\n' "$s"
}

process_ppid() {
  local p="$1" s
  s="$(ps -o ppid= -p "$p" 2>/dev/null || true)"
  s="$(printf '%s' "$s" | tr -d ' ')"
  case "$s" in ''|*[!0-9]*) return 0 ;; esac
  printf '%s\n' "$s"
}

# The pid recorded in holder/pid and ticket/pid. Normally $PPID (the calling gate script).
# Bash may insert a temporary forked shell for command substitution/redirection; such a
# wrapper shares the caller's exact argv and exits when the helper returns, so climb past
# ancestors with the same command line to the long-lived caller.
resolve_owner_pid() {
  local cur cur_args parent parent_args hops
  if [ -n "${GATE_QUEUE_OWNER_PID:-}" ]; then
    case "$GATE_QUEUE_OWNER_PID" in
      *[!0-9]*) ;;
      *) printf '%s\n' "$GATE_QUEUE_OWNER_PID"; return 0 ;;
    esac
  fi
  cur="${PPID:-$$}"
  case "$cur" in ''|*[!0-9]*) cur="$$" ;; esac
  cur_args="$(process_args "$cur")"
  hops=0
  while [ "$hops" -lt 8 ] && [ -n "$cur_args" ]; do
    parent="$(process_ppid "$cur")"
    if [ -z "$parent" ] || [ "$parent" -le 1 ]; then
      break
    fi
    parent_args="$(process_args "$parent")"
    if [ -z "$parent_args" ] || [ "$parent_args" != "$cur_args" ]; then
      break
    fi
    cur="$parent"
    hops=$((hops + 1))
  done
  printf '%s\n' "$cur"
}

do_acquire() {
  local queue="$1" name="$2" wait_s="$3" poll="$4"
  local tickets_dir="$queue/tickets" holder="$queue/holder"
  local owner_pid start_ns deadline_ns now_ns_val elapsed attempt ns ticket_id ticket_dir
  local first hpid label

  if ! mkdir -p "$tickets_dir" 2>/dev/null; then
    echo "gate-queue: cannot create $tickets_dir" >&2
    return 69
  fi

  owner_pid="$(resolve_owner_pid)"

  ticket_id=""
  ticket_dir=""
  attempt=0
  while :; do
    ns="$(now_ns)"
    if [ "$attempt" -gt 0 ]; then
      ns=$((ns + attempt))
    fi
    ticket_id="${ns}-${name}"
    ticket_dir="$tickets_dir/${ticket_id}.ticket"
    if mkdir "$ticket_dir" 2>/dev/null; then
      break
    fi
    attempt=$((attempt + 1))
    if [ "$attempt" -ge 200 ]; then
      echo "gate-queue: cannot allocate a ticket in $tickets_dir" >&2
      return 69
    fi
  done
  printf '%s\n' "$name" > "$ticket_dir/name"
  printf '%s\n' "$owner_pid" > "$ticket_dir/pid"

  start_ns="$(now_ns)"
  deadline_ns=$((10#$start_ns + 10#$wait_s * 1000000000))
  while :; do
    if [ -d "$holder" ] || [ -e "$holder" ]; then
      hpid="$(cat "$holder/pid" 2>/dev/null || true)"
      if [ -n "$hpid" ] && ! kill -0 "$hpid" 2>/dev/null; then
        if reclaim_stale_holder "$queue" "$hpid"; then
          continue
        fi
      fi
    else
      first="$(first_live_ticket "$tickets_dir" 2>/dev/null || true)"
      if [ "$first" = "${ticket_id}.ticket" ]; then
        if mkdir "$holder" 2>/dev/null; then
          printf '%s\n' "$name" > "$holder/name"
          printf '%s\n' "$ticket_id" > "$holder/ticket"
          printf '%s\n' "$owner_pid" > "$holder/pid"
          now_ns_val="$(now_ns)"
          elapsed=$(( (10#$now_ns_val - 10#$start_ns) / 1000000000 ))
          [ "$elapsed" -lt 0 ] && elapsed=0
          printf 'gate-queue: acquired %s ticket %s waited %ss\n' "$name" "$ticket_id" "$elapsed"
          return 0
        fi
      fi
    fi

    now_ns_val="$(now_ns)"
    if [ $((10#$now_ns_val)) -ge "$deadline_ns" ]; then
      rm -rf "$ticket_dir"
      label="$(holder_label "$queue")"
      printf 'GATE BUSY: gate queue held by %s; waited %ss\n' "$label" "$wait_s" >&2
      return 75
    fi
    sleep "$poll"
  done
}

do_release() {
  local queue="$1" name="$2"
  local holder="$queue/holder" tickets_dir="$queue/tickets"
  local owner_pid hname hticket hpid belongs aside n
  local reaped_name reaped_ticket reaped_pid ok_remove
  local entry tdir tpid

  owner_pid="$(resolve_owner_pid)"

  hname="$(cat "$holder/name" 2>/dev/null || true)"
  hticket="$(cat "$holder/ticket" 2>/dev/null || true)"
  hpid="$(cat "$holder/pid" 2>/dev/null || true)"

  belongs=0
  if [ -d "$holder" ]; then
    if [ -n "$hname" ] && [ "$hname" = "$name" ]; then
      belongs=1
    elif [ -z "$hname" ] && [ -n "$hticket" ]; then
      case "$hticket" in
        *-"$name"|*"-$name".ticket) belongs=1 ;;
      esac
    elif [ -z "$hname" ] && [ -z "$hticket" ] && [ -n "$hpid" ] && [ "$hpid" = "$owner_pid" ]; then
      belongs=1
    fi
  fi

  if [ "$belongs" -eq 1 ]; then
    aside="$queue/holder.release.$$"
    n=0
    while [ -e "$aside" ]; do
      n=$((n + 1))
      aside="$queue/holder.release.$$.$n"
    done
    if mv "$holder" "$aside" 2>/dev/null; then
      reaped_name="$(cat "$aside/name" 2>/dev/null || true)"
      reaped_ticket="$(cat "$aside/ticket" 2>/dev/null || true)"
      reaped_pid="$(cat "$aside/pid" 2>/dev/null || true)"
      ok_remove=0
      if [ -n "$reaped_name" ] && [ "$reaped_name" = "$name" ]; then
        ok_remove=1
      elif [ -z "$reaped_name" ] && [ -n "$reaped_ticket" ]; then
        case "$reaped_ticket" in
          *-"$name"|*"-$name".ticket) ok_remove=1 ;;
        esac
      elif [ -z "$reaped_name" ] && [ -z "$reaped_ticket" ] && [ "$reaped_pid" = "$owner_pid" ]; then
        ok_remove=1
      fi
      if [ "$ok_remove" -eq 1 ]; then
        if [ -n "$reaped_ticket" ]; then
          case "$reaped_ticket" in
            ''|*/*|*..*) ;;
            *) rm -rf "$tickets_dir/$reaped_ticket.ticket" "$tickets_dir/$reaped_ticket" ;;
          esac
        fi
        rm -rf "$aside"
      else
        if [ ! -e "$holder" ]; then
          mv "$aside" "$holder" 2>/dev/null || true
        fi
      fi
    fi
  fi

  # Remove the holder's ticket when the holder belonged to us. Otherwise (holder already
  # gone) remove tickets this caller owns by name and owner pid; a queued waiter with the
  # same name but a different pid is left alone.
  if [ -d "$tickets_dir" ]; then
    if [ "$belongs" -eq 1 ] && [ -n "$hticket" ]; then
      case "$hticket" in
        ''|*/*|*..*) ;;
        *) rm -rf "$tickets_dir/$hticket.ticket" "$tickets_dir/$hticket" ;;
      esac
    else
      for entry in $(sorted_tickets "$tickets_dir"); do
        tdir="$tickets_dir/$entry"
        [ -d "$tdir" ] || continue
        tpid="$(cat "$tdir/pid" 2>/dev/null || true)"
        case "$entry" in
          *-"$name".ticket)
            if [ "$tpid" = "$owner_pid" ]; then
              rm -rf "$tdir"
              continue
            fi
            ;;
        esac
      done
    fi
  fi

  printf 'gate-queue: released %s\n' "$name"
  return 0
}

do_status() {
  local queue="$1"
  local holder="$queue/holder" tickets_dir="$queue/tickets"
  local hname hticket hpid entry tdir tname tpid count

  if [ -d "$holder" ]; then
    hname="$(cat "$holder/name" 2>/dev/null || true)"
    hticket="$(cat "$holder/ticket" 2>/dev/null || true)"
    hpid="$(cat "$holder/pid" 2>/dev/null || true)"
    printf 'holder: %s (ticket %s, pid %s)\n' "${hname:-unknown}" "${hticket:-unknown}" "${hpid:-unknown}"
  else
    printf 'holder: none\n'
  fi
  printf 'queued:\n'
  count=0
  if [ -d "$tickets_dir" ]; then
    for entry in $(sorted_tickets "$tickets_dir"); do
      tdir="$tickets_dir/$entry"
      tname="$(cat "$tdir/name" 2>/dev/null || true)"
      tpid="$(cat "$tdir/pid" 2>/dev/null || true)"
      printf '  %s (name %s, pid %s)\n' "$entry" "${tname:-unknown}" "${tpid:-unknown}"
      count=$((count + 1))
    done
  fi
  if [ "$count" -eq 0 ]; then
    printf '  (none)\n'
  fi
  printf 'count: %s\n' "$count"
  return 0
}

self_test_dead_pid() {
  local p i
  for i in 1 2 3 4 5; do
    /bin/sh -c 'exit 0' &
    p=$!
    wait "$p" 2>/dev/null || true
    if ! kill -0 "$p" 2>/dev/null; then
      printf '%s\n' "$p"
      return 0
    fi
  done
  printf '999999\n'
}

self_test() {
  local tmp q rc out dead_pid fail=0

  tmp="$(mktemp -d "${TMPDIR:-/tmp}/gate-queue-selftest.XXXXXX")" || {
    echo "gate-queue: self-test: mktemp failed" >&2
    return 1
  }
  q="$tmp/queue"

  # 1. acquire, status, release.
  out="$(bash "$0" acquire "$q" --name selfa --wait-seconds 3 --poll 0.05 2>&1)"
  rc=$?
  case "$out" in
    "gate-queue: acquired selfa ticket "*" waited "*) [ "$rc" -eq 0 ] || fail=1 ;;
    *) fail=1 ;;
  esac
  if [ "$(cat "$q/holder/name" 2>/dev/null || true)" != "selfa" ]; then
    fail=1
  fi
  out="$(bash "$0" status "$q" 2>&1)"
  case "$out" in
    *"holder: selfa"*) ;;
    *) fail=1 ;;
  esac
  out="$(bash "$0" release "$q" --name selfa 2>&1)"
  rc=$?
  case "$out" in
    "gate-queue: released selfa"*) [ "$rc" -eq 0 ] || fail=1 ;;
    *) fail=1 ;;
  esac
  if [ -e "$q/holder" ]; then
    fail=1
  fi

  # 2. stale holder (dead pid) is reclaimed.
  dead_pid="$(self_test_dead_pid)"
  mkdir -p "$q/holder"
  printf 'stale-owner\n' > "$q/holder/name"
  printf '%s\n' "$dead_pid" > "$q/holder/pid"
  out="$(bash "$0" acquire "$q" --name selfb --wait-seconds 3 --poll 0.05 2>&1)"
  rc=$?
  case "$out" in
    "gate-queue: acquired selfb ticket "*" waited "*) [ "$rc" -eq 0 ] || fail=1 ;;
    *) fail=1 ;;
  esac
  if [ "$(cat "$q/holder/name" 2>/dev/null || true)" != "selfb" ]; then
    fail=1
  fi
  bash "$0" release "$q" --name selfb >/dev/null 2>&1 || fail=1
  if [ -e "$q/holder" ]; then
    fail=1
  fi

  rm -rf "$tmp"
  if [ "$fail" -eq 0 ]; then
    echo "gate-queue: self-test passed"
    return 0
  fi
  echo "gate-queue: self-test FAILED" >&2
  return 1
}

main() {
  local cmd queue name wait_s poll arg

  cmd="${1:-}"
  case "$cmd" in
    --self-test)
      shift
      self_test
      return $?
      ;;
    -h|--help)
      usage
      return 0
      ;;
    acquire|release|status)
      shift
      ;;
    '')
      usage >&2
      return 2
      ;;
    *)
      echo "gate-queue: unknown command: $cmd" >&2
      usage >&2
      return 2
      ;;
  esac

  if [ "$#" -lt 1 ]; then
    echo "gate-queue: missing <queue-dir>" >&2
    usage >&2
    return 2
  fi
  queue="$1"
  shift

  case "$cmd" in
    acquire)
      name=""
      wait_s=600
      poll=0.5
      while [ "$#" -gt 0 ]; do
        arg="$1"
        case "$arg" in
          --name)
            [ "$#" -ge 2 ] || { echo "gate-queue: --name needs a value" >&2; return 2; }
            name="$2"
            shift 2
            ;;
          --name=*)
            name="${arg#--name=}"
            shift
            ;;
          --wait-seconds)
            [ "$#" -ge 2 ] || { echo "gate-queue: --wait-seconds needs a value" >&2; return 2; }
            wait_s="$2"
            shift 2
            ;;
          --wait-seconds=*)
            wait_s="${arg#--wait-seconds=}"
            shift
            ;;
          --poll)
            [ "$#" -ge 2 ] || { echo "gate-queue: --poll needs a value" >&2; return 2; }
            poll="$2"
            shift 2
            ;;
          --poll=*)
            poll="${arg#--poll=}"
            shift
            ;;
          *)
            echo "gate-queue: unknown option: $arg" >&2
            usage >&2
            return 2
            ;;
        esac
      done
      if ! valid_name "$name"; then
        echo "gate-queue: --name must be non-empty [A-Za-z0-9._-]" >&2
        return 2
      fi
      case "$wait_s" in
        ''|*[!0-9]*)
          echo "gate-queue: --wait-seconds must be a non-negative integer" >&2
          return 2
          ;;
      esac
      case "$poll" in
        ''|*[!0-9.]*|*.*.*)
          echo "gate-queue: --poll must be a positive number" >&2
          return 2
          ;;
      esac
      case "$poll" in
        *[0-9]*) ;;
        *)
          echo "gate-queue: --poll must be a positive number" >&2
          return 2
          ;;
      esac
      do_acquire "$queue" "$name" "$wait_s" "$poll"
      return $?
      ;;
    release)
      name=""
      while [ "$#" -gt 0 ]; do
        arg="$1"
        case "$arg" in
          --name)
            [ "$#" -ge 2 ] || { echo "gate-queue: --name needs a value" >&2; return 2; }
            name="$2"
            shift 2
            ;;
          --name=*)
            name="${arg#--name=}"
            shift
            ;;
          *)
            echo "gate-queue: unknown option: $arg" >&2
            usage >&2
            return 2
            ;;
        esac
      done
      if ! valid_name "$name"; then
        echo "gate-queue: --name must be non-empty [A-Za-z0-9._-]" >&2
        return 2
      fi
      do_release "$queue" "$name"
      return $?
      ;;
    status)
      if [ "$#" -ne 0 ]; then
        echo "gate-queue: status takes only <queue-dir>" >&2
        return 2
      fi
      do_status "$queue"
      return $?
      ;;
  esac
  return 2
}

main "$@"
exit $?
