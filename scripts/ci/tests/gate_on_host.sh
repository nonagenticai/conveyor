#!/usr/bin/env bash
# gate_on_host.sh — scripts/ci/gate-on-host.sh and its runner, end to end and offline (#4619).
#
#   bash scripts/ci/tests/gate_on_host.sh [gatehost.N | all]
#
# No real machine is involved. A fake `ssh` runs the remote command on this machine under another
# HOME, a fake gate does what the case asks, and git and the stamp script are the real ones.
# Two fake machines, alpha and beta, live under one temporary directory.
#
# @verify=gatehost.1 — no configured machine is a clear error; an option-shaped name is refused.
# @verify=gatehost.2 — the developer's own machine is refused before any gate runs.
# @verify=gatehost.3 — machines are tried in order; busy exits 75, unreachable exits 69.
# @verify=gatehost.4 — the gate's exit code is returned unchanged; a red gate is not retried.
# @verify=gatehost.5 — only the exact pushed commit is judged.
# @verify=gatehost.6 — the stamp follows only a real pass; an old stamp is removed first.
# @verify=gatehost.7 — a refused Rust step is shown as refused and never counts as passed.
# @verify=gatehost.8 — a run cleans up after itself, also when interrupted or killed.
# @verify=gatehost.9 — another run on the same machine is never touched.
# @verify=gatehost.10 — the refusal and the delivery document name the command.
# @verify=gatehost.11 — no machine is named in the repository or in the command's own messages.
# @verify=gatehost.12 — the gate's own Rust route compiles nothing.
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
WANT="${1:-all}"
W="$(mktemp -d "${TMPDIR:-/tmp}/gate-on-host-test.XXXXXX")" || exit 2
W="$(cd "$W" && pwd -P)"
STARTED=()
cleanup() {
  local pid
  for pid in ${STARTED[@]+"${STARTED[@]}"}; do kill "$pid" 2>/dev/null; done
  rm -rf -- "$W"
}
trap cleanup EXIT

pass=0 fail=0 case_fail=0 seen=0
check() { # <what> <got> <want>
  if [ "$2" != "$3" ]; then echo "    FAIL: $1: got '$2', want '$3'"; case_fail=1; fi
}
has() { # <what> <text>
  if ! grep -qF -- "$2" "$W/out"; then
    echo "    FAIL: $1: the output lacks '$2'"; tail -8 "$W/out" | sed 's/^/      | /'; case_fail=1
  fi
}
until_true() { # <seconds> <command...>
  local n=$(($1 * 10)); shift
  while ! "$@" 2>/dev/null; do n=$((n - 1)); [ "$n" -gt 0 ] || return 1; sleep 0.1; done
}
gone() { ! kill -0 "$1" 2>/dev/null; }

# ── the fakes ────────────────────────────────────────────────────────────────────────────────
mkdir -p "$W/bin" "$W/tools" "$W/tmp" "$W/home/.config/conveyor"
foreign="gate-on-host-result 1-2-3 gate 0 yes 0" # the result line of some other run
cat >"$W/bin/ioreg" <<'X'
#!/usr/bin/env bash
echo '    "IOPlatformUUID" = "ID-developer"'
X
cat >"$W/bin/ssh" <<X
#!/usr/bin/env bash
while [ "\$#" -gt 0 ]; do case "\$1" in -o) shift 2 ;; -*) shift ;; *) break ;; esac; done
host="\$1"; shift
# git reaches the project's origin over ssh as well when its address says github.com.
case "\$host" in *@github.com) [ -z "\$*" ] || exec git-upload-pack "$W/project.git"; exit 0 ;; esac
home="$W/hosts/\$host"
echo "\$host \$*" >>"$W/ssh.log"
[ -d "\$home" ] && [ ! -e "\$home/down" ] || { echo "ssh: connect to host \$host: refused" >&2; exit 255; }
cd "\$home" || exit 255
case "\$*" in *" run "*) [ ! -e "\$home/drops" ] || { echo "half a gate"; echo "$foreign"; exit 255; } ;; esac
env -i HOME="\$home" PATH=/usr/bin:/bin GATE_HOST_PG_BIN="\$home/.cargo/bin" \\
  bash -c "[ ! -e env ] || . ./env; \$*"
rc=\$?
case "\$*" in *" run "*) [ ! -e "\$home/echoes" ] || echo "$foreign" ;; esac
exit \$rc
X
cat >"$W/tools/ioreg" <<'X'
#!/usr/bin/env bash
echo "    \"IOPlatformUUID\" = \"$(cat "$HOME/id")\""
X
# Like the real one: format and metadata need no compiler, anything else starts rustc through
# RUSTC_WRAPPER. The fake rustc writes down each crate it would have compiled.
cat >"$W/tools/cargo" <<'X'
#!/usr/bin/env bash
echo "$*" >>"$HOME/cargo.log"
case "$1" in fmt|metadata) exit 0 ;; esac
$RUSTC_WRAPPER rustc --crate-name ___ --print cfg && $RUSTC_WRAPPER rustc --crate-name demo src/lib.rs
X
cp "$W/tools/cargo" "$W/tools/cargo-nextest"
cat >"$W/tools/rustc" <<'X'
#!/usr/bin/env bash
[ "$2" = ___ ] || echo "$2" >>"$HOME/compiled"
X
cat >"$W/tools/initdb" <<'X'
#!/usr/bin/env bash
mkdir -p "$2"
X
cat >"$W/tools/postgres" <<'X'
#!/usr/bin/env bash
echo $$ >>"$HOME/pids"
exec sleep 300
X
cp "$W/tools/postgres" "$W/tools/redis-server"
printf '#!/usr/bin/env bash\nexit 0\n' >"$W/tools/pg_isready"
printf '#!/usr/bin/env bash\necho PONG\n' >"$W/tools/redis-cli"
cp "$W/tools/pg_isready" "$W/tools/uv"
cp "$W/tools/pg_isready" "$W/tools/actionlint"
chmod +x "$W"/bin/* "$W"/tools/*

machine() { # <name> <id>
  mkdir -p "$W/hosts/$1/.cargo" "$W/hosts/$1/.local/bin"
  cp -R "$W/tools" "$W/hosts/$1/.cargo/bin"
  mv "$W/hosts/$1/.cargo/bin/uv" "$W/hosts/$1/.cargo/bin/actionlint" "$W/hosts/$1/.local/bin/"
  echo "$2" >"$W/hosts/$1/id"
}

# The fake gate records what it was given, then does what the machine's `behaviour` file says.
mkdir -p "$W/repo/scripts/ci"
cp "$ROOT/scripts/ci/gate-on-host.sh" "$ROOT/scripts/ci/gate-on-host-runner.sh" \
   "$ROOT/scripts/ci/gate-stamp.sh" "$W/repo/scripts/ci/"
cat >"$W/repo/scripts/ci/gate-affected.sh" <<'X'
#!/usr/bin/env bash
{ echo "commit=$(git rev-parse HEAD)"; echo "file=$(cat subject)"; echo "dir=$PWD"; echo "tmp=$TMPDIR"
  echo "main=$(git rev-parse origin/main)"; echo "base=$BASE"; echo "db=$TEST_DATABASE_URL"
  echo "basetype=$(git cat-file -t "$BASE")"; echo "origin=$(git remote get-url origin)"; echo "uv=$(command -v uv)"
  echo "live=$(git rev-parse -q --verify refs/remotes/origin/design-pack-live)"
  echo "data=$(git rev-parse -q --verify refs/heads/design-pack-data)"; } >"$HOME/judged"
stamp() { bash scripts/ci/gate-stamp.sh; }
if [ -e "$HOME/behaviour" ]; then . "$HOME/behaviour"; else stamp; fi
X
g() { git -C "$W/repo" "$@"; }
export GIT_CONFIG_GLOBAL="$W/gitconfig" GIT_CONFIG_NOSYSTEM=1
git config --file "$W/gitconfig" user.name fixture
git config --file "$W/gitconfig" user.email fixture@example.invalid
git config --file "$W/gitconfig" init.defaultBranch main
git init -q --bare "$W/project.git"
git init -q "$W/repo"
echo one >"$W/repo/subject"
g add -A && g commit -qm one && g remote add origin "$W/project.git" && g push -q origin HEAD:main
# Three commits that are not in the topic branch: another base, and the two design-pack branches.
for name in side design-pack-live design-pack-data; do
  g checkout -qb "$name" origin/main && g commit -q --allow-empty -m "$name" && g push -q origin "$name"
done
SIDE_SHA="$(g rev-parse side)" LIVE_SHA="$(g rev-parse design-pack-live)" DATA_SHA="$(g rev-parse design-pack-data)"
g checkout -qb deep origin/main && g commit -q --allow-empty -m deep1 && g commit -q --allow-empty -m deep2 && g push -q origin deep
# Two commits as well, so that a clone of depth 1 lacks the one in between.
g checkout -qb topic origin/main && g commit -q --allow-empty -m between && echo two >"$W/repo/subject" && g commit -qam two && g push -q origin topic
HEAD_SHA="$(g rev-parse HEAD)" MAIN_SHA="$(g rev-parse origin/main)"
STAMP="$W/repo/.git/conveyor-gate-ok"

fresh() { # two idle machines and a clean checkout at the pushed commit
  rm -rf -- "$W/hosts" "$W/ssh.log" "$STAMP" "$W/out"
  g reset -q --hard "$HEAD_SHA"
  machine alpha ID-alpha
  machine beta ID-beta
}
on() { cat >"$W/hosts/$1/behaviour"; }
gate_env=(HOME="$W/home" TMPDIR="$W/tmp" PATH="$W/bin:$PATH" GATE_HOST_WAIT=0 GATE_HOST_POLL=0)
run() { run_in "$W/repo" "$@"; }
run_in() { # <checkout> [VAR=value...]; the exit code lands in RC
  local dir="$1"; shift
  RC=0
  (cd "$dir" && env -u GATE_HOSTS_FILE -u XDG_CONFIG_HOME -u BASE "${gate_env[@]}" GATE_HOSTS=alpha,beta "$@" \
    bash scripts/ci/gate-on-host.sh) >"$W/out" 2>&1 || RC=$?
}
stamped() { cut -d' ' -f1 "$STAMP" 2>/dev/null || true; }
ran_on() { local h r=""; for h in alpha beta; do [ -e "$W/hosts/$h/judged" ] && r="$r$h "; done; echo "$r"; }
clean() { # <machine>: nothing of any run is left there
  local h="$W/hosts/$1" pid
  check "$1: run directories" "$(find "$h/gate" -maxdepth 1 -name 'run.*' 2>/dev/null | grep -c '')" 0
  check "$1: refs of the run" "$(git -C "$h/gate/store/project.git" for-each-ref refs/gate-runs 2>/dev/null | grep -c '')" 0
  check "$1: slot" "$(ls "$h/gate/project.lock" 2>/dev/null)" ""
  while read -r pid; do
    if [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null; then echo "    FAIL: $1: process $pid of the run is alive"; case_fail=1; fi
  done <<<"$(cat "$h/pids" 2>/dev/null)"
}
occupy() { # <machine> [pid]: another run holds the slot; alive unless a dead pid is given
  mkdir -p "$W/hosts/$1/gate/project.lock/holder"
  echo other >"$W/hosts/$1/gate/project.lock/holder/name"
  echo "${2:-$$}" >"$W/hosts/$1/gate/project.lock/holder/pid"
}
scenario() { # <id> <title> <function>
  if [ "$WANT" != all ] && [ "$WANT" != "$1" ]; then return; fi
  seen=1 case_fail=0
  fresh
  "$3"
  if [ "$case_fail" -eq 0 ]; then echo "ok: $1 $2"; pass=$((pass + 1)); else echo "FAIL: $1 $2"; fail=$((fail + 1)); fi
}

# ── the cases ────────────────────────────────────────────────────────────────────────────────
no_configuration() {
  run GATE_HOSTS=
  check "exit" "$RC" 2; has "names the variable" GATE_HOSTS=; has "names the file" .config/conveyor/gate-hosts
  run GATE_HOSTS=-oProxyCommand=x
  check "an option as a name" "$RC" 2
  check "ssh calls" "$(cat "$W/ssh.log" 2>/dev/null)" ""
  printf '# mine\n\nbeta # second\n' >"$W/home/.config/conveyor/gate-hosts"
  run GATE_HOSTS=
  check "the file is read" "$RC/$(ran_on)" "0/beta "
  rm "$W/home/.config/conveyor/gate-hosts"
}
own_machine() {
  echo ID-developer >"$W/hosts/alpha/id"
  run
  check "exit" "$RC" 2; has "says why" "the machine you are on"
  check "gates run" "$(ran_on)" ""; check "stamp" "$(stamped)" ""
  # The runner refuses by itself too: the caller's probe is not the only guard.
  HOME="$W/hosts/alpha" "$W/bin/ssh" alpha "bash -s -- run n1 project ID-developer $HEAD_SHA $MAIN_SHA $W/project.git 60" \
    <"$ROOT/scripts/ci/gate-on-host-runner.sh" >"$W/out" 2>&1
  has "the runner refuses" "gate-on-host-result n1 self"; check "gates run by the runner" "$(ran_on)" ""
  : >"$W/hosts/alpha/id"
  run
  check "a machine without an identity" "$RC/$(ran_on)" "2/"
}
machine_order() {
  run; check "first machine" "$RC/$(ran_on)" "0/alpha "
  fresh; occupy alpha; run; check "first busy" "$RC/$(ran_on)" "0/beta "
  fresh; touch "$W/hosts/alpha/down"; run; check "first unreachable" "$RC/$(ran_on)" "0/beta "
  fresh; mkdir -p "$W/hosts/alpha/gate/project.lock"; echo $$ >"$W/hosts/alpha/gate/project.lock/pid"; run
  check "first busy, slot held the older way" "$RC/$(ran_on)" "0/beta "
  sleep 0 & wait $!; fresh; occupy alpha $!; run; check "the slot of a dead run is taken over" "$RC/$(ran_on)" "0/alpha "; clean alpha
  fresh; occupy alpha; occupy beta; run; check "both busy" "$RC/$(ran_on)/$(stamped)" "75//"; has "busy" "GATE BUSY"
  fresh; occupy alpha; touch "$W/hosts/beta/down"; run; check "busy and unreachable" "$RC" 75
  fresh; touch "$W/hosts/alpha/down" "$W/hosts/beta/down"; run
  check "none reachable" "$RC/$(stamped)" "69/"; has "no verdict" "NO VERDICT"
  fresh; touch "$W/hosts/alpha/drops" "$W/hosts/beta/drops"; run
  check "connection lost during the run" "$RC/$(stamped)" "69/"
  fresh; rm "$W/hosts/alpha/.cargo/bin/initdb"; run; check "a tool is missing" "$RC/$(ran_on)" "0/beta "
  local tool
  for tool in uv actionlint; do
    # This machine may have the real one, so the fake build machine is told that it has none.
    fresh; cat >"$W/hosts/alpha/env" <<X
command() { [ "\$*" != "-v $tool" ] && builtin command "\$@"; }
export -f command
X
    run GATE_HOSTS=alpha; check "$tool is missing" "$RC/$(ran_on)/$(stamped)" "69//"; has "names $tool" "$tool is not installed"
  done
}
exit_codes() {
  local code
  for code in 1 7 69 75 255; do
    fresh; echo "exit $code" | on alpha; run
    check "gate exits $code" "$RC/$(ran_on)/$(stamped)" "$code/alpha /"; has "says it is the gate's" "the gate itself exited $code"
  done
  fresh; run; check "gate exits 0" "$RC" 0
  fresh; echo "sleep 60" | on alpha; run GATE_HOST_MAX_SECONDS=5
  check "a gate that never ends" "$RC/$(ran_on)/$(stamped)" "69/alpha /"; clean alpha
}
# What counts is whether the history to send is there, not whether git calls the clone shallow.
incomplete_history() {
  local clone="$W/clone"
  lacking() { # <what>
    check "$1: marked shallow" "$(git -C "$clone" rev-parse --is-shallow-repository)" true
    check "$1: refused without contact" "$RC/$(cat "$W/ssh.log" 2>/dev/null)" "2/"; has "$1: says why" "git fetch --unshallow"
  }
  fresh; git clone -q --depth 1 --branch topic "file://$W/project.git" "$clone"
  run_in "$clone"; lacking "an incomplete head"; rm -rf -- "$clone"
  fresh; git clone -q --branch topic "file://$W/project.git" "$clone"; echo "$HEAD_SHA" >"$clone/.git/shallow"
  check "only marked: marked shallow" "$(git -C "$clone" rev-parse --is-shallow-repository)" true
  run_in "$clone"; check "only marked: the gate runs" "$RC/$(ran_on)" "0/alpha "
  rm -rf -- "$clone"; git clone -q --single-branch --branch topic "file://$W/project.git" "$clone"
  git -C "$clone" fetch -q --depth 1 origin deep:deep side:side
  fresh; run_in "$clone" BASE=deep; lacking "an incomplete base"
  # An origin whose main is the branch this clone has only the tip of.
  git clone -q --bare "$W/project.git" "$W/ahead.git"; git -C "$W/ahead.git" update-ref refs/heads/main refs/heads/deep
  git -C "$clone" remote set-url origin "file://$W/ahead.git"
  fresh; run_in "$clone" BASE=HEAD; lacking "an incomplete main"
  rm -rf -- "$clone" "$W/ahead.git"
}
exact_commit() {
  local judged="$W/hosts/alpha/judged"
  echo scratch >"$W/repo/untracked"; run; rm "$W/repo/untracked"
  check "exit" "$RC" 0; has "untracked files are mentioned" "1 untracked file"
  check "commit" "$(sed -n 's/^commit=//p' "$judged")" "$HEAD_SHA"
  check "content" "$(sed -n 's/^file=//p' "$judged")" two
  check "origin/main" "$(sed -n 's/^main=//p' "$judged")" "$MAIN_SHA"
  check "base" "$(sed -n 's/^base=//p' "$judged")" "$MAIN_SHA"
  check "design-pack branches" "$(sed -n 's/^live=//p; s/^data=//p' "$judged" | tr '\n' ' ')" "$LIVE_SHA $DATA_SHA "
  check "the user's own bin directory is searched" "$(sed -n 's/^uv=//p' "$judged")" "$W/hosts/alpha/.local/bin/uv"
  fresh; run BASE=side
  check "another base" "$RC/$(sed -n 's/^base=//p; s/^basetype=//p' "$judged" | tr '\n' ' ')" "0/$SIDE_SHA commit "
  fresh; g remote set-url origin "ssh://deploy:s3cret@github.com/owner/project.git"; run
  g remote set-url origin "$W/project.git"
  check "the origin address" "$RC/$(sed -n 's/^origin=//p' "$judged")" "0/https://github.com/owner/project.git"
  check "its credential on a build machine" "$(grep '^alpha' "$W/ssh.log" | grep -c s3cret)" 0
  incomplete_history
  fresh; echo edited >"$W/repo/subject"; run
  check "uncommitted change" "$RC/$(cat "$W/ssh.log" 2>/dev/null)" "2/"; has "says why" "uncommitted"
  fresh; g commit -q --allow-empty -m unpushed; run
  check "unpushed commit" "$RC/$(cat "$W/ssh.log" 2>/dev/null)" "2/"; has "says why" "push the branch first"
}
stamp_rule() {
  run; check "a pass stamps the commit" "$RC/$(stamped)" "0/$HEAD_SHA"
  fresh; echo "stamp; exit 1" | on alpha; run; check "red after a stamp" "$RC/$(stamped)" "1/"
  fresh; echo "exit 0" | on alpha; run; check "exit 0 without a stamp" "$RC/$(stamped)" "1/"; has "says so" "NOT A PASS"
  # No `fresh`: the stamp of an earlier pass must not outlive a later run that is no pass.
  fresh; run; echo "exit 1" | on alpha; run; check "red after an earlier pass" "$RC/$(stamped)" "1/"
  rm "$W/hosts/alpha/behaviour"; run; check "a pass again" "$RC/$(stamped)" "0/$HEAD_SHA"
  touch "$W/hosts/alpha/down" "$W/hosts/beta/down"; run
  check "unreachable after an earlier pass" "$RC/$(stamped)" "69/"
  fresh; run; run GATE_HOSTS=-x; check "a wrong setting after an earlier pass" "$RC/$(stamped)" "2/"
  fresh; mkdir -p "$STAMP/x"; run; check "a stamp that cannot be removed" "$RC/$(ran_on)" "2/"; rm -rf -- "$STAMP"
  fresh; echo 'echo "$BASE 1 x" >.git/conveyor-gate-ok' | on alpha; run
  check "the machine stamped another commit" "$RC/$(stamped)" "1/"; has "says so" "NOT A PASS"
  fresh; echo "exit 1" | on alpha; touch "$W/hosts/alpha/echoes"; run
  check "another run's result line after ours" "$RC/$(stamped)" "1/"
  fresh; echo "stamp; git -C '$W/repo' checkout -q --detach origin/main" | on alpha; run
  check "the checkout moved" "$RC/$(stamped)" "0/"; has "says so" "NO STAMP"; g checkout -q topic
}
compiled() { cat "$W/hosts/alpha/compiled" 2>/dev/null; }
# The Rust route gate-affected.sh had before #4588, line for line where it decides: which cargo it
# asks, and when it calls cargo-nextest itself. A branch can bring it back, so it is kept here.
gate_route() { # <check to run>
  cat <<'X'
GUARD="${CARGO_GUARD:-$HOME/.claude/scripts/cargo-guard.py}"
if [ -x "$GUARD" ] && TARGET="$("$GUARD" --print-target 2>/dev/null)"; then
  CARGO_RUN=("$GUARD")
  export CARGO_TARGET_DIR="$TARGET"
  echo "route: cargo-guard"
else
  CARGO_RUN=(cargo)
  echo "route: plain cargo"
fi
run_package_tests() {
  if [ "${GATE_LOCAL_NEXTEST:-0}" = "1" ] && [ -n "${NEXTEST_BIN:-}" ] && [ -x "${NEXTEST_BIN}" ]; then
    echo "route: nextest run"
    "$NEXTEST_BIN" nextest run -p demo
    return $?
  fi
  "${CARGO_RUN[@]}" test -p demo --lib --tests
}
X
  echo "$1"
}
rust_route() {
  gate_route '"${CARGO_RUN[@]}" clippy -p demo || exit 1; stamp' | on alpha; run
  check "clippy" "$RC/$(stamped)/$(compiled)" "1//"; has "the guard is asked" "route: cargo-guard"
  has "clippy is listed" "    cargo clippy -p demo"
  fresh; gate_route 'run_package_tests || exit 1; stamp' | on alpha; run
  check "tests" "$RC/$(stamped)/$(compiled)" "1//"; has "tests are listed" "    cargo test -p demo --lib --tests"
  # A machine whose own environment asks for nextest: still not started.
  printf 'export GATE_LOCAL_NEXTEST=1 NEXTEST_BIN="$HOME/.cargo/bin/cargo-nextest"\n' >"$W/hosts/alpha/env"
  run; check "tests with nextest asked for" "$RC/$(compiled)/$(grep -c 'route: nextest' "$W/out")" "1//0"
  # Started by full path, past the guard and past PATH: the compiler itself is refused.
  fresh; echo '"$HOME/.cargo/bin/cargo" build; "$HOME/.cargo/bin/cargo-nextest" nextest run; stamp' | on alpha; run
  check "by full path" "$RC/$(stamped)/$(compiled)" "1//"; has "the crate is listed" "    rustc, crate demo"
}
refused_rust() {
  local how
  for how in cargo '"$CARGO_GUARD"'; do
    fresh; echo "$how clippy --all-targets || exit 1; stamp" | on alpha; run
    check "$how: exit" "$RC/$(stamped)" "1/"; has "$how: listed as refused" "    cargo clippy --all-targets"
    has "$how: called refused" "REFUSED, not passed"; check "$how: compiled" "$(compiled)" ""
    fresh; echo "$how test || true; stamp" | on alpha; run
    check "$how: a swallowed refusal" "$RC/$(stamped)" "1/"; has "$how: no pass" "NOT A PASS"
  done
  fresh; echo "cargo fmt --all -- --check && cargo metadata --locked && stamp" | on alpha; run
  check "format and metadata run" "$RC/$(grep -c '' "$W/hosts/alpha/cargo.log")" "0/2"
}
start_long_gate() { # sets CALLER once the gate runs on alpha
  rm -f "$W/hosts/alpha/pids" "$W/hosts/alpha/started"
  on alpha <<'X'
sleep 300 & echo $! >>"$HOME/pids"
touch "$HOME/started"
wait
X
  (cd "$W/repo" && exec env "${gate_env[@]}" GATE_HOSTS=alpha bash scripts/ci/gate-on-host.sh) >"$W/out" 2>&1 &
  CALLER=$!
  STARTED+=("$CALLER")
  until_true 30 test -e "$W/hosts/alpha/started" || { echo "    FAIL: the gate did not start"; case_fail=1; }
  check "database, Redis and a child run" "$(grep -c '' "$W/hosts/alpha/pids")" 3
}
no_run_left() { [ -z "$(find "$W/hosts/alpha/gate" -maxdepth 1 -name 'run.*')" ] && [ ! -e "$W/hosts/alpha/gate/project.lock/holder" ]; }
own_cleanup() {
  local rc=0
  run; check "exit" "$RC" 0; clean alpha
  fresh; echo "sleep 300 & echo \$! >>\"\$HOME/pids\"; exit 1" | on alpha; run; check "red" "$RC" 1; clean alpha
  fresh; start_long_gate; kill -TERM "$CALLER"; wait "$CALLER" 2>/dev/null || rc=$?
  check "terminated" "$rc/$(stamped)" "143/"; clean alpha
  fresh; start_long_gate; kill -KILL "$CALLER"; wait "$CALLER" 2>/dev/null
  until_true 30 no_run_left; clean alpha; check "no stamp" "$(stamped)" ""
}
others_untouched() {
  local h="$W/hosts/alpha" other
  run
  plant() {
    mkdir -p "$h/gate/run.others" "$h/gate/project/.git"
    echo keep >"$h/gate/run.others/file"; echo keep >"$h/gate/project/.git/conveyor-gate-ok"
    git -C "$h/gate/store/project.git" update-ref refs/gate-runs/other/head "$MAIN_SHA"
    # Same names as this run's own processes, so a kill by name would hit them.
    (cd "$h" && exec bash -c 'exec -a "bash scripts/ci/gate-affected.sh postgres redis-server" sleep 300') & other=$!
    STARTED+=("$other")
  }
  intact() {
    check "$1: directory" "$(cat "$h/gate/run.others/file" 2>/dev/null)" keep
    check "$1: stamp" "$(cat "$h/gate/project/.git/conveyor-gate-ok" 2>/dev/null)" keep
    check "$1: ref" "$(git -C "$h/gate/store/project.git" rev-parse -q --verify refs/gate-runs/other/head)" "$MAIN_SHA"
    if gone "$other"; then echo "    FAIL: $1: the other process was killed"; case_fail=1; fi
  }
  plant
  run; check "exit" "$RC" 0; intact "after a pass"
  start_long_gate; kill -TERM "$CALLER"; wait "$CALLER" 2>/dev/null; intact "after an interruption"
  rm -f "$h/behaviour"; occupy alpha; run GATE_HOSTS=alpha
  check "busy" "$RC" 75; intact "when busy"
  check "the other slot" "$(cat "$h/gate/project.lock/holder/name" 2>/dev/null)" other
  # Two runs share no refs: the gate sees its own origin/main in its own repository.
  check "own checkout" "$(sed -n 's#^dir=.*/gate/run\.[^/]*/##p' "$h/judged")" project
  check "own temporary directory" "$(sed -n 's#^tmp=.*/gate/run\.[^/]*/##p' "$h/judged")" tmp
}
pointers() {
  # The function alone: this harness never starts the real gate.
  sed -n '/^refusal_line() {/,/^}/p' "$ROOT/scripts/ci/gate-affected.sh" >"$W/refusal"
  echo refusal_line >>"$W/refusal"
  FAILED_CHECKS=demo bash "$W/refusal" >"$W/out" 2>&1
  has "the refusal still names the check" "failing: demo"
  has "the gate's refusal names the command" "bash scripts/ci/gate-on-host.sh"
  GATE_ON_HOST=1 bash "$W/refusal" >"$W/out" 2>&1
  check "not on the build machine itself" "$(grep -c gate-on-host "$W/out")" 0
  cp "$ROOT/docs/plans/03-DELIVERY.md" "$W/out"
  has "the delivery document names the command" "bash scripts/ci/gate-on-host.sh"
  has "and where machines are listed" "/.config/conveyor/gate-hosts"
}
nothing_private() {
  local f
  for f in gate-on-host.sh gate-on-host-runner.sh; do
    check "$f: address, home directory, key or login" \
      "$(grep -nE '([0-9]{1,3}\.){3}[0-9]{1,3}|/Users/|/home/|id_(rsa|ed25519)|\.pem|ssh -i|[a-z0-9]@[a-z0-9]' "$ROOT/scripts/ci/$f" \
        | grep -vE '127\.0\.0\.1|postgresql@19|gate@example\.invalid')" ""
  done
  echo "exit 1" | on alpha; run; check "machine names after a red gate" "$RC/$(grep -cE 'alpha|beta' "$W/out")" "1/0"
  fresh; echo 'echo "error in $PWD/subject and $HOME/x"; exit 1' | on alpha; run
  check "home directories in the output" "$RC/$(grep -c "$W/hosts" "$W/out")/$(grep -c "$W/hosts" "$W/repo/.git/gate-on-host.log")" "1/0/0"
  has "shown as a tilde" "and ~/x"
  fresh; touch "$W/hosts/alpha/down" "$W/hosts/beta/drops"; run
  check "machine names when unreachable" "$RC/$(grep -cE 'alpha|beta' "$W/out")" "69/0"
}

scenario gatehost.1 "no configured machine is a clear error" no_configuration
scenario gatehost.2 "the developer's own machine is refused" own_machine
scenario gatehost.3 "machines are tried in order; busy is 75, unreachable is 69" machine_order
scenario gatehost.4 "the gate's exit code is returned unchanged" exit_codes
scenario gatehost.5 "only the exact pushed commit is judged" exact_commit
scenario gatehost.6 "the stamp follows only a real pass" stamp_rule
scenario gatehost.7 "a refused Rust step is shown as refused" refused_rust
scenario gatehost.12 "the gate's own Rust route compiles nothing" rust_route
scenario gatehost.8 "a run cleans up after itself, also when interrupted" own_cleanup
scenario gatehost.9 "another run is never touched" others_untouched
scenario gatehost.10 "the refusal and the delivery document name the command" pointers
scenario gatehost.11 "no machine is named in the repository or the messages" nothing_private

if [ "$seen" -eq 0 ]; then echo "gate_on_host: unknown scenario: $WANT" >&2; exit 2; fi
echo "gate_on_host: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
