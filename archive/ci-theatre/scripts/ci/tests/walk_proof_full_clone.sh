#!/usr/bin/env bash
# walk_proof_full_clone.sh — verify the T20 walk-proof harness in a full clone after the
# #3243 readiness fold and in a shallow --depth 1 clone (conveyor#3348).
#
# Offline-ish git fixture harness: clones the PR head into throwaway clones under $TMPDIR,
# carries the pre-fold branch refs that hold the receipt's recorded head_sha, and runs
# scripts/ci/tests/t20_walk_proof.sh there. No network, no browser, no Rust compile.
#
#   @verify=WALKPROOF.1 a full clone carrying the pre-fold receipt head passes all four
#                      walk-proof scenarios while the recorded per-file walk_tree_sha256
#                      values equal the files at HEAD
#   @verify=WALKPROOF.2 a copy whose receipt walk_tree_sha256 for one walk spec is changed
#                      is refused naming that spec; a shallow --depth 1 clone of the
#                      unmodified PR head still exits 0
#
# Usage: bash scripts/ci/tests/walk_proof_full_clone.sh WALKPROOF.1|WALKPROOF.2|all
set -euo pipefail

ID="${1:-all}"
case "$ID" in
  WALKPROOF.1|WALKPROOF.2|all) ;;
  *) echo "usage: $0 WALKPROOF.1|WALKPROOF.2|all" >&2; exit 2 ;;
esac

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || true)"
if [ -z "$ROOT" ]; then
  ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
fi
cd "$ROOT"

RECORDED_HEAD="f40b53d5137c69f430e5a74c0ef097727632ee6a"
BRANCH="issue/3191-t20-walk-organisation-view-preset"
SPEC="apps/walk/e2e/portfolio-organisation/org-chart.spec.ts"
RECEIPT="docs/evidence/t20/walk/receipt.json"
ALL_IDS=(T20W1.1 T20W1.2 T20W2.1 T20W2.2)

tmp="$(mktemp -d "${TMPDIR:-/tmp}/walkproof-clone.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

fail=0
ok() { echo "ok: $1 $2"; }
bad() { echo "FAIL: $1 $2" >&2; fail=1; }

# Materialize the PR head into a full clone at $1. The two walk-proof harness files at the
# PR head are taken from $ROOT when they are edited but not yet committed (a shared worktree
# before the main thread commits); unrelated dirty files in the shared worktree are left out.
materialize_pr_head() {
  local dest="$1" p touched=0
  local files=(
    scripts/ci/tests/t20_walk_proof.sh
    scripts/ci/tests/walk_proof_full_clone.sh
  )
  git clone -q "$ROOT" "$dest"
  for p in "${files[@]}"; do
    if [ -e "$ROOT/$p" ] || [ -L "$ROOT/$p" ]; then
      if [ ! -e "$dest/$p" ] || ! cmp -s "$ROOT/$p" "$dest/$p"; then
        mkdir -p "$dest/$(dirname "$p")"
        cp -p "$ROOT/$p" "$dest/$p"
        touched=1
      fi
    elif [ -e "$dest/$p" ]; then
      rm -f "$dest/$p"
      touched=1
    fi
  done
  if [ "$touched" -eq 1 ]; then
    (
      cd "$dest"
      git config user.email test@example.invalid
      git config user.name test
      git add -A -- "${files[@]}"
      if ! git diff --cached --quiet; then
        git -c core.hooksPath=/dev/null -c commit.gpgsign=false \
          commit -q -m "test: PR head working tree"
      fi
    )
  fi
  # Carry the branch refs recorded with the receipt's pre-fold head_sha, fetched from the
  # source checkout when the local clone did not already include them.
  git -C "$dest" fetch -q origin "+refs/heads/$BRANCH:refs/remotes/origin/$BRANCH" \
    2>/dev/null || true
  if ! git -C "$dest" cat-file -e "$RECORDED_HEAD^{commit}" 2>/dev/null; then
    local url
    url="$(git -C "$ROOT" remote get-url origin 2>/dev/null || true)"
    if [ -n "$url" ]; then
      git -C "$dest" fetch -q "$url" "+refs/heads/$BRANCH:refs/remotes/origin/$BRANCH" \
        2>/dev/null || true
    fi
  fi
  if git -C "$dest" cat-file -e "$RECORDED_HEAD^{commit}" 2>/dev/null; then
    local tip
    tip="$(git -C "$ROOT" rev-parse --verify -q "refs/heads/$BRANCH^{commit}" || \
           git -C "$ROOT" rev-parse --verify -q "refs/remotes/origin/$BRANCH^{commit}" || true)"
    if [ -n "$tip" ] && git -C "$dest" cat-file -e "$tip^{commit}" 2>/dev/null; then
      git -C "$dest" update-ref "refs/remotes/origin/$BRANCH" "$tip" 2>/dev/null || true
    fi
  fi
}

run_full_clone_pass() {
  local full="$tmp/full" out rc id
  materialize_pr_head "$full"
  if [ ! -d "$full" ]; then
    bad WALKPROOF.1 "full clone was not created"
    return 0
  fi
  if ! git -C "$full" cat-file -e "$RECORDED_HEAD^{commit}" 2>/dev/null; then
    bad WALKPROOF.1 "full clone does not carry the recorded pre-fold head $RECORDED_HEAD"
    return 0
  fi
  set +e
  git -C "$full" merge-base --is-ancestor "$RECORDED_HEAD" HEAD
  rc=$?
  set -e
  if [ "$rc" -ne 1 ]; then
    bad WALKPROOF.1 "recorded head is not an existing non-ancestor object in the full clone (merge-base exit $rc)"
    return 0
  fi
  if ! git -C "$full" rev-parse --verify -q "refs/remotes/origin/$BRANCH^{commit}" >/dev/null && \
     ! git -C "$full" rev-parse --verify -q "refs/heads/$BRANCH^{commit}" >/dev/null; then
    bad WALKPROOF.1 "full clone does not carry the branch ref $BRANCH"
    return 0
  fi

  set +e
  out=$(cd "$full" && bash scripts/ci/tests/t20_walk_proof.sh 2>&1)
  rc=$?
  set -e
  if [ "$rc" -eq 0 ]; then
    ok WALKPROOF.1 "full clone with pre-fold head $RECORDED_HEAD passes bash scripts/ci/tests/t20_walk_proof.sh"
  else
    bad WALKPROOF.1 "full clone walk proof exited $rc: $(printf '%s\n' "$out" | tail -n 3 | tr '\n' ' ')"
    return 0
  fi
  for id in "${ALL_IDS[@]}"; do
    set +e
    out=$(cd "$full" && bash scripts/ci/tests/t20_walk_proof.sh "$id" 2>&1)
    rc=$?
    set -e
    if [ "$rc" -eq 0 ] && printf '%s\n' "$out" | grep -q "^ok: $id "; then
      ok WALKPROOF.1 "full clone $id exits 0"
    else
      bad WALKPROOF.1 "full clone $id exited $rc: $(printf '%s\n' "$out" | tail -n 3 | tr '\n' ' ')"
    fi
  done

  # The head is accepted only through the recorded per-file walk_tree_sha256 binding to HEAD.
  set +e
  out=$(cd "$full" && python3 -I - "$RECEIPT" 2>&1 <<'PY'
import hashlib
import json
import sys
from pathlib import Path

receipt = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
tree = receipt.get("walk_tree_sha256") or {}
specs = [
    "apps/walk/e2e/portfolio-organisation/org-chart.spec.ts",
    "apps/walk/e2e/portfolio-organisation/raci.spec.ts",
    "apps/walk/e2e/portfolio-organisation/seat.spec.ts",
]
missing = [s for s in specs if not tree.get(s)]
if missing:
    print("receipt walk_tree_sha256 lacks " + ", ".join(missing))
    sys.exit(1)
mismatch = []
for rel, recorded in sorted(tree.items()):
    path = Path(rel)
    if not path.is_file():
        mismatch.append(f"{rel} missing")
    elif hashlib.sha256(path.read_bytes()).hexdigest() != recorded:
        mismatch.append(f"{rel} differs")
if mismatch:
    print("; ".join(mismatch))
    sys.exit(1)
PY
)
  rc=$?
  set -e
  if [ "$rc" -eq 0 ]; then
    ok WALKPROOF.1 "receipt head accepted through the recorded per-file walk_tree_sha256 binding to HEAD"
  else
    bad WALKPROOF.1 "recorded per-file walk_tree_sha256 does not match HEAD: $out"
  fi
}

run_tamper_and_shallow() {
  local full="$tmp/full2" copy="$tmp/tampered" shallow="$tmp/shallow" out rc
  materialize_pr_head "$full"
  if [ ! -d "$full" ]; then
    bad WALKPROOF.2 "full clone was not created"
    return 0
  fi
  git clone -q "$full" "$copy"

  set +e
  out=$(python3 -I - "$copy/$RECEIPT" "$SPEC" 2>&1 <<'PY'
import json
import sys
from pathlib import Path

path = Path(sys.argv[1])
rel = sys.argv[2]
data = json.loads(path.read_text(encoding="utf-8"))
tree = data.get("walk_tree_sha256") or {}
old = tree.get(rel)
if not isinstance(old, str) or len(old) != 64:
    print(f"receipt has no sha256 for {rel}")
    sys.exit(1)
tree[rel] = ("0" if old[0] != "0" else "1") + old[1:]
data["walk_tree_sha256"] = tree
path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
PY
)
  rc=$?
  set -e
  if [ "$rc" -ne 0 ]; then
    bad WALKPROOF.2 "could not tamper receipt walk_tree_sha256 for $SPEC: $out"
    return 0
  fi

  set +e
  out=$(cd "$copy" && bash scripts/ci/tests/t20_walk_proof.sh T20W1.1 2>&1)
  rc=$?
  set -e
  if [ "$rc" -eq 0 ]; then
    bad WALKPROOF.2 "tampered walk_tree_sha256 was accepted (exit 0)"
  elif printf '%s\n' "$out" | grep -qF "FAIL: T20W1.1 $SPEC sha256 differs from the tree the receipt executed"; then
    ok WALKPROOF.2 "tampered walk_tree_sha256 refused (exit $rc) and names $SPEC"
  else
    bad WALKPROOF.2 "tampered walk_tree_sha256 refused (exit $rc) but did not name $SPEC: $(printf '%s\n' "$out" | tail -n 3 | tr '\n' ' ')"
  fi

  # A shallow --depth 1 clone of the unmodified PR head still passes.
  set +e
  out=$(git clone -q --depth 1 --no-local "file://$full" "$shallow" 2>&1)
  rc=$?
  set -e
  if [ "$rc" -ne 0 ]; then
    bad WALKPROOF.2 "shallow clone failed: $out"
    return 0
  fi
  if git -C "$shallow" cat-file -e "$RECORDED_HEAD^{commit}" 2>/dev/null; then
    bad WALKPROOF.2 "shallow --depth 1 clone unexpectedly carries $RECORDED_HEAD"
  fi
  set +e
  out=$(cd "$shallow" && bash scripts/ci/tests/t20_walk_proof.sh 2>&1)
  rc=$?
  set -e
  if [ "$rc" -eq 0 ]; then
    ok WALKPROOF.2 "shallow --depth 1 clone of the unmodified PR head exits 0"
  else
    bad WALKPROOF.2 "shallow --depth 1 clone of the unmodified PR head exited $rc: $(printf '%s\n' "$out" | tail -n 3 | tr '\n' ' ')"
  fi
}

case "$ID" in
  WALKPROOF.1)
    run_full_clone_pass
    ;;
  WALKPROOF.2)
    run_tamper_and_shallow
    ;;
  all)
    run_full_clone_pass
    run_tamper_and_shallow
    ;;
esac

exit "$fail"
