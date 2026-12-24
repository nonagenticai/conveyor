---
document_id: "01a26642-abc7-7558-bf9b-3636a735906e"
version: 1
title: "Evidence — S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display"
project: "S09"
unit: "S09"
category: "evidence"
published_at: "2026-12-11T18:13:17.888144+00:00"
---

# Evidence — S09 Documents and integrations (retrospective, 2026-11-24)

## Claim

S09 is the delivery track's document, repository, secret and read-only display boundary: four tables, 26 of 27 actions, nine events, MinIO bytes behind one authorized stream and write-only secrets. The record claims it built, but at the 2026-11-24 snapshot the project is closed with no baseline, charter, delivery contract or Phase-G review in the record and no run of the gate properties; this rework reconstructs the lifecycle set, publishes the project brief and this evidence page, and re-closes the project retrospectively at level consistent.

## Evidence

- **Project row:** 01a1d039-0d2d-71f1-a403-c9abe52c1888, key S09, status closed, version 10, created 2026-11-12T14:46:02Z, updated 2026-11-24T07:41:22Z; meta adm_phase G, plateau delivery, track v1, tranche 4, viability rework, measured_status built, plan_status planned, depends_on S03 and S04, expected_outputs project-brief and evidence, closure_outputs empty.
- **Linked issues:** 156, 168, 183, 195, 231, 245, 571, 577 and 579, all recorded closed in the snapshot.
- **Tranche:** tranche 4 (01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce) authorised 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb.
- **Publication:** the project's only contemporaneous document is the evidence page 01a1e687-7682-753d-b60e-1f00243b13a3, published 2026-11-16T22:43:22Z.
- **Plan content:** migrations/0013_documents.sql for the four tables; the integrations module; 27 declared actions of which 26 are registered; nine event types; the seven gate properties a to g in section 7.
- **Pre-rework audit:** docs/evidence/rework/S09.json records verdict red with failures for the baseline, charter, delivery contract, Phase-G review and closure outputs.

## Verification

An independent reader can repeat the record checks through acceptance/programme/S09.toml and the plan section 7 gate: bring up Postgres and an ephemeral MinIO container, apply migration 0013 twice through the server binary, run the named test targets documents_roundtrip, documents_limits, documents_ingest, secrets_never_revealed, externals_declared, reports_match_sql, repositories_crud and s07_requests, and check the served-spec lock with --check-lock. The deployed MinIO leg needs the operator's endpoint, credentials and bucket policy; the live strata_ingest call needs a reachable target and a sealed per-tenant token. The compile and test verdict comes from the repository's GitHub-hosted preflight. This rework's write is checked by scripts/rework-content-check.py before scripts/rework-project.py runs it.

## Links

- Plan: docs/plans/slices/S09-documents-integrations.md
- Acceptance instrument: acceptance/programme/S09.toml
- Project: 01a1d039-0d2d-71f1-a403-c9abe52c1888
- Tranche 4: 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce; authorising review: 01a22231-474d-7ce9-bc57-8bb7c99c2dbb
- Published evidence page: 01a1e687-7682-753d-b60e-1f00243b13a3
- Standing delegation: 01a1ff1f-e4ba-72dc-9c1a-13049933cf14
- Audit pack: docs/evidence/rework/S09.json

## Gap

- No recorded run of the seven gate properties: round-trip, cap, secret, workers, reports, externals and billing are defined in plan section 7 but not evidenced in the snapshot.
- No contemporaneous charter, Statement of Architecture Work, delivery contract, Phase A–D set or Phase-G review existed; this set is retrospective and does not attest contemporaneous intent.
- No project baseline exists in the record, and the closure outputs are empty, so the original closed row had no governed close behind it; this retrospective closure supplies the decision without inventing a baseline.
- documents.ingest is the one declared action of 27 not registered, because it needs a live strata_ingest target.
- The deployed MinIO leg and its bucket policy are unproven; only the S3 wire was proven locally.
- The plan frontmatter reads planned while the meta says measured_status built; the two are not reconciled.
- The nine linked issues are recorded closed but their acceptance is not re-verified here, and the strata_rag /query versus /api/query path contract remains a stated risk.
