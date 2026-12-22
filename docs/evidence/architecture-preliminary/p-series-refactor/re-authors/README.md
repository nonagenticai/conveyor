---
document: evidence/architecture-preliminary/p-series-refactor/re-authors/README
version: 1
status: prepared-live-pending
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3120
rationale: index of the 18 prepared offline re-author payloads for the live compliance reviews (#3299–#3316, parent conveyor#3120, R-03) whose reviewed records cite retired SPEC §3 principle ids P1–P11; prepared from the committed local snapshot — live re-author remains live-pending; immutable records are re-versioned never edited in place; live DB verification pending; no review level change; no waiver is granted.
---

# Prepared re-author payloads — index (prepared, live-pending)

**Status: prepared-live-pending.** These are the prepared offline re-author drafts for the 18
compliance reviews whose reviewed records cite retired SPEC §3 principle ids `P1–P11`
(conveyor#3299–#3316, parent conveyor#3120, owner decision R-03). Each payload is derived from the
committed local snapshot only; **no live database was read or written; live DB verification is pending**. The live re-author is a governed live act through the `documents.*` / `architecture.*`
action path and has **not** been performed — it stays **live-pending**.

- **Immutable-record rule:** approved compliance-review rows and their reviewed records are
  immutable approved history and are never edited in place. The refactor records a **new
  document/version** through the governed action path.
- **No review level change** — every project's recorded level is carried unchanged.
- **No waiver is granted** (owner decision R-03,
  `docs/conveyor-strategy-architecture-2026-12-19/DECISION-REGISTER.md` §1/§1a).
- **Mapping:** `docs/architecture/principles/catalogue.v5.json` `crosswalk.spec_v2_s3` and
  `docs/SPEC_V2.md` §15.1 D100 (PF-1 v5 `AP-01…AP-33`, adopted 2026-12-19):
  `P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08,
  P10→AP-09, P11→AP-10`.
- **Only textual change:** each payload's rewritten record draft is verbatim from the committed
  source except each retired SPEC §3 principle citation rewritten through `crosswalk.spec_v2_s3`;
  sentence structure is preserved and the crosswalk entry is cited. A parenthetical citation such
  as `SPEC_V2 §3 P1–P11` is rewritten to its target namespace (`PF-1 v5 AP-01–AP-11`) — the
  retired `§3 P` prefix is replaced by the PF-1 v5 name, not retained. Non-principle P-number uses
  (priority labels `P0`/`P1`, project dependency `P0`, T12's `§12 P11/P12` delivery-slice part
  citation) are unchanged and are not retired principle citations.
- **GAPs:** S06c and S16 have no `docs/evidence/record-w4/replay.jsonl` entry (the replay snapshot
  omits them); their committed rework-batch Statement of Architecture Work text is rewritten and
  the missing replay section is marked **GAP — source text not committed**. No replay body text is
  invented. Every other cited source text is committed.
- **Machine-readable index:** `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/re-authors.json`.

## The 18 payloads

| Project | Review id | Contract id | Level | Issue | Stale ids → AP ids | Payload | Status |
|---|---|---|---|---|---|---|---|
| S06 | `01a27fff-8de5-7280-99d4-598c4ac39d60` | `01a27fff-5935-77c5-ac50-779ca0448e31` | compliant | #3299 | P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10 | `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/s06.md` | prepared — rewritten; none |
| S06b | `01a27fff-e454-72c7-8e3c-1177dc7e4860` | `01a27fff-a804-75dc-a08b-e865a69b578c` | compliant | #3300 | P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10 | `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/s06b.md` | prepared — rewritten; none |
| S06c | `01a27ffe-a561-74a5-a1aa-c6ee9882661c` | `01a27ffe-021f-78eb-8481-de1a7ad21f07` | compliant | #3301 | P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10 | `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/s06c.md` | prepared — GAP: record-w4 replay snapshot absent; GAP: no `record-w4` replay snapshot entry (batch SoAW committed and rewritten); no replay text invented |
| S06d | `01a27fff-1046-725c-a97d-add625de8fdd` | `01a27ffe-df70-7e65-af39-58ebaedd8ccb` | compliant | #3302 | P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10 | `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/s06d.md` | prepared — rewritten; none |
| S08 | `01a27fff-96f0-75f1-bc50-cb6de547745e` | `01a27fff-5bf2-7ce6-b28e-536645aac19a` | compliant | #3303 | P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10 | `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/s08.md` | prepared — rewritten; none |
| S10 | `01a28000-2863-7e89-8956-a4e08338f387` | `01a27fff-f904-7069-b43f-6b0ca1a6eec6` | compliant | #3304 | P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10 | `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/s10.md` | prepared — rewritten; none |
| S11 | `01a28000-7dbd-7699-b8cf-6001bea1e0df` | `01a28000-3786-7f8d-bde7-bda03ad80c90` | compliant | #3305 | P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10 | `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/s11.md` | prepared — rewritten; none |
| S13 | `01a28010-de4f-7b72-b805-cf93cbca2e43` | `01a28010-a2e0-7d39-8106-d5ec20d5ca7e` | compliant | #3306 | P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10 | `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/s13.md` | prepared — rewritten; none |
| S15 | `01a28011-738c-7acf-a5e1-29e4c3342c8f` | `01a28011-388b-7aa9-9b60-7d4f67c94e35` | consistent | #3307 | P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10 | `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/s15.md` | prepared — rewritten; none |
| S16 | `01a28011-bb3c-7dd5-8065-00aa0ea47dc9` | `01a28011-8331-7778-a686-494f3a1a965d` | compliant | #3308 | P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10 | `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/s16.md` | prepared — GAP: record-w4 replay snapshot absent; GAP: no `record-w4` replay snapshot entry (batch SoAW committed and rewritten); no replay text invented |
| S17 | `01a28012-05b2-7dc5-91ac-5349167d176a` | `01a28011-cbd3-7aa8-8e12-2e71253f8654` | compliant | #3309 | P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10 | `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/s17.md` | prepared — rewritten; none |
| S19 | `01a28011-55c9-71a6-8c01-ad254058f119` | `01a28011-24d4-76cd-a4cc-8065b0339435` | compliant | #3310 | P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10 | `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/s19.md` | prepared — rewritten; none |
| T0 | `01a28012-6ec9-7b35-afcf-2e0b177a0ae8` | `01a28012-3ef3-7d95-a663-588323e082ce` | compliant | #3312 | P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10 | `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/t0.md` | prepared — rewritten; none |
| T12 | `01a27ffa-71b2-7d90-9a99-d340e596b89c` | `01a27ff9-e2d4-77bd-bdff-ff1443a34b77` | consistent | #3313 | P1→AP-11 | `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/t12.md` | prepared — rewritten; none |
| T17 | `01a2800f-5d59-7270-a3e5-9e7d2a7f4767` | `01a2800f-00d3-7cf2-b60a-b1ee91e261b7` | compliant | #3314 | P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10 | `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/t17.md` | prepared — rewritten; none |
| T19 | `01a27ff0-0626-75c1-8f65-ff0e4f7f2e81` | `01a27fee-20e7-7e0c-b567-7051c1256e7f` | consistent | #3315 | P4→AP-03 | `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/t19.md` | prepared — rewritten; none |
| SPEC-V2 | `01a2800e-a419-704e-9ba9-1425db10df30` | `01a2800e-332c-75a1-8e14-aa98d1f89e8c` | compliant | #3311 | P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10 | `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/spec-v2.md` | prepared — rewritten; none |
| T19F | `01a27f9a-1dc3-731e-92c6-80d66cab5992` | `01a27f99-5245-701d-ab8b-667b14cb8608` | compliant | #3316 | P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10 | `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/t19f.md` | prepared — rewritten; none |

## Live-pending notes

- The live re-author is a governed live act and remains **live-pending**; no live database row
  was read or changed, and live DB verification of the review/record set is pending.
- The review findings themselves carry no retired principle id; the retired citations are in the
  reviewed record (Statement of Architecture Work, contract or artefact), which the refactor
  re-versions through the governed action path.
- The related GitHub issues #3299–#3316 are the opened per-review refactor issues prepared in
  `docs/evidence/architecture-preliminary/prepared-issues/refactor-*.md`; the payloads here prepare
  the live act they will perform.
- No waiver is granted.

## Verify

`bash scripts/ci/tests/p_series_refactor_reports.sh REF.3`
