#!/usr/bin/env bash
# End-to-end fixture for gate-affected.sh: the local gate requires NO hosted preflight verdict
# (preflight.yml is manual workflow_dispatch only; ci-public proves compile/lint at integration,
# merge_group and main), no case compiles Rust, and a docs-only diff needs no verdict. The
# reusable ids are gate-hosted-verdict.1 (a Rust diff passes with no preflight run),
# .2 (no preflight state blocks the gate: missing/red/running/off-head all pass),
# .3 (affected packages are named as not proved locally), .4 (no compiling cargo or cargo-guard
# call in any case), .5 (the commit status is self-reported and buys nothing), .6 (no workflow
# runs the gate), .7 (an empty diff gets no stamp) and .8 (tracked files that differ from HEAD
# refuse).
#
# The real gate script and the real scripts/ci/preflight_verdict.py run end-to-end in a throwaway
# git repository with the environment they cannot have here (a cargo workspace, GitHub, a full
# repo) replaced by stubs. The stub `gh` answers from one state file. The stub `cargo` and
# `cargo-guard` record every call that is not `fmt` or `metadata`; the fixture fails if any case
# left one. No network, no compilation, no container.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

# @verify=GATEFIX.14.3 check 1c is skipped for tests-only paths in a served-spec crate and the lock writer never runs
#
# --docs-only runs the bounded case alone (P1.2's Verify line); the default runs all three.
# GATEFIX.3.1/3.2 delegate to the dedicated check-1a end-of-gate harness (gate_1a_end.sh).
MODE=all
for arg in "$@"; do
  case "$arg" in
    --docs-only) MODE=docs-only ;;
    GATEFIX.14.3) MODE=all ;;
    GATEFIX.3.1|GATEFIX.3.2)
      exec bash scripts/ci/tests/gate_1a_end.sh "$arg"
      ;;
    *) echo "gate_affected_scope: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

SB="$(mktemp -d "${TMPDIR:-/tmp}/gate-affected-scope.XXXXXX")"
trap 'rm -rf "$SB"' EXIT
REPO="$SB/repo"
BIN="$SB/bin"
mkdir -p "$REPO/scripts/ci/tests" "$REPO/scripts/proof" "$REPO/docs/design/scripts" \
  "$REPO/crates/demo/src" "$REPO/crates/demo/tests" "$REPO/crates/conveyor-actions/src" "$BIN"
cp scripts/ci/gate-affected.sh "$REPO/scripts/ci/gate-affected.sh"
cp scripts/ci/preflight_verdict.py scripts/ci/rust_inputs.py scripts/ci/gate-status.sh "$REPO/scripts/ci/"
# The gate writes its stamp on success (#2162); the sandbox must carry the writer it calls, or
# every "must pass" case dies at the last line for a missing dependency rather than a gate verdict.
cp scripts/ci/gate-stamp.sh "$REPO/scripts/ci/gate-stamp.sh"

# ── stubs: everything the gate calls outside the selection ──────────────────────────────────
# design-pack records its invocation and pin environment so the fixture can assert check 1b runs
# --core with no snapshot pin; design-pack-fail makes it red.
cat > "$REPO/scripts/ci/design-pack.sh" <<EOF
#!/usr/bin/env bash
printf '%s PACK_DATA_PIN=%s PACK_BASE_SHA=%s cargo=%s\n' "\$*" "\${PACK_DATA_PIN:-}" "\${PACK_BASE_SHA:-}" "\${SHORTCUT_CARGO:-off}" \\
  >> "$SB/design-pack-invocations"
[ ! -e "$SB/design-pack-fail" ]
EOF
printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/tests/release_fetch_retry.sh"
printf 'import sys\nsys.exit(0)\n' > "$REPO/scripts/check-migration-ledger.py"
# check-docs records each invocation and fails only when the fixture asks it to (#3584).
cat > "$REPO/docs/design/scripts/check-docs.cjs" <<EOF
const fs = require("node:fs");
fs.appendFileSync("$SB/check-docs-invocations", "check-docs\n");
process.exit(fs.existsSync("$SB/check-docs-fail") ? 1 : 0);
EOF
printf 'import sys\nsys.exit(0)\n' > "$REPO/scripts/proof/collect_units.py"
printf 'import sys\nsys.exit(0)\n' > "$REPO/scripts/ci/check-release-fetch.py"
# check 1d (walk coverage) runs for crates/actions/ diffs; stub its two offline commands so a
# test-only crates/actions/tests/ fixture reaches check 1c instead of failing on the stub tree.
printf 'import sys\nsys.exit(0)\n' > "$REPO/scripts/build-walk-coverage.py"
printf 'import sys\nsys.exit(0)\n' > "$REPO/scripts/ci/walk-grounding-check.py"
# check 5's DCO check (#2017): its own fixtures are `scripts/ci/tests/signoff.sh`, and the commits
# below are synthetic. Stub both — this fixture proves the SELECTION, not the signature.
printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/check-signoff.sh"
printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/tests/signoff.sh"
# check 1c names the lock and leaves its proof to CI; a run of the lock writer here is a failure.
printf '#!/usr/bin/env bash\nprintf "served-spec lock is STALE: fixture\\n" >&2\nexit 1\n' \
  > "$REPO/scripts/ci/served-spec-lock.sh"
chmod +x "$REPO"/scripts/ci/*.sh "$REPO"/scripts/ci/tests/*.sh
# As in the real repository: what the gate leaves behind is ignored, so no case commits it.
printf '__pycache__/\n.gate-tmp/\n' > "$REPO/.gitignore"

# The fixture decides the closure the gate sees.
cat > "$REPO/scripts/ci/affected.sh" <<EOF
#!/usr/bin/env bash
if [ -f "$SB/affected_fail" ]; then
  echo "affected: simulated closure failure" >&2
  exit 2
fi
cat "$SB/affected.txt" 2>/dev/null || true
EOF
chmod +x "$REPO/scripts/ci/affected.sh"

# cargo (fmt/metadata) never compiles. The metadata answer names two packages: `demo-pkg` for the
# gate runs (with its lib and integration-test targets, so check 2 can narrow to a target), and
# `conveyor-actions`, which the script's own --self-test resolves (#1744).
cat > "$BIN/cargo" <<EOF
#!/usr/bin/env bash
case "\${1:-}" in
  fmt|metadata) ;;
  *) printf 'cargo %s\n' "\$*" >> "$SB/compile-calls" ;;
esac
case "\${1:-}" in
  metadata) printf '{"packages":[{"name":"demo-pkg","manifest_path":"$REPO/crates/demo/Cargo.toml","targets":[{"name":"demo","kind":["lib"],"src_path":"$REPO/crates/demo/src/lib.rs"},{"name":"value","kind":["test"],"src_path":"$REPO/crates/demo/tests/value.rs"}]},{"name":"conveyor-actions","manifest_path":"$REPO/crates/conveyor-actions/Cargo.toml"}]}\n' ;;
esac
exit 0
EOF
printf '[package]\nname = "conveyor-actions"\nversion = "0.0.0"\n' > "$REPO/crates/conveyor-actions/Cargo.toml"

# cargo-guard: the gate must never call it. A call is recorded and succeeds, so a compile that
# came back would be caught by the record and not by luck.
cat > "$BIN/cargo-guard" <<EOF
#!/usr/bin/env bash
printf 'cargo-guard %s\n' "\$*" >> "$SB/compile-calls"
exit 0
EOF

# gh: `run list` and `run view` answer from $SB/preflight-state for the SHA the gate asked about.
# `run list` answers only when it is filtered to preflight.yml: other workflows pass at this SHA too.
cat > "$BIN/gh" <<EOF
#!/usr/bin/env bash
state="\$(cat "$SB/preflight-state" 2>/dev/null || echo green)"
sha=""; prev=""
for a in "\$@"; do [ "\$prev" = "--commit" ] && sha="\$a"; prev="\$a"; done
run() { printf '{"databaseId":%s,"headSha":"%s","event":"push","status":"%s","conclusion":"%s","url":"https://example.invalid/%s"}' "\$1" "\$2" "\$3" "\$4" "\$1"; }
other=0000000000000000000000000000000000000000
case "\$1 \$2" in
  "run list")
    printf '%s\n' "\$sha" >> "$SB/verdict-shas"
    case " \$* " in *" --workflow preflight.yml "*) ;; *) echo 'fixture: no workflow filter' >&2; exit 1 ;; esac
    case "\$state" in
      green|no-clippy|red-job) printf '[%s]\n' "\$(run 7 "\$sha" completed success)" ;;
      missing) echo '[]' ;;
      wrong-sha) printf '[%s]\n' "\$(run 7 "\$other" completed success)" ;;
      red) printf '[%s]\n' "\$(run 7 "\$sha" completed failure)" ;;
      red-after-green) printf '[%s,%s]\n' "\$(run 7 "\$sha" completed success)" "\$(run 8 "\$sha" completed failure)" ;;
      green-then-running) printf '[%s,%s]\n' "\$(run 7 "\$sha" completed success)" "\$(run 8 "\$sha" in_progress '')" ;;
      green-then-cancelled) printf '[%s,%s]\n' "\$(run 7 "\$sha" completed success)" "\$(run 8 "\$sha" completed cancelled)" ;;
      foreign-event) printf '[%s]\n' "\$(run 7 "\$sha" completed success | sed 's/"push"/"pull_request"/')" ;;
      running) printf '[%s]\n' "\$(run 7 "\$sha" in_progress '')" ;;
      skipped) printf '[%s]\n' "\$(run 7 "\$sha" completed skipped)" ;;
      cancelled) printf '[%s]\n' "\$(run 7 "\$sha" completed cancelled)" ;;
      not-json) echo '<html>rate limited</html>' ;;
      null-run) echo '[null]' ;;
      no-jobs) printf '[%s]\n' "\$(run 7 "\$sha" completed success)" ;;
      unreadable) echo 'HTTP 401: Bad credentials' >&2; exit 1 ;;
    esac ;;
  "run view")
    step=success; [ "\$state" = no-clippy ] && step=skipped
    [ "\$state" != no-jobs ] || { echo '{"message":"Server Error"}'; exit 0; }
    job=success; [ "\$state" = red-job ] && job=failure
    printf '{"jobs":[{"conclusion":"%s","steps":[{"name":"cargo clippy --all-targets -D warnings","conclusion":"%s"}]}]}\n' "\$job" "\$step" ;;
  "api -X")
    printf '%s\n' "\$*" >> "$SB/status-posts"
    [ ! -e "$SB/status-refused" ] || exit 1 ;;
esac
exit 0
EOF
chmod +x "$BIN/cargo" "$BIN/cargo-guard" "$BIN/gh"
echo green > "$SB/preflight-state"

# ── the sandbox repository: the #1596 shape, no removed const ───────────────────────────────
git -C "$REPO" init -q -b main
git -C "$REPO" config user.email fixture@example.invalid
git -C "$REPO" config user.name fixture
git -C "$REPO" config diff.renames true # git's default, whatever the host's config says
printf 'pub const MAX_CALLS: usize = 12;\npub fn count() -> usize { 8 }\n' > "$REPO/crates/demo/src/lib.rs"
printf 'assert_eq!(MAX_CALLS, 12);\nassert_eq!(count(), 8);\n' > "$REPO/crates/demo/tests/value.rs"
printf 'const RESERVED_GAPS: [i64; 3] = [6, 84, 87];\n' > "$REPO/crates/demo/tests/s07_schema.rs"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m base
git -C "$REPO" update-ref refs/remotes/origin/main "$(git -C "$REPO" rev-parse main)"
git -C "$REPO" checkout -q -b issue
# The measured shape: a bare source literal and a bare expected literal move together; neither
# removed line is a `const`, so check 2 selects nothing and only the package run can see it.
printf 'pub const MAX_CALLS: usize = 12;\npub fn count() -> usize { 14 }\n' > "$REPO/crates/demo/src/lib.rs"
printf 'assert_eq!(MAX_CALLS, 12);\nassert_eq!(count(), 14);\n' > "$REPO/crates/demo/tests/value.rs"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m head

# Every gate invocation drops an inherited BASE/HEAD. The gate reads them from the environment
# (gate-affected.sh:34-35), and the sandbox repo builds its own history — so a value set by the
# caller (CI's checks-merge exports the merge_group base/head SHAs) would be applied to THESE
# fixtures and check 1a would refuse on a branch the sandbox never had (#1885).
run_gate() { # $1 = the affected closure the stub returns
  printf '%s\n' "$1" > "$SB/affected.txt"
  rm -f "$SB/design-pack-invocations" "$SB/check-docs-invocations" "$SB/verdict-shas"
  ( cd "$REPO" && env -u BASE -u HEAD -u TEST_DATABASE_URL -u REDIS_URL SHORTCUT_CARGO=1 \
      PATH="$BIN:$PATH" CARGO_GUARD="$BIN/cargo-guard" \
      bash scripts/ci/gate-affected.sh --no-fetch ) > "$SB/out.log" 2>&1
}

if [ "$MODE" = all ]; then
# 1. a Rust diff passes with no preflight run at all, with no test Postgres.
# @verify=affected-package-tests
# @verify=gate-hosted-verdict.1
if run_gate "demo-pkg"; then ok "a Rust diff passes with no hosted preflight run"; else
  bad "a Rust diff must pass without a hosted preflight run (see $SB/out.log)"; cat "$SB/out.log"; fi
head_sha="$(git -C "$REPO" rev-parse HEAD)"
grep -q 'check 1: hosted compile/lint verdict not required locally' "$SB/out.log"   && [ ! -s "$SB/verdict-shas" ]   && ok "check 1 reports the closure and never asks gh for a preflight verdict"   || { bad "check 1 must not consult preflight"; tail -8 "$SB/out.log"; }
grep -q 'check 2: no changed numeric constant' "$SB/out.log" \
  && ok "the shape removes no const, so check 2 selects nothing (the measured miss)" \
  || bad "the shape must not trip check 2's constant selection"
# @verify=GATEAFFECTED.1
# @verify=GATEAFFECTED.2
# @verify=gate-hosted-verdict.3
grep -Eq "^check 2b: NOT PROVED HERE — no test ran for the affected packages: demo-pkg ?$" "$SB/out.log" \
  && grep -qF "check 2b: the full ci-public suite (project/tranche integration, merge_group and main) decides them" "$SB/out.log" \
  && ok "check 2b names the affected package as not proved locally and names the full CI route" \
  || bad "check 2b must name demo-pkg as not proved locally and the full CI route"

# 2. no preflight state blocks the gate: absent, red, running, off-head, unreadable and a
# skipped clippy step are all irrelevant now that preflight is manual dispatch only.
# @verify=affected-regression-1596
# @verify=GATE2B-REFUSE
# @verify=gate-hosted-verdict.2
stamp="$(git -C "$REPO" rev-parse --absolute-git-dir)/conveyor-gate-ok"
for state in missing wrong-sha red red-after-green running green-then-running green-then-cancelled \
             foreign-event skipped cancelled no-clippy red-job unreadable not-json null-run no-jobs; do
  echo "$state" > "$SB/preflight-state"
  rm -f "$stamp"
  if run_gate "demo-pkg" && [ -s "$stamp" ]; then
    grep -q 'check 1: hosted compile/lint verdict not required locally' "$SB/out.log" \
      && [ ! -s "$SB/verdict-shas" ] \
      && ok "preflight state '$state' does not block a Rust diff (no gh preflight lookup)" \
      || { bad "preflight state '$state' must not trigger a preflight lookup"; tail -8 "$SB/out.log"; }
  else
    bad "preflight state '$state' must not refuse the gate"; tail -8 "$SB/out.log"
  fi
  echo green > "$SB/preflight-state"
done
# The standalone preflight_verdict helper still fails closed for its own callers: `gh` not
# installed, and `gh` hanging past its time limit, are unreadable (exit 2), never a pass.
mkdir -p "$SB/no-gh"
rc=0
PATH="$SB/no-gh" "$(command -v python3)" -I "$REPO/scripts/ci/preflight_verdict.py" --sha "$head_sha" \
  > "$SB/no-gh.log" 2>&1 || rc=$?
[ "$rc" -eq 2 ] && grep -q 'UNREADABLE.*gh could not run' "$SB/no-gh.log" \
  && ok "a missing gh is unreadable, not a pass" || { bad "a missing gh must exit 2 (got $rc)"; cat "$SB/no-gh.log"; }
rc=0
python3 -I - "$REPO/scripts/ci/preflight_verdict.py" "$head_sha" > "$SB/slow-gh.log" 2>&1 <<'PY' || rc=$?
import runpy, subprocess, sys
def hangs(argv, timeout=None, **_):
    if timeout is None:
        sys.exit("gh is called without a time limit")
    raise subprocess.TimeoutExpired(argv, timeout)
subprocess.run = hangs
sys.exit(runpy.run_path(sys.argv[1])["main"](["--sha", sys.argv[2]]))
PY
[ "$rc" -eq 2 ] && grep -q 'UNREADABLE.*timed out' "$SB/slow-gh.log" \
  && ok "a gh that hangs is unreadable, not a pass" || { bad "a hanging gh must exit 2 (got $rc)"; cat "$SB/slow-gh.log"; }
# Control: a pass writes the stamp.
run_gate "demo-pkg" && [ -s "$stamp" ] \
  && ok "control: a pass writes the gate stamp" || bad "control: a pass must write the gate stamp"
grep -Eq "^$head_sha [0-9]+ rust-tests=not-run-locally proven-by=checks$" "$stamp" \
  && ok "the stamp says that no Rust test ran here and where they are proven" \
  || bad "the stamp must say that no Rust test ran here (got: $(cat "$stamp"))"

# A refusal takes back the stamp an earlier run left for the same HEAD.
touch "$SB/design-pack-fail"
if ! run_gate "demo-pkg" && [ ! -e "$stamp" ]; then ok "a refusal removes the earlier stamp"; else
  bad "a refusal must remove the earlier stamp"; fi
rm -f "$SB/design-pack-fail"
run_gate "demo-pkg" || bad "control: the gate must pass again"

# 2-status. The commit status repeats the stamp on request, for the stamped commit only. It is
# self-reported, so a forged one must buy nothing: the verdict reader never looks at statuses.
# @verify=gate-hosted-verdict.5
status() { ( cd "$REPO" && PATH="$BIN:$PATH" bash scripts/ci/gate-status.sh ) > "$SB/status.log" 2>&1; }
[ ! -e "$SB/status-posts" ] && ok "a gate run publishes no status unless asked" \
  || bad "a gate run must not publish a status by itself"
status && grep -q "statuses/$head_sha .*state=success.*NOT run locally.*target_url=https://example.invalid/7" "$SB/status-posts" \
  && ok "the status names the stamped commit, the missing Rust tests and the preflight run" \
  || { bad "the status must describe the stamped commit"; cat "$SB/status.log"; }
rm -f "$SB/status-posts"
printf '%040d 1\n' 0 > "$stamp"
status && [ ! -e "$SB/status-posts" ] && grep -q "no gate stamp for $head_sha" "$SB/status.log" \
  && ok "a stamp for another commit publishes nothing" || bad "a stamp for another commit must publish nothing"
run_gate "demo-pkg" || bad "control: the gate must pass again"
touch "$SB/status-refused"
status && grep -q 'WARN: gate status not published' "$SB/status.log" && [ -s "$stamp" ] \
  && ok "a refused status is a warning and leaves the stamp" || bad "a refused status must only warn"
rm -f "$SB/status-refused"
grep -qiE 'statuses|/status|conveyor/gate-affected-local' "$REPO/scripts/ci/preflight_verdict.py" "$REPO/scripts/ci/gate-affected.sh" \
  && bad "the gate must not read commit statuses" || ok "a forged status changes nothing: the gate reads none"

# A pass for another commit must not stamp the one that is checked out.
rm -f "$stamp"
other_sha="$(git -C "$REPO" commit-tree -p HEAD -m other 'HEAD^{tree}')"
( cd "$REPO" && env -u BASE HEAD="$other_sha" PATH="$BIN:$PATH" bash scripts/ci/gate-affected.sh --no-fetch ) \
  > "$SB/out.log" 2>&1 || true
[ ! -e "$stamp" ] && grep -q "NO STAMP: the checkout is at $head_sha" "$SB/out.log" \
  && ok "judging another commit writes no stamp for this one" \
  || { bad "judging $other_sha must not stamp $head_sha"; tail -5 "$SB/out.log"; }

# An empty diff judges nothing, so BASE=HEAD on a Rust branch must not produce a stamp.
# @verify=gate-hosted-verdict.7
rm -f "$stamp"
echo missing > "$SB/preflight-state"
rc=0
( cd "$REPO" && env -u HEAD BASE=HEAD PATH="$BIN:$PATH" bash scripts/ci/gate-affected.sh --no-fetch ) \
  > "$SB/out.log" 2>&1 || rc=$?
[ "$rc" -eq 0 ] && [ ! -e "$stamp" ] && grep -q 'NO STAMP: the diff against HEAD is empty' "$SB/out.log" \
  && ! grep -q 'the PR may open' "$SB/out.log" \
  && ok "an empty diff writes no stamp and says so" \
  || { bad "BASE=HEAD must write no stamp and say so (exit $rc)"; tail -5 "$SB/out.log"; }
echo green > "$SB/preflight-state"

# The static checks read the worktree and the stamp names HEAD, so the two must agree.
# @verify=gate-hosted-verdict.8
dirty_refused() { # <what> <file the refusal must name> <when it must be seen>
  rm -f "$stamp"
  if run_gate "demo-pkg"; then bad "$1 must refuse the gate"; else ok "$1 refuses the gate"; fi
  grep -q 'failing: check 0: worktree differs from HEAD' "$SB/out.log" && grep -qE "^    .* $2\$" "$SB/out.log" \
    && grep -q "differ from HEAD $3;" "$SB/out.log" \
    && [ ! -e "$stamp" ] && ok "$1: seen $3, names $2, writes no stamp" \
    || { bad "$1: must be seen $3, name $2 and write no stamp"; tail -5 "$SB/out.log"; }
}
printf 'edited\n' >> "$REPO/crates/demo/tests/value.rs"
dirty_refused "an unstaged edit" crates/demo/tests/value.rs "at the start"
git -C "$REPO" add crates/demo/tests/value.rs
dirty_refused "a staged edit" crates/demo/tests/value.rs "at the start"
git -C "$REPO" show HEAD:crates/demo/tests/value.rs > "$REPO/crates/demo/tests/value.rs"
dirty_refused "a staged edit undone in the worktree only" crates/demo/tests/value.rs "at the start"
git -C "$REPO" add crates/demo/tests/value.rs
# check-migration-ledger.py runs in check 5: the hook edits a tracked file while the gate runs.
printf 'import pathlib, sys\nif pathlib.Path("%s").exists():\n    open("scripts/proof/collect_units.py", "a").write("# late\\n")\nsys.exit(0)\n' \
  "$SB/edit-midway" > "$REPO/scripts/check-migration-ledger.py"
git -C "$REPO" commit -qam "a check with a hook"
touch "$SB/edit-midway"
dirty_refused "an edit while the checks run" scripts/proof/collect_units.py "after the checks ran"
rm -f "$SB/edit-midway"
git -C "$REPO" show HEAD:scripts/proof/collect_units.py > "$REPO/scripts/proof/collect_units.py"
printf 'note\n' > "$REPO/scratch-note.txt"
if run_gate "demo-pkg" && [ -s "$stamp" ] && grep -qx '    scratch-note.txt' "$SB/out.log"; then
  ok "an untracked file is named and does not refuse"; else
  bad "an untracked file must be named and must not refuse"; tail -5 "$SB/out.log"; fi
rm -f "$REPO/scratch-note.txt"

# A branch that changes preflight.yml is no longer special: the local gate does not consult
# preflight's verdict (it is manual dispatch only), so the Rust diff passes any preflight change.
git -C "$REPO" checkout -q -b own-preflight issue
mkdir -p "$REPO/.github/workflows"
printf 'name: preflight\n' > "$REPO/.github/workflows/preflight.yml"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m own-preflight
if run_gate "demo-pkg"; then ok "a Rust diff that changes preflight.yml passes the static gate"; else
  bad "a Rust diff that changes preflight.yml must pass (see $SB/out.log)"; tail -8 "$SB/out.log"; fi
grep -q 'check 1: hosted compile/lint verdict not required locally' "$SB/out.log" \
  && [ ! -s "$SB/verdict-shas" ] \
  && ok "changing preflight.yml no longer triggers a verdict lookup" \
  || { bad "changing preflight.yml must not trigger a verdict lookup"; tail -8 "$SB/out.log"; }
printf 'assert_eq!(count(), 14);\n' > "$REPO/crates/demo/tests/value.rs"
git -C "$REPO" commit -qam "a later Rust commit"
rm -f "$stamp"
if run_gate "demo-pkg" && [ -s "$stamp" ]; then
  ok "preflight.yml changed in an earlier commit passes too"; else
  bad "preflight.yml changed in an earlier commit must pass"; tail -8 "$SB/out.log"; fi

# The same in a diff of 4,000 files, and the claim and reauthor checks still see their sources.
# Each stub prints its own name, so the case proves that the check ran.
# @verify=LONGLIST.1
# @verify=LONGLIST.2
# @verify=LONGLIST.3
mkdir -p "$REPO/docs/evidence" "$REPO/scripts/claims" "$REPO/zz-long/generated/path/that/fills/the/pipe"
for f in verify-claims.py reauthor-outputs.py claims/action-residuals.py ci/check-claims-feed.py \
  ci/tests/test_verify_claims.py ci/tests/test_claims_feed.py ci/tests/test_action_residuals.py \
  ci/tests/test_reauthor_outputs.py ci/tests/test_decide_gates.py ci/tests/test_publish_reauth.py; do
  printf 'print("ran %s")\n' "$f" > "$REPO/scripts/$f"
done
(cd "$REPO/zz-long/generated/path/that/fills/the/pipe" && for i in $(seq 1 4000); do echo "$i" > "generated_file_$i.txt"; done)
git -C "$REPO" add -A
git -C "$REPO" commit -q -m "a long diff"
rm -f "$stamp"
if run_gate "demo-pkg" && [ -s "$stamp" ] \
  && grep -q 'check 1: hosted compile/lint verdict not required locally' "$SB/out.log"; then
  ok "LONGLIST.1 preflight.yml in a diff of 4,000 files passes without a self-verdict check"; else
  bad "LONGLIST.1 preflight.yml in a diff of 4,000 files must pass"; tail -5 "$SB/out.log"; fi
long_ran() { # id, what, script... — the gate ran every named script
  local id="$1" what="$2" missing="" f; shift 2
  for f in "$@"; do grep -qx "ran $f" "$SB/out.log" || missing="$missing $f"; done
  if [ -z "$missing" ]; then ok "$id a long diff runs the $what checks"; else
    bad "$id a long diff must run the $what checks; not run:$missing"; fi
}
long_ran LONGLIST.2 claims verify-claims.py ci/tests/test_verify_claims.py ci/check-claims-feed.py \
  ci/tests/test_claims_feed.py claims/action-residuals.py ci/tests/test_action_residuals.py
long_ran LONGLIST.3 reauthor ci/tests/test_reauthor_outputs.py ci/tests/test_decide_gates.py \
  ci/tests/test_publish_reauth.py

# The same in a diff of 4,000 files, and the claim and reauthor checks still see their sources.
# Each stub prints its own name, so the case proves that the check ran.
# @verify=LONGLIST.1
# @verify=LONGLIST.2
# @verify=LONGLIST.3
mkdir -p "$REPO/docs/evidence" "$REPO/scripts/claims" "$REPO/zz-long/generated/path/that/fills/the/pipe"
for f in verify-claims.py reauthor-outputs.py claims/action-residuals.py ci/check-claims-feed.py \
  ci/tests/test_verify_claims.py ci/tests/test_claims_feed.py ci/tests/test_action_residuals.py \
  ci/tests/test_reauthor_outputs.py ci/tests/test_decide_gates.py ci/tests/test_publish_reauth.py; do
  printf 'print("ran %s")\n' "$f" > "$REPO/scripts/$f"
done
(cd "$REPO/zz-long/generated/path/that/fills/the/pipe" && for i in $(seq 1 4000); do echo "$i" > "generated_file_$i.txt"; done)
git -C "$REPO" add -A
git -C "$REPO" commit -q -m "a long diff"
rm -f "$stamp"
if ! run_gate "demo-pkg" && [ ! -e "$stamp" ] \
  && grep -q 'REFUSED check 1: this branch changes .github/workflows/preflight.yml' "$SB/out.log"; then
  ok "LONGLIST.1 preflight.yml in a diff of 4,000 files is refused"; else
  bad "LONGLIST.1 preflight.yml in a diff of 4,000 files must refuse"; tail -5 "$SB/out.log"; fi
long_ran() { # id, what, script... — the gate ran every named script
  local id="$1" what="$2" missing="" f; shift 2
  for f in "$@"; do grep -qx "ran $f" "$SB/out.log" || missing="$missing $f"; done
  if [ -z "$missing" ]; then ok "$id a long diff runs the $what checks"; else
    bad "$id a long diff must run the $what checks; not run:$missing"; fi
}
long_ran LONGLIST.2 claims verify-claims.py ci/tests/test_verify_claims.py ci/check-claims-feed.py \
  ci/tests/test_claims_feed.py claims/action-residuals.py ci/tests/test_action_residuals.py
long_ran LONGLIST.3 reauthor ci/tests/test_reauthor_outputs.py ci/tests/test_decide_gates.py \
  ci/tests/test_publish_reauth.py

# A Rust file moved under docs/ is a Rust change: both paths of the move count.
git -C "$REPO" checkout -q -b moved-source main
git -C "$REPO" mv crates/demo/tests/s07_schema.rs docs/s07_schema.rs
git -C "$REPO" commit -q -m "move a Rust file"
[ "$(git -C "$REPO" diff --name-status main...HEAD | cut -c1-4)" = R100 ] || bad "the case must be a pure rename"
echo missing > "$SB/preflight-state"
rm -f "$stamp"
if run_gate "demo-pkg" && [ -s "$stamp" ] \
  && grep -q 'check 1: hosted compile/lint verdict not required locally' "$SB/out.log" \
  && grep -Eq "^check 2b: NOT PROVED HERE — no test ran for the affected packages: demo-pkg ?$" "$SB/out.log"; then
  ok "a Rust file moved under docs/ is a Rust surface and passes without a hosted verdict"; else
  bad "a Rust file moved under docs/ must be a Rust surface (see $SB/out.log)"; tail -8 "$SB/out.log"; fi
echo green > "$SB/preflight-state"

# A document that Rust compiles in needs the verdict; the docs-only case below needs none.
base_main="$(git -C "$REPO" rev-parse main)"
git -C "$REPO" checkout -q -b note-base main
printf 'pub const NOTE: &str = include_str!("../../../docs/note.md");\n' >> "$REPO/crates/demo/src/lib.rs"
printf 'one\n' > "$REPO/docs/note.md"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m "a compiled-in note"
git -C "$REPO" update-ref refs/remotes/origin/main HEAD
git -C "$REPO" checkout -q -b note-change
printf 'two\n' > "$REPO/docs/note.md"
git -C "$REPO" commit -qam note-change
echo missing > "$SB/preflight-state"
if run_gate "demo-pkg" \
  && grep -q 'check 1: hosted compile/lint verdict not required locally' "$SB/out.log" \
  && grep -Eq "^check 2b: NOT PROVED HERE — no test ran for the affected packages: demo-pkg ?$" "$SB/out.log"; then
  ok "a compiled-in document is treated as Rust surface and passes without a hosted verdict"
else
  bad "a compiled-in document must be treated as Rust surface (see $SB/out.log)"; tail -8 "$SB/out.log"; fi
# No answer from rust_inputs.py counts as a Rust input, never as "no Rust here".
git -C "$REPO" checkout -q -b opaque-base note-base
printf 'pub const OPAQUE: &str = include_str!(WHERE);\n' >> "$REPO/crates/demo/src/lib.rs"
git -C "$REPO" commit -qam "an include that cannot be resolved"
git -C "$REPO" update-ref refs/remotes/origin/main HEAD
git -C "$REPO" checkout -q -b opaque-change
printf '# unrelated\n' > "$REPO/docs/unrelated.md"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m opaque-change
if run_gate "demo-pkg" \
  && grep -q 'rust-inputs: UNRESOLVED' "$SB/out.log" \
  && grep -q 'check 1: hosted compile/lint verdict not required locally' "$SB/out.log" \
  && grep -Eq "^check 2b: NOT PROVED HERE — no test ran for the affected packages: demo-pkg ?$" "$SB/out.log"; then
  ok "an unresolved Rust input is reported as Rust surface and passes without a hosted verdict"
else
  bad "an unresolved Rust input must be reported as Rust surface (see $SB/out.log)"; tail -8 "$SB/out.log"; fi
echo green > "$SB/preflight-state"
git -C "$REPO" update-ref refs/remotes/origin/main "$base_main"
# A docs-only diff needs no verdict: case 3 below runs with none.

# 2b-skip. A CI-only diff has no Rust surface, so 2b skips with a named line and runs no test (#1762).
# @verify=GATE2B-SKIP
git -C "$REPO" checkout -q main
git -C "$REPO" checkout -q -b ci-only
mkdir -p "$REPO/.github/workflows"
printf 'name: ci\n' > "$REPO/.github/workflows/ci.yml"
printf '# example\n' > "$REPO/scripts/ci/example.sh"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m ci-only
if run_gate "demo-pkg"; then ok "a CI-only diff passes the gate without the test Postgres"; else
  bad "a CI-only diff must pass (see $SB/out.log)"; cat "$SB/out.log"; fi
grep -Fxq 'check 2b: skipped — the diff changes no Rust source, manifest, build input, migration or nextest config' "$SB/out.log" \
  && ok "check 2b names the skip" \
  || bad "check 2b must print the exact skip line on a CI-only diff"
[ ! -s "$SB/verdict-shas" ] \
  && ok "a CI-only diff asks for no compile verdict" \
  || bad "a CI-only diff must ask for no compile verdict"

# 2c. A `.claude/`-only diff has no Rust surface: clippy does not run at all, and check 1 says so.
# Measured 2026-12-10 on #2017: a `.claude/`-only lane selected 31 packages and spent 11+ minutes
# in clippy while holding one of the two machine-wide build slots.
# @verify=gatebusy.2
git -C "$REPO" checkout -q main
git -C "$REPO" checkout -q -b skills-only
mkdir -p "$REPO/.claude/skills/example"
printf -- '---\nname: example\ndescription: fixture\n---\n# example\n' \
  > "$REPO/.claude/skills/example/SKILL.md"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m skills-only
if run_gate "demo-pkg"; then ok "a skills-only diff passes the gate"; else
  bad "a skills-only diff must pass (see $SB/out.log)"; cat "$SB/out.log"; fi
grep -Fxq 'check 1: skipped — the diff changes no Rust source, manifest or build input (RUST_SURFACE empty)' "$SB/out.log" \
  && ok "check 1 names RUST_SURFACE as the skip reason" \
  || bad "check 1 must print the exact RUST_SURFACE skip line"
[ ! -s "$SB/verdict-shas" ] \
  && ok "a skills-only diff asks for no compile verdict" \
  || bad "a skills-only diff must ask for no compile verdict"

# 2d. A `.githooks/`-only diff (the repo early-gate and pre-push chain, #2847) has no Rust
# surface either: without this, adding a hook made gate-affected select every package and try to
# compile locally, against the 2026-11-20 no-local-compile direction.
git -C "$REPO" checkout -q main
git -C "$REPO" checkout -q -b hooks-only
mkdir -p "$REPO/.githooks"
printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/.githooks/pre-push"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m hooks-only
if run_gate "demo-pkg"; then ok "a hooks-only diff passes the gate"; else
  bad "a hooks-only diff must pass (see $SB/out.log)"; cat "$SB/out.log"; fi
grep -Fxq 'check 1: skipped — the diff changes no Rust source, manifest or build input (RUST_SURFACE empty)' "$SB/out.log" \
  && ok "check 1 treats a hooks-only diff as no Rust surface" \
  || bad "check 1 must treat .githooks/ as CI config (RUST_SURFACE empty)"
[ ! -s "$SB/verdict-shas" ] \
  && ok "a hooks-only diff asks for no compile verdict" \
  || bad "a hooks-only diff must ask for no compile verdict"

# 2e. An acceptance-manifest-only diff has no Rust surface either: acceptance/programme/*.toml is
# declarative verifier data, mapped by affected.py to no package and read by no crate. Counting
# it as Rust surface made a docs+manifest diff demand the test Postgres and compile locally.
git -C "$REPO" checkout -q main
git -C "$REPO" checkout -q -b acceptance-only
mkdir -p "$REPO/acceptance/programme"
printf '[project]\nkey = "S00"\n' > "$REPO/acceptance/programme/S00.toml"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m acceptance-only
if run_gate "demo-pkg"; then ok "an acceptance-only diff passes the gate"; else
  bad "an acceptance-only diff must pass (see $SB/out.log)"; cat "$SB/out.log"; fi
grep -Fxq 'check 1: skipped — the diff changes no Rust source, manifest or build input (RUST_SURFACE empty)' "$SB/out.log" \
  && ok "check 1 treats an acceptance-only diff as no Rust surface" \
  || bad "check 1 must treat acceptance/ as non-Rust data (RUST_SURFACE empty)"
[ ! -s "$SB/verdict-shas" ] \
  && ok "an acceptance-only diff asks for no compile verdict" \
  || bad "an acceptance-only diff must ask for no compile verdict"
fi

# 3. a docs-only diff runs no test target.
# @verify=affected-tests-bounded
git -C "$REPO" checkout -q main
git -C "$REPO" checkout -q -b docs-only
printf '# note\n' > "$REPO/README.md"
git -C "$REPO" add README.md
git -C "$REPO" commit -q -m docs
echo missing > "$SB/preflight-state"
if run_gate ""; then ok "a docs-only diff passes the gate with no preflight run"; else
  bad "a docs-only diff must pass (see $SB/out.log)"; cat "$SB/out.log"; fi
grep -q 'check 2b: no Rust package is affected' "$SB/out.log" \
  && ok "the gate reports no affected Rust package" \
  || bad "the gate must report no affected Rust package"
[ ! -s "$SB/verdict-shas" ] \
  && ok "a docs-only diff asks for no compile verdict" \
  || bad "a docs-only diff must ask for no compile verdict"
echo green > "$SB/preflight-state"
# check 1b (#4578): every diff runs the offline core invariants, never a pack build.
grep -Fxq -- '--core PACK_DATA_PIN= PACK_BASE_SHA= cargo=off' "$SB/design-pack-invocations" 2>/dev/null \
  && ok "check 1b runs design-pack --core on a docs-only diff" \
  || bad "check 1b must run design-pack --core (got: $(cat "$SB/design-pack-invocations" 2>/dev/null))"
# @verify=GDOC.1.1 a non-design diff skips check-docs (the generated docs index belongs to no build of this commit)
grep -Fq "check 5: check-docs — skipped (the generated docs index is not rebuilt" "$SB/out.log" \
  && ok "GDOC.1.1 a non-design diff names the check-docs skip" \
  || bad "GDOC.1.1 a non-design diff must name the check-docs skip"
[ ! -s "$SB/check-docs-invocations" ] \
  && ok "GDOC.1.1 a non-design diff runs no check-docs" \
  || bad "GDOC.1.1 a non-design diff must run no check-docs"

# 3a. a design-touching diff runs the same core invariants (#4578), and a red one refuses the gate.
git -C "$REPO" checkout -q -b design-diff origin/main
mkdir -p "$REPO/docs/design/data"
printf '{}\n' > "$REPO/docs/design/data/fixture.json"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m design-diff
if run_gate ""; then ok "a design-touching diff passes the gate"; else
  bad "a design-touching diff must pass (see $SB/out.log)"; cat "$SB/out.log"; fi
grep -Fxq -- '--core PACK_DATA_PIN= PACK_BASE_SHA= cargo=off' "$SB/design-pack-invocations" 2>/dev/null \
  && ok "check 1b runs design-pack --core on a design diff" \
  || bad "check 1b must run design-pack --core (got: $(cat "$SB/design-pack-invocations" 2>/dev/null))"
grep -q 'cargo=off$' "$SB/design-pack-invocations" 2>/dev/null \
  && ok "check 1b drops an inherited SHORTCUT_CARGO=1, which would make a design check compile" \
  || bad "check 1b must not pass SHORTCUT_CARGO on"
touch "$SB/design-pack-fail"
if run_gate ""; then bad "a red core invariant must red the gate"; else
  ok "a red core invariant reds the gate"; fi
grep -q "REFUSED check 1b" "$SB/out.log" \
  && ok "the gate names check 1b in its refusal" \
  || bad "the gate must name check 1b in its refusal"
rm -f "$SB/design-pack-fail"

# 3b. a published migration edited in place is refused; only a restore of its first-published
# bytes, or a new migration, passes (#2070). The live ledger holds every applied migration's
# checksum, so a tree that changes one cannot start.
# @verify=bug0157.4
git -C "$REPO" checkout -q main
mkdir -p "$REPO/migrations"
printf 'CREATE TABLE a(x int);\n' > "$REPO/migrations/0157_platform.sql"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m "the published migration"
git -C "$REPO" update-ref refs/remotes/origin/main "$(git -C "$REPO" rev-parse main)"
git -C "$REPO" checkout -q -b migration-edit
printf 'CREATE TABLE a(x int, y int);\n' > "$REPO/migrations/0157_platform.sql"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m "the edit #2047 made"
if run_gate ""; then bad "an edited applied migration must red the gate"; else
  ok "an edited applied migration reds the gate"; fi
grep -q 'REFUSED check 3b' "$SB/out.log" \
  && ok "check 3b names the refusal" || bad "check 3b must refuse an edited migration"
grep -q 'migrations/0157_platform.sql' "$SB/out.log" \
  && ok "check 3b names the edited file" || bad "check 3b must name the edited file"

# @verify=bug0157.5
git -C "$REPO" checkout -q main -- migrations/0157_platform.sql
git -C "$REPO" add -A
git -C "$REPO" commit -q -m "restore the published bytes (#2070)"
if run_gate ""; then ok "a restore of the first-published bytes passes the gate"; else
  bad "a restore of the first-published bytes must pass (see $SB/out.log)"; cat "$SB/out.log"; fi
grep -q 'no applied migration edited or deleted' "$SB/out.log" \
  && ok "an edit and its restore net to no change" \
  || bad "an edit and its restore must net to no change"
# The real incident's shape: main carries the bad bytes, the lane restores them. The net diff is
# a change, and the one accepted change is a revert to the first-published blob.
git -C "$REPO" checkout -q main
printf 'CREATE TABLE a(x int, y int);\n' > "$REPO/migrations/0157_platform.sql"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m "main carries the edit"
git -C "$REPO" update-ref refs/remotes/origin/main "$(git -C "$REPO" rev-parse main)"
git -C "$REPO" checkout -q -b migration-restore
git -C "$REPO" checkout -q main~1 -- migrations/0157_platform.sql
git -C "$REPO" add -A
git -C "$REPO" commit -q -m "the lane restores the published bytes"
if run_gate ""; then ok "a lane restoring main's edited migration passes the gate"; else
  bad "a lane restoring main's edited migration must pass (see $SB/out.log)"; cat "$SB/out.log"; fi
grep -q 'restored to its first-published bytes' "$SB/out.log" \
  && ok "check 3b names the restore as the sanctioned repair" \
  || bad "check 3b must name the restore"
# After the fix merges, main carries the published bytes again; a lane then only adds a file.
git -C "$REPO" checkout -q migration-restore
git -C "$REPO" update-ref refs/remotes/origin/main "$(git -C "$REPO" rev-parse migration-restore)"
git -C "$REPO" checkout -q -b migration-add
printf 'CREATE TABLE b(x int);\n' > "$REPO/migrations/0158_next.sql"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m "a new migration"
if run_gate ""; then ok "a new migration file passes the gate"; else
  bad "a new migration file must pass (see $SB/out.log)"; cat "$SB/out.log"; fi
grep -q 'no applied migration edited or deleted' "$SB/out.log" \
  && ok "check 3b reports no edit when only a file is added" \
  || bad "check 3b must report no edit for an addition"

# 3c. a failing affected.sh is refused, not silently treated as an empty closure.
# @verify=CISCRIPT.3
: > "$SB/affected_fail"
if run_gate "demo-pkg"; then
  bad "CISCRIPT.3 a failing affected.sh must refuse the gate"
else
  ok "CISCRIPT.3 a failing affected.sh refuses the gate"
fi
grep -q 'REFUSED check 1: scripts/ci/affected.sh failed to compute the diff closure' "$SB/out.log" \
  && ok "CISCRIPT.3 the closure failure names check 1" \
  || bad "CISCRIPT.3 check 1 must name the affected closure failure"
grep -q 'check 1: affected closure' "$SB/out.log" \
  && ok "CISCRIPT.3 the refusal records the affected closure failure" \
  || bad "CISCRIPT.3 the refusal must record the affected closure failure"
grep -q 'gate-affected: OK' "$SB/out.log" \
  && bad "CISCRIPT.3 a failed closure must not print gate-affected: OK" \
  || ok "CISCRIPT.3 a failed closure does not stamp the gate OK"
rm -f "$SB/affected_fail"

# 3d. a served-spec diff names the lock as unproved and never runs the lock writer; a red manual
# preflight state does not refuse the static gate or stop checks 2 and 2b.
# @verify=gate-fail-fast
git -C "$REPO" checkout -q -b spec-stale origin/main
mkdir -p "$REPO/crates/api/src"
printf 'pub fn changed_spec() {}\n' > "$REPO/crates/api/src/lib.rs"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m spec-stale
if run_gate "demo-pkg"; then
  ok "gate-fail-fast a served-spec diff passes without a hosted preflight verdict"
else
  bad "gate-fail-fast a served-spec diff must pass (see $SB/out.log)"; cat "$SB/out.log"
fi
grep -q 'check 1c: NOT PROVED HERE — served-spec.lock.json for crates/api/src/lib.rs' "$SB/out.log" \
  && ok "gate-fail-fast check 1c says the lock is not proved here" \
  || bad "gate-fail-fast check 1c must say the lock is not proved here"
grep -q 'served-spec lock is STALE: fixture' "$SB/out.log" \
  && bad "gate-fail-fast the lock writer must not run locally" \
  || ok "gate-fail-fast the lock writer does not run locally"
echo red > "$SB/preflight-state"
if run_gate "demo-pkg" \
  && grep -qE '^check 2b:' "$SB/out.log" \
  && grep -q 'check 1: hosted compile/lint verdict not required locally' "$SB/out.log"; then
  ok "gate-fail-fast a red preflight state does not refuse or stop the static checks"
else
  bad "gate-fail-fast a red preflight state must not refuse or stop the static checks"; tail -8 "$SB/out.log"
fi
echo green > "$SB/preflight-state"

# 3d2. a test-only diff inside a served-spec crate does not trigger check 1c (#3332): the
# served-spec lock writer is never invoked (it fails in this fixture) and the skip line is
# printed; real src changes above still run it.
# @verify=gate-spec-test-only
git -C "$REPO" checkout -q -b spec-test-only origin/main
mkdir -p "$REPO/crates/actions/tests" "$REPO/crates/api/tests" "$REPO/crates/api/src/tests"
printf '#[test] fn fixture() {}\n' > "$REPO/crates/actions/tests/fixture.rs"
printf '#[test] fn fixture() {}\n' > "$REPO/crates/api/tests/fixture.rs"
printf 'pub fn helper() {}\n' > "$REPO/crates/api/src/tests/helpers.rs"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m spec-test-only
spec_test_only_ok=1
if run_gate "demo-pkg"; then
  ok "gate-spec-test-only a test-only served-spec diff passes the gate"
else
  bad "gate-spec-test-only a test-only served-spec diff must pass (see $SB/out.log)"; cat "$SB/out.log"
  spec_test_only_ok=0
fi
grep -Fxq 'check 1c: skipped — the diff changes no served-spec source' "$SB/out.log" \
  && ok "gate-spec-test-only check 1c skips a test-only served-spec diff" \
  || { bad "gate-spec-test-only check 1c must print the skip line for test-only files"; spec_test_only_ok=0; }
if grep -q 'served-spec lock is STALE: fixture' "$SB/out.log"; then
  bad "gate-spec-test-only the served-spec lock writer must not run for test-only files"
  spec_test_only_ok=0
else
  ok "gate-spec-test-only the served-spec lock writer did not run for test-only files"
fi
if [ "$spec_test_only_ok" -eq 1 ]; then
  echo "ok: GATEFIX.14.3 check 1c is skipped for tests-only paths in a served-spec crate and the lock writer never runs"
else
  echo "FAIL: GATEFIX.14.3 check 1c was not skipped for tests-only paths as the scenario requires"
  fail=1
fi

# 3e. check 2 names the test file that still carries a changed constant's old value.
# @verify=gate-matched-target
git -C "$REPO" checkout -q -b const-change origin/main
printf 'pub const MAX_CALLS: usize = 24;\npub fn count() -> usize { 8 }\n' > "$REPO/crates/demo/src/lib.rs"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m const-change
if run_gate "demo-pkg"; then
  ok "gate-matched-target a changed constant with a matching test passes the gate"
else
  bad "gate-matched-target the changed-constant diff must pass (see $SB/out.log)"; cat "$SB/out.log"
fi
grep -q 'check 2: changed constants: MAX_CALLS 12' "$SB/out.log" \
  && ok "gate-matched-target check 2 extracts the changed constant's old value" \
  || bad "gate-matched-target check 2 must extract MAX_CALLS 12"
grep -q "check 2: NOT PROVED HERE — tests still carry an old value" "$SB/out.log" \
  && grep -qx '    crates/demo/tests/value.rs' "$SB/out.log" \
  && ok "gate-matched-target check 2 names the matching test file" \
  || bad "gate-matched-target check 2 must name crates/demo/tests/value.rs"

# 3f. an array literal that grows keeps its old numbers: no changed constant, no check 2 run.
# @verify=gate-array-literal
git -C "$REPO" checkout -q -b arr-change origin/main
printf 'const RESERVED_GAPS: [i64; 4] = [6, 84, 87, 234];\n' > "$REPO/crates/demo/tests/s07_schema.rs"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m arr-change
if run_gate "demo-pkg"; then
  ok "gate-array-literal an array-literal growth passes the gate"
else
  bad "gate-array-literal an array-literal growth must pass (see $SB/out.log)"; cat "$SB/out.log"
fi
grep -q 'check 2: no changed numeric constant' "$SB/out.log" \
  && ok "gate-array-literal an array-literal growth does not select check 2" \
  || bad "gate-array-literal an array-literal growth must not trip check 2"

# 3g. a branch behind origin/main whose merge is clean passes check 1a (#3464).
# @verify=GATEAFF.3
git -C "$REPO" checkout -q -b behind-clean origin/main
printf '# behind but clean\n' > "$REPO/behind-clean.md"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m behind-clean
git -C "$REPO" checkout -q -b main-ahead origin/main
printf '# main ahead\n' > "$REPO/main-ahead.md"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m main-ahead
git -C "$REPO" update-ref refs/remotes/origin/main "$(git -C "$REPO" rev-parse main-ahead)"
git -C "$REPO" checkout -q behind-clean
if run_gate ""; then
  ok "GATEAFF.3 a behind-but-clean branch passes check 1a"
else
  bad "GATEAFF.3 a behind-but-clean branch must pass (see $SB/out.log)"; cat "$SB/out.log"
fi
grep -q 'check 1a: merge is clean' "$SB/out.log" \
  && ok "GATEAFF.3 check 1a reports the merge is clean" \
  || bad "GATEAFF.3 check 1a must report the merge is clean"
grep -q 'REFUSED check 1a' "$SB/out.log" \
  && bad "GATEAFF.3 a clean behind merge must not refuse check 1a" \
  || ok "GATEAFF.3 a clean behind merge is not refused"

# 3h. a branch whose merge with origin/main conflicts is still refused with the path named (#3464).
# @verify=GATEAFF.4
git -C "$REPO" checkout -q -b conflict-branch origin/main
printf 'base\nbranch change\n' > "$REPO/conflict.txt"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m branch-side
git -C "$REPO" checkout -q -b conflict-main origin/main
printf 'base\nmain change\n' > "$REPO/conflict.txt"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m main-side
git -C "$REPO" update-ref refs/remotes/origin/main "$(git -C "$REPO" rev-parse conflict-main)"
git -C "$REPO" checkout -q conflict-branch
if run_gate ""; then
  bad "GATEAFF.4 a conflicting merge must be refused"
else
  ok "GATEAFF.4 a conflicting merge is refused check 1a"
fi
grep -q 'REFUSED check 1a' "$SB/out.log" \
  && ok "GATEAFF.4 check 1a names the refusal" \
  || bad "GATEAFF.4 check 1a must refuse the conflict"
grep -q 'conflict.txt' "$SB/out.log" \
  && ok "GATEAFF.4 check 1a names the conflicted path" \
  || bad "GATEAFF.4 check 1a must name the conflicted path"

# 3i. a test that CI's checks-fast runs, and that names a changed script, runs here too (#4626).
# @verify=GATEAFF.5
git -C "$REPO" update-ref refs/remotes/origin/main "$(git -C "$REPO" rev-parse conflict-main)"
git -C "$REPO" checkout -q -b ci-tests origin/main
cp scripts/ci/affected_ci_tests.py "$REPO/scripts/ci/"
mkdir -p "$REPO/.github/workflows"
printf 'jobs:\n  checks-fast:\n    steps:\n      - run: bash scripts/ci/tests/lib_test.sh\n      - run: bash scripts/ci/tests/other_test.sh\n  policy:\n    steps: []\n' \
  > "$REPO/.github/workflows/ci-public.yml"
printf 'ANSWER = 1\n' > "$REPO/scripts/ci/deep.py"
printf 'import deep\n' > "$REPO/scripts/ci/lib.py"
printf '#!/usr/bin/env bash\npython3 scripts/ci/lib.py && grep -q "ANSWER = 1" scripts/ci/deep.py\n' > "$REPO/scripts/ci/tests/lib_test.sh"
printf '#!/usr/bin/env bash\ntouch "%s/other-ran"\ncargo build\n' "$SB" > "$REPO/scripts/ci/tests/other_test.sh"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m ci-tests-base
git -C "$REPO" update-ref refs/remotes/origin/main HEAD
git -C "$REPO" checkout -q -b ci-tests-red
printf 'ANSWER = 2\n' > "$REPO/scripts/ci/deep.py"
git -C "$REPO" commit -qam ci-tests-red
if run_gate ""; then bad "GATEAFF.5 a red CI test of a script two imports away must refuse"; else
  ok "GATEAFF.5 a red CI test of a script two imports away refuses"; fi
grep -q 'FAILED check: check 5: CI test bash scripts/ci/tests/lib_test.sh' "$SB/out.log" \
  && ok "GATEAFF.5 the refusal names the test" || { bad "GATEAFF.5 the refusal must name the test"; cat "$SB/out.log"; }
[ ! -e "$SB/other-ran" ] && ok "GATEAFF.5 a test that the diff does not touch is not run" || bad "GATEAFF.5 an unrelated test ran"
printf 'ANSWER = 1 # the same\n' > "$REPO/scripts/ci/deep.py"
git -C "$REPO" commit -qam ci-tests-green
run_gate "" && ok "GATEAFF.5 the same test green passes" || { bad "GATEAFF.5 a green test must pass"; cat "$SB/out.log"; }
printf '# changed\n' >> "$REPO/scripts/ci/tests/other_test.sh"
git -C "$REPO" commit -qam ci-tests-compile
if ! run_gate "" && grep -q 'no Rust compile on this host: cargo build' "$SB/out.log"; then ok "GATEAFF.5 a test that compiles Rust is refused by name"; else
  bad "GATEAFF.5 a compile in a test must be refused"; cat "$SB/out.log"; fi

pick="$SB/pick"; mkdir -p "$pick/.github/workflows" "$pick/scripts/ci"
printf 'jobs:\n  checks-fast:\n    steps:\n      - run: python3 scripts/ci/lib.py --check\n      - name: x\n        run: |\n          python3 -I scripts/ci/lib.py --self-test\n          python3 scripts/ci/lib.py --write\n          python3 scripts/ci/lib.py --check "$BASE"\n  policy:\n    steps: []\n' \
  > "$pick/.github/workflows/ci-public.yml"
printf 'ANSWER = 1\n' > "$pick/scripts/ci/deep.py"
printf 'import deep\n' > "$pick/scripts/ci/lib.py"
picked="$(python3 -I scripts/ci/affected_ci_tests.py --root "$pick" --changed scripts/ci/deep.py)"
[ "$picked" = "$(printf 'python3 scripts/ci/lib.py --check\npython3 -I scripts/ci/lib.py --self-test')" ] \
  && ok "GATEAFF.5 the --check and --self-test commands of a changed script are selected, and no other command of it" \
  || bad "GATEAFF.5 the --check and --self-test commands must be selected; got: $picked"

# 4. the edited script's own self-test stays green (#1744).
# @verify=GATEAFFECTED.3
rm -f "$SB/affected.txt"
if ( cd "$REPO" && env -u BASE -u HEAD PATH="$BIN:$PATH" bash scripts/ci/gate-affected.sh --self-test ) \
    > "$SB/selftest.log" 2>&1; then
  ok "the gate script's self-test passes"
  grep -q 'gate-affected self-test: passed=[0-9][0-9]* failed=0' "$SB/selftest.log" \
    && ok "the self-test reports zero failures" \
    || bad "the self-test must report zero failures"
else
  bad "the gate script's self-test must pass (see $SB/selftest.log)"
  cat "$SB/selftest.log"
fi

# 4b. No workflow runs the gate itself, so its refusals cannot change a CI verdict. A comment, a
# fixture and --self-test are not a run.
# @verify=gate-hosted-verdict.6
ci_runs="$(grep -rnE '(bash|sh|\./)[^#]*scripts/ci/gate-affected\.sh' .github/workflows | grep -vE '^[^:]+:[0-9]+:[[:space:]]*#|--self-test' || true)"
[ -z "$ci_runs" ] && ok "no workflow runs gate-affected.sh" || bad "a workflow runs gate-affected.sh: $ci_runs"

# 5. across every case above, the gate made no compiling call (owner direction 2026-11-20).
# @verify=gate-hosted-verdict.4
if [ ! -s "$SB/compile-calls" ]; then
  ok "no case compiled Rust: cargo ran only fmt and metadata, cargo-guard never ran"
else
  bad "the gate made a compiling call:"; sort "$SB/compile-calls" | uniq -c
fi

# scenario_attest reads the harness's `ok: <id>` lines; name the reusable scenarios only when
# every case above passed (a red exit proves none of them).
if [ "$fail" -eq 0 ] && [ "$MODE" = all ]; then
  for id in gate-hosted-verdict.1 gate-hosted-verdict.2 gate-hosted-verdict.3 gate-hosted-verdict.4 \
            gate-hosted-verdict.5 gate-hosted-verdict.6 gate-hosted-verdict.7 gate-hosted-verdict.8; do
    echo "ok: $id"
  done
fi

exit "$fail"
