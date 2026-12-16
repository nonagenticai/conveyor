#!/usr/bin/env bash
# web_knowledge_depth.sh — the knowledge workbench carries the source, memory and configuration
# depth (conveyor#2736, scenario KN1.1).
#
# The literal scenario tag stays on apps/web/e2e/knowledge.spec.ts so the id binds one changed
# test file; this inventory harness avoids repeating it. It proves the three knowledge screens
# carry the promised wiring and that the exercising Playwright scenario is present:
#
#   - apps/web/src/screens/sources.rs   the seven-state transformation chain, passage inspector
#                                       and the retrieval test beside content (sources.list or a
#                                       named fail-closed gate, knowledge.query, eval candidates)
#   - apps/web/src/screens/memory.rs    Current / History / Derivation record views, successor
#                                       and exclusion reason, memory.record_get / records_list /
#                                       record_supersede / record_exclude or named gates
#   - apps/web/src/screens/knowledge.rs Current release / Draft / Compare, release snapshot,
#                                       knowledge-contract editor and memory-policy editor
#   - apps/web/e2e/knowledge.spec.ts    the tagged KN1.1 scenario that renders the records
#
# Offline and non-compiling: the browser proof is that spec in the web workflow; scenario
# attestation runs this harness at the head.
#
# Run: bash scripts/ci/tests/web_knowledge_depth.sh KN1.1
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"

WANT="${1:-}"
case "$WANT" in
  ""|KN1.1) ;;
  *)
    echo "usage: web_knowledge_depth.sh [KN1.1]" >&2
    exit 2
    ;;
esac

SOURCES=apps/web/src/screens/sources.rs
MEMORY=apps/web/src/screens/memory.rs
KNOWLEDGE=apps/web/src/screens/knowledge.rs
SPEC=apps/web/e2e/knowledge.spec.ts
fail=0

bad() {
  echo "FAIL: KN1.1 $1"
  fail=1
}

need() { # file needle what
  local file="$1" needle="$2" what="$3"
  if [ ! -f "$file" ]; then
    bad "$file is missing ($what)"
    return
  fi
  if ! grep -Fq -- "$needle" "$file"; then
    bad "$file lacks '$needle' ($what)"
  fi
}

# ── the source transformation inspector and retrieval test ────────────────────────────────────
for state in imported extracted reviewed published eligible retrieved included; do
  need "$SOURCES" "(\"$state\"," "the seven-state chain carries $state"
done
need "$SOURCES" '"sources.list"' 'the inspector invokes sources.list'
need "$SOURCES" 'sources.list is not in this role' 'an absent sources.list names its manifest gate'
need "$SOURCES" 'data-testid="source-inspector"' 'the source inspector panel'
need "$SOURCES" 'data-testid="source-inspector-gate"' 'the source inspector gate is addressable'
need "$SOURCES" 'data-testid="source-chain"' 'the seven-state chain renders'
need "$SOURCES" 'data-testid=format!("source-chain-{state_key}")' 'each chain state carries its test id'
need "$SOURCES" 'data-testid="source-passages"' 'the extracted passages table'
need "$SOURCES" 'review_state' 'a passage renders its review state'
need "$SOURCES" 'enabled' 'a passage renders whether it is enabled'
need "$SOURCES" 'data-testid="source-record"' 'the source record metadata'
need "$SOURCES" 'data-testid="sources-expected-evidence"' 'the retrieval test shows the expected evidence'
need "$SOURCES" '"Expected evidence"' 'the retrieval test reads the expected evidence'
need "$SOURCES" 'data-testid="sources-hits"' 'the retrieval hits render with locator/score/layer'
need "$SOURCES" '"eval_cases.create"' 'a retrieval miss records an evaluation candidate through eval_cases.create'
need "$SOURCES" 'eval_cases.create is not in this role' 'an absent eval_cases.create names its manifest gate'

# ── the memory record lifecycle ────────────────────────────────────────────────────────────────
for view in '"Current"' '"History"' '"Derivation"'; do
  need "$MEMORY" "$view" "the record views carry $view"
done
need "$MEMORY" 'data-testid="memory-record-lifecycle"' 'the memory record lifecycle panel'
need "$MEMORY" 'data-testid="memory-records-gate"' 'the record lifecycle gate is addressable'
need "$MEMORY" '"memory.records_list"' 'the record list invokes memory.records_list'
need "$MEMORY" '"memory.record_get"' 'the record inspector invokes memory.record_get'
need "$MEMORY" 'data-testid="memory-record-history"' 'the History view renders'
need "$MEMORY" 'data-testid="memory-record-successor"' 'History shows the successor'
need "$MEMORY" 'data-testid="memory-record-exclusion-reason"' 'History shows the exclusion reason'
need "$MEMORY" 'exclusion_reason' 'the exclusion reason is read from the record'
need "$MEMORY" 'supersedes_reason' 'the supersession reason is read from the successor'
need "$MEMORY" 'data-testid="memory-record-current"' 'the Current view renders'
need "$MEMORY" 'data-testid="memory-record-derivation"' 'the Derivation view renders'
need "$MEMORY" '"memory.record_supersede"' 'a correction adds a successor through memory.record_supersede'
need "$MEMORY" '"memory.record_exclude"' 'an exclusion is recorded through memory.record_exclude'
need "$MEMORY" 'memory.record_exclude is not in this role' 'an absent memory.record_exclude names its manifest gate'
need "$MEMORY" 'memory.record_supersede is not in this role' 'an absent memory.record_supersede names its manifest gate'
need "$MEMORY" '"Exclusion reason"' 'the exclusion requires a reason'

# ── effective configuration views and the two editors ──────────────────────────────────────────
for view in '"Current release"' '"Draft"' '"Compare"'; do
  need "$KNOWLEDGE" "$view" "the configuration views carry $view"
done
need "$KNOWLEDGE" 'data-testid="knowledge-config-tabs"' 'the configuration views are a tablist'
need "$KNOWLEDGE" 'release_snapshot' 'the current release reads the frozen release snapshot'
need "$KNOWLEDGE" 'data-testid="knowledge-compare"' 'the Compare view renders current vs draft'
need "$KNOWLEDGE" 'data-testid="knowledge-layers"' 'the layer resolution renders from the release'
need "$KNOWLEDGE" 'data-testid="knowledge-contract"' 'the knowledge-contract panel'
need "$KNOWLEDGE" '"capabilities.get"' 'the contract reads the capability detail'
need "$KNOWLEDGE" '"capabilities.bind_knowledge"' 'the knowledge-contract editor binds a pack'
need "$KNOWLEDGE" 'data-testid="knowledge-contract-gate"' 'an absent bind action names its manifest gate'
need "$KNOWLEDGE" 'data-testid="knowledge-memory-policy"' 'the memory-policy panel'
need "$KNOWLEDGE" 'data-testid="knowledge-memory-policy-effective"' 'the effective memory policy is shown'
need "$KNOWLEDGE" '"job_catalogue.update"' 'the memory-policy editor saves the draft definition'
need "$KNOWLEDGE" 'data-testid="knowledge-memory-policy-gate"' 'an absent update action names its manifest gate'

# ── the exercising browser scenario is present ─────────────────────────────────────────────────
if [ ! -f "$SPEC" ]; then
  bad "$SPEC is missing (the exercising Playwright spec)"
else
  need "$SPEC" 'verify=KN1.1' 'the scenario tag binding KN1.1'
  need "$SPEC" 'the source inspector and memory lifecycle views render their records' 'the spec names the scenario'
  need "$SPEC" '/knowledge/sources' 'the scenario opens the source inspector'
  need "$SPEC" '/knowledge/memory' 'the scenario opens the memory record lifecycle'
  need "$SPEC" 'data-testid="source-chain"' 'the scenario asserts the seven-state chain'
  need "$SPEC" 'source-chain-imported' 'the scenario asserts the chain records a reached state'
  need "$SPEC" 'source-chain-included' 'the scenario asserts the chain records a not-reached state'
  need "$SPEC" 'source-passages' 'the scenario asserts the passages render'
  need "$SPEC" 'memory-record-history' 'the scenario asserts the History view'
  need "$SPEC" 'Successor claim text' 'the scenario asserts History shows the successor'
  need "$SPEC" 'superseded by a corrected work-package claim' 'the scenario asserts History shows the exclusion reason'
  need "$SPEC" '"sources.list"' 'the scenario stubs the sources.list read'
  need "$SPEC" '"memory.record_get"' 'the scenario stubs the memory.record_get read'
fi

# ── the screens render no static fixture ───────────────────────────────────────────────────────
for screen in "$SOURCES" "$MEMORY" "$KNOWLEDGE"; do
  if ! bash scripts/ci/tests/web_no_fixture.sh "$screen" >/dev/null 2>&1; then
    bad "web_no_fixture.sh refused $screen"
  fi
done

if [ "$fail" -ne 0 ]; then
  echo "web_knowledge_depth: FAILED" >&2
  exit 1
fi

echo "ok: KN1.1 the source inspector renders the seven-state chain and passages and the memory History view shows the successor and exclusion reason"
echo "web_knowledge_depth: passed"
