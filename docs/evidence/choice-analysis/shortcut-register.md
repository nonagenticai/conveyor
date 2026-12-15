# Choice analysis — the shortcut register

Every measured shortcut has exactly one disposition: an issue (with an executable test when the finding is code-owned) or a recorded determination.

## Metrics

- projects: 52
- projects_by_status: {'active': 3, 'archived': 1, 'closed': 48}
- tranches: 14
- tranche_reviews: 16
- compliance_reviews: 124
- non_conformant: 3
- waivers: 0
- documents: 1737

## Findings

| Finding | Kind | Severity | Subject | Disposition | Test |
|---|---|---|---|---|---|
| audit:seed_live_drift:S06 | code | P2 | S06 | #1555 | python3 -I scripts/audit-programme-conformance.py --self-test |
| audit:seed_live_drift:S14 | code | P2 | S14 | #1555 | python3 -I scripts/audit-programme-conformance.py --self-test |
| audit:seed_live_drift:S15 | code | P2 | S15 | #1555 | python3 -I scripts/audit-programme-conformance.py --self-test |
| audit:seed_live_drift:S19 | code | P2 | S19 | #1555 | python3 -I scripts/audit-programme-conformance.py --self-test |
| audit:seed_live_drift:T18 | code | P2 | T18 | #1555 | python3 -I scripts/audit-programme-conformance.py --self-test |
| audit:seed_live_drift:T19F | code | P2 | T19F | #1555 | python3 -I scripts/audit-programme-conformance.py --self-test |
| register:benefit_group_incomplete:B1 | record | P1 | B1 | #853 | — |
| register:benefit_group_incomplete:B8 | record | P1 | B8 | #853 | — |
| register:benefit_post_missing:B7 | record | P1 | B7 | #1478 | — |
| anomaly:non_conformant:01a2028e-a1be-779d-a762-8d118fc2ec0b | record | P1 | 01a1d039-0d33-7e7e-890e-b437b0c78db9 | superseded: the reviewed contract is no longer live; the project's live delivery contract carries review 01a23ac8-bfa2-7559-9f5e-b264e9629cc3 (#1476) | — |
| anomaly:non_conformant:01a20204-542b-77bb-846a-183671a18675 | record | P1 | 01a1d039-0d39-79ce-84b6-1173b94bc67f | superseded: the reviewed contract is no longer live; the project's live delivery contract carries review 01a2420d-fc1f-72f5-8215-f72218f3624a (#1476) | — |
| anomaly:non_conformant:01a2005d-20eb-72af-a5de-4606c0b16008 | record | P1 | 01a1d039-0d33-7282-b7b0-6dde32c38ab1 | superseded: the reviewed contract is no longer live; the project's live delivery contract carries review 01a23ac8-3257-707e-bea1-82c6817a95bf (#1476) | — |
| anomaly:draft_artefact:01a2317b-bf99-7485-b256-1d2cd45e97bc | record | P2 | 01a1d039-0d39-79ce-84b6-1173b94bc67f | recorded as a draft, not evidence: no rule requires it approved and the published artefact set counts approved and superseded rows only | — |
| anomaly:re_review:tranche-2 | record | P2 | tranche-2 | re-review: the later review is the tranche's current decision (the summary names both); the earlier is history | — |
| anomaly:re_review:tranche-13 | record | P2 | tranche-13 | re-review: the later review is the tranche's current decision (the summary names both); the earlier is history | — |
| measured:publish_guard_truncation | code | P1 | publish-standards.sh prints missing[:10] | #1547 | bash scripts/ci/tests/design_pack_guard.sh |
| measured:instrument_followups | code | P2 | acceptance command paths; zero-gap self-test | #1556 | python3 -I scripts/check-v2-gap-ledger.py --self-test |
| determination:deploy_gated_categories | record | P2 | project-dossier, tranche-summary | the 73/73 documents were published by the 2026-12-09 post-deploy run; no publish gap remains (#1982) | — |
