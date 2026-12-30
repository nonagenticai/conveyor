#!/usr/bin/env bash
# @verify=gatestamp.1
# @verify=gatepr.6 the gate writes the stamp it passed (success-only ordering)
# The fixture for scripts/ci/gate-stamp.sh — the local gate's durable pass that
# .claude/hooks/block-ungated-pr.py reads at `gh pr create`. Two properties, both required:
#   1. the stamp names THIS tree's full HEAD sha and a fresh epoch, exactly two fields;
#   2. gate-affected.sh can only write it after its failure branch, so a refused gate never
#      stamps — the stamp is success-by-construction.
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
here="$root/scripts/ci/gate-stamp.sh"
affected="$root/scripts/ci/gate-affected.sh"

fail() { echo "gate_stamp: FAIL — $*" >&2; exit 1; }

# ── 1. the stamp's shape, in a throwaway repository ───────────────────────────────────────────
# The stamp lands in the worktree's git dir, so the fixture needs a real repository; one empty
# signed-off commit is all the HEAD sha it must name.
tmp="$(mktemp -d "${TMPDIR:-/tmp}/gate-stamp.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
git -C "$tmp" init -q
git -C "$tmp" -c user.name=gate -c user.email=gate@example.invalid commit -q --allow-empty --signoff -m one
head="$(git -C "$tmp" rev-parse HEAD)"

( cd "$tmp" && bash "$here" ) || fail "gate-stamp.sh exited non-zero"
gitdir="$(git -C "$tmp" rev-parse --absolute-git-dir)"
stamp="$gitdir/conveyor-gate-ok"
[ -f "$stamp" ] || fail "no stamp at $stamp"

# Exactly two whitespace-separated fields: the full HEAD sha and the epoch.
fields="$(cat "$stamp")"
set -- $fields
[ "$#" -eq 2 ] || fail "want two fields in '$fields', got $#"
[ "$1" = "$head" ] || fail "field 1 '$1' is not HEAD '$head'"
case "$2" in
  *[!0-9]*|'') fail "field 2 '$2' is not an integer" ;;
esac
now="$(date +%s)"
delta=$(( now - $2 ))
[ "$delta" -lt 0 ] && delta=$(( -delta ))
[ "$delta" -le 60 ] || fail "field 2 '$2' is ${delta}s from now (want <= 60)"

# ── 2. the call is after the failure branch (success-only) ────────────────────────────────────
# gate-affected.sh ends with `if [ "$failed" -ne 0 ]; then … exit 1; fi`; every stamp call must be
# numbered after that closing `fi`, so the only run that reaches it is the one where every check
# passed. A call inserted before it would stamp a refused gate.
branch_if="$(grep -n 'if \[ "\$failed" -ne 0 \]; then' "$affected" | head -1 | cut -d: -f1 || true)"
[ -n "$branch_if" ] || fail "gate-affected.sh has no failure branch"
branch_fi="$(awk -v start="$branch_if" 'NR > start && /^fi$/ { print NR; exit }' "$affected")"
[ -n "$branch_fi" ] || fail "no closing fi after line $branch_if in gate-affected.sh"
stamp_lines="$(grep -nF 'gate-stamp.sh' "$affected" | cut -d: -f1 || true)"
[ -n "$stamp_lines" ] || fail "gate-affected.sh never calls gate-stamp.sh"
while IFS= read -r line; do
  [ "$line" -gt "$branch_fi" ] || fail "gate-stamp.sh is called at line $line, not after the failure branch (fi at line $branch_fi); a refused gate could stamp"
done <<< "$stamp_lines"

echo "gate_stamp: OK"
