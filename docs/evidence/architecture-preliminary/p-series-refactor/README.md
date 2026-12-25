---
document: evidence/architecture-preliminary/p-series-refactor/README
version: 1
status: prepared
held: held — owner approval required
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3120
rationale: index and method for the written compliance-review reports (REF.1, conveyor#3120, R-03); derived from the committed local snapshot only — live DB verification pending; no waiver; held for owner approval.
---

# P-series compliance-review refactor reports — index (prepared, live-pending)

**Status: prepared — live-pending. Held — owner approval required.** These are the written reports
for the live compliance reviews whose reviewed record still cites retired principle ids (REF.1,
conveyor#3120, owner decision R-03). They are derived from the committed local snapshot; **no live
database was queried and live DB verification is pending**. **No waiver is granted.**

## Source of truth and derivation

- Source of truth available locally: the committed live-record evidence —
  `docs/evidence/rework/<PROJECT>/reissue-review-record-input.json` and
  `docs/evidence/rework/<PROJECT>/reissue-review-record.json` (2026-12-16 re-issued live reviews),
  `docs/evidence/t19f/acceptance-fix/05-live-review-readback.json` (T19F),
  `docs/evidence/record-w4/replay.jsonl` (live-record replay), the committed rework batch
  `statement-of-architecture-work.md` documents, and the rework content/readback files.
- Derivation: a live compliance review is in scope when its reviewed record (Statement of
  Architecture Work, contract or artefact document) contains a retired principle citation. The
  scan covered the retired SPEC §3 series P1–P11 forms (`SPEC_V2 §3 P1–P11`, `§3 Pn`,
  `§3 principles P1–P11`, `SPEC_V2 §10.x and Pn`, and the bare `P4 conflict exclusion` in the T19
  contract). A scan of the same committed review records **found no** old `AP-01…AP-20`,
  `PF-1 v4 P1…P10` or `DP-1…DP-13` citations, so no report needs those namespaces and every
  report's `stale_namespace` is `spec_v2_s3`. The retirements resolve through
  `docs/architecture/principles/catalogue.v5.json` `crosswalk.spec_v2_s3` and `docs/SPEC_V2.md`
  §15.1 D100 (PF-1 v5 `AP-01…AP-33`). Every cited stale id in the source text is present in the
  report's `stale_ids` (checked by `scripts/ci/tests/p_series_refactor_reports.sh REF.1`).
- Finding on the review rows: the live compliance reviews' own `findings` text carries no retired
  principle id; the retired citations are in the reviewed record (Statement of Architecture Work,
  contract or artefact) the review assesses.
- Excluded as non-principle P numbers: T12's `§12 P11/P12` delivery-slice part citation, T9's and
  T20's project-local principle series, S12's `spec.ts ... parts P2`, and priority labels P0/P1/P2.

## Reports (18 live compliance reviews)

| Project | Review id | Contract id | Level | Stale ids | Report | Prepared issue (held) |
|---|---|---|---|---|---|---|
| S06 | `01a27fff-8de5-7280-99d4-598c4ac39d60` | `01a27fff-5935-77c5-ac50-779ca0448e31` | compliant | P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11 | `docs/evidence/architecture-preliminary/p-series-refactor/report-s06.md` | `docs/evidence/architecture-preliminary/prepared-issues/refactor-s06.md` |
| S06b | `01a27fff-e454-72c7-8e3c-1177dc7e4860` | `01a27fff-a804-75dc-a08b-e865a69b578c` | compliant | P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11 | `docs/evidence/architecture-preliminary/p-series-refactor/report-s06b.md` | `docs/evidence/architecture-preliminary/prepared-issues/refactor-s06b.md` |
| S06c | `01a27ffe-a561-74a5-a1aa-c6ee9882661c` | `01a27ffe-021f-78eb-8481-de1a7ad21f07` | compliant | P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11 | `docs/evidence/architecture-preliminary/p-series-refactor/report-s06c.md` | `docs/evidence/architecture-preliminary/prepared-issues/refactor-s06c.md` |
| S06d | `01a27fff-1046-725c-a97d-add625de8fdd` | `01a27ffe-df70-7e65-af39-58ebaedd8ccb` | compliant | P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11 | `docs/evidence/architecture-preliminary/p-series-refactor/report-s06d.md` | `docs/evidence/architecture-preliminary/prepared-issues/refactor-s06d.md` |
| S08 | `01a27fff-96f0-75f1-bc50-cb6de547745e` | `01a27fff-5bf2-7ce6-b28e-536645aac19a` | compliant | P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11 | `docs/evidence/architecture-preliminary/p-series-refactor/report-s08.md` | `docs/evidence/architecture-preliminary/prepared-issues/refactor-s08.md` |
| S10 | `01a28000-2863-7e89-8956-a4e08338f387` | `01a27fff-f904-7069-b43f-6b0ca1a6eec6` | compliant | P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11 | `docs/evidence/architecture-preliminary/p-series-refactor/report-s10.md` | `docs/evidence/architecture-preliminary/prepared-issues/refactor-s10.md` |
| S11 | `01a28000-7dbd-7699-b8cf-6001bea1e0df` | `01a28000-3786-7f8d-bde7-bda03ad80c90` | compliant | P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11 | `docs/evidence/architecture-preliminary/p-series-refactor/report-s11.md` | `docs/evidence/architecture-preliminary/prepared-issues/refactor-s11.md` |
| S13 | `01a28010-de4f-7b72-b805-cf93cbca2e43` | `01a28010-a2e0-7d39-8106-d5ec20d5ca7e` | compliant | P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11 | `docs/evidence/architecture-preliminary/p-series-refactor/report-s13.md` | `docs/evidence/architecture-preliminary/prepared-issues/refactor-s13.md` |
| S15 | `01a28011-738c-7acf-a5e1-29e4c3342c8f` | `01a28011-388b-7aa9-9b60-7d4f67c94e35` | consistent | P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11 | `docs/evidence/architecture-preliminary/p-series-refactor/report-s15.md` | `docs/evidence/architecture-preliminary/prepared-issues/refactor-s15.md` |
| S16 | `01a28011-bb3c-7dd5-8065-00aa0ea47dc9` | `01a28011-8331-7778-a686-494f3a1a965d` | compliant | P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11 | `docs/evidence/architecture-preliminary/p-series-refactor/report-s16.md` | `docs/evidence/architecture-preliminary/prepared-issues/refactor-s16.md` |
| S17 | `01a28012-05b2-7dc5-91ac-5349167d176a` | `01a28011-cbd3-7aa8-8e12-2e71253f8654` | compliant | P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11 | `docs/evidence/architecture-preliminary/p-series-refactor/report-s17.md` | `docs/evidence/architecture-preliminary/prepared-issues/refactor-s17.md` |
| S19 | `01a28011-55c9-71a6-8c01-ad254058f119` | `01a28011-24d4-76cd-a4cc-8065b0339435` | compliant | P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11 | `docs/evidence/architecture-preliminary/p-series-refactor/report-s19.md` | `docs/evidence/architecture-preliminary/prepared-issues/refactor-s19.md` |
| T0 | `01a28012-6ec9-7b35-afcf-2e0b177a0ae8` | `01a28012-3ef3-7d95-a663-588323e082ce` | compliant | P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11 | `docs/evidence/architecture-preliminary/p-series-refactor/report-t0.md` | `docs/evidence/architecture-preliminary/prepared-issues/refactor-t0.md` |
| T12 | `01a27ffa-71b2-7d90-9a99-d340e596b89c` | `01a27ff9-e2d4-77bd-bdff-ff1443a34b77` | consistent | P1 | `docs/evidence/architecture-preliminary/p-series-refactor/report-t12.md` | `docs/evidence/architecture-preliminary/prepared-issues/refactor-t12.md` |
| T17 | `01a2800f-5d59-7270-a3e5-9e7d2a7f4767` | `01a2800f-00d3-7cf2-b60a-b1ee91e261b7` | compliant | P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11 | `docs/evidence/architecture-preliminary/p-series-refactor/report-t17.md` | `docs/evidence/architecture-preliminary/prepared-issues/refactor-t17.md` |
| T19 | `01a27ff0-0626-75c1-8f65-ff0e4f7f2e81` | `01a27fee-20e7-7e0c-b567-7051c1256e7f` | consistent | P4 | `docs/evidence/architecture-preliminary/p-series-refactor/report-t19.md` | `docs/evidence/architecture-preliminary/prepared-issues/refactor-t19.md` |
| SPEC-V2 | `01a2800e-a419-704e-9ba9-1425db10df30` | `01a2800e-332c-75a1-8e14-aa98d1f89e8c` | compliant | P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11 | `docs/evidence/architecture-preliminary/p-series-refactor/report-spec-v2.md` | `docs/evidence/architecture-preliminary/prepared-issues/refactor-spec-v2.md` |
| T19F | `01a27f9a-1dc3-731e-92c6-80d66cab5992` | `01a27f99-5245-701d-ab8b-667b14cb8608` | compliant | P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11 | `docs/evidence/architecture-preliminary/p-series-refactor/report-t19f.md` | `docs/evidence/architecture-preliminary/prepared-issues/refactor-t19f.md` |

## Prepared re-author payloads (2026-12-22)

For each of the 18 reviews, an offline prepared re-author payload is committed under
`docs/evidence/architecture-preliminary/p-series-refactor/re-authors/<project>.md`
(`s06`, `s06b`, `s06c`, `s06d`, `s08`, `s10`, `s11`, `s13`, `s15`, `s16`, `s17`, `s19`, `t0`, `t12`,
`t17`, `t19`, `spec-v2`, `t19f`), with the index `re-authors/README.md` and the machine-readable
`re-authors/re-authors.json`. Each payload maps its review to its opened issue (conveyor#3299–#3316)
and its stale ids through `crosswalk.spec_v2_s3` (`docs/architecture/principles/catalogue.v5.json`;
`docs/SPEC_V2.md` §15.1 D100), and carries the rewritten record draft whose only textual change is
each retired SPEC §3 P-id citation rewritten to its `AP-##` entry. The approved record is immutable:
the refactor is a new document/version through the governed action path, never an in-place edit; the
recorded review levels are unchanged; no waiver is granted; live DB verification is pending. S06c and
S16 carry an explicit **GAP — source text not committed** for the absent `record-w4` replay snapshot
(their committed rework-batch Statement of Architecture Work text is rewritten; no replay text is
invented). **The live re-author is a governed live act and remains live-pending; no live claim is
made.** Verified by `bash scripts/ci/tests/p_series_refactor_reports.sh REF.3`.

## Live-pending notes

- No live database read was made; the set is derived from the committed local snapshot. Live DB
  verification of the live `architecture_compliance_review` rows is pending.
- S06c and S16 are present in the committed rework-batch Statement of Architecture Work evidence but
  not in the record-w4 replay snapshot; their live review records are committed under
  `docs/evidence/rework/S06c/` and `docs/evidence/rework/S16/`.
- Approved records are immutable: the refactor is a new document/version through the governed action
  path, never an in-place edit; the recorded review levels are unchanged.
- **No waiver is granted.** Each prepared GitHub issue body was opened on GitHub 2026-12-21 (conveyor#3299–#3316) with owner approval.

## Verify

`bash scripts/ci/tests/p_series_refactor_reports.sh REF.1`
`bash scripts/ci/tests/p_series_refactor_reports.sh REF.2`
`bash scripts/ci/tests/p_series_refactor_reports.sh REF.3`
