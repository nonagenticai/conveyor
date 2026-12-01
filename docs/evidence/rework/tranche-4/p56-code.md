# T16 — the two CODE findings (v1-p56-1, v1-p56-2), resolved

The only CODE residue in tranche 4. Both findings are SPEC_V2 §5.6: the SOP intake path.
Resolved on the `issue/854-tranche-4` lane as its own slice (branch `slice/854/p56-code`,
merged into the lane), 2026-11-28.

## v1-p56-1 — the review gate resolves from the tenant's policy

**Was:** `procedures.review_source` refused every non-user actor (`ctx.actor_kind != "user"`)
and read no tenant policy, so a tenant could not configure a rule or machine pre-review.

**Now:** the action applies the same admission the one approval writer enforces
(`crates/store/src/approval.rs`, SPEC §5.4):

1. a person is the default decider;
2. a decision that names a **published, P0-owned `category='decision'` output** is a `rule`
   act — the reference is validated (`assert_delegation_ref`) and recorded;
3. otherwise a non-human decider is admitted only when the tenant's `approval_policy` row for
   `procedures.review_source` names its kind (`store::approval_policy::allows_approver_kind`,
   migration 0093's vocabulary; an absent row is the strict `human` default).

The act is recorded on the source's own `meta.review = {by, kind, delegation_ref}` — the asset
carries no decision table, and §5.4's "by naming its delegation" must be readable afterwards.

**Proof** (`crates/actions/tests/sop_ingestion.rs`, driven through `conveyor_actions::invoke`,
the one entry every transport uses — the HTTP machine path is closed earlier by the channel
allowlist, a separate fail-closed guard):

| test | proves |
|---|---|
| `a_machine_cannot_review_a_source_without_a_policy` | an `agent` decider with no policy row is refused `source.review_gate_refused` (403) and the source stays `draft` |
| `a_policy_naming_the_agent_admits_it` | a policy row `approver_kind='agent'` admits it; the source is `approved` and `meta.review.kind='agent'` |
| `a_delegated_rule_review_is_admitted` | an unknown delegation is refused `delegation_ref_invalid`; a published P0 delegation is admitted, the source is `approved`, `meta.review.kind='rule'` with the reference |

## v1-p56-2 — intake takes a batch

**Was:** every intake action took one source; 200 SOPs meant 200 calls, with no per-item result
and no batch that could be held to "never publishes itself".

**Now:** `procedures.ingest_batch` takes `items: [IngestSopIn]` (1..=200), runs each item on its
own savepoint through the same writer `procedures.ingest_sop` uses (`ingest_sop_tx`), and
returns `{items: [{index, outcome, draft|refusal}], drafted, refused, published: 0}`. A
refused item rolls back alone — including the `sop_source` asset it created before the fork
refused — and the items before it stand.

**Proof:**

| test | proves |
|---|---|
| `a_two_source_batch_drafts_and_publishes_nothing` | two sources → `drafted: 2, refused: 0, published: 0`, both process rows `draft` |
| `a_refused_batch_item_leaves_no_partial_rows` | item 1 drafts, item 2 is refused `procedure.draft_exists`, and the refused item's `sop_source` asset does not exist (savepoint rollback) |

## Gates at the head

```
cargo test -p conveyor-actions --test sop_ingestion         20 passed; 0 failed
cargo test -p conveyor-actions --test registry              18 passed; 0 failed   (EXPECTED 636; 611 internal + 25 external)
cargo fmt --all -- --check                                  exit 0
build-docs.py --check                                       exit 0
check-docs.cjs / check-data.cjs / check-standards.cjs       exit 0 / 465 checks passed / 1300 artefacts
```

Generated pins regenerated from this build: `docs/design/data/actions.json`
(`conveyor admin actions dump --json`) and `served-spec.lock.json`
(`conveyor snapshot --tenant nonagentic --print-openapi --write-lock`, 667 operations); the
design-data manifest re-pinned (`repin-manifest.py`, one entry changed).

## Ledger

`docs/evidence/v1-conformance-findings.json` resolves both findings with the commit,
the test names and the command result above.

## Not claimed here

- The deployed engine does not serve `procedures.ingest_batch` until this lane merges and the
  image rolls — no live act uses it yet.
- The transcode of a refused item's error into `refusal: "<code>: <detail>"` is the item's
  record, not a retry mechanism; a caller re-submits the refused items.
