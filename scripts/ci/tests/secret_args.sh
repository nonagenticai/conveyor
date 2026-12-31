#!/usr/bin/env bash
# secret_args.sh — a secret or a database address never goes onto a child's command line (#4732).
#
# @verify=CHILDENV.5 a secret option, a secret variable, an address with a password and a shell
#   text with one of these are refused in Rust, shell, Python and a workflow, with file and line.
# @verify=CHILDENV.6 the environment, standard input, a file path and a variable's name pass.
# @verify=CHILDENV.7 the list of existing places only shrinks, and every line has a reason.
# @verify=CHILDENV.8 every place in this repository is on the list, and CI runs this harness.
#
# `ok: <id>` is the line scenario_attest.py reads. It is printed once per scenario, and only after
# every case of that scenario ran and passed.
#
# Static and offline: every value below is made up, and nothing is compiled or started.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

want="${1:-all}"
case "$want" in
  all|CHILDENV.5|CHILDENV.6|CHILDENV.7|CHILDENV.8) ;;
  *) echo "usage: secret_args.sh [CHILDENV.5|CHILDENV.6|CHILDENV.7|CHILDENV.8]" >&2; exit 2 ;;
esac

fail=0
passed=0
failed=0
ok() { echo "  pass: $1"; passed=$((passed + 1)); }
bad() { echo "  fail: $1"; failed=$((failed + 1)); fail=1; }
runs() { [ "$want" = all ] || [ "$want" = "$1" ]; }
# scenario ID CASES TEXT — the verdict line of one scenario: every one of its CASES passed.
scenario() {
  if [ "$failed" -eq 0 ] && [ "$passed" -eq "$2" ]; then
    echo "ok: $1 $3 ($passed cases)"
  else
    echo "FAIL: $1 $3 ($passed of $2 cases passed, $failed failed)"
    fail=1
  fi
  passed=0
  failed=0
}
check() { python3 -I "$ROOT/scripts/ci/check-secret-args.py" "$@"; }

TMP="$(mktemp -d "${TMPDIR:-/tmp}/secret-args.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null

# A fresh repository with an empty list and one file: file name, body on standard input.
fixture() {
  rm -rf "$TMP/repo"
  mkdir -p "$TMP/repo/$(dirname "$1")" "$TMP/repo/scripts/ci"
  : > "$TMP/repo/scripts/ci/secret-args.allow"
  cat > "$TMP/repo/$1"
  git -C "$TMP/repo" init -q
  git -C "$TMP/repo" add -A
}

# refused LABEL FILE LINE FORM — the fixture has exactly one place, at that line, of that form.
refused() {
  local out rc
  fixture "$2"
  out="$(check --root "$TMP/repo" 2>&1)"
  rc=$?
  if [ "$rc" -eq 1 ] && [ "$(grep -c "^  $2:" <<<"$out")" -eq 1 ] && grep -qF "  $2:$3: $4: " <<<"$out"; then
    ok "refused: $1"
  else
    bad "not refused as $2:$3 $4 (exit $rc): $1"
    echo "$out" | sed 's/^/    /'
  fi
}

# passes LABEL FILE — the fixture has no place.
passes() {
  local out rc
  fixture "$2"
  out="$(check --root "$TMP/repo" 2>&1)"
  rc=$?
  if [ "$rc" -eq 0 ]; then ok "passes: $1"; else bad "refused (exit $rc): $1"; echo "$out" | sed 's/^/    /'; fi
}

if runs CHILDENV.5; then
  refused "Rust: a database option" src/a.rs 2 option <<'EOF'
fn start(url: &str) {
    Command::new("tool").arg("--database-url").arg(url);
}
EOF
  refused "Rust: a password option with its value" src/a.rs 1 option <<'EOF'
fn start(p: &str) { Command::new("tool").arg(format!("--password={p}")); }
EOF
  refused "Rust: a token in an argument" src/a.rs 2 value <<'EOF'
fn start(token: &str) {
    Command::new("curl").args(["-H", &format!("Authorization: Bearer {token}")]);
}
EOF
  refused "Rust: an address inside a sh -c text" src/a.rs 2 address <<'EOF'
fn start() {
    Command::new("sh").arg("-c").arg("tool postgres://someone:made-up@db.example/x");
}
EOF
  refused "Rust: a secret variable inside a sh -c text" src/a.rs 1 shell <<'EOF'
fn start() { Command::new("sh").args(["-c", "tool \"$DATABASE_URL\""]); }
EOF
  refused "Python: a database option" tool.py 2 option <<'EOF'
import subprocess
subprocess.run(["tool", "--database-url", address], check=True)
EOF
  refused "Python: a secret read from the environment" tool.py 2 value <<'EOF'
import os, subprocess
subprocess.run(["tool", os.environ["SERVICE_TOKEN"]], env=clean)
EOF
  refused "Python: a token in a formatted argument" tool.py 3 value <<'EOF'
import subprocess
subprocess.check_output(
    ["curl", "-H", f"Authorization: Bearer {api_token}"])
EOF
  refused "shell: a database address behind an option" tool.sh 3 option <<'EOF'
#!/usr/bin/env bash
# a comment with --database-url "$DATABASE_URL" is not a command
tool snapshot \
  --out x --database-url "$address"
EOF
  refused "shell: a password option" tool.sh 1 option <<'EOF'
tool --password=made-up
EOF
  refused "shell: an option in an argument array" tool.sh 1 option <<'EOF'
args+=(--db-url "$address")
EOF
  refused "shell: a token in a header" tool.sh 1 value <<'EOF'
out="$(curl -H "Authorization: Bearer ${API_TOKEN:-}" https://api.example)"
EOF
  refused "shell: a value for docker run -e" tool.sh 1 value <<'EOF'
docker run -e "SERVICE_PASSWORD=$SERVICE_PASSWORD" image
EOF
  refused "shell: an address inside a sh -c text" tool.sh 1 shell <<'EOF'
sh -c 'tool "$DATABASE_URL"'
EOF
  refused "shell: an address with a password" tool.sh 1 address <<'EOF'
psql postgres://someone:made-up@db.example/x
EOF
  refused "workflow: a secret in a command" .github/workflows/w.yml 7 value <<'EOF'
jobs:
  one:
    steps:
      - name: a step
        run: |
          set -eu
          curl -H "Authorization: Bearer ${{ secrets.DEPLOY }}" https://api.example
EOF
  refused "shell: PGPASSWORD with a value for docker run -e" tool.sh 1 value <<'EOF'
docker run -e PGPASSWORD="$x" image
EOF
  refused "shell: MYSQL_PWD with a value behind env" tool.sh 1 value <<'EOF'
env MYSQL_PWD=made-up mysql
EOF
  refused "shell: the value of PGPASSWORD" tool.sh 1 value <<'EOF'
tool "$PGPASSWORD"
EOF
  refused "Rust: PGPASSWORD with a value" src/a.rs 1 value <<'EOF'
fn start(p: &str) { Command::new("env").arg(format!("PGPASSWORD={p}")).arg("psql"); }
EOF
  refused "Python: MYSQL_PWD with a value" tool.py 2 value <<'EOF'
import subprocess
subprocess.run(["env", f"MYSQL_PWD={p}", "mysql"])
EOF
  scenario CHILDENV.5 21 "a secret or an address with a password on a child's command line is refused"
fi

if runs CHILDENV.6; then
  passes "Rust: the environment, and a test module" src/a.rs <<'EOF'
fn start(database_url: &str) {
    // the old form was .arg("--database-url").arg(database_url)
    Command::new("tool").env("DATABASE_URL", database_url).arg("--token-file").arg(token_path);
}
#[cfg(test)]
mod tests {
    fn made_up() { Command::new("tool").arg("--token").arg("made-up"); }
}
EOF
  passes "Python: env=, input=, a declared option and a file" tool.py <<'EOF'
import argparse, os, subprocess
parser = argparse.ArgumentParser()
parser.add_argument("--database-url", default=os.environ.get("DATABASE_URL"))
subprocess.run(["tool", "--password-file", path], env={"DATABASE_URL": database_url}, input=token)
EOF
  passes "shell: the environment, standard input, a file and a name" tool.sh <<'EOF'
DATABASE_URL="$DATABASE_URL" tool snapshot --out x
export SERVICE_TOKEN="$OTHER_TOKEN"
[ -n "$SERVICE_TOKEN" ] || exit 1
printf '%s' "$SERVICE_TOKEN" | tool login --password-stdin
tool <<<"$SERVICE_TOKEN"
tool --token-file /run/secrets/token --password "$PASSWORD_FILE"
docker run -e SERVICE_TOKEN image
tool --token SERVICE_TOKEN
curl ${SERVICE_TOKEN:+--fail} https://api.example
case "$1" in --token) shift ;; esac
EOF
  passes "workflow: a secret in env:" .github/workflows/w.yml <<'EOF'
jobs:
  one:
    steps:
      - env:
          DEPLOY_TOKEN: ${{ secrets.DEPLOY }}
        run: tool deploy
EOF
  passes "shell: PGPASSWORD and MYSQL_PWD in the environment, and by name" tool.sh <<'EOF'
PGPASSWORD="$x" psql
export MYSQL_PWD="$x"
docker run -e PGPASSWORD -e MYSQL_PWD image
EOF
  passes "Rust: PGPASSWORD in the environment" src/a.rs <<'EOF'
fn start(p: &str) { Command::new("psql").env("PGPASSWORD", p).arg("-c").arg("select 1"); }
EOF
  scenario CHILDENV.6 6 "the environment, standard input, a file and a variable's name pass"
fi

if runs CHILDENV.7; then
  fixture tool.sh <<'EOF'
tool --token "$x"
EOF
  list="$TMP/repo/scripts/ci/secret-args.allow"
  repo_git() { git -C "$TMP/repo" -c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false "$@"; }
  judge() { # label, expected exit, expected text, options
    local label="$1" expected="$2" text="$3" out rc
    shift 3
    out="$(check --root "$TMP/repo" "$@" 2>&1)"
    rc=$?
    if [ "$rc" -eq "$expected" ] && grep -qF -- "$text" <<<"$out"; then ok "$label"; else
      bad "$label (exit $rc)"; echo "$out" | sed 's/^/    /'
    fi
  }
  judge "a place that is not listed is refused" 1 "1 place(s), 0 listed"
  echo 'tool.sh | 1 | made-up reason' > "$list"
  judge "a listed place passes" 0 "1 listed place(s) left"
  repo_git add -A
  repo_git commit -q -m base || bad "the fixture base could not be committed"
  judge "the same list as on the base passes" 0 "OK" --base HEAD
  # shellcheck disable=SC2016 # the text is a fixture
  echo 'tool --token "$y"' >> "$TMP/repo/tool.sh"
  judge "a second place in a listed file is refused" 1 "2 place(s), 1 listed" --base HEAD
  # shellcheck disable=SC2016 # the text is a fixture
  echo 'tool --token "$y"' > "$TMP/repo/tool.sh"
  judge "a place that replaces another is refused" 1 "tool.sh:1: option: --token: this place is not on the base" --base HEAD
  # shellcheck disable=SC2016 # the text is a fixture
  printf '%s\n' 'true' '  tool --token "$x"' > "$TMP/repo/tool.sh"
  judge "a listed place that only moved passes" 0 "OK" --base HEAD
  # shellcheck disable=SC2016 # the text is a fixture
  printf '%s\n' 'tool --token "$x"' 'tool --token "$y"' > "$TMP/repo/tool.sh"
  echo 'tool.sh | 2 | made-up reason' > "$list"
  judge "a longer list than on the base is refused" 1 "the list only shrinks" --base HEAD
  echo 'true' > "$TMP/repo/tool.sh"
  echo 'tool.sh | 1 | made-up reason' > "$list"
  judge "a repaired place must leave the list" 1 "lower the count or remove the line" --base HEAD
  echo 'tool.sh | 1 |' > "$list"
  judge "a line without a reason is refused" 2 "expected"
  : > "$list"
  judge "a base that cannot be read is refused" 2 "cannot be read" --base no-such-ref
  rm "$list"
  judge "a missing list is refused" 2 "the list is missing"
  scenario CHILDENV.7 11 "the list of existing places only shrinks"
fi

if runs CHILDENV.8; then
  clean() { # options of the check
    if check "$@"; then ok "the repository is clean against its list"; else bad "the repository has a new place"; fi
  }
  if base="$(git merge-base refs/remotes/origin/main HEAD 2>/dev/null)"; then
    clean --base "$base"
  else
    bad "origin/main is absent, so the list cannot be compared"
  fi
  fast="$(sed -n '/^  checks-fast:/,/^  [a-z][a-z-]*:$/p' .github/workflows/ci-public.yml)"
  if grep -qE '^ +run: bash scripts/ci/tests/secret_args\.sh$' <<<"$fast"; then
    ok "the fast checks run this harness"
  else
    bad "ci-public.yml's checks-fast job does not run this harness"
  fi
  scenario CHILDENV.8 2 "every place in this repository is on the list, and CI runs this harness"
fi

exit "$fail"
