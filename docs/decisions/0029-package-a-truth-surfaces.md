# 0029 — Package A truth surfaces: the design review, its refinements and the SPEC-V2 decision set

Status: Accepted · Date: 2026-12-10 · Recorded by: the package A P0 design review (#2113) ·
Review: `docs/reviews/2026-12-10-package-a-design-review.md` · Test:
`scripts/ci/tests/package_a_review.sh` · Spec: `docs/SPEC_V2.md` §15.1–§15.2 · Absorbs: #2088,
#2096, #2099, #2100

## Context

Work package A (#2113) absorbs four closure-rework units: #2088 (closure carriers), #2096 (record
freshness), #2099 (SPEC-V2 decisions) and #2100 (standards artefacts and claim text). The P0
acceptance is a recorded design review that compares each unit's design with the live state and
dispositions every gap as `refined` or `accepted`.

The review measured the tree at the claim commit `3ac99e69f2` (design baseline `main@f823ff9baa`) on
2026-12-10. Three measurements drove the refinements: the generated pack under `docs/design/docs/`
is gitignored build output (4 tracked HTML files), so a checker cannot read it from a clean
checkout; all 26 slice plans carry `parity_ids: PENDING-S0`, not S04 alone; and
`scripts/model-artefacts.py` admits `--verify --project KEY`, not a bare `--verify`.

## Decision

1. **The four absorbed units' designs stand; the gaps are the unbuilt baselines.** #2088, #2096,
   #2099 and #2100 each remain the carrier of their own build; the P0 review records the absence
   and does not implement it.

2. **Refinements recorded by this ADR:**
   - **#2088** — the carrier ledger reads the 11 authored reviews under
     `docs/evidence/standards-authoring/closure-review/` plus the live `docs.js` index, never
     generated HTML, and keys on the authored review id; publishing a review records its live
     document id.
   - **#2096** — the plan sweep spans the whole tracked plan set (14 `planned` plans today) and the
     reconciler compares committed Markdown sources with the live `docs.js` index at run time,
     pinning no page count; S19's `rbuild --` lines stay only inside the marked historical block.
   - **#2099** — #21 (runtime split) is recorded as resolved by the executor-seam decision's
     acceptance, not as an independent ledger row, so the checker's question set equals the
     document's set.
   - **#2100** — the Archi import is verified with `model-artefacts.py --verify --project S08`;
     S08-R2 carries the three-consumer extract command verbatim; the pending-parity check spans all
     26 plans and resolves at S00's `parity/parity.yaml`.

3. **The SPEC-V2 decision set is accepted.** The executor seam (external runtime deferred) and
   §15.2 #6 (first job set) are accepted here; the MSP programme definition and the TOGAF ADM
   capability are recorded by ADR 0030 (package B). Five questions are deferred with triggers:
   #14 to T17; #15 to `docs/SPEC_LEGACY_KAG.md`; #16 to T1; #18 to the w2v migration; #20 to the
   discovery slice. #21 resolves with the executor-seam decision. The amendment to
   `docs/SPEC_V2.md` is #2099's build, not this slice.

4. **Evidence, not assertion.** This ADR claims no build of the four units and no run of their
   acceptance commands; it cites the review's measured commands and exit codes.

## Consequences

- The package A build slices execute against the refined designs. A slice that reads generated
  HTML, pins a page count, treats `PENDING-S0` as S04-only, or uses a bare `--verify` contradicts
  this record.
- #2099 applies the decision set to `docs/SPEC_V2.md`; until it lands, the specification still
  reads open/proposed, and that is the recorded, accepted baseline.
- `scripts/ci/tests/package_a_review.sh` guards the review: a section removed, or a gap left
  without a disposition, is a red.

## Evidence

- Review: `docs/reviews/2026-12-10-package-a-design-review.md`.
- `bash scripts/ci/tests/package_a_review.sh` → exit 0, including the removed-section and
  undispositioned-gap self-test fixtures.
- `node docs/design/scripts/check-docs.cjs` → exit 0.
