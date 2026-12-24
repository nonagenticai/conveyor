#!/usr/bin/env bash
# End-to-end fixture for gate-affected.sh check 2b (#1678): the changed packages' own tests are
# selected, the measured #1596 shape reds the gate locally, and a docs-only diff runs no test
# target.
#
# The real gate script runs end-to-end in a throwaway git repository with the environment it
# cannot have here (a cargo workspace, a Postgres, a full repo) replaced by stubs. The stub
# cargo-guard models the demo package's test as the one assertion the fixture writes — source
# value vs expected value — so a deliberately stale expectation genuinely fails the run. No
# network, no compilation, no container.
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
cp scripts/ci/shard_s3_profile.py "$REPO/scripts/ci/shard_s3_profile.py"
# check 1b classifies the diff with the real `design` predicate (#3464), so the sandbox needs it.
cp scripts/ci/classify_paths.py "$REPO/scripts/ci/classify_paths.py"
# The gate writes its stamp on success (#2162); the sandbox must carry the writer it calls, or
# every "must pass" case dies at the last line for a missing dependency rather than a gate verdict.
cp scripts/ci/gate-stamp.sh "$REPO/scripts/ci/gate-stamp.sh"

# ── stubs: everything the gate calls outside the selection ──────────────────────────────────
# design-pack records its invocation and the #3464 pin environment so the fixture can assert
# both "no design-pack command ran" (non-design diff) and the pinned invocation (design diff).
cat > "$REPO/scripts/ci/design-pack.sh" <<EOF
#!/usr/bin/env bash
printf '%s PACK_DATA_PIN=%s PACK_BASE_SHA=%s\n' "\$*" "\${PACK_DATA_PIN:-}" "\${PACK_BASE_SHA:-}" \\
  >> "$SB/design-pack-invocations"
exit 0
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
# check 1c's lock writer: a stale lock on a served-spec surface must refuse before clippy/tests.
printf '#!/usr/bin/env bash\nprintf "served-spec lock is STALE: fixture\\n" >&2\nexit 1\n' \
  > "$REPO/scripts/ci/served-spec-lock.sh"
chmod +x "$REPO"/scripts/ci/*.sh "$REPO"/scripts/ci/tests/*.sh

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
  metadata) printf '{"packages":[{"name":"demo-pkg","manifest_path":"$REPO/crates/demo/Cargo.toml","targets":[{"name":"demo","kind":["lib"],"src_path":"$REPO/crates/demo/src/lib.rs"},{"name":"value","kind":["test"],"src_path":"$REPO/crates/demo/tests/value.rs"}]},{"name":"conveyor-actions","manifest_path":"$REPO/crates/conveyor-actions/Cargo.toml"}]}\n' ;;
esac
exit 0
EOF
printf '[package]\nname = "conveyor-actions"\nversion = "0.0.0"\n' > "$REPO/crates/conveyor-actions/Cargo.toml"

# cargo-guard: clippy passes; `test -p ...` models the demo package's one assertion.
cat > "$BIN/cargo-guard" <<EOF
#!/usr/bin/env bash
if [ "\${1:-}" = "--print-target" ]; then echo "$SB/target"; exit 0; fi
if [ "\${1:-}" = "clippy" ]; then
  shift
  printf '%s\n' "\$*" >> "$SB/clippy-invocations"
  exit 0
fi
if [ "\${1:-}" = "test" ]; then
  shift
  printf '%s\n' "\$*" >> "$SB/test-invocations"
  python3 - "$REPO/crates/demo" <<'PY'
import pathlib, re, sys
demo = pathlib.Path(sys.argv[1])
print("ran test file crates/demo/tests/value.rs")
src = re.search(r"fn count\\(\\) -> usize \\{ (\\d+) \\}", (demo / "src/lib.rs").read_text())
exp = re.search(r"assert_eq!\\(count\\(\\), (\\d+)\\);", (demo / "tests/value.rs").read_text())
if not src or not exp or src.group(1) != exp.group(1):
    print("test result: FAILED. 1 failed; 0 passed")
    sys.exit(1)
sys.exit(0)
PY
  exit \$?
fi
exit 0
EOF
chmod +x "$BIN/cargo" "$BIN/cargo-guard"

# ── the sandbox repository: the #1596 shape, no removed const ───────────────────────────────
git -C "$REPO" init -q -b main
git -C "$REPO" config user.email fixture@example.invalid
git -C "$REPO" config user.name fixture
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
#
# The queue route is dropped for the same reason (#1939): checks-merge exports
# MERGE_GATE_NEXTEST=1 and NEXTEST_BIN job-wide, and this fixture's subject is the LOCAL gate —
# without the drop, check 2b takes the queue route and prints the nextest argv, so the assertion
# reads a route it is not testing (measured on #1957's merge group, 2026-12-09).
run_gate() { # $1 = the affected closure the stub returns
  printf '%s\n' "$1" > "$SB/affected.txt"
  rm -f "$SB/test-invocations" "$SB/clippy-invocations" "$SB/design-pack-invocations" "$SB/check-docs-invocations"
  ( cd "$REPO" && env -u BASE -u HEAD -u MERGE_GATE_NEXTEST -u NEXTEST_BIN \
      -u GATE_AFFECTED_REMOTE -u GATE_FULL_REMOTE -u GATE_REMOTE_INNER \
      GATE_LOCAL_NEXTEST=0 \
      PATH="$BIN:$PATH" CARGO_GUARD="$BIN/cargo-guard" \
      TEST_DATABASE_URL="postgres://fixture/db" REDIS_URL="redis://fixture/redis" \
      bash scripts/ci/gate-affected.sh --no-fetch ) > "$SB/out.log" 2>&1
}

run_gate_no_db() { # as run_gate, with no test Postgres in the environment
  printf '%s\n' "$1" > "$SB/affected.txt"
  rm -f "$SB/test-invocations" "$SB/design-pack-invocations" "$SB/check-docs-invocations"
  ( cd "$REPO" && env -u BASE -u HEAD -u MERGE_GATE_NEXTEST -u NEXTEST_BIN \
      -u GATE_AFFECTED_REMOTE -u GATE_FULL_REMOTE -u GATE_REMOTE_INNER \
      GATE_LOCAL_NEXTEST=0 \
      PATH="$BIN:$PATH" CARGO_GUARD="$BIN/cargo-guard" \
      env -u TEST_DATABASE_URL -u REDIS_URL bash scripts/ci/gate-affected.sh --no-fetch ) > "$SB/out.log" 2>&1
}

if [ "$MODE" = all ]; then
# 1. the measured shape is selected through its package, and the test file runs.
# @verify=affected-package-tests
if run_gate "demo-pkg"; then ok "the consistent #1596 shape passes the gate"; else
  bad "the consistent #1596 shape must pass (see $SB/out.log)"; cat "$SB/out.log"; fi
grep -q 'check 2: no changed numeric constant' "$SB/out.log" \
  && ok "the shape removes no const, so check 2 selects nothing (the measured miss)" \
  || bad "the shape must not trip check 2's constant selection"
# @verify=GATEAFFECTED.2
grep -q 'check 2b: demo-pkg; disk free' "$SB/out.log" \
  && grep -q 'route: test -p demo-pkg --lib --tests -- --test-threads=1' "$SB/out.log" \
  && ok "check 2b runs the affected package's tests" \
  || bad "check 2b must run the affected package's tests"
# @verify=GATEAFFECTED.1
grep -qx -e '-p demo-pkg --lib --tests -- --test-threads=1' "$SB/test-invocations" 2>/dev/null \
  && ok "the changed package's test target is among the selected tests" \
  || bad "the changed package's test target was not selected"
grep -q 'ran test file crates/demo/tests/value.rs' "$SB/out.log" \
  && ok "the changed test file runs" || bad "the changed test file did not run"

# 2. a deliberately stale expectation reds the gate before the PR.
# @verify=affected-regression-1596
printf 'assert_eq!(count(), 8);\n' > "$REPO/crates/demo/tests/value.rs"   # stale vs the source
if run_gate "demo-pkg"; then bad "a stale expectation must red the gate"; else
  ok "a stale expectation reds the gate"; fi
grep -q 'test result: FAILED' "$SB/out.log" \
  && ok "the failure surfaces from the package test run" \
  || bad "the stale expectation must fail inside check 2b"
grep -q 'gate-affected: REFUSED' "$SB/out.log" \
  && ok "the gate refuses on the package test failure" \
  || bad "the gate must refuse after a failed package test"
printf 'assert_eq!(count(), 14);\n' > "$REPO/crates/demo/tests/value.rs"
git -C "$REPO" checkout -q -- . 2>/dev/null || true

# 2b-converse. A diff with a Rust surface and no test Postgres still refuses (#1762).
# @verify=GATE2B-REFUSE
if run_gate_no_db "demo-pkg"; then bad "a Rust-surface diff without the test Postgres must refuse"; else
  ok "a Rust-surface diff without the test Postgres refuses"; fi
grep -q 'REFUSED check 2b' "$SB/out.log" \
  && ok "check 2b names its refusal when the Rust surface needs the test Postgres" \
  || bad "check 2b must refuse a Rust-surface diff without the test Postgres"

# 2b-skip. A CI-only diff has no Rust surface, so 2b skips with a named line and runs no test (#1762).
# @verify=GATE2B-SKIP
git -C "$REPO" checkout -q main
git -C "$REPO" checkout -q -b ci-only
mkdir -p "$REPO/.github/workflows"
printf 'name: ci\n' > "$REPO/.github/workflows/ci.yml"
printf '# example\n' > "$REPO/scripts/ci/example.sh"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m ci-only
if run_gate_no_db "demo-pkg"; then ok "a CI-only diff passes the gate without the test Postgres"; else
  bad "a CI-only diff must pass (see $SB/out.log)"; cat "$SB/out.log"; fi
grep -Fxq 'check 2b: skipped — the diff changes no Rust source, manifest, build input, migration or nextest config; CI'"'"'s checks-shard runs the full suite' "$SB/out.log" \
  && ok "check 2b names the skip and the shard that still covers it" \
  || bad "check 2b must print the exact skip line on a CI-only diff"
[ ! -s "$SB/test-invocations" ] \
  && ok "a CI-only diff runs no package test target" \
  || bad "a CI-only diff must run no package test target"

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
rm -f "$SB/clippy-invocations"
if run_gate "demo-pkg"; then ok "a skills-only diff passes the gate"; else
  bad "a skills-only diff must pass (see $SB/out.log)"; cat "$SB/out.log"; fi
grep -Fxq 'check 1: skipped — the diff changes no Rust source, manifest or build input (RUST_SURFACE empty)' "$SB/out.log" \
  && ok "check 1 names RUST_SURFACE as the skip reason" \
  || bad "check 1 must print the exact RUST_SURFACE skip line"
[ ! -s "$SB/clippy-invocations" ] \
  && ok "a skills-only diff runs no clippy" \
  || bad "a skills-only diff must run no clippy"
[ ! -s "$SB/test-invocations" ] \
  && ok "a skills-only diff runs no package test target" \
  || bad "a skills-only diff must run no package test target"

# 2d. A `.githooks/`-only diff (the repo early-gate and pre-push chain, #2847) has no Rust
# surface either: without this, adding a hook made gate-affected select every package and try to
# compile locally, against the 2026-11-20 no-local-compile direction.
git -C "$REPO" checkout -q main
git -C "$REPO" checkout -q -b hooks-only
mkdir -p "$REPO/.githooks"
printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/.githooks/pre-push"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m hooks-only
rm -f "$SB/clippy-invocations"
if run_gate "demo-pkg"; then ok "a hooks-only diff passes the gate"; else
  bad "a hooks-only diff must pass (see $SB/out.log)"; cat "$SB/out.log"; fi
grep -Fxq 'check 1: skipped — the diff changes no Rust source, manifest or build input (RUST_SURFACE empty)' "$SB/out.log" \
  && ok "check 1 treats a hooks-only diff as no Rust surface" \
  || bad "check 1 must treat .githooks/ as CI config (RUST_SURFACE empty)"
[ ! -s "$SB/clippy-invocations" ] \
  && ok "a hooks-only diff runs no clippy" \
  || bad "a hooks-only diff must run no clippy"
[ ! -s "$SB/test-invocations" ] \
  && ok "a hooks-only diff runs no package test target" \
  || bad "a hooks-only diff must run no package test target"

# 2e. An acceptance-manifest-only diff has no Rust surface either: acceptance/programme/*.toml is
# declarative verifier data, mapped by affected.py to no package and read by no crate. Counting
# it as Rust surface made a docs+manifest diff demand the test Postgres and compile locally.
git -C "$REPO" checkout -q main
git -C "$REPO" checkout -q -b acceptance-only
mkdir -p "$REPO/acceptance/programme"
printf '[project]\nkey = "S00"\n' > "$REPO/acceptance/programme/S00.toml"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m acceptance-only
rm -f "$SB/clippy-invocations"
if run_gate "demo-pkg"; then ok "an acceptance-only diff passes the gate"; else
  bad "an acceptance-only diff must pass (see $SB/out.log)"; cat "$SB/out.log"; fi
grep -Fxq 'check 1: skipped — the diff changes no Rust source, manifest or build input (RUST_SURFACE empty)' "$SB/out.log" \
  && ok "check 1 treats an acceptance-only diff as no Rust surface" \
  || bad "check 1 must treat acceptance/ as non-Rust data (RUST_SURFACE empty)"
[ ! -s "$SB/clippy-invocations" ] \
  && ok "an acceptance-only diff runs no clippy" \
  || bad "an acceptance-only diff must run no clippy"
[ ! -s "$SB/test-invocations" ] \
  && ok "an acceptance-only diff runs no package test target" \
  || bad "an acceptance-only diff must run no package test target"
fi

# 3. a docs-only diff runs no test target.
# @verify=affected-tests-bounded
git -C "$REPO" checkout -q main
git -C "$REPO" checkout -q -b docs-only
printf '# note\n' > "$REPO/README.md"
git -C "$REPO" add README.md
git -C "$REPO" commit -q -m docs
if run_gate ""; then ok "a docs-only diff passes the gate"; else
  bad "a docs-only diff must pass (see $SB/out.log)"; cat "$SB/out.log"; fi
grep -q 'check 2b: no Rust package is affected' "$SB/out.log" \
  && ok "the gate reports no affected Rust package" \
  || bad "the gate must report no affected Rust package"
[ ! -s "$SB/test-invocations" ] \
  && ok "no package test target runs on a docs-only diff" \
  || bad "a docs-only diff must run no package test target"
# check 1b (#3464): a diff with no design input skips by name and runs no design-pack command.
grep -Fxq 'check 1b: skipped — the diff has no design input' "$SB/out.log" \
  && ok "check 1b names the skip on a non-design diff" \
  || bad "check 1b must print the named skip line on a non-design diff"
[ ! -s "$SB/design-pack-invocations" ] \
  && ok "a non-design diff runs no design-pack data command" \
  || bad "a non-design diff must run no design-pack data command"
# @verify=GDOC.1.1 a non-design diff skips check-docs (the generated docs index belongs to no build of this commit)
grep -Fq "check 5: check-docs — skipped (no design input" "$SB/out.log" \
  && ok "GDOC.1.1: a non-design diff names the check-docs skip" \
  || bad "GDOC.1.1: a non-design diff must name the check-docs skip"
[ ! -s "$SB/check-docs-invocations" ] \
  && ok "GDOC.1.1: a non-design diff runs no check-docs" \
  || bad "GDOC.1.1: a non-design diff must run no check-docs"

# 3a. a design-touching diff runs design-pack --data with the snapshot pinned to the base (#3464).
git -C "$REPO" checkout -q -b design-diff origin/main
dbase="$(git -C "$REPO" rev-parse origin/main)"
mkdir -p "$REPO/docs/design/data"
printf '{}\n' > "$REPO/docs/design/data/fixture.json"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m design-diff
if run_gate ""; then ok "a design-touching diff passes the gate"; else
  bad "a design-touching diff must pass (see $SB/out.log)"; cat "$SB/out.log"; fi
grep -q -- "--data PACK_DATA_PIN=1 PACK_BASE_SHA=$dbase" "$SB/design-pack-invocations" 2>/dev/null \
  && ok "check 1b runs design-pack --data pinned to the base commit (PACK_DATA_PIN=1, PACK_BASE_SHA)" \
  || bad "check 1b must run design-pack --data with PACK_DATA_PIN=1 and PACK_BASE_SHA=$dbase (got: $(cat "$SB/design-pack-invocations" 2>/dev/null))"
# @verify=GDOC.1.2 a design diff still runs check-docs against the freshly built pack, and a
# failing check-docs still fails the gate.
[ -s "$SB/check-docs-invocations" ] \
  && ok "GDOC.1.2: a design diff runs check-docs after the design-pack build" \
  || bad "GDOC.1.2: a design diff must run check-docs"
touch "$SB/check-docs-fail"
if run_gate ""; then bad "GDOC.1.2: a failing check-docs must red the gate"; else
  ok "GDOC.1.2: a failing check-docs reds the gate"; fi
grep -q "check-docs" "$SB/out.log" \
  && ok "GDOC.1.2: the gate names check-docs in its refusal" \
  || bad "GDOC.1.2: the gate must name check-docs in its refusal"
rm -f "$SB/check-docs-fail"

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

# 3d. fail fast: a stale served-spec lock refuses at check 1c, BEFORE clippy and the test suite.
# 2026-12-20: #3149 failed check 1c at 15235 s because the script kept running check 2b's suite.
# @verify=gate-fail-fast
git -C "$REPO" checkout -q -b spec-stale origin/main
mkdir -p "$REPO/crates/api/src"
printf 'pub fn changed_spec() {}\n' > "$REPO/crates/api/src/lib.rs"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m spec-stale
if run_gate "demo-pkg"; then
  bad "gate-fail-fast a stale served-spec lock must refuse the gate"
else
  ok "gate-fail-fast a stale served-spec lock refuses the gate"
fi
grep -q 'FAILED check: check 1c: served-spec-lock' "$SB/out.log" \
  && ok "gate-fail-fast the stale lock failure names check 1c" \
  || bad "gate-fail-fast check 1c failure must name itself"
grep -q 'gate-affected: REFUSED — failing: check 1c: served-spec-lock' "$SB/out.log" \
  && ok "gate-fail-fast the refusal line names check 1c" \
  || bad "gate-fail-fast refusal line must name check 1c"
grep -q 'served-spec.lock.json is stale' "$SB/out.log" \
  && ok "gate-fail-fast the refusal tells the author how to regenerate the lock" \
  || bad "gate-fail-fast the stale-lock refusal must name the regenerated lock"
[ ! -s "$SB/clippy-invocations" ] \
  && ok "gate-fail-fast a stale lock stops before clippy" \
  || bad "gate-fail-fast a stale lock must not run clippy"
[ ! -s "$SB/test-invocations" ] \
  && ok "gate-fail-fast a stale lock stops before checks 2 and 2b" \
  || bad "gate-fail-fast a stale lock must not run the test suite"
if grep -q 'check 2b:' "$SB/out.log"; then
  bad "gate-fail-fast a stale lock must not reach check 2b"
else
  ok "gate-fail-fast a stale lock never reaches check 2b"
fi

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

# 3e. check 2 narrows a changed constant to the matched test target, not the closure: the
# changed-constant run invokes `cargo test -p demo-pkg --test value`, not the whole package set.
# @verify=gate-matched-target
git -C "$REPO" checkout -q -b const-change origin/main
printf 'pub const MAX_CALLS: usize = 24;\npub fn count() -> usize { 8 }\n' > "$REPO/crates/demo/src/lib.rs"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m const-change
if run_gate "demo-pkg"; then
  ok "gate-matched-target a changed constant with a matching test passes when the test passes"
else
  bad "gate-matched-target the changed-constant run must pass (see $SB/out.log)"; cat "$SB/out.log"
fi
grep -q 'check 2: changed constants: MAX_CALLS 12' "$SB/out.log" \
  && ok "gate-matched-target check 2 extracts the changed constant's old value" \
  || bad "gate-matched-target check 2 must extract MAX_CALLS 12"
grep -qx -e '-p demo-pkg --test value -- --test-threads=1' "$SB/test-invocations" 2>/dev/null \
  && ok "gate-matched-target check 2 runs only the matched test target" \
  || bad "gate-matched-target check 2 must run -p demo-pkg --test value (got: $(cat "$SB/test-invocations" 2>/dev/null))"
grep -q 'route: test -p demo-pkg --test value -- --test-threads=1' "$SB/out.log" \
  && ok "gate-matched-target the narrowed check 2 route is named in the log" \
  || bad "gate-matched-target the narrowed check 2 route must be named"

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

exit "$fail"
