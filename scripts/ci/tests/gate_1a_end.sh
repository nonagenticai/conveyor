#!/usr/bin/env bash
# gate_1a_end.sh — end-of-gate check 1a re-validation in scripts/ci/gate-affected.sh (#3332).
#
# Runs the real gate-affected.sh end to end in a throwaway git repository with a docs-only diff
# and stubbed tools (no network, no cargo compile, no database). A stub called during check 5
# ("check-migration-ledger.py") advances refs/remotes/origin/main mid-run, so the gate's
# start-of-run GATE_1A_TIP differs from the tip it sees at the end:
#   - GATEFIX.3.1  origin/main advances to a conflicting tip -> REFUSED check 1a (end), no stamp.
#   - GATEFIX.3.2  origin/main advances to a merge-clean tip -> "still merge-clean" + stamp;
#                  and an unchanged origin/main also reaches the still-merge-clean line + stamp.
#
# @verify=GATEFIX.3.1 — origin/main advancing to a conflicting tip refuses the stamp
# @verify=GATEFIX.3.2 — origin/main advancing to a merge-clean tip still stamps
#
# Usage: bash scripts/ci/tests/gate_1a_end.sh [GATEFIX.3.1|GATEFIX.3.2]
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT"

WANT="${1:-}"
case "$WANT" in
  ""|GATEFIX.3.1|GATEFIX.3.2) ;;
  *) echo "gate_1a_end: unknown argument: $WANT" >&2; exit 2 ;;
esac
want() { [ -z "$WANT" ] || [ "$WANT" = "$1" ]; }

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
git_clean() {
  env -u GIT_DIR -u GIT_INDEX_FILE -u GIT_WORK_TREE -u GIT_COMMON_DIR -u GIT_PREFIX \
      -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES git "$@"
}

SB="$(mktemp -d "${TMPDIR:-/tmp}/gate-1a-end.XXXXXX")"
trap 'rm -rf "$SB"' EXIT
REPO="$SB/repo"
BIN="$SB/bin"
mkdir -p "$REPO/scripts/ci/tests" "$REPO/scripts/proof" "$REPO/docs/design/scripts" "$BIN"
cp scripts/ci/gate-affected.sh "$REPO/scripts/ci/gate-affected.sh"
cp scripts/ci/rust_inputs.py "$REPO/scripts/ci/rust_inputs.py"
cp scripts/ci/classify_paths.py "$REPO/scripts/ci/classify_paths.py"
cp scripts/ci/gate-stamp.sh "$REPO/scripts/ci/gate-stamp.sh"
printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/design-pack.sh"
printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/tests/release_fetch_retry.sh"
printf 'process.exit(0);\n' > "$REPO/docs/design/scripts/check-docs.cjs"
printf 'import sys\nsys.exit(0)\n' > "$REPO/scripts/proof/collect_units.py"
printf 'import sys\nsys.exit(0)\n' > "$REPO/scripts/ci/check-release-fetch.py"
printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/check-signoff.sh"
printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/tests/signoff.sh"
printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/served-spec-lock.sh"
printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/affected.sh"

# The check-5 hook: when GATE_ADVANCE_TO_FILE names an already-written SHA, move origin/main to
# it mid-run (check 5 runs after GATE_1A_TIP is captured and before the end-of-gate check 1a).
cat > "$REPO/scripts/check-migration-ledger.py" <<'PY'
import os
import subprocess
import sys

advance = os.environ.get("GATE_ADVANCE_TO_FILE", "")
if advance and os.path.exists(advance):
    with open(advance, encoding="utf-8") as fh:
        sha = fh.read().strip()
    if sha:
        subprocess.run(["git", "update-ref", "refs/remotes/origin/main", sha], check=False)
sys.exit(0)
PY
chmod +x "$REPO"/scripts/ci/*.sh "$REPO"/scripts/ci/tests/*.sh

cat > "$BIN/cargo" <<EOF
#!/usr/bin/env bash
case "\${1:-}" in
  metadata) printf '{"packages":[]}\n' ;;
esac
exit 0
EOF
cat > "$BIN/cargo-guard" <<EOF
#!/usr/bin/env bash
if [ "\${1:-}" = "--print-target" ]; then echo "$SB/target"; exit 0; fi
exit 0
EOF
chmod +x "$BIN/cargo" "$BIN/cargo-guard"

# ── the sandbox repository: base -> branch (README edit); two candidate main tips ────────────
git_clean -C "$REPO" init -q -b main
git_clean -C "$REPO" config user.email fixture@example.invalid
git_clean -C "$REPO" config user.name fixture
git_clean -C "$REPO" config commit.gpgsign false
printf 'base\n' > "$REPO/README.md"
printf 'keep\n' > "$REPO/keep.txt"
mkdir -p "$REPO/crates/demo/src"
printf 'pub fn demo() {}\n' > "$REPO/crates/demo/src/lib.rs"
git_clean -C "$REPO" add -A
git_clean -C "$REPO" commit -q -m base
BASE="$(git_clean -C "$REPO" rev-parse main)"
git_clean -C "$REPO" update-ref refs/remotes/origin/main "$BASE"
git_clean -C "$REPO" checkout -q -b issue
printf 'base\nbranch change\n' > "$REPO/README.md"
git_clean -C "$REPO" add -A
git_clean -C "$REPO" commit -q -m branch-side

# a merge-clean main tip: touches a file the branch does not touch
git_clean -C "$REPO" checkout -q -b clean-main "$BASE"
printf 'main addition\n' > "$REPO/notes.md"
git_clean -C "$REPO" add -A
git_clean -C "$REPO" commit -q -m main-clean
CLEAN_TIP="$(git_clean -C "$REPO" rev-parse HEAD)"

# a conflicting main tip: edits the same line of README.md
git_clean -C "$REPO" checkout -q -b conflict-main "$BASE"
printf 'base\nmain change\n' > "$REPO/README.md"
git_clean -C "$REPO" add -A
git_clean -C "$REPO" commit -q -m main-conflict
CONFLICT_TIP="$(git_clean -C "$REPO" rev-parse HEAD)"

git_clean -C "$REPO" checkout -q issue
HEAD_SHA="$(git_clean -C "$REPO" rev-parse HEAD)"
STAMP="$REPO/.git/conveyor-gate-ok"
ADVANCE_FILE="$SB/advance-to"

run_gate() { # <advance-sha-or-empty>
  printf '%s\n' "$1" > "$ADVANCE_FILE"
  git_clean -C "$REPO" update-ref refs/remotes/origin/main "$BASE"
  rm -f "$STAMP"
  RC=0
  (
    cd "$REPO"
    env -u BASE -u HEAD -u MERGE_GATE_NEXTEST -u NEXTEST_BIN \
      -u GATE_AFFECTED_REMOTE -u GATE_FULL_REMOTE -u GATE_REMOTE_INNER \
      -u GIT_DIR -u GIT_INDEX_FILE -u GIT_WORK_TREE -u GIT_COMMON_DIR -u GIT_PREFIX \
      PATH="$BIN:$PATH" \
      CARGO_GUARD="$BIN/cargo-guard" \
      GATE_ADVANCE_TO_FILE="$ADVANCE_FILE" \
      bash scripts/ci/gate-affected.sh --no-fetch
  ) > "$SB/out.log" 2>&1 || RC=$?
  OUT="$(cat "$SB/out.log")"
}

if want GATEFIX.3.2; then
pre32="$fail"
# unchanged origin/main: the gate still reaches the end-of-gate line and writes the stamp.
run_gate ""
if [ "$RC" -eq 0 ] && printf '%s\n' "$OUT" | grep -qF "check 1a (end): origin/main $BASE still merge-clean"; then
  ok "unchanged origin/main prints the still-merge-clean line"
else
  bad "unchanged origin/main did not print the still-merge-clean line (rc=$RC): $OUT"
fi
if [ -f "$STAMP" ] && [ "$(awk '{print $1}' "$STAMP")" = "$HEAD_SHA" ]; then
  ok "unchanged origin/main writes the gate stamp for HEAD"
else
  bad "unchanged origin/main did not write the gate stamp"
fi

# origin/main advances mid-run to a merge-clean tip: prints the new tip and stamps.
run_gate "$CLEAN_TIP"
if [ "$RC" -eq 0 ] && printf '%s\n' "$OUT" | grep -qF "check 1a (end): origin/main $CLEAN_TIP still merge-clean"; then
  ok "an advanced merge-clean origin/main prints that it is still merge-clean"
else
  bad "an advanced merge-clean origin/main was not reported (rc=$RC): $OUT"
fi
if [ -f "$STAMP" ] && [ "$(awk '{print $1}' "$STAMP")" = "$HEAD_SHA" ]; then
  ok "an advanced merge-clean origin/main writes the gate stamp for HEAD"
else
  bad "an advanced merge-clean origin/main did not write the gate stamp"
fi
if printf '%s\n' "$OUT" | grep -qF 'gate-affected: OK'; then
  ok "the gate reports OK after the end check passes"
else
  bad "the gate did not report OK after the end check"
fi
if [ "$fail" = "$pre32" ]; then
  echo "ok: GATEFIX.3.2 origin/main advancing to a merge-clean tip still stamps: the gate prints that origin/main is still merge-clean and writes the gate stamp"
else
  echo "FAIL: GATEFIX.3.2 origin/main advancing to a merge-clean tip did not still stamp"
fi
fi

if want GATEFIX.3.1; then
pre31="$fail"
# origin/main advances mid-run to a conflicting tip: refuse check 1a (end), name the path, no stamp.
run_gate "$CONFLICT_TIP"
if [ "$RC" -ne 0 ]; then
  ok "an advanced conflicting origin/main refuses the gate"
else
  bad "an advanced conflicting origin/main exited 0"
fi
if printf '%s\n' "$OUT" | grep -qF "REFUSED check 1a (end): origin/main advanced to $CONFLICT_TIP and now conflicts with HEAD: README.md"; then
  ok "the refusal names check 1a (end), the new tip and the conflicted path"
else
  bad "check 1a (end) refusal missing or malformed: $OUT"
fi
if [ ! -e "$STAMP" ]; then
  ok "no gate stamp is written after the check 1a (end) refusal"
else
  bad "a gate stamp was written despite the check 1a (end) refusal: $(cat "$STAMP")"
fi
if printf '%s\n' "$OUT" | grep -qF 'gate-affected: OK'; then
  bad "the gate still printed OK after the check 1a (end) refusal"
else
  ok "the gate does not print OK after the check 1a (end) refusal"
fi
if [ "$fail" = "$pre31" ]; then
  echo "ok: GATEFIX.3.1 origin/main advancing to a conflicting tip refuses the stamp: it refuses check 1a (end), names the conflicted paths and writes no gate stamp"
else
  echo "FAIL: GATEFIX.3.1 origin/main advancing to a conflicting tip did not refuse the stamp as the scenario requires"
fi
fi

echo "gate_1a_end: failed=$fail"
[ "$fail" -eq 0 ]
