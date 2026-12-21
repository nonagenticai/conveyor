# T20 — live record read-back (issue #3142, T20P2.1/T20P2.2)

Captured 2026-12-21 through the deployed conveyor engine (`conveyor admin action invoke
--tenant nonagentic`) against the live primary. No snapshot is hand-edited; the design-pack
snapshot index read is the published `origin/design-pack-data@7867867c1f` (`docs/design/docs/outputs.js`,
generated `2026-12-20T12:31:54Z`).

## Project row (`projects-get.json`, `projects-get-before.json`)

- `development_projects` `01a249bc-6380-7de8-bf09-8367397aa880`, key `T20`, status `active`,
  version 3 after the `projects.update` act (`projects-update-input.json`, `projects-update.out`).
- `meta.adm_phase` `G`, `meta.tranche` `10`, `meta.closure_outputs` `["closure-review"]`.
- `meta.expected_outputs` (17, in record order): `project-brief`, `evidence`, `inception-analysis`, `architecture-analysis`, `architecture-design`, `architecture-artifact`, `statement-of-architecture-work`, `delivery-contract`, `compliance-review`, `project-wbs`, `project-baseline`, `project-registers`, `change-control`, `user-stories`, `acceptance-criteria`, `definition-of-ready`, `definition-of-done`.
- Meta recorded by this unit: `acceptance_audit_unit` `3142`, `closure_review_id` `01a29733-6fdb-7671-be32-ff6023267143`,
  `closure_review_published_at` `2026-12-21T06:05:24.591049Z`, `phase_g_compliance_review_id`
  `01a29732-2df8-740a-9f70-e2a3e495ee71`, `phase_g_compliance_review_level` `consistent`, `closure_recommendation`,
  `closure_evidence_ref` `docs/evidence/t20/closure/`, `closure_evidence_unit` `3142`.

## Published documents (`documents-list-before.json`, `documents-list.json`)

- Before this unit: 40 T20 document rows, 20 published (17 expected outputs + project-dossier
  `01a2759c-3a0e-7044-8018-080e202c14a1` + architecture-artifact-instance
  `01a275bc-b670-70fe-80c8-c8c3e91675ac` and `01a275bc-bec1-7317-a7ed-1dafa3fd6554`).
- After publishing the closure output: 41 rows, 21 published, including the closure-review
  document `01a29733-6fdb-7671-be32-ff6023267143` (published `2026-12-21T06:05:24.591049Z`, `meta.gate` `01a29734-2379-772b-a0f7-9d6adb15e223`).
- The 17 expected-output rows resolve to the published ids in
  `docs/plans/T20/closure-review.md` §Outputs; each agrees with `meta.expected_outputs`.

## Snapshot provenance (`outputs-snapshot-t20.json`)

The published index holds 20 T20 output entries with `provenance.gate`, `provenance.commit`
`e78c8420f0bb5b77ac24e4b775b0c00302233699` and `provenance.owner` `georgiedekker`; the 17
expected-output entries map one-to-one to the live `documents-list` ids. The closure-review
output is composed in this unit and will enter the next design-pack refresh with its own
provenance (commit recorded from the snapshot manifest at that publish).

## Phase-G compliance review (`compliance-review-act/review-get.json`)

- Live `architecture_compliance_review` `01a29732-2df8-740a-9f70-e2a3e495ee71`, project `01a249bc-6380-7de8-bf09-8367397aa880`,
  contract `01a25037-799b-7738-b75e-5edf39723a09`, level `consistent`, reviewed_by
  `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (`conveyor-approver`, distinct from requester
  `01a1cf1e-09dd-7580-99cc-de395f3e86cc`), reviewed_at `2026-12-21T06:02:57.569354Z`, version 1; no review
  existed before this act (`architecture-reviews-before.json` empty).

## Supporting documents

`supporting-document-determination.md` / `.json` records the determination against the
output-standard class `v2-built` (standard version 7): neither
`benefit-profile` nor `epic` is required by the class `now`/`closure` sets; `msp-profile.md` and
`safe-epic.md` remain supporting documents.
