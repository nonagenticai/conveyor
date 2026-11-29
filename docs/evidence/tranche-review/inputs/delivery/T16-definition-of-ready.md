# Definition of ready — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)

## Independent

The slice's dependencies are T2, T13, P0; no other unit's files are touched. The 2026-11-28 rework changes only T16's content pack, `acceptance/programme/T16.toml` and T16's record rows on the #854 lane.

## Negotiable

The outcome is fixed by the gate in `acceptance/programme/T16.toml` and `docs/SPEC_V2.md#12`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.

## Valuable

The rework removes the 16 live v4 packages that name T16 SOP, RDF/OWL and process-document ingestion: std-delivery-acceptance-criteria-t16, std-delivery-definition-of-done-t16, std-delivery-definition-of-ready-t16, std-delivery-user-stories-t16, std-pmp-project-registers-t16, std-togaf-architecture-artifact-instance-01a22212-bfc8-7e03-9369-a979b5db3947, std-togaf-architecture-artifact-instance-01a22212-dc6e-7ddc-a3da-56bddcbdbcd1, std-togaf-architecture-artifact-instance-01a22212-f6ff-7b22-b2da-39fce0615573, std-togaf-architecture-artifact-instance-01a22213-11cf-7d68-bd9f-5f63486541e8, std-togaf-architecture-artifact-instance-01a22213-2d11-7a71-abe8-aa099196cb1c, std-togaf-architecture-artifact-instance-01a22213-4746-783f-8ad7-a4e2f6fc0bd1, std-togaf-architecture-artifact-instance-01a22213-6220-7dd4-971c-18664a9bbe89, std-togaf-compliance-review-t16, std-togaf-phase-g-t16-g, v1-p56-1, v1-p56-2. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.

## Estimable

The baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T16.toml`; the work is the 16 packages the live audit derives. The WSJF inputs are business value 10, time criticality 8, risk reduction 7, job size 8, recorded in the tranche-4 refinement cadence.

## Small

One project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.

## Testable

Every criterion in the acceptance-criteria document carries a verify: the 17 checks of `verify-project.py --project T16`, the content checker, and the live snapshot. None is a prose assertion.

## Dependencies

T16 depends on T2, T13 and P0; SPEC_V2 places T16 after T2 and T13, with T17 after T16 and T3, and T16 follows the tool spine as the first authoring feature built on it. The slice sits in tranche 4 (01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce) of programme 01a1d039-0d24-7d16-ae52-4841e96ccfac; the tranche-4 PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095 lists T16 in its scope and capacity, and the refinement cadence 01a202a2-2705-7392-a2d1-03ca2b3a174e records its WSJF inputs.
