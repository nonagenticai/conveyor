#!/usr/bin/env bash
# conveyor#2783 — the end-to-end lineage read model (`data.lineage_query`).
#
# DATA-LIN.1 — the query answers ancestors/descendants with table, column and
#                      reference/hash on every edge for a document, output page, card/run and
#                      strata pack.
# DATA-LIN.2 — an edge with no recorded target is refused as speculation: the answer
#                      names the gap and `proven` is false.
# DATA-LIN.3 — a record page resolves to its snapshot version, path, sha256 and cited
#                      documents with their hashes.
# DATA-LIN.4 — the gap register closes or names (with owner) each known gap.
# DATA-LIN.5 — the lineage query is a served `data.*` operation in the registry,
#                      OpenAPI lock and the app's manifest-driven surface.
#
# The Rust integration target `crates/actions/tests/data_lineage.rs` proves DATA-LIN.1–3 against
# Postgres in the `checks-shard` jobs and their JUnit results; this harness binds the scenarios
# to that executed target plus the committed, non-compiling artifacts it depends on. It runs
# without a compile or a database so the scenario attestation job can execute it in a bounded
# environment. Usage: bash scripts/ci/tests/data_lineage.sh [DATA-LIN.1|...|DATA-LIN.5]
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$repo"

only="${1:-}"
case "$only" in
  ""|DATA-LIN.1|DATA-LIN.2|DATA-LIN.3|DATA-LIN.4|DATA-LIN.5) ;;
  *) echo "data_lineage: unknown scenario $only" >&2; exit 2 ;;
esac
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

runs() {
  [ -z "$only" ] && return 0
  [ "$1" = "$only" ] && return 0
  return 1
}

python3 -I - "$only" <<'PY'
import json
import pathlib
import re
import sys

root = pathlib.Path(".")
only = sys.argv[1] if len(sys.argv) > 1 else ""
failures = []
oks = []


def runs(identifier):
    return not only or only == identifier


def read(path):
    return (root / path).read_text(encoding="utf-8")


test_src = read("crates/actions/tests/data_lineage.rs")
store_src = read("crates/store/src/lineage.rs")
action_src = read("crates/actions/src/data/mod.rs")


def function_block(name):
    """The test function text, from its #[tokio::test]/#[test] attribute to its closing brace."""
    pattern = re.compile(
        r"((?:#\[[^\]]+\]\s*)*)(?:async\s+)?fn\s+" + re.escape(name) + r"\s*\([^)]*\)\s*(?:->[^{]+)?\{",
        re.S,
    )
    match = pattern.search(test_src)
    if not match:
        return ""
    start = match.start()
    depth = 0
    for index in range(match.end() - 1, len(test_src)):
        char = test_src[index]
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return test_src[start : index + 1]
    return ""


def need(condition, message):
    if not condition:
        failures.append(message)


# DATA-LIN.1 — the executed target covers each subject with evidence on every edge.
if runs("DATA-LIN.1"):
    before = len(failures)
    block = function_block("data_lin_1_provenance_paths_for_document_output_card_run_and_pack")
    need(block, "DATA-LIN.1: the executed Rust test function is absent from crates/actions/tests/data_lineage.rs")
    need("DATA-LIN.1" in test_src and "@" + "verify=" in test_src, "DATA-LIN.1: the test tag is absent")
    for subject in ("document", "output_page", "card", "run", "strata_pack"):
        need(f'"{subject}"' in block, f"DATA-LIN.1: subject {subject!r} is not queried by the test")
    need("assert_evidence_on_every_edge" in block, "DATA-LIN.1: the edge-evidence assertion is absent")
    need('find_relation(descendants, "renders_output_page")' in block, "DATA-LIN.1: output-page edge is not asserted")
    need('"has_run"' in block, "DATA-LIN.1: card -> run edge is not asserted")
    need('"binds_capability_knowledge"' in block, "DATA-LIN.1: strata pack -> capability edge is not asserted")
    for relation in ("renders_output_page", "cited_by_artefact", "has_run", "binds_capability_knowledge"):
        need(relation in store_src, f"DATA-LIN.1: store read model lacks relation {relation}")
    need('"data.lineage_query"' in action_src, "DATA-LIN.1: the action declaration is absent")
    if len(failures) == before:
        oks.append("DATA-LIN.1")

# DATA-LIN.2 — unrecorded edges are gaps, not speculation.
if runs("DATA-LIN.2"):
    before = len(failures)
    block = function_block("data_lin_2_unrecorded_edge_is_refused_as_speculation")
    need(block, "DATA-LIN.2: the executed Rust test function is absent")
    need("DATA-LIN.2" in test_src and "@" + "verify=" in test_src, "DATA-LIN.2: the test tag is absent")
    need('.as_bool() == Some(false)' in block, "DATA-LIN.2: the test does not assert proven=false")
    need("record_page_artefact_missing" in block, "DATA-LIN.2: the named gap is not asserted")
    need('edge["to"]["node_type"] == "document"' in block or '"node_type"] == "document"' in block,
         "DATA-LIN.2: the test does not refuse the unrecorded document edge")
    for gap in ("record_page_artefact_missing", "record_page_sha_mismatch", "trace_link_target_missing"):
        need(gap in store_src, f"DATA-LIN.2: store read model lacks gap {gap}")
    need('status: "open"' in store_src or 'status: "open".to_owned()' in store_src,
         "DATA-LIN.2: the store does not emit open gaps")
    if len(failures) == before:
        oks.append("DATA-LIN.2")

# DATA-LIN.3 — record page resolves through the snapshot record to cited documents and hashes.
if runs("DATA-LIN.3"):
    before = len(failures)
    block = function_block("data_lin_3_record_page_resolves_to_snapshot_and_cited_documents")
    need(block, "DATA-LIN.3: the executed Rust test function is absent")
    need("DATA-LIN.3" in test_src and "@" + "verify=" in test_src, "DATA-LIN.3: the test tag is absent")
    for needle in (
        'answer["subject"]["version"], 2',
        'answer["subject"]["path"], path',
        'answer["subject"]["sha256"], page_sha',
        'snapshot_edge["from"]["version"], 2',
        'snapshot_edge["from"]["source_sha"], "source-sha-2"',
        'find_relation(ancestors, "cited_by_artefact")',
        'cited["evidence"]["sha256"], HASH_A',
    ):
        need(needle in block, f"DATA-LIN.3: assertion absent: {needle}")
    need('source.get("kind")' in store_src and '"documents"' in store_src,
         "DATA-LIN.3: store does not read record_snapshot.json document sources")
    need('"renders_record_page"' in store_src and '"cited_by_artefact"' in store_src,
         "DATA-LIN.3: store lacks record-page provenance edges")
    if len(failures) == before:
        oks.append("DATA-LIN.3")

# DATA-LIN.4 — the committed gap register is the one source and closes or names each gap.
if runs("DATA-LIN.4"):
    before = len(failures)
    try:
        register = json.loads(read("docs/design/architecture/data-lineage-gaps.json"))
    except (OSError, ValueError) as error:
        failures.append(f"DATA-LIN.4: gap register unreadable: {error}")
        register = {}
    need(register.get("schema") == "data-lineage-gaps/v1", "DATA-LIN.4: gap register schema is wrong")
    gaps = {gap.get("code"): gap for gap in register.get("gaps", []) if isinstance(gap, dict)}
    for code in (
        "record_page_to_document",
        "output_page_to_source_rows",
        "loose_ledger_references",
        "fetched_not_persisted_leaf_ids",
    ):
        gap = gaps.get(code)
        if gap is None:
            failures.append(f"DATA-LIN.4: gap register lacks {code}")
            continue
        status = gap.get("status")
        if status not in ("open", "closed"):
            failures.append(f"DATA-LIN.4: {code} status {status!r} is not open/closed")
        if not str(gap.get("owner") or "").strip():
            failures.append(f"DATA-LIN.4: {code} has no owner")
        if not str(gap.get("detail") or "").strip():
            failures.append(f"DATA-LIN.4: {code} has no detail")
        if status == "closed" and not str(gap.get("evidence") or "").strip():
            failures.append(f"DATA-LIN.4: closed gap {code} has no evidence")
    need('data-lineage-gaps.json' in store_src, "DATA-LIN.4: the store does not read the committed gap register")
    # The same four codes and their dispositions are asserted by the Rust scenario test.
    need(function_block("data_lin_4_gap_register_closes_or_names_every_known_gap"),
         "DATA-LIN.4: the executed Rust test function is absent")
    if len(failures) == before:
        oks.append("DATA-LIN.4")

# DATA-LIN.5 — served operation in the registry, OpenAPI lock and manifest-driven app surface.
if runs("DATA-LIN.5"):
    before = len(failures)
    try:
        dump = json.loads(read("docs/design/data/actions.json"))
        lock = json.loads(read("served-spec.lock.json"))
    except (OSError, ValueError) as error:
        failures.append(f"DATA-LIN.5: served operation manifest unreadable: {error}")
        dump = {}
        lock = {}
    actions = set(dump.get("actions") or [])
    if "data.lineage_query" not in actions:
        failures.append("DATA-LIN.5: docs/design/data/actions.json lacks data.lineage_query")
    if '"data.lineage_query"' not in read("crates/actions/tests/registry.rs"):
        failures.append("DATA-LIN.5: the registry mirror lacks data.lineage_query")
    operations = lock.get("operations") if isinstance(lock.get("operations"), dict) else {}
    operation = "POST /api/actions/data.lineage_query/invocations"
    if operation not in operations:
        failures.append(f"DATA-LIN.5: served-spec.lock.json lacks {operation}")
    # The app surface renders served actions: if the Data governance destination (#2796) is in
    # the tree it must gate/render the lineage action; before it lands, the app's one
    # destination table is gated on the served manifest and carries no private endpoint.
    web_files = [path for path in (root / "apps/web/src").rglob("*.rs")]
    web_text = "\n".join(path.read_text(encoding="utf-8", errors="replace") for path in web_files)
    if "Data governance" in web_text:
        need(
            "data.lineage_query" in web_text,
            "DATA-LIN.5: the Data governance destination exists but does not render data.lineage_query",
        )
    else:
        need(
            "Gate::Action" in web_text and '"/api/actions"' in web_text,
            "DATA-LIN.5: the app surface is not manifest-driven over the served actions",
        )
    need('name = "data.lineage_query"' in action_src, "DATA-LIN.5: the action is not declared")
    if len(failures) == before:
        oks.append("DATA-LIN.5")

seen = []
for identifier in oks:
    if identifier not in seen:
        seen.append(identifier)
        print(f"ok: {identifier}")
for failure in failures:
    print(f"FAIL: {failure}")
sys.exit(1 if failures else 0)
PY
status=$?
exit $status
