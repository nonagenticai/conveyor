#!/usr/bin/env bash
# mem-guard.sh — swap headroom and memory evidence for a heavy compile on a hosted runner (#4584).
#
#   bash scripts/ci/mem-guard.sh swap            # add a swap file; best effort, always exits 0
#   bash scripts/ci/mem-guard.sh run -- <cmd…>   # run <cmd>, sample memory, exit with its status
#
# WHY. 7 of 41 `checks-build` jobs (measured 2026-12-30) died with "The runner has received a
# shutdown signal" about three minutes after `Compiling conveyor-server`. Their logs carry no memory
# figure, so memory exhaustion on the 16 GB runner is an INFERENCE. `swap` is the mitigation that
# leaves compile parallelism alone; `run` records what the next kill needs to prove or refute it:
#   * MemAvailable near 0, swap filling, `full` pressure high  -> memory exhaustion;
#   * a kill with memory available and no pressure             -> look elsewhere.
# Each sample is one line on the live step log, so the lines before a kill survive it.
#
# `run` never retries and never changes the verdict: a failing command fails the step with its own
# status, and a termination signal exits 143 (130 for INT).
#
# Overrides (the offline fixture uses them): MEM_GUARD_PROC (default /proc),
# MEM_GUARD_INTERVAL seconds (15), MEM_GUARD_SWAP_GIB (16), MEM_GUARD_DISK_FLOOR_GIB (40, the same
# floor the reclaim step uses), MEM_GUARD_SWAP_FILE (/ci-swap.img).
set -euo pipefail

PROC="${MEM_GUARD_PROC:-/proc}"
INTERVAL="${MEM_GUARD_INTERVAL:-15}"
SWAP_GIB="${MEM_GUARD_SWAP_GIB:-16}"
DISK_FLOOR_GIB="${MEM_GUARD_DISK_FLOOR_GIB:-40}"
SWAP_FILE="${MEM_GUARD_SWAP_FILE:-/ci-swap.img}"

# snapshot -> "<avail MiB> <mem total MiB> <swap used MiB> <swap total MiB> <oom kills> <full avg10>"
# An unreadable field is `?`, never a number.
snapshot() {
  local f files=()
  for f in "$PROC/meminfo" "$PROC/vmstat" "$PROC/pressure/memory"; do
    # A kernel without PSI has the file but refuses the read.
    if head -c1 "$f" >/dev/null 2>&1; then files+=("$f"); fi
  done
  awk '
    FILENAME ~ /meminfo$/  { sub(":", "", $1); kb[$1] = $2 }
    FILENAME ~ /vmstat$/   && $1 == "oom_kill" { oom = $2 }
    FILENAME ~ /memory$/   && $1 == "full" { sub("avg10=", "", $2); psi = $2 }
    function mib(key) { return (key in kb) ? int(kb[key] / 1024) : "?" }
    END {
      used = ("SwapTotal" in kb && "SwapFree" in kb) ? int((kb["SwapTotal"] - kb["SwapFree"]) / 1024) : "?"
      print mib("MemAvailable"), mib("MemTotal"), used, mib("SwapTotal"), (oom == "" ? "?" : oom), (psi == "" ? "?" : psi)
    }
  ' ${files[@]+"${files[@]}"} </dev/null
}

disk_free_gib() { df -Pk / | awk 'NR==2 {print int($4 / 1048576)}'; }

add_swap() {
  local have free
  have="$(awk '$1 == "SwapTotal:" {print int($2 / 1048576)}' "$PROC/meminfo" 2>/dev/null || true)"
  if [ "${have:-0}" -ge "$SWAP_GIB" ]; then
    echo "mem-guard: ${have} GiB swap already present; nothing to add"
    return 0
  fi
  free="$(disk_free_gib)"
  if [ "$((free - SWAP_GIB))" -lt "$DISK_FLOOR_GIB" ]; then
    echo "::warning title=mem-guard::no swap added: ${free} GiB free on /, and ${SWAP_GIB} GiB of swap would leave less than the ${DISK_FLOOR_GIB} GiB floor"
    return 0
  fi
  if sudo fallocate -l "${SWAP_GIB}G" "$SWAP_FILE" && sudo chmod 600 "$SWAP_FILE" \
      && sudo mkswap "$SWAP_FILE" >/dev/null && sudo swapon "$SWAP_FILE"; then
    echo "mem-guard: added ${SWAP_GIB} GiB swap at $SWAP_FILE (${free} GiB was free on /)"
  else
    sudo rm -f "$SWAP_FILE" || true
    echo "::warning title=mem-guard::the swap file could not be enabled; the compile continues without it"
  fi
}

run_guarded() {
  local state started child sampler rc=0 signal_rc=0
  state="$(mktemp "${TMPDIR:-/tmp}/mem-guard.XXXXXX")"
  started=$SECONDS

  sample() { # <label>; appends the raw snapshot so the summary can take the extremes
    local avail total used swap oom psi top
    read -r avail total used swap oom psi <<<"$(snapshot)"
    printf '%s %s %s\n' "$avail" "$used" "$oom" >>"$state"
    # `|| true`: a closed pipe or a ps without --sort must not disturb the command's verdict.
    top="$(ps -eo rss=,comm= 2>/dev/null | sort -rn 2>/dev/null | awk 'NR<=3 {printf "%s%s=%dMiB", (NR>1 ? "," : ""), $2, $1/1024}' || true)"
    echo "mem-guard $1 t=$((SECONDS - started))s avail=${avail}/${total}MiB swap_used=${used}/${swap}MiB full_avg10=${psi} oom_kill=${oom} disk_free=$(disk_free_gib)GiB top=${top}"
  }

  summary() { # <status>
    awk -v status="$1" '
      $1 != "?" && (low == "" || $1 + 0 < low) { low = $1 + 0 }
      $2 != "?" && (high == "" || $2 + 0 > high) { high = $2 + 0 }
      $3 != "?" { if (first == "") first = $3; last = $3 }
      END {
        printf "mem-guard summary status=%s samples=%d min_avail=%sMiB peak_swap=%sMiB oom_kills=%s\n", \
          status, NR, (low == "" ? "?" : low), (high == "" ? "?" : high), (first == "" ? "?" : last - first)
      }' "$state"
    rm -f "$state"
  }

  sample start
  "$@" &
  child=$!
  # The sleep holds no log descriptor and dies with the sampler, so neither outlives the step.
  (
    set +e
    nap=""
    trap 'kill $nap 2>/dev/null; exit 0' TERM
    while :; do
      sleep "$INTERVAL" >/dev/null 2>&1 &
      nap=$!
      wait "$nap"
      sample sample
    done
  ) &
  sampler=$!

  # Forward the signal, then keep waiting: the last sample is taken before the runner is gone.
  trap 'signal_rc=143; sample terminated; kill -TERM "$child" 2>/dev/null || true' TERM HUP
  # A background child of a non-interactive shell ignores INT, so INT is forwarded as TERM too.
  trap 'signal_rc=130; sample interrupted; kill -TERM "$child" 2>/dev/null || true' INT

  # A trapped signal interrupts `wait`; loop until the child itself is gone.
  while :; do
    rc=0
    wait "$child" || rc=$?
    kill -0 "$child" 2>/dev/null || break
  done
  kill -TERM "$sampler" 2>/dev/null || true
  wait "$sampler" 2>/dev/null || true
  trap - TERM HUP INT
  if [ "$signal_rc" -ne 0 ]; then rc=$signal_rc; fi
  sample end
  summary "$rc"
  return "$rc"
}

case "${1:-}" in
  swap)
    add_swap
    ;;
  run)
    shift
    [ "${1:-}" = "--" ] && shift
    [ "$#" -gt 0 ] || { echo "mem-guard: run needs a command" >&2; exit 2; }
    run_guarded "$@"
    ;;
  *)
    echo "usage: mem-guard.sh swap | run -- <command…>" >&2
    exit 2
    ;;
esac
