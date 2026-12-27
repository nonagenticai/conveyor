#!/usr/bin/env bash
# programme_surface_truth.sh — the human-facing programme surfaces name the board and the
# truth-surface refresh path (conveyor#4168).
#
# @verify=SURFTRUTH.1 the entry points name the conveyor programme board and the Ready/Blocked meaning
# @verify=SURFTRUTH.2 the design README records the programme-truth.js provenance and refresh step
# @verify=SURFTRUTH.3 the progress dossier is the owning generator's output for the installed snapshot
#
# Usage: bash scripts/ci/tests/programme_surface_truth.sh SURFTRUTH.1|SURFTRUTH.2|SURFTRUTH.3|all
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

ID="${1:-all}"
case "$ID" in
  SURFTRUTH.1|SURFTRUTH.2|SURFTRUTH.3|all) ;;
  *) echo "usage: $0 SURFTRUTH.1|SURFTRUTH.2|SURFTRUTH.3|all" >&2; exit 2 ;;
esac

fail=0
ok() { echo "ok: $ID $1"; }
bad() { echo "FAIL: $ID $1" >&2; fail=1; }
has() {
  local file="$1" text="$2" label="$3"
  if [ -f "$file" ] && grep -qF -- "$text" "$file"; then
    ok "$label"
  else
    bad "$label (missing '$text' in $file)"
  fi
}

run_one() {
  case "$1" in
    SURFTRUTH.1)
      local board="https://github.com/orgs/nonagenticai/projects/2"
      local doc
      for doc in CLAUDE.md docs/plans/00-INDEX.md docs/plans/work-package-pr-lineage.md; do
        has "$doc" "## Where to see the programme" "$doc carries the board section"
        has "$doc" "$board" "$doc names the conveyor programme board URL"
        has "$doc" '`Ready` = no `needs` prerequisite' "$doc states the Ready meaning"
        has "$doc" '`Blocked` = a `needs` prerequisite' "$doc states the Blocked meaning"
        has "$doc" "docs/plans/project-board-layout.md" "$doc links the board layout"
      done
      ;;
    SURFTRUTH.2)
      local readme="docs/design/README.md"
      has "$readme" "programme-truth.js" "the design README names programme-truth.js"
      has "$readme" "programme-truth/v1" "the design README names the programme-truth/v1 schema"
      has "$readme" "snapshot_git_sha" "the design README names the snapshot_git_sha binding"
      has "$readme" "final-ledger.json" "the design README names the audit ledger source"
      has "$readme" "HISTORICAL" "the design README names the HISTORICAL mismatch banner"
      has "$readme" "publish-data.sh --data-only" "the design README names the design-pack publish command"
      has "$readme" "design-pack-publish" "the design README names the design-pack-publish workflow"
      ;;
    SURFTRUTH.3)
      if [ ! -f docs/design/data/msp.json ] || [ ! -f docs/design/docs/outputs.js ]; then
        echo "ok: SURFTRUTH.3 (skipped: design pack not installed; run scripts/ci/install-design-pack-data.sh)"
        return 0
      fi
      local tmp
      tmp="$(mktemp -d "${TMPDIR:-/tmp}/surftruth.XXXXXX")"
      if ! python3 scripts/build-programme-progress.py --out "$tmp/PROGRAMME-PROGRESS.md" >/dev/null 2>"$tmp/err"; then
        bad "build-programme-progress.py failed: $(tail -2 "$tmp/err" | tr '\n' ' ')"
        rm -rf "$tmp"
        return 0
      fi
      if diff -u docs/plans/PROGRAMME-PROGRESS.md "$tmp/PROGRAMME-PROGRESS.md" >"$tmp/diff" 2>&1; then
        ok "the committed PROGRAMME-PROGRESS.md equals the generator's output for the installed snapshot"
      else
        bad "the committed PROGRAMME-PROGRESS.md differs from the generator's output: $(head -5 "$tmp/diff" | tr '\n' ' ')"
      fi
      rm -rf "$tmp"
      ;;
  esac
}

if [ "$ID" = "all" ]; then
  for id in SURFTRUTH.1 SURFTRUTH.2 SURFTRUTH.3; do
    ID="$id"
    run_one "$id"
  done
else
  run_one "$ID"
fi

if [ "$fail" -ne 0 ]; then
  echo "$ID: FAILED" >&2
  exit 1
fi
echo "ok: $ID"
exit 0
