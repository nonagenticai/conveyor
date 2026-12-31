# Choice analysis — the shortcut register

Every measured shortcut has exactly one disposition: an issue (with an executable test when the finding is code-owned) or a recorded determination.

## Metrics

- projects: 87
- projects_by_status: {'active': 76, 'archived': 1, 'closed': 5, 'draft': 1, 'paused': 4}
- tranches: 18
- tranche_reviews: 18
- compliance_reviews: 204
- non_conformant: 4
- waivers: 1
- documents: 2716

## Findings

| Finding | Kind | Severity | Subject | Disposition | Test |
|---|---|---|---|---|---|
| anomaly:non_conformant:01a2c1cb-8cbe-7880-bc06-7a7a6025ac60 | record | P1 | 01a260f9-567f-7bf9-a803-d62df315f434 | superseded: the reviewed contract is no longer live; the project's live delivery contract carries review 01a2c1cb-8cbe-7880-bc06-7a7a6025ac60 (#1476) | — |
| anomaly:non_conformant:01a2028e-a1be-779d-a762-8d118fc2ec0b | record | P1 | 01a1d039-0d33-7e7e-890e-b437b0c78db9 | superseded: the reviewed contract is no longer live; the project's live delivery contract carries review 01a27f94-64ba-7b02-aec1-11e1e2fd59fa (#1476) | — |
| anomaly:non_conformant:01a20204-542b-77bb-846a-183671a18675 | record | P1 | 01a1d039-0d39-79ce-84b6-1173b94bc67f | superseded: the reviewed contract is no longer live; the project's live delivery contract carries review 01a2420d-fc1f-72f5-8215-f72218f3624a (#1476) | — |
| anomaly:non_conformant:01a2005d-20eb-72af-a5de-4606c0b16008 | record | P1 | 01a1d039-0d33-7282-b7b0-6dde32c38ab1 | superseded: the reviewed contract is no longer live; the project's live delivery contract carries review 01a27f93-cea3-7c16-89f0-f0898e2db366 (#1476) | — |
| anomaly:draft_artefact:01a260fa-6e53-704a-96ce-2d3ef382b150 | record | P2 | 01a260f9-567f-7bf9-a803-d62df315f434 | recorded as a draft, not evidence: no rule requires it approved and the published artefact set counts approved and superseded rows only | — |
| anomaly:draft_artefact:01a2317b-bf99-7485-b256-1d2cd45e97bc | record | P2 | 01a1d039-0d39-79ce-84b6-1173b94bc67f | recorded as a draft, not evidence: no rule requires it approved and the published artefact set counts approved and superseded rows only | — |
| anomaly:draft_artefact:01a260ff-f65e-77ad-a04d-a9a341eeb1d9 | record | P2 | 01a260f9-567f-7bf9-a803-d62df315f434 | recorded as a draft, not evidence: no rule requires it approved and the published artefact set counts approved and superseded rows only | — |
| anomaly:draft_artefact:01a260fd-7e99-7e6a-972b-7f098c56d620 | record | P2 | 01a260f9-567f-7bf9-a803-d62df315f434 | recorded as a draft, not evidence: no rule requires it approved and the published artefact set counts approved and superseded rows only | — |
| anomaly:draft_artefact:01a2c51d-200e-73fa-97ab-0cb64b43743b | record | P2 | 01a266e5-f94a-7efa-ac45-bea03042b9b0 | recorded as a draft, not evidence: no rule requires it approved and the published artefact set counts approved and superseded rows only | — |
| anomaly:re_review:tranche-2 | record | P2 | tranche-2 | re-review: the later review is the tranche's current decision (the summary names both); the earlier is history | — |
| anomaly:re_review:tranche-13 | record | P2 | tranche-13 | re-review: the later review is the tranche's current decision (the summary names both); the earlier is history | — |
| measured:publish_guard_truncation | code | P1 | publish-standards.sh prints missing[:10] | #1547 | bash scripts/ci/tests/design_pack_guard.sh |
| measured:instrument_followups | code | P2 | acceptance command paths; zero-gap self-test | #1556 | python3 -I scripts/check-v2-gap-ledger.py --self-test |
| determination:deploy_gated_categories | record | P2 | project-dossier, tranche-summary | the 73/73 documents were published by the 2026-12-09 post-deploy run; no publish gap remains (#1982) | — |
