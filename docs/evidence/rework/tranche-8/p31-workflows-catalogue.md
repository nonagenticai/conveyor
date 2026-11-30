# P3.1 — the reusable workflows catalogue ships

Issue #952's P3.1 resolves `v1-s13-1` by the **ship** route (the issue's default). This note is
the evidence the ledger's `resolved_by` cites.

## What shipped

`seed/processes/workflows/catalogue.yaml` — three reusable tool sequences, each a two-node
`{schema: 1, nodes, edges}` document whose templates address the caller's input (`run.inputs.*`):

| key | sequence | actions |
|---|---|---|
| `flow.card-brief` | read a card, attach a Markdown brief to it | `cards.get` → `documents.compose` |
| `flow.card-note` | read a card, record a note on it | `cards.get` → `cards.comment` |
| `flow.document-revise` | read a document, replace its body | `documents.get` → `documents.update` |

The loader (`crates/store/src/process_seed.rs`) reads `workflows/*.yaml` the way it reads
`maps.yaml`: the directory is embedded with `include_dir!`, every file is parsed in path order,
the document's own shape is checked (schema 1, at least one node, unique node ids, edges naming
existing nodes), a key the tenant already published is skipped, and each remaining key is created
and published then counted in `SeedCounts::workflows`. Workflows are applied **before** the type
files, because a `call` step resolves its target at apply time (`apply_type_file`'s
`UnknownCallTarget` rule).

Scope boundary, recorded in `seed/processes/README.md`: the 348 n8n flows are not being ported
(owner audit 2026-11-10). A sequence earns a row here only when more than one process needs it as
one step. The workflow-second limb of `call` was already implemented and tested for API-created
rows; what was missing was the catalogue path from a process, which this ships.

## Proof

| Test | Result |
|---|---|
| `crates/store/tests/process_seed.rs::the_workflows_catalogue_loads` | 1 passed — each key is a published `workflow` row carrying the file's own document; a second apply inserts nothing and creates no version 2 |
| `crates/actions/tests/call_step.rs::a_call_step_resolves_a_catalogue_workflow` | 1 passed — a real `call` step targets `flow.card-note` with no workflow created through the API, and the child run's `workflow_id` is that catalogue row |

Both ran through `cargo-guard.py` on m4 against a fresh `postgres:18`; the branch's compile/lint
verdict is `preflight.yml`'s.

## Ledger

`docs/evidence/v1-conformance-findings.json` → `v1-s13-1.resolved_by = {commit 4c74f39ee, test,
evidence}`. `resolve_tranche_review_evidence` does not read the ledger; the S13 receipt's
`S13-rework` check (P0) does, and fails on any unresolved P1 — so this resolution is what lets the
S13 receipt be green, not the pack alone.
