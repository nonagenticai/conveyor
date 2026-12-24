#!/usr/bin/env bash
# conveyor#2671 — the knowledge workbench's read models (U4.1–U4.3).
#
# @verify=U4.1 — a run's compiled context is readable after the call; included/excluded entries
#                 carry reason and budget; prompt_sha256 is present and the prompt text is absent.
# @verify=U4.2 — a superseded record keeps its history; record_get returns both records and the
#                 exclusion reason; recall honours the exclusion.
# @verify=U4.3 — an imported source is not shown as reviewed, published or included.
#
# Runs the targeted integration test through the sanctioned guarded runner; the compile/lint
# verdict belongs to the repository's GitHub-hosted preflight, and the test's exit code is the
# scenario verdict here.
#
# Usage: bash scripts/ci/tests/knowledge_read_models.sh U4.1|U4.2|U4.3
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$repo"

guard="${CARGO_GUARD:-$HOME/.claude/scripts/cargo-guard.py}"
if [ ! -x "$guard" ]; then
  echo "knowledge_read_models: cargo-guard.py is required — a bare compiling cargo is refused" >&2
  exit 1
fi

run_one() {
  local id="$1" filter="$2"
  echo "== @verify=${id} cargo-test integration ${filter}"
  python3 "$guard" test -p conveyor-actions --test integration "knowledge_read_models::${filter}" -- --nocapture
  echo "ok: ${id}"
}

case "${1:-}" in
  U4.1)
    run_one U4.1 context_manifest_lists_included_and_excluded_entries
    ;;
  U4.2)
    run_one U4.2 memory_record_lifecycle_keeps_history_and_exclusion_reason
    ;;
  U4.3)
    run_one U4.3 imported_source_is_not_reviewed_or_published
    ;;
  "")
    run_one U4.1 context_manifest_lists_included_and_excluded_entries
    run_one U4.2 memory_record_lifecycle_keeps_history_and_exclusion_reason
    run_one U4.3 imported_source_is_not_reviewed_or_published
    ;;
  *)
    echo "knowledge_read_models: unknown scenario $1 (expected U4.1, U4.2 or U4.3)" >&2
    exit 2
    ;;
esac
