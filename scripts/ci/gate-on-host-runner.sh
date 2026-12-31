#!/usr/bin/env bash
# gate-on-host-runner.sh — the build machine's half of gate-on-host.sh (#4619). Never run it by hand:
# gate-on-host.sh streams it over ssh, so nothing has to be installed or updated on the machine.
#
#   bash -s -- probe <nonce> <repo> <caller machine id>
#   bash -s -- run   <nonce> <repo> <caller machine id> <head> <base> <origin url> <max seconds>
#
# One run owns one directory, ~/gate/run.XXXXXX: its checkout, database, Redis and temporary files
# are all in there. It removes that directory, its own refs and its own child processes, and nothing
# else. Objects come from a bare store that no run checks out, so runs share no working tree.
#
# stdin stays open for as long as the caller lives. When it closes, the caller is gone and the run
# stops and cleans up. The last line printed is the result; without it there is no verdict:
#   gate-on-host-result <nonce> <ready|self|busy|unusable|timeout|interrupted>
#   gate-on-host-result <nonce> gate <exit code> <stamped: yes|no> <refused Rust steps>
#
# Settings read on the build machine: GATE_HOST_PG_BIN (directory of the PostgreSQL 19 binaries).
# Portable to bash 3.2.
set -uo pipefail

machine_id() {
  if command -v ioreg >/dev/null 2>&1; then
    ioreg -rd1 -c IOPlatformExpertDevice 2>/dev/null | sed -n 's/.*"IOPlatformUUID" = "\([^"]*\)".*/\1/p'
  elif [ -r /etc/machine-id ]; then
    cat /etc/machine-id
  fi
}

say() { echo "gate-on-host: $*"; }

set_path() {
  local dir path=""
  for dir in "$HOME/.cargo/bin" "$HOME/.local/bin" /opt/homebrew/opt/ffmpeg-full/bin /opt/homebrew/bin \
             /usr/local/bin /usr/bin /bin /usr/sbin /sbin; do
    [ -d "$dir" ] && path="${path:+$path:}$dir"
  done
  export PATH="$path"
}

find_postgres() {
  local dir
  for dir in "${GATE_HOST_PG_BIN:-}" /opt/homebrew/opt/postgresql@19/bin \
             /usr/local/opt/postgresql@19/bin /usr/lib/postgresql/19/bin; do
    if [ -n "$dir" ] && [ -x "$dir/postgres" ] && [ -x "$dir/initdb" ]; then
      printf '%s\n' "$dir"
      return 0
    fi
  done
  return 1
}

free_port() {
  python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])'
}

# Every child starts as the leader of its own process group, so stopping a group can only reach
# processes this run started.
stop_group() { # <pid> <signal>
  local pid="$1" i=0
  [ -n "$pid" ] || return 0
  kill "-$2" -- "-$pid" 2>/dev/null || return 0
  while kill -0 -- "-$pid" 2>/dev/null; do
    i=$((i + 1))
    if [ "$i" -gt 50 ]; then kill -KILL -- "-$pid" 2>/dev/null; break; fi
    sleep 0.1
  done
  wait "$pid" 2>/dev/null
}

alive() { [ -n "$1" ] && kill -0 "$1" 2>/dev/null; }

# One gate at a time per machine: whoever creates $SLOT/holder has the slot. Other gate launchers use
# the same directory; one of them only writes $SLOT/pid, so a live pid there counts as busy too.
take_slot() {
  local pid
  mkdir -p "$SLOT" || return 1
  pid="$(cat "$SLOT/holder/pid" 2>/dev/null)"
  if [ -n "$pid" ] && ! alive "$pid"; then
    # Its run was killed outright. Moving is atomic; what moved must still be what was dead.
    mv "$SLOT/holder" "$RUN_ROOT/dead-holder" 2>/dev/null || return 1
    if [ "$(cat "$RUN_ROOT/dead-holder/pid" 2>/dev/null)" != "$pid" ]; then
      [ -e "$SLOT/holder" ] || mv "$RUN_ROOT/dead-holder" "$SLOT/holder"
      return 1
    fi
  fi
  mkdir "$SLOT/holder" 2>/dev/null || return 1
  echo $$ >"$SLOT/holder/pid"
  echo "$NONCE" >"$SLOT/holder/name"
  if alive "$(cat "$SLOT/pid" 2>/dev/null)"; then leave_slot; return 1; fi
}

leave_slot() {
  [ "$(cat "$SLOT/holder/name" 2>/dev/null)" = "$NONCE" ] || return 0
  mv "$SLOT/holder" "$RUN_ROOT/holder" && rmdir "$SLOT" 2>/dev/null
}

RESULT=interrupted
RUN_ROOT="" GATE_PID="" PG_PID="" REDIS_PID="" WATCH_PID=""

cleanup() {
  trap '' HUP INT TERM PIPE
  trap - EXIT
  stop_group "$GATE_PID" TERM
  stop_group "$PG_PID" INT
  stop_group "$REDIS_PID" TERM
  if [ -n "$WATCH_PID" ]; then kill "$WATCH_PID" 2>/dev/null; wait "$WATCH_PID" 2>/dev/null; fi
  leave_slot
  if [ -d "$STORE" ]; then
    git -C "$STORE" for-each-ref --format='delete %(refname)' "refs/gate-runs/$NONCE/" 2>/dev/null \
      | git -C "$STORE" update-ref --stdin 2>/dev/null
  fi
  case "$RUN_ROOT" in
    "$HOME"/gate/run.??????)
      cd "$HOME" && rm -rf -- "$RUN_ROOT" 2>/dev/null
      if [ -e "$RUN_ROOT" ]; then say "WARNING: could not remove this run's directory $RUN_ROOT"; fi ;;
  esac
  printf '\ngate-on-host-result %s %s\n' "$NONCE" "$RESULT"
  exit 0
}

unusable() { say "this machine cannot run the gate: $*"; RESULT=unusable; exit; }

# Nothing compiles here. Three layers, because a gate has more than one way to reach a compiler:
#   cargo-guard  what gate-affected.sh asks first. It must answer --print-target, or the gate falls
#                back to plain cargo;
#   cargo        first on PATH, for every plain call;
#   rustc-guard  RUSTC_WRAPPER, for a cargo or cargo-nextest started by its full path. Cargo's own
#                version and target questions pass (they name no crate, or the crate `___`).
# Each refusal is written down, so the summary can say "refused" even when a check hides it.
write_rust_refusal() { # <directory> <real cargo> <record>
  mkdir -p "$1"
  cat >"$1/cargo" <<STUB
#!/usr/bin/env bash
sub="\${1:-}"
case "\$sub" in +*) sub="\${2:-}" ;; esac
last=""
for last in "\$@"; do :; done
case "\$sub:\$last" in
  --print-target:*) echo "$1/target"; exit 0 ;;
  fmt:*|metadata:*|locate-project:*|:*|*:--version|*:-V) exec "$2" "\$@" ;;
esac
printf 'cargo %s\n' "\$*" >>"$3"
echo "REFUSED: cargo \$* — Rust is not compiled on a build machine; preflight.yml is the compile verdict" >&2
exit 1
STUB
  cp "$1/cargo" "$1/cargo-guard"
  cat >"$1/rustc-guard" <<STUB
#!/usr/bin/env bash
previous=""
for word in "\$@"; do
  if [ "\$previous" = --crate-name ] && [ "\$word" != ___ ]; then
    printf 'rustc, crate %s\n' "\$word" >>"$3"
    echo "REFUSED: compiling crate \$word — preflight.yml is the compile verdict" >&2
    exit 1
  fi
  previous="\$word"
done
exec "\$@"
STUB
  chmod +x "$1/cargo" "$1/cargo-guard" "$1/rustc-guard"
}

# A private repository that borrows the store's objects and has its own refs, so another run's
# push cannot move origin/main or the design-pack branches under this gate.
make_checkout() { # <directory>
  git init -q "$1" || return 1
  printf '%s\n' "$STORE/objects" >"$1/.git/objects/info/alternates"
  git -C "$STORE" for-each-ref --format='%(objectname) %(refname)' "refs/gate-runs/$NONCE/" \
    | while read -r object ref; do
        name="${ref#refs/gate-runs/"$NONCE"/}"
        case "$name" in
          main) echo "update refs/remotes/origin/main $object" ;;
          heads/*) echo "update refs/$name $object"; echo "update refs/remotes/origin/${name#heads/} $object" ;;
          tags/*) echo "update refs/$name $object" ;;
        esac
      done | git -C "$1" update-ref --stdin || return 1
  git -C "$1" remote add origin "$ORIGIN_URL" || return 1
  git -C "$1" config user.name gate && git -C "$1" config user.email gate@example.invalid || return 1
  git -C "$1" checkout -q --detach "$HEAD_SHA"
}

start_services() {
  local pgbin port redis_port i=0
  pgbin="$(find_postgres)" || unusable "PostgreSQL 19 is not installed"
  command -v redis-server >/dev/null 2>&1 || unusable "redis-server is not installed"
  port="$(free_port)" && redis_port="$(free_port)" || unusable "python3 cannot reserve a port"
  "$pgbin/initdb" -D "$RUN_ROOT/pg" -U postgres --auth=trust -E UTF8 >"$RUN_ROOT/pg.log" 2>&1 \
    || { tail -5 "$RUN_ROOT/pg.log"; unusable "initdb failed"; }
  mkdir -p "$RUN_ROOT/redis"
  set -m
  "$pgbin/postgres" -D "$RUN_ROOT/pg" -p "$port" -c listen_addresses=127.0.0.1 \
    -c unix_socket_directories= -c fsync=off -c max_connections=300 \
    </dev/null >>"$RUN_ROOT/pg.log" 2>&1 &
  PG_PID=$!
  redis-server --port "$redis_port" --bind 127.0.0.1 --save '' --appendonly no \
    --dir "$RUN_ROOT/redis" </dev/null >"$RUN_ROOT/redis.log" 2>&1 &
  REDIS_PID=$!
  set +m
  until "$pgbin/pg_isready" -q -h 127.0.0.1 -p "$port" \
      && [ "$(redis-cli -h 127.0.0.1 -p "$redis_port" ping 2>/dev/null)" = PONG ]; do
    i=$((i + 1))
    if [ "$i" -gt 60 ] || ! kill -0 "$PG_PID" 2>/dev/null || ! kill -0 "$REDIS_PID" 2>/dev/null; then
      tail -5 "$RUN_ROOT/pg.log" "$RUN_ROOT/redis.log"
      unusable "the test database or Redis did not start"
    fi
    sleep 0.5
  done
  export TEST_DATABASE_URL="postgres://postgres:postgres@127.0.0.1:$port/postgres"
  export REDIS_URL="redis://127.0.0.1:$redis_port"
}

run_gate() {
  local checkout record real_cargo tool rc=0 started stamped=no refused=0 stamp
  echo "gate-on-host-home $NONCE $HOME"
  trap cleanup EXIT
  trap 'exit' HUP INT TERM PIPE
  # Under `set -m` a background job keeps stdin. (A copy on another descriptor makes bash 3.2 crash in
  # every child: it frees the buffer it reads this script from twice.) The signal is repeated, because
  # one sent while the slot is being taken is ignored.
  set -m
  ( while read -r _; do :; done
    for _ in 1 2 3 4 5; do kill -TERM $$ 2>/dev/null || exit; sleep 1 >/dev/null 2>&1; done ) &
  WATCH_PID=$!
  set +m

  RUN_ROOT="$(mktemp -d "$HOME/gate/run.XXXXXX")" || unusable "cannot create a directory under ~/gate"
  checkout="$RUN_ROOT/$REPO" record="$RUN_ROOT/refused-rust"
  trap '' HUP INT TERM PIPE
  take_slot || rc=1
  trap 'exit' HUP INT TERM PIPE
  if [ "$rc" -ne 0 ]; then RESULT=busy; exit; fi

  real_cargo="$(command -v cargo)" || unusable "cargo is not installed (the gate formats and reads the manifest)"
  # The gate skips the checks that need these when they are missing, and would pass without them.
  for tool in uv actionlint; do
    command -v "$tool" >/dev/null 2>&1 || unusable "$tool is not installed (the gate would skip its checks)"
  done
  make_checkout "$checkout" || unusable "cannot check out $HEAD_SHA"
  start_services
  write_rust_refusal "$RUN_ROOT/bin" "$real_cargo" "$record"
  mkdir -p "$RUN_ROOT/tmp"
  export PATH="$RUN_ROOT/bin:$PATH" CARGO_GUARD="$RUN_ROOT/bin/cargo-guard" TMPDIR="$RUN_ROOT/tmp"
  export RUSTC_WRAPPER="$RUN_ROOT/bin/rustc-guard" GATE_LOCAL_NEXTEST=0
  unset NEXTEST_BIN MERGE_GATE_NEXTEST RUSTC_WORKSPACE_WRAPPER
  export BASE="$BASE_SHA" HEAD="$HEAD_SHA" GATE_ON_HOST=1
  cd "$checkout" || unusable "cannot enter the checkout"

  say "judging $HEAD_SHA against base $BASE_SHA"
  rc=0 started=$SECONDS
  set -m
  bash scripts/ci/gate-affected.sh --no-fetch </dev/null &
  GATE_PID=$!
  set +m
  while kill -0 "$GATE_PID" 2>/dev/null; do
    if [ $((SECONDS - started)) -ge "$MAX_SECONDS" ]; then
      say "the gate ran longer than ${MAX_SECONDS}s and was stopped; no verdict"
      RESULT='timeout'
      exit
    fi
    sleep 1
  done
  wait "$GATE_PID" || rc=$?

  stamp="$(cut -d' ' -f1 "$checkout/.git/conveyor-gate-ok" 2>/dev/null)"
  if [ "$rc" -eq 0 ] && [ "$stamp" = "$HEAD_SHA" ]; then stamped=yes; fi
  if [ -s "$record" ]; then
    refused="$(grep -c '' "$record")"
    say "REFUSED, not passed — these Rust steps did not run here (preflight.yml is the compile verdict):"
    sort -u "$record" | sed 's/^/    /'
  fi
  say "the gate exited $rc after $((SECONDS - started))s"
  RESULT="gate $rc $stamped $refused"
  exit
}

main() {
  local mode="$1" caller="$4" own
  NONCE="$2" REPO="$3"
  exec 2>&1
  set_path
  STORE="$HOME/gate/store/$REPO.git"
  SLOT="$HOME/gate/$REPO.lock"
  own="$(machine_id)"
  # An unknown identity cannot be told apart from the caller's own, so it is refused as well.
  if [ -z "$own" ] || [ "$own" = "$caller" ]; then RESULT=self; fi
  if [ "$mode" = probe ]; then
    if [ "$RESULT" != self ]; then
      RESULT=ready
      { mkdir -p "$HOME/gate/store" && git init -q --bare "$STORE"; } || RESULT=unusable
    fi
  elif [ "$RESULT" != self ]; then
    HEAD_SHA="$5" BASE_SHA="$6" ORIGIN_URL="$7" MAX_SECONDS="$8"
    run_gate
  fi
  printf '\ngate-on-host-result %s %s\n' "$NONCE" "$RESULT"
}

# One line: bash must have read the whole script before anything else reads stdin.
main "$@"; exit 0
