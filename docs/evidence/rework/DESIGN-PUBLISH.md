# DESIGN-PUBLISH — retrospective rework note (2026-11-21)

**Verdict:** rework (U3's verdict) — completed through the reconstituted lifecycle.

**Evidence found:** the published design pack, its data and evidence pages, the closure review and the declared outputs.

**Records created:** charter, Statement of Architecture Work, seven A–D artefacts approved by the
board, delivery contract (requester ≠ approver, delegation cited), project baseline with one WBS
deliverable, closure review output, Phase-G compliance review, closure gate and closure. The 37
acts are in `transcript.jsonl`; each write was read back by `programme-record.py`.

**Verification:** `python3 scripts/verify-project.py --project DESIGN-PUBLISH --snapshot <fresh>` is green
(11 checks, 0 failures) at `d7293f96`; the strict audit on the same snapshot carries no
P0/P1 entry for the project.

**Residuals:** the live public window is narrower than the committed pack (102 outputs live vs 165 in the pack); the republish from live rows is U7's, and the project-brief URL 404s live until then.

## #2856 re-measurement (2026-12-16)

Re-measured on a fresh live snapshot through the deployed worker pod binary at
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`:

- The 2026-12 re-authoring had unpublished the standing delegation cited by the live delivery
  contract's Phase-G review (`01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; published replacement
  `01a2757d-b30b-7256-990c-b6bed029befa`). `architecture.reviews_record` refuses a second review
  on the same (project, contract), so the delivery contract was re-issued under the published
  delegation (`01a28000-7164-7445-8fb6-4b981f2125eb`, board decision
  `01a28000-9bc4-7204-ae37-2d66a37a99e2`) and its Phase-G review recorded on the live contract
  (`01a28001-4b59-7eee-b35b-0b2ffc2361ac`, compliant) — `docs/evidence/rework/DESIGN-PUBLISH/review-repair.md`.
- `DESIGN-PUBLISH-capability-gate` (`scripts/check-design-publish-gate.py`, clause-bound to the
  two clauses of the declared gate, 1 positive + 11 refusal fixtures) was added to
  `acceptance/programme/DESIGN-PUBLISH.toml`; it proves the published closure review, every
  declared closure output page, the pack's executed output-index and data-snapshot checks, and
  the distinct-approver closure gate bound through the one acceptance gate.
- P2 remains OPEN on the published pack: 48 outputs, gate provenance 48/48, commit provenance
  0/48 (`data-provenance-commit="unrecorded"` on every page), 31 retrospective-titled and 4
  attachment-only rendered-svg pages, 0 TODO/TBD markers — `docs/evidence/rework/DESIGN-PUBLISH/output-provenance.json`.
  Update of 2026-12-31: the open gap is owned by #4451. #2918, which was named here for commit
  provenance and the strict check-outputs gate, is closed. The current count is in
  `docs/evidence/rework/DESIGN-PUBLISH/p2-provenance-gap.json`.
- The live status was reopened from `closed` (v14) to `active` (v15) by `projects.reopen` with
  the P1/P2 gaps recorded (`docs/evidence/rework/DESIGN-PUBLISH/status-reopen.md`).
- `python3 scripts/verify-project.py --project DESIGN-PUBLISH` regenerated
  `docs/evidence/rework/DESIGN-PUBLISH.json`: capability gate, contract and review pass; the
  receipt remains honestly red on `DESIGN-PUBLISH-artefact-standard`, `DESIGN-PUBLISH-rework`
  (`std-safe-epic-design-publish` P1 and `seed_live_drift` P1 from the reopened active row) and
  the aggregate `gate`.
