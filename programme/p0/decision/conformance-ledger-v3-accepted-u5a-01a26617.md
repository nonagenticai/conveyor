---
document_id: "01a26617-2901-7136-8d0b-f16b34dddbe2"
version: 1
title: "Conformance ledger v3 — accepted (U5a)"
project: "P0"
unit: "526"
category: "decision"
published_at: "2026-12-11T18:11:08.382738+00:00"
---

# Conformance ledger v3 — accepted (U5a)

## Context

The U5a batch of the #526 retrospective rework ran the MSP/TOGAF conformance audit against a live snapshot. The audit instrument is `scripts/audit-programme-conformance.py` against the rules in `governance/conformance.json`; its strict gate treats the ledger header as the acceptance — "a baseline without one is a list, not an accepted record" — and requires the header to name who accepted the ledger, who approved it, the acceptance document, the delegation and the snapshot. The prior register, taken at snapshot `a33e6562`, carried 22 P0 gaps, 131 P1 gaps and 12 P2 gaps. The batch's own 12 entries (1 P0 + 11 P1) sat in the register. The U5a act regenerated the ledger from the live snapshot at `main@5dfd3fa0` and accepted it.

## Decision

The conformance ledger v3 is accepted: 146 P0/P1 entries — 27 P0 and 119 P1 — taken from the live snapshot at `main@5dfd3fa0` (manifest sha256 `a71ec6ab…`, 170 outputs). Every entry carries disposition `rework`, owner `programme owner` and expiry `2027-02-18`, with the reason "accepted in the U5a ledger act (2026-11-21); rework before 2027-02-18 under the standing delegation". The ledger header records `accepted_at` 2026-11-21T11:08:14Z, `accepted_by` conveyor-e2e, `approver` conveyor-approver, `acceptance_ref` `01a1fdca-949a-7129-ab76-e6f7868826be` and `delegation_ref` `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`. The strict audit is green at the accepting commit.

## Consequences

The committed ledger is the acceptance baseline. The strict gate fails on a P0/P1 gap the ledger does not carry, on a gap whose severity worsens, and on an entry with no owner, no valid disposition or a past expiry. The entries are dispositions to rework, not fixes: the batch's own 12 entries are deleted as P9 fixes them, the new SAFe rules add honest entries, and the viability gate requires the unwaived count at zero. Each entry expires 2027-02-18, so the acceptance is time-bound and must be renewed or burned down.

## Evidence

- Commit `3f55f29068` ("#526 U5a: the lifecycle reads back; the ledger accepted") records: "Conformance ledger v3: 146 P0/P1 entries from the live snapshot at main@5dfd3fa0, accepted by conveyor-e2e under the standing delegation (document 01a1fdca-949a-7129-ab76-e6f7868826be); strict audit green."
- `docs/evidence/conformance-baseline.json` at that commit is version 3 with the header above and the snapshot block (`git_sha` `5dfd3fa0`, `generated_at` 2026-11-21T11:06:22Z, `manifest_sha256` `a71ec6abd972908e6a23439eadec713848ec519d9c216706aa70939847fa382c`, `outputs` 170).
- The gap register at the same commit (`docs/evidence/conformance-gap-register.md`) reads P0 27, P1 119, P2 3.
- Issue #526's P1a row records "ledger v3 committed: 146 P0/P1 (27 P0/119 P1), accepted by conveyor-e2e under delegation 01a1fb9f… (acceptance 01a1fdca…), strict green"; its Plan / audit source names the adopted rework plan (2026-11-21), U5a row, and the instrument files.
- The information strategy composed 2026-12-04 from the programme record lists the document: "| Conformance ledger v3 — accepted (U5a) | decision | 526 | 01a1fdca-949a-7129-ab76-e6f7868826be |" (`docs/evidence/asset-authoring/p0/journal.jsonl`, `governed_assets.compose` entry).

## Links

- Issue #526; audit instrument `scripts/audit-programme-conformance.py`; standard `governance/conformance.json`.
- Ledger `docs/evidence/conformance-baseline.json` (version 3 at commit `3f55f29068`); gap register `docs/evidence/conformance-gap-register.md` (same commit).
- `docs/evidence/record/inputs/programme/compose-programme-strategies.json`; `docs/evidence/asset-authoring/p0/journal.jsonl`.
- Acceptance document: `01a1fdca-949a-7129-ab76-e6f7868826be` (this document).

## Gap

- The original body was never committed. Its recorded identity is sha256 `71659846bc6780e283f8cba80639b9b62fd74ed21b2e3af8eb4331601821af0c`, 2552 bytes, status 200, as read at commit `9150ff2a49` and recorded 2026-12-10 (`docs/evidence/claims.json`). This body was authored 2026-12-11 from the recorded facts above; it is not a recovery of those bytes.
- The record carries no authored narrative beyond the ledger header, the per-entry reasons, the commit message and the #526 rows; no alternatives discussion is recorded, so none is stated.
- The repository's current `docs/evidence/conformance-baseline.json` has since been re-accepted (2026-12-07, acceptance ref "#1725 (M5T S14; a shrink-only ratchet: the two T20 entries resolved at the main merge)"); the U5a acceptance recorded here is historical.
