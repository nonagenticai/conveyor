# T13's TOGAF completion artefacts — the measured gate

Measured 2026-11-28 on the live record (migration 110) and the committed pack, for #967.

## The gap (before)

| Artefact | Live record | Committed pack (2026-11-28T12:46) |
|---|---|---|
| `std-togaf-statement-of-intent-t13` | absent — no `statement_of_intent` contract for T13 | absent |
| `std-togaf-waiver-t13` | absent — `architecture_waiver` has 0 rows for T13 | absent |
| `std-togaf-architecture-analysis-t13` | published | evidenced |
| the four Delivery documents | published | evidenced on required headings; optional headings carried by #930 |

## The waiver is correctly absent

Review `01a22226-5d88-734b-8f8a-4b4a91d097f8` (level `compliant`, reviewed 2026-11-28T12:34:29Z)
records the five residual findings T13-R1…R5 and states, in its own findings text:

> the review refuses to waive what is still open: the five Phase-G findings … are recorded as open
> items with owners.

The live waiver list for T13 is empty (0 rows). A waiver artefact would therefore contradict the
review that produced the findings; the correct record is **absent**, and this document is the
evidence that the absence is measured, not an omission. The findings remain carried by T14
(catalogue import) and T15 (toolkit authoring and publication).

## The act

| Act | Target | Read-back |
|---|---|---|
| `architecture.contracts_request` (`statement_of_intent`, Phase H) | T13 `01a1d039-0d37-730f-8f8a-2f50e5a0933d` | `contracts_get`: status live, approver ≠ requester |
| `architecture.contracts_approve` under `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` | the new contract | the same read-back |

Payload: `docs/evidence/record/inputs/t13-standards/soi-request.json`. The body carries the
intended use, the ownership (the Board, the platform operator and the tenant administrator) and
the six measures of effectiveness, each tied to a named test in
`crates/actions/tests/tool_platform.rs` / `s3_wire.rs`.

## Result (measured 2026-11-28)

- **Statement of intent** `01a22320-e5d3-7e0e-a975-56917c1f7ba6`, kind `statement_of_intent`,
  phase `h`, status **live**, requested by `01a1e607…`, approved by `01a1e8a7…` at
  `2026-11-28T17:08:18Z` — a distinct approver under delegation
  `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.
- **Document** `01a22322-14fc-76ca-ade5-b5e8cc2b9489` composed and published at
  `2026-11-28T17:09:25Z` with the three required headings (Intended use, Ownership, Measures of
  effectiveness), each resolving to the contract row; the trace edge
  `01a22322-2b25-797a-82a7-d8e38228dcd7` links it to T13 as `satisfies`.
- **Regenerated pack** (live publish, 2026-11-28): `std-togaf-statement-of-intent-t13` =
  **evidenced**; `std-togaf-waiver-t13` = **absent** (0 waivers on the record, and the review
  refuses to waive its open items — recorded above, not an omission);
  the four Delivery rows remain `partial` on their optional headings until #930's lane merges.
  The only other standards status that moved in the same regeneration was
  `std-togaf-phase-h-platform-h` (absent → partial), a live-record change outside this unit.
- **T13 acceptance receipt** re-run at the live snapshot: **green**, 18 checks, 0 failures
  (evidence written to a temp dir; the committed receipt was not overwritten).
- **Gates**: `publish-standards.sh --check`, `build-docs.py --check`, `check-standards.cjs`,
  `check-docs.cjs`, `check-data.cjs` and `check-outputs.cjs` all exit 0.

Note on the instrument: `generate-standards.py --check-category` reads headings from the
snapshot's document row, which the public snapshot does not carry, so it reports every authored
document as "carries no body or headings". The acceptance instrument is the generated record
(`docs/design/data/standards.json`), which resolves headings from the rendered page — that is the
row asserted above.
