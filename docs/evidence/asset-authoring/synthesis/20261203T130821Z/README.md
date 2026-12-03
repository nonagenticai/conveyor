# The synthesis, corrected to v2 after the independent audit

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P38 (correction)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What changed

The independent `validator-deep` audit of the lane returned NO on one gate: the published
synthesis asserted four counts the record does not support. The document was corrected and
republished:

| Field | Original (v1) | Corrected (v2) |
|---|---|---|
| Document | `01a23bea-d044-732e-bdfa-c20a9486ac40` | same |
| Published at | 2026-12-03T12:39:39.691286Z | **2026-12-03T13:08:16.856295Z** |
| Version | 1 | 2 |
| Content hash | `e224f765…` | **`ae8e266a6fa04cbd45e012913f1e088eefe25fef69a90968473846fe08f48883`** (equals the repo copy's sha256) |

The correction cycle: `documents.publish {publish:false}` → `documents.update` with the corrected
body → `documents.publish {publish:true}`; the publish transition re-ran the heading gate and
passed. The read-back is `document.json` beside this file.

## The four defects the audit found (all real, all fixed)

1. **"Eleven of them" claimed more process projects than the record supports.** It is **ten**
   (S13, S20, T3, T5, T6, T10, T12, T15, T16 plus SPEC-V2's three cited delivery processes);
   S19/T17 are P39, not among the 34.
2. **The 34-project list was wrong.** It read "S02–S13" (which silently includes S05/S06/S06a, not
   applied on this lane) and double-listed T2–T9. Now: S02–S04, S06b–S06d, S07–S13, S16, S20,
   SPEC-V2, T0, T1, T10–T16, T19, T2–T9.
3. **The register row range was wrong.** "rows 15–57" → the register carries **rows 1–52**.
4. **"its two renders" did not fit SPEC-V2.** The 34 include SPEC-V2, whose four diagram keys carry
   four renders; the sentence now says "its diagram renders published".

Also corrected while there: the lane-start baseline now reads **74** outstanding rows (the
issue's measured value), not 76 — the 76 was the count after P39 added S19/T17's two
`process_flow` rows.

## Discrepancy named (not repaired)

1. The served standards snapshot lags this correction as it lagged the publication; the pack
   refresh picks up the latest version. The live `documents.get` is the proof now.

**Addendum (2026-12-03T13:17Z, v3):** the second audit found one more instance of the same
lane-start count in Risk 1 ("76 approved diagram rows … at the lane's start") — the start count
is 74; 76 was the post-P39 count. The line is corrected and the document republished as v3
(published 2026-12-03T13:17:47.706418Z, content hash
`6a8d30ac852d84890a77f99685fc1f719e109a30c40952e12ede99f966302360`, equal to the repo copy's
sha256). The v2 → v3 cycle restates the v1 → v2 one: unpublish, update, publish; the heading gate
passed again.
