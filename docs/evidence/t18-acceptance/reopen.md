# T18 — live project reopened on measured gaps (issue #2898, P3)

Measured 2026-12-16 against the fresh live snapshot (`generated_at 2026-12-16T14:38:59Z`) and the
normalised output pack.

## Why the closure is overturned

The row was `closed` with reason "the re-certification of the record-only closure against merged
PR #1782 (T18)". That closure was taken as a re-certification without capability acceptance:

- P1 is not discharged. The manifest's only executable capability check before this issue was
  `T18-coverage` (`python3 scripts/build-v2-coverage.py --check`), which proves that the coverage
  record is current and that every destination route + named spec exists. It does not prove the
  declared gate's other clauses. The new executable check `T18-capability`
  (`scripts/ci/tests/t18_capability.py`) measures them and exits 1 with 12 named gaps:
  - 9 of 13 destination specs carry none of the repository's machine-readable
    `[empty]`/`[error]`/`[happy]`/`[refusal]` four-state cases: portfolio, meetings, programme,
    adm, documents, plan, operations, tools, studio;
  - `procedures.spec.ts` has no happy publish path from the app (only the unreviewed-source
    refusal);
  - `improve.spec.ts` route-stubs `kata.adopt`, so no signed-in tenant drives kata -> adoption;
  - `adm.spec.ts` asserts only the phase-advance refusal, no successful phase advance.
  The clauses that do hold: `build-v2-coverage.py --check` exits 0 and every destination row is
  `exists` from a real non-Gate route and a present spec; `web_no_fixture.sh` passes over 93
  screens; the portfolio/projects/programme, jobs release/binding, execution tools.call ledger and
  operations incident/postmortem assertions drive real actions.
- P2 passes on the materialised and normalised pack: all 34 T18 outputs carry
  `provenance.gate`, `provenance.commit` (`393c8063bc9f2a1847b4eb5491250be94b6c1f92`) and a real
  owner (`georgiedekker`), no page shows `Gate unrecorded` or `unrendered`, and no body contains
  TODO/placeholder. The two thin pages are rendered-SVG artefact instances; the retrospective
  titles are the historical in-place re-authoring (see `outputs-provenance.json`).
- `T18-review` was repaired live: the live delivery contract's Phase-G review cited an
  unpublished delegation. Because a contract carries one review (ON CONFLICT DO NOTHING -> 409
  on an in-place re-record, measured and saved at
  `readback/reviews-record-same-contract.err`), the contract was re-issued by the book
  (`contracts_request` superseding `01a23d06-cafb-746b-be63-93a037f8aeaf`, board decision,
  `contracts_approve`, then `reviews_record` by `conveyor-approver` under the published
  owner-decision delegation `01a2757e-5905-778d-bf46-25155d50a106`). Read-backs are under
  `readback/`.

## Action

`projects.reopen` moves the row to `active`, matching the manifest's `T18-project` expectation,
and records the remaining gaps in the reopen reason/cost/scope on the row.

## Fresh-snapshot verification after the reopen

`python3 scripts/verify-project.py --project T18 --snapshot <fresh live snapshot>/data` writes
`receipt-fresh.json` (`verdict: red`, 17 checks):

- `T18-project` — PASS (project T18 is active).
- `T18-review` — PASS (live contract `01a27f93-6aed-7d44-975a-0c39194a0909` review
  `01a27f94-10ba-7d42-bf81-074009ae5d16` cites the published delegation
  `01a2757e-5905-778d-bf46-25155d50a106`).
- `T18-coverage` — PASS.
- `T18-capability` — FAIL, exit 1, 12 named gaps (the four-state convention is absent from
  portfolio, meetings, programme, adm, documents, plan, operations, tools and studio; procedures
  has no app-driven happy publish path; improve route-stubs `kata.adopt`; adm asserts only the
  phase-advance refusal). The full stdout is on the receipt.
- `T18-artefact-standard` and `T18-rework` — FAIL on the newly surfaced
  `std-safe-epic-t18:T18` (SAFe P1, open): an in-flight project owes a published epic
  (`scripts/generate-standards.py` §8.2), which the closed row did not require. The reopen made
  the row in-flight and this standard obligation visible; the epic is the next gap to deliver.
- `gate` — FAIL because `T18-capability`, `T18-artefact-standard` and `T18-rework` did not pass.

The fresh snapshot was built read-only by the deployed `conveyor snapshot` command at
`2026-12-16T14:38:59Z` (pinned pod `conveyor-ddb454984-9lfcg`); only the verifier's needed data
files and the normalised pack's docs pages were copied locally. The full fresh snapshot is not
committed (it is a build output).
