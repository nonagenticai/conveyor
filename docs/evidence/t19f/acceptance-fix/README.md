# T19F acceptance repair — issue #2900 (2026-12-16)

Worktree: `.worktrees/issue-2900-t19f-acceptance`, branch `issue/2900-t19f-acceptance`, based on
the batch lane tip `d2427cfadf`.

## P1 — delegation reference and executable capability acceptance

### Same-contract `architecture.reviews_record` (refused)

The live delivery contract `01a23d08-1fa2-72a2-86f5-71d99474aa9a` carried Phase-G review
`01a23fc8-4359-779c-9b65-e352b911e71f` (level `compliant`) whose `evidence.delegation_ref` was
`01a2021d-cca2-757c-bfc2-21bd4e4b6d85` — a decision document no longer published after the
2026-12 re-authoring, so `T19F-review` was red. The published re-authored replacement is
decision `01a2757e-5905-778d-bf46-25155d50a106` (active, publishable, published; owned by
PLATFORM).

A direct `architecture.reviews_record` call on the same contract through
`scripts/programme-record.py` (input `same-contract-review-input.json`, evidence
`00-same-contract-review.md`, actor `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`)
was refused: `409 the compliance review: this delivery contract already records its one level`
(one review per `(tenant, project, contract)`; no review-update action exists).

### Governed contract revision (all writes live, via programme-record.py, evidence + read-back)

1. `architecture.contracts_request` (`01-contract-request.md`) → revised delivery contract
   `01a27f99-5245-701d-ab8b-667b14cb8608`, draft, superseding
   `01a23d08-1fa2-72a2-86f5-71d99474aa9a`; same body with `delegation_ref` =
   `01a2757e-5905-778d-bf46-25155d50a106`, declared `enacting_actions`, and a `revision_note`.
2. `architecture.board_decide` (`02-board-decision.md`) by body
   `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e` (`conveyor-architecture-board`), actor
   `conveyor-approver`, delegation `01a2757e-5905-778d-bf46-25155d50a106` → approval
   `01a27f99-a30c-7dda-ab37-4c1b7787673f`.
3. `architecture.contracts_approve` (`03-contract-approve.md`), If-Match 1, actor
   `conveyor-approver` → contract `01a27f99-5245-701d-ab8b-667b14cb8608` is live (v2),
   approved_by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (distinct from requester
   `01a1cf1e-09dd-7580-99cc-de395f3e86cc`).
4. `architecture.reviews_record` (`04-review.md`), actor `conveyor-approver` → review
   `01a27f9a-1dc3-731e-92c6-80d66cab5992`, level `compliant`, contract_id
   `01a27f99-5245-701d-ab8b-667b14cb8608`, `evidence.delegation_ref` =
   `01a2757e-5905-778d-bf46-25155d50a106`; prior reference retained under `evidence.repoint`.

Read-backs are appended in each `0N-*.md` and saved as JSON in `05-live-*.json`:
`05-live-project-readback.json` (T19F `status: closed`, `closure_deferred_to_tranche: 6`),
`05-live-contracts-readback.json` (one live delivery contract `01a27f99-5245-...`),
`05-live-review-readback.json` (review `01a27f9a-1dc3-...` on the live contract),
`05-delegation-readback.json` (replacement decision active/publishable/published).

### Strengthened executable checks

Measured gaps in `scripts/t19f-live-gate-check.py --check` against the manifest gate: it did not
assert the authoring route or human review, the immutability of the v1/v2 meeting_type rows, the
cadence row's `meeting_type_key` or that exactly one non-cancelled meeting exists for the cadence,
the sitting seat/decision linkage, the body activated by `architecture.board_decide`, or the
recorded closure deferral. The check now makes 37 assertions (was 13) and exits 0; its output is
`docs/evidence/t19f/live-gate-check.txt`.

Added `scripts/check-t19f-forum-gate.py --self-test`, bound in the manifest as `T19F-forum-gate`
and in `gate_checks`, mapping all five manifest gate clauses to 13 named executable checks:
the real-Postgres tests in `crates/api/tests/meetings_authoring.rs`,
`meetings_binding.rs`, `meetings_policy.rs` for the four capability clauses, and the
closure-review deferral statement in `docs/plans/T19F/closure-review.md` for the fifth.

## P2 — output and closure provenance

On the materialized + normalized published pack (`docs/design/docs/outputs.js`, 2164 outputs;
36 belonging to T19F): every T19F output carries `provenance.gate` and `provenance.commit`
(`393c8063...` after normalization), a real owner (`georgiedekker`), and a non-placeholder body
(no TODO/TBD/FIXME/placeholder; rendered-SVG pages are not placeholders). `node
docs/design/scripts/check-outputs.cjs` exits 0 ("2164 page(s) and the index agree"). On the fresh
live snapshot (2167 outputs, 36 T19F) the same holds after provenance normalization.
The five "(retrospective, ...)" titles are historical after the owner-ruled in-place
re-authoring, not placeholders.

## P3 — status matches measured truth

P1 and P2 pass on fresh evidence: `python3 scripts/verify-project.py --project T19F` against the
fresh live snapshot returns `T19F: green — 18 checks, 0 failures, 0 warnings` (exit 0), including
`T19F-project`, `T19F-review`, `T19F-live-gate` and `T19F-forum-gate`. Because both parts pass,
the closure is supported by the measured capability and output evidence; the manifest pin was
aligned to the live row (`status = "closed"`, description states the closure review deferred
closure to the tranche-6 review, now recorded) instead of reopening the project. The fresh
snapshot was taken from the live primary with the deployed pod binary (git sha `5a1b6912f2...`,
binary sha256 `1f4ad2fab0ba...`) into the gitignored pack build output; the evidence receipt is
`docs/evidence/rework/T19F.json` (verdict `green`).

## Corrections to the issue body (measured on a stale 2026-12-13 checkout)

- On the fresh pack the verifier's `T19F-project` check did not fail: current
  `verify-project.py` accepts an `active` manifest pin against a `closed` row as the recorded
  pre-closure deviation. The red checks were `T19F-review` and its consequences (`gate`,
  `closed-on-red`); after the live repair the fresh snapshot is green 18/18.
- P2's "all outputs render `Gate unrecorded`" and "3 thin/TODO placeholders" were stale: on the
  normalized fresh pack all 36 T19F outputs have gate+commit and none has placeholder content.

## Tests

`python3 scripts/ci/tests/test_audit_t19f.py` — 3 tests carrying the literal tags
`@verify=T19F.1`, `@verify=T19F.2`, `@verify=T19F.3`, each with positive and negative fixtures;
exits 0.
