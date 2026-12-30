#!/usr/bin/env bash
# Offline self-test for scripts/ci/gate-queue.sh (conveyor#3332).
#
# Checks:
#   FIFO       three staggered concurrent acquires hold ~1s each; the acquisition order
#              recorded to a file equals the lexicographic ticket order.
#   EXCLUSION  events alternate ENTER/EXIT: no two holders run at once.
#   TIMEOUT    a waiting 4th acquire with --wait-seconds 1 while someone holds exits 75
#              with the GATE BUSY line, removes its own ticket and leaves the holder intact.
#   STALE      a holder whose pid file names a dead process is reclaimed.
# Offline, no network, no docker, completes in <10s.
#
# @verify=GATEFIX.8.1 — concurrent gates acquire the slot in ticket FIFO order with mutual exclusion
# @verify=GATEFIX.8.2 — a waiter that exceeds its wait exits 75 GATE BUSY without disturbing the holder
# @verify=GATEFIX.8.3 — a dead holder's stale lock is reclaimed and release is idempotent
#
# Usage: bash scripts/ci/tests/gate_queue.sh [GATEFIX.8.1|GATEFIX.8.2|GATEFIX.8.3]
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1
QUEUE="scripts/ci/gate-queue.sh"

WANT="${1:-}"
case "$WANT" in
  ""|GATEFIX.8.1|GATEFIX.8.2|GATEFIX.8.3) ;;
  *) echo "gate_queue: unknown argument: $WANT" >&2; exit 2 ;;
esac
want() { [ -z "$WANT" ] || [ "$WANT" = "$1" ]; }

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

make_dead_pid() {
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

START_EPOCH="$(date +%s)"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/gate-queue-test.XXXXXX")" || {
  echo "FAIL: mktemp" >&2
  exit 1
}
trap 'rm -rf "$TMP"' EXIT

Q="$TMP/q"
EVENTS="$TMP/events"
ERRORS="$TMP/errors"
: > "$EVENTS"
: > "$ERRORS"

if want GATEFIX.8.1; then
before81="$fail"
# ---------------------------------------------------------------- FIFO + mutual exclusion
# Three staggered concurrent acquirers. Each writes ENTER <name> <ticket> before holding for
# ~1s, then EXIT <name> before releasing, so the events file is the acquisition-order record
# and also proves mutual exclusion (ENTER/EXIT must strictly alternate).
for i in 1 2 3; do
  (
    name="worker$i"
    out="$(bash "$QUEUE" acquire "$Q" --name "$name" --wait-seconds 10 --poll 0.1 2>&1)"
    rc=$?
    if [ "$rc" -ne 0 ]; then
      printf 'acquire %s rc=%s out=%s\n' "$name" "$rc" "$out" >> "$ERRORS"
      exit 0
    fi
    ticket="$(printf '%s\n' "$out" | awk '{ for (j = 1; j <= NF; j++) if ($j == "ticket") { print $(j + 1); exit } }')"
    if [ -z "$ticket" ]; then
      printf 'no ticket %s out=%s\n' "$name" "$out" >> "$ERRORS"
      exit 0
    fi
    printf 'ENTER %s %s\n' "$name" "$ticket" >> "$EVENTS"
    sleep 1
    printf 'EXIT %s\n' "$name" >> "$EVENTS"
    rel_out="$(bash "$QUEUE" release "$Q" --name "$name" 2>&1)"
    rrc=$?
    if [ "$rrc" -ne 0 ]; then
      printf 'release %s rc=%s out=%s\n' "$name" "$rrc" "$rel_out" >> "$ERRORS"
    fi
  ) &
  if [ "$i" -lt 3 ]; then
    sleep 0.3
  fi
done
wait

if [ -s "$ERRORS" ]; then
  bad "workers: $(tr '\n' ';' < "$ERRORS")"
else
  ok "workers: three staggered acquire/hold/release cycles completed"
fi

enters="$(grep -c '^ENTER ' "$EVENTS" 2>/dev/null || true)"
exits="$(grep -c '^EXIT ' "$EVENTS" 2>/dev/null || true)"
if [ "$enters" = "3" ] && [ "$exits" = "3" ]; then
  ok "events: 3 ENTER and 3 EXIT recorded"
else
  bad "events: enters=$enters exits=$exits"
fi

awk '$1 == "ENTER" { print $3 }' "$EVENTS" > "$TMP/acquired-order"
LC_ALL=C sort "$TMP/acquired-order" > "$TMP/ticket-order"
distinct="$(LC_ALL=C sort -u "$TMP/acquired-order" | wc -l | tr -d ' ')"
if [ "$enters" = "3" ] && [ "$distinct" = "3" ] && cmp -s "$TMP/ticket-order" "$TMP/acquired-order"; then
  ok "FIFO: acquisition order matches sorted ticket order ($(tr '\n' ' ' < "$TMP/acquired-order"))"
else
  bad "FIFO: acquired=$(tr '\n' ' ' < "$TMP/acquired-order") sorted=$(tr '\n' ' ' < "$TMP/ticket-order") distinct=$distinct"
fi

awk '
  $1 == "ENTER" {
    if (inhold) { print "overlap: " $2 " entered while " holder " held"; bad = 1 }
    if (seen[$2]++) { print "duplicate ENTER: " $2; bad = 1 }
    inhold = 1; holder = $2; nenter++; next
  }
  $1 == "EXIT" {
    if (!inhold) { print "EXIT without ENTER: " $2; bad = 1 }
    else if (holder != $2) { print "EXIT mismatch: holder=" holder " exit=" $2; bad = 1 }
    inhold = 0; holder = ""; nexit++; next
  }
  END {
    if (inhold) { print "unclosed hold: " holder; bad = 1 }
    if (nenter != 3) { print "expected 3 ENTER, saw " nenter; bad = 1 }
    if (nexit != 3) { print "expected 3 EXIT, saw " nexit; bad = 1 }
    if (bad) exit 1
  }
' "$EVENTS" > "$TMP/exclusion.out" 2>&1
erc=$?
if [ "$erc" -eq 0 ]; then
  ok "EXCLUSION: ENTER/EXIT strictly alternate (no overlapping holders)"
else
  bad "EXCLUSION: $(tr '\n' ';' < "$TMP/exclusion.out")"
fi

leftover="$(ls -A "$Q/tickets" 2>/dev/null || true)"
if [ ! -e "$Q/holder" ] && [ -z "$leftover" ]; then
  ok "release: holder and tickets removed after all workers released"
else
  bad "release: holder=$(test -e "$Q/holder" && echo present || echo absent) leftover=$leftover"
fi
if [ "$fail" = "$before81" ]; then
  echo "ok: GATEFIX.8.1 concurrent gates acquire the slot in ticket FIFO order with mutual exclusion"
else
  echo "FAIL: GATEFIX.8.1 concurrent gates did not acquire the slot in ticket FIFO order with mutual exclusion"
fi
fi

if want GATEFIX.8.2; then
before82="$fail"
# ---------------------------------------------------------------- timeout while held
: > "$ERRORS"
(
  name="holdA"
  out="$(bash "$QUEUE" acquire "$Q" --name "$name" --wait-seconds 10 --poll 0.05 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    printf 'holdA acquire rc=%s out=%s\n' "$rc" "$out" >> "$ERRORS"
    exit 1
  fi
  sleep 2
  bash "$QUEUE" release "$Q" --name "$name" >/dev/null 2>&1
) &
hold_job=$!

waiting=0
while [ "$waiting" -lt 100 ] && [ "$(cat "$Q/holder/name" 2>/dev/null || true)" != "holdA" ]; do
  sleep 0.05
  waiting=$((waiting + 1))
done
if [ "$(cat "$Q/holder/name" 2>/dev/null || true)" = "holdA" ]; then
  ok "TIMEOUT: background holder holdA acquired"
else
  bad "TIMEOUT: background holder holdA did not acquire"
fi

wout="$(bash "$QUEUE" acquire "$Q" --name waiterB --wait-seconds 1 --poll 0.1 2>&1)"
wrc=$?
busy_msg=0
case "$wout" in
  *"GATE BUSY: gate queue held by holdA; waited 1s"*) busy_msg=1 ;;
esac
if [ "$wrc" -eq 75 ] && [ "$busy_msg" -eq 1 ]; then
  ok "TIMEOUT: waiting 4th acquire exited 75 with the GATE BUSY line"
else
  bad "TIMEOUT: rc=$wrc out=$wout"
fi

if [ "$(cat "$Q/holder/name" 2>/dev/null || true)" = "holdA" ]; then
  ok "TIMEOUT: live holder holdA was left intact"
else
  bad "TIMEOUT: holder changed after waiter timeout: $(cat "$Q/holder/name" 2>/dev/null || echo missing)"
fi
if ls -1 "$Q/tickets" 2>/dev/null | grep -q 'waiterB'; then
  bad "TIMEOUT: timed-out waiterB ticket still queued"
else
  ok "TIMEOUT: timed-out waiterB ticket removed"
fi

wait "$hold_job" 2>/dev/null
hrc=$?
if [ "$hrc" -ne 0 ] || [ -s "$ERRORS" ]; then
  bad "TIMEOUT: background holder failed: $(cat "$ERRORS" 2>/dev/null)"
else
  ok "TIMEOUT: background holder released cleanly"
fi

leftover="$(ls -A "$Q/tickets" 2>/dev/null || true)"
if [ ! -e "$Q/holder" ] && [ -z "$leftover" ]; then
  ok "TIMEOUT: queue empty after holder release"
else
  bad "TIMEOUT: holder=$(test -e "$Q/holder" && echo present || echo absent) leftover=$leftover"
fi
if [ "$fail" = "$before82" ]; then
  echo "ok: GATEFIX.8.2 a waiter that exceeds its wait exits 75 GATE BUSY without disturbing the holder"
else
  echo "FAIL: GATEFIX.8.2 a waiter that exceeds its wait did not exit 75 GATE BUSY cleanly"
fi
fi

if want GATEFIX.8.3; then
before83="$fail"
# ---------------------------------------------------------------- stale holder reclaim
Q3="$TMP/q-stale"
stale_ticket="0000000000000000001-stale-owner"
dead_pid="$(make_dead_pid)"
mkdir -p "$Q3/tickets/$stale_ticket.ticket" "$Q3/holder"
printf 'stale-owner\n' > "$Q3/tickets/$stale_ticket.ticket/name"
printf '%s\n' "$dead_pid" > "$Q3/tickets/$stale_ticket.ticket/pid"
printf 'stale-owner\n' > "$Q3/holder/name"
printf '%s\n' "$stale_ticket" > "$Q3/holder/ticket"
printf '%s\n' "$dead_pid" > "$Q3/holder/pid"

sout="$(bash "$QUEUE" acquire "$Q3" --name fresh --wait-seconds 3 --poll 0.1 2>&1)"
src=$?
fresh_name="$(cat "$Q3/holder/name" 2>/dev/null || true)"
if [ "$src" -eq 0 ] && [ "$fresh_name" = "fresh" ]; then
  case "$sout" in
    "gate-queue: acquired fresh ticket "*) ok "STALE: dead holder reclaimed and fresh acquire succeeded" ;;
    *) bad "STALE: unexpected acquire output: $sout" ;;
  esac
else
  bad "STALE: rc=$src holder=$fresh_name out=$sout"
fi

if [ -e "$Q3/tickets/$stale_ticket.ticket" ]; then
  bad "STALE: dead holder's ticket still present"
else
  ok "STALE: dead holder's ticket removed"
fi

# A non-owner release must not remove the live holder.
bash "$QUEUE" release "$Q3" --name other-owner >/dev/null 2>&1
if [ "$(cat "$Q3/holder/name" 2>/dev/null || true)" = "fresh" ]; then
  ok "STALE: a non-owner release leaves the holder intact"
else
  bad "STALE: a non-owner release disturbed the holder"
fi

bash "$QUEUE" release "$Q3" --name fresh >/dev/null 2>&1
leftover="$(ls -A "$Q3/tickets" 2>/dev/null || true)"
if [ ! -e "$Q3/holder" ] && [ -z "$leftover" ]; then
  ok "STALE: fresh released and queue cleaned"
else
  bad "STALE: holder=$(test -e "$Q3/holder" && echo present || echo absent) leftover=$leftover"
fi
# Releasing twice is a no-op that still exits 0 and leaves the queue clean.
bash "$QUEUE" release "$Q3" --name fresh >/dev/null 2>&1; rrc=$?
leftover="$(ls -A "$Q3/tickets" 2>/dev/null || true)"
if [ "$rrc" -eq 0 ] && [ ! -e "$Q3/holder" ] && [ -z "$leftover" ]; then
  ok "STALE: releasing twice is a no-op"
else
  bad "STALE: second release rc=$rrc holder=$(test -e "$Q3/holder" && echo present || echo absent) leftover=$leftover"
fi
if [ "$fail" = "$before83" ]; then
  echo "ok: GATEFIX.8.3 a dead holder's stale lock is reclaimed and release is idempotent"
else
  echo "FAIL: GATEFIX.8.3 stale holder reclaim or idempotent release failed"
fi
fi

# ---------------------------------------------------------------- bound
END_EPOCH="$(date +%s)"
elapsed=$((END_EPOCH - START_EPOCH))
if [ "$elapsed" -lt 10 ]; then
  ok "BOUND: total elapsed ${elapsed}s (<10s)"
else
  bad "BOUND: total elapsed ${elapsed}s (>=10s)"
fi

if [ "$fail" -eq 0 ]; then
  echo "gate_queue: all checks passed (${elapsed}s)"
else
  echo "gate_queue: FAILED"
fi
exit "$fail"
