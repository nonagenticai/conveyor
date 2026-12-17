# T5 acceptance repair — issue #2905 (2026-12-16)

All live writes used `scripts/programme-record.py` with an existing `--evidence` file and a
verified read-back, against the live tenant `nonagentic`. The evidence inputs, writes and
read-backs are in this directory; the refreshed acceptance receipt is
`docs/evidence/rework/T5.json`.

## P1 — executable capability acceptance

`scripts/check-t5-kata-gate.py` binds every clause of T5's declared gate to named tests:

| Clause | Named tests |
|---|---|
| a procedure change is measured on a held-out instrument | `crates/actions/tests/kata_measure.rs::a_procedure_change_is_measured_on_the_held_out_split` |
| a regression is reverted | `crates/actions/tests/kata_revert.rs::a_measured_regression_reverts_the_candidate`, `a_flat_or_incomparable_result_adopts_nothing` |
| self-approval is refused | `crates/actions/tests/kata_adopt.rs::the_kata_cannot_approve_its_own_adoption`, `a_non_human_approving_decision_cannot_adopt`, `a_machine_principal_cannot_adopt` |
| an unmeasurable kata is not opened | `crates/actions/tests/kata_open.rs::a_kata_without_an_instrument_is_not_opened` |

`T5-kata-gate` (`kind = "command"`) is bound into `acceptance/programme/T5.toml`'s
`gate_checks` and runs `python3 -I scripts/check-t5-kata-gate.py --self-test`
(4 clauses and 7 tests mapped and bound, exit 0).

### P1 — T5-review

The same-contract `architecture.reviews_record` was refused `409 the compliance review: this
delivery contract already records its one level` (`2026-12-16-review-delegation.md`). The
governed contract-reissue path was executed:

| Act | Action | Actor | Result |
|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` superseding `01a23ac2-b7c2-7183-9fdf-6094fe74eb93`, body preserved + `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` + `enacting_actions` + `revision_note` | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a27ff9-7e29-77f9-9e30-f96788009d72` draft v1, read back |
| Board decision | `architecture.board_decide`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, subject contract `01a27ff9-7e29-77f9-9e30-f96788009d72`, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approval `01a27ff9-cd0e-70bf-be12-d2580547d5dc` (write succeeded; the automatic `architecture.board_get` read-back lacked `id`, so the board was read back explicitly — `2026-12-16-contract-reissue-board-readback.json`) |
| Approve contract | `architecture.contracts_approve` If-Match 1, approval `01a27ff9-cd0e-70bf-be12-d2580547d5dc` | `conveyor-approver` (distinct from requester) | contract `01a27ff9-7e29-77f9-9e30-f96788009d72` live v2, supersedes `01a23ac2-b7c2-7183-9fdf-6094fe74eb93` (now `superseded`) |
| Phase-G review | `architecture.reviews_record` on live contract `01a27ff9-7e29-77f9-9e30-f96788009d72`, level `compliant`, same findings/outcome/evidence, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b`, `repoint` note | `conveyor-approver` | review `01a27ffa-86d4-7336-97a9-884797e03afc`, read back |

## P2 — output provenance

`docs/evidence/rework/T5/output-provenance.json` records the 36 published T5 outputs:

- every output has a recorded gate and owner `georgiedekker`;
- every page exists, none renders `Gate unrecorded`, no placeholder marker and no thin body;
- `provenance.commit` is `null` on all 36 entries pending the shared output-provenance
  mechanism (#2918 / batch branch); this is the remaining P2 gap.
- `node docs/design/scripts/check-outputs.cjs` → exit 0,
  `check-outputs: 2167 page(s) and the index agree`.

## P3 — live status

`projects.reopen` moved the live row from `closed` (v15) to `active` (v16), with reason, cost,
scope and decision reference recorded on `meta`; see `2026-12-16-status-reopen.md` and the
read-back `2026-12-16-projects-get.json`. `seed/programme.json`'s T5 row was reconciled from
`closed` to `active` (same one-line precedent as T16) so the seed does not claim a closure
the live row no longer has.

## Verification commands

- `python3 -I scripts/check-t5-kata-gate.py --self-test` → `t5-kata-gate: 4 clauses and 7 tests are mapped and bound`, exit 0
- `CONVEYOR_SSH_KEY=... CONVEYOR_HOST=... python3 scripts/verify-project.py --project T5 --snapshot /private/tmp/t5-fresh-snap2/data --evidence-dir docs/evidence/rework` → `T5: green — 19 checks, 0 failures, 0 warnings`, exit 0
- `python3 -I scripts/check-t5-kata-gate.py --check` → `t5-kata-gate: the receipt records T5-kata-gate passing over all 7 tests`, exit 0
- `node docs/design/scripts/check-outputs.cjs` → exit 0
