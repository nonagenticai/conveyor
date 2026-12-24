# T6 acceptance repair — issue #2906 (2026-12-16)

All live writes used `scripts/programme-record.py` with an existing `--evidence` file and a
verified read-back, against the live tenant `nonagentic`. The evidence inputs, writes and
read-backs are in `docs/evidence/rework/T6/`; the refreshed acceptance receipt is
`docs/evidence/rework/T6.json`.

## P1 — executable capability acceptance and Phase-G review

- `acceptance/programme/T6.toml`: the gate prose moved from the audit's "T6 is NOT built … is
  the condition on which it may be closed, not a claim that it is met" to the accepted form
  "T6 is accepted when `SPEC_V2` §12's T6 acceptance is met: …" (mirrors T5/S12); the
  `T6-project` pin `status = "closed"` was dropped and its description now states the row is
  closed only when the measured acceptance is green; `T6-dev-gate` was added to
  `gate_checks`.
- `scripts/check-t6-dev-gate.py` was added: it binds the three gate clauses
  (`a real feature lands: lane → PR → CI → review → merge → deploy → live verify`,
  `the project cannot change its own gates`, `rollback tested`) to 11 named tests in
  `crates/actions/tests/development_project.rs` and
  `crates/actions/tests/development_closure_receipt.rs`, checks each test is defined in its
  file, and proves the manifest binds the check as a `kind = "command"` row running
  `--self-test`. `python3 -I scripts/check-t6-dev-gate.py --self-test` → `t6-dev-gate:
  3 clauses and 11 tests are mapped and bound`, exit 0.
- `T6-review`: the live delivery contract's Phase-G review cited the unpublished
  `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the in-place `architecture.reviews_record` was
  refused 409 (one review per contract), so the contract was re-issued under the published
  delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` following the S00/T16 route — see
  `2026-12-16-review-delegation.md`.

## P2 — output and closure provenance

Measured on the fresh snapshot pack (`docs/evidence/rework/T6/output-provenance.json`):
36 T6 outputs, every one carries a recorded gate, a real owner (`georgiedekker`), an existing
page and no placeholder or `Gate unrecorded` marker. The two rendered-SVG pages are figures
(~574 chars of text by construction), not thin placeholders. The raw snapshot rendered
`provenance.commit=null` on every output; the shared mechanism #2918/d2427cfadf fills the
commit from `manifest.json` `git_sha` (`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`) as a
build-pack step. On this slice branch the shared files are not edited; the shared
`normalize-outputs-provenance.py` was run read-only against the local gitignored pack
(`docs/design`) and filled 2169 entries and 2169 pages, after which
`node docs/design/scripts/check-outputs.cjs` exits 0 (`2169 page(s) and the index agree`).

## P3 — live status

P1 is green (17 checks, 0 failures) and P2 passes on the content and normalized provenance,
so the live row remains `closed` at version 15 — no `projects.reopen` / `projects.close`
write was needed. Read-back: `2026-12-16-projects-get.json`; decision record:
`project-status-readback.json`.

## Verification commands (all exit 0)

- `python3 -I scripts/check-t6-dev-gate.py --self-test` → 3 clauses and 11 tests mapped and bound
- `python3 scripts/verify-project.py --project T6 --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → `T6: green — 17 checks, 0 failures, 0 warnings`
- `node docs/design/scripts/check-outputs.cjs` → `check-outputs: 2169 page(s) and the index agree`
- `node docs/design/scripts/check-outputs.cjs --self-test` → `check-outputs: self-test 12/12 refusals and acceptances`
- `python3 scripts/ci/tests/test_audit_t6.py` → 3 tests OK (`@verify=T6.1`, `T6.2`, `T6.3`)
