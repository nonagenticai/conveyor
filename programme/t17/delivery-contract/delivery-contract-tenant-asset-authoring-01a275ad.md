---
document_id: "01a275ad-ee05-760e-8b11-df35895f89f8"
version: 1
title: "Delivery Contract — Tenant asset authoring"
project: "T17"
unit: "artefact:T17:delivery-contract:2a650d1f8febc9c2"
category: "delivery-contract"
published_at: "2026-12-14T17:55:30.224285+00:00"
---

# Delivery Contract — Tenant asset authoring

## Commitments

The contract_field record for `commitments`, made against contract `01a22849-a2b1-7c8b-b65d-5fa5e4aeef41` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the commitments in full. The delivery contract is `01a22849-a2b1-7c8b-b65d-5fa5e4aeef41` — titled "Delivery contract — T17 Tenant Asset Authoring (retrospective, 2026-11-27)", status `live`, phase `f`, version 2 — and it carries the approved commitment record.

> The delivery commits to the 15-check acceptance manifest, the seven Phase A–D artefacts, the authoring lifecycle tests, the asset-review refusals, the output-standard checks and the real-app authoring E2E. Each commitment is executable: the manifest names the check and the tests are the named scenarios in `crates/actions/tests/authoring.rs`, `asset_review.rs`, `authoring_standard.rs` and `apps/web/e2e/authoring.spec.ts`.

Its manifest of record is acceptance/programme/T17.toml. The contract records its acceptance at: 2026-11-27. The contract's retrospective note reads: This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous commitment. Its evidence is the fresh snapshot receipt and the published evidence/closure-review documents; where the two differ, the receipt wins and the difference is recorded.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22849-a2b1-7c8b-b65d-5fa5e4aeef41",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: The delivery commits to the 15-check acceptance manifest, the seven Phase A\u2013D artefacts, the authoring lifecycle tests, the asset-review refusals, the output-standard checks and the real-app authoring E2E. Each commitment is executable: the manifest names the check and the tests are the named scenarios in `crates/actions/tests/authoring.rs`, `asset_review.rs`, `authoring_standard.rs` and `apps/web/e2e/authoring.spec.ts`.",
      "value": "The delivery commits to the 15-check acceptance manifest, the seven Phase A\u2013D artefacts, the authoring lifecycle tests, the asset-review refusals, the output-standard checks and the real-app authoring E2E. Each commitment is executable: the manifest names the check and the tests are the named scenarios in `crates/actions/tests/authoring.rs`, `asset_review.rs`, `authoring_standard.rs` and `apps/web/e2e/authoring.spec.ts`."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a22849-ae60-7220-815c-6591932c2c3e",
      "approved_at": "2026-11-29T17:10:49.73441+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The Architecture Board approves the Phase A\u2013D set and this contract under the standing delegation; the programme architect prepares the evidence and the recommendation, and the Board's approval is recorded as the contract's gate rather than asserted by the builder.",
        "commitments": "The delivery commits to the 15-check acceptance manifest, the seven Phase A\u2013D artefacts, the authoring lifecycle tests, the asset-review refusals, the output-standard checks and the real-app authoring E2E. Each commitment is executable: the manifest names the check and the tests are the named scenarios in `crates/actions/tests/authoring.rs`, `asset_review.rs`, `authoring_standard.rs` and `apps/web/e2e/authoring.spec.ts`.",
        "compliance": "Compliance is assessed at the retrospective Phase-G review: the implementation landed on main through PRs #632, #659 and #687; `docs/evidence/v2-coverage.md` reports `actions:authoring` = `exists`; the record set is supplied by this rework. The dependency order is refused at the draft attempt, not at publish, and that scoped refusal is named rather than rounded up. T17 stays active; the tranche review decides the final closure.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T17.toml",
        "retrospective": "This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous commitment. Its evidence is the fresh snapshot receipt and the published evidence/closure-review documents; where the two differ, the receipt wins and the difference is recorded."
      },
      "created_at": "2026-11-29T17:10:43.928936+00:00",
      "id": "01a22849-a2b1-7c8b-b65d-5fa5e4aeef41",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 T17 Tenant Asset Authoring (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T17:10:49.73441+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

The contract_field record for `compliance`, made against contract `01a22849-a2b1-7c8b-b65d-5fa5e4aeef41` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the compliance method in full. The delivery contract is `01a22849-a2b1-7c8b-b65d-5fa5e4aeef41` — titled "Delivery contract — T17 Tenant Asset Authoring (retrospective, 2026-11-27)", status `live`, version 2.

> Compliance is assessed at the retrospective Phase-G review: the implementation landed on main through PRs #632, #659 and #687; `docs/evidence/v2-coverage.md` reports `actions:authoring` = `exists`; the record set is supplied by this rework. The dependency order is refused at the draft attempt, not at publish, and that scoped refusal is named rather than rounded up. T17 stays active; the tranche review decides the final closure.

Its manifest of record is acceptance/programme/T17.toml. The contract records its acceptance at: 2026-11-27. The contract's retrospective note reads: This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous commitment. Its evidence is the fresh snapshot receipt and the published evidence/closure-review documents; where the two differ, the receipt wins and the difference is recorded.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22849-a2b1-7c8b-b65d-5fa5e4aeef41",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is assessed at the retrospective Phase-G review: the implementation landed on main through PRs #632, #659 and #687; `docs/evidence/v2-coverage.md` reports `actions:authoring` = `exists`; the record set is supplied by this rework. The dependency order is refused at the draft attempt, not at publish, and that scoped refusal is named rather than rounded up. T17 stays active; the tranche review decides the final closure.",
      "value": "Compliance is assessed at the retrospective Phase-G review: the implementation landed on main through PRs #632, #659 and #687; `docs/evidence/v2-coverage.md` reports `actions:authoring` = `exists`; the record set is supplied by this rework. The dependency order is refused at the draft attempt, not at publish, and that scoped refusal is named rather than rounded up. T17 stays active; the tranche review decides the final closure."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a22849-ae60-7220-815c-6591932c2c3e",
      "approved_at": "2026-11-29T17:10:49.73441+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The Architecture Board approves the Phase A\u2013D set and this contract under the standing delegation; the programme architect prepares the evidence and the recommendation, and the Board's approval is recorded as the contract's gate rather than asserted by the builder.",
        "commitments": "The delivery commits to the 15-check acceptance manifest, the seven Phase A\u2013D artefacts, the authoring lifecycle tests, the asset-review refusals, the output-standard checks and the real-app authoring E2E. Each commitment is executable: the manifest names the check and the tests are the named scenarios in `crates/actions/tests/authoring.rs`, `asset_review.rs`, `authoring_standard.rs` and `apps/web/e2e/authoring.spec.ts`.",
        "compliance": "Compliance is assessed at the retrospective Phase-G review: the implementation landed on main through PRs #632, #659 and #687; `docs/evidence/v2-coverage.md` reports `actions:authoring` = `exists`; the record set is supplied by this rework. The dependency order is refused at the draft attempt, not at publish, and that scoped refusal is named rather than rounded up. T17 stays active; the tranche review decides the final closure.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T17.toml",
        "retrospective": "This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous commitment. Its evidence is the fresh snapshot receipt and the published evidence/closure-review documents; where the two differ, the receipt wins and the difference is recorded."
      },
      "created_at": "2026-11-29T17:10:43.928936+00:00",
      "id": "01a22849-a2b1-7c8b-b65d-5fa5e4aeef41",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 T17 Tenant Asset Authoring (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T17:10:49.73441+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval is recorded on row `01a22849-ae60-7220-815c-6591932c2c3e` with status `approved`. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` approved it at `2026-11-29T17:10:49.73441+00:00`, and the request was raised by `01a1e607-17d9-77d3-98d3-a43a87c4633d`, and the two identifiers are distinct, so the record shows the decision taken by an approver other than the requester.

The approved delivery contract is `01a22849-a2b1-7c8b-b65d-5fa5e4aeef41` — titled "Delivery contract — T17 Tenant Asset Authoring (retrospective, 2026-11-27)", status `live`, version 2, phase `f`, project `01a1d039-0d38-7db1-b685-d76bd4cebf47` — carrying approval `01a22849-ae60-7220-815c-6591932c2c3e` at `2026-11-29T17:10:49.73441+00:00`.

Its body records the approval statement:

> The Architecture Board approves the Phase A–D set and this contract under the standing delegation; the programme architect prepares the evidence and the recommendation, and the Board's approval is recorded as the contract's gate rather than asserted by the builder.

The delegation it cites is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. The acceptance date it records is 2026-11-27. Its retrospective note reads: This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous commitment. Its evidence is the fresh snapshot receipt and the published evidence/closure-review documents; where the two differ, the receipt wins and the difference is recorded.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-29T17:10:49.73441+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22849-ae60-7220-815c-6591932c2c3e",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a22849-ae60-7220-815c-6591932c2c3e \u2014 approved"
    }
  ],
  "source": "computed:contract_approval"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a22849-ae60-7220-815c-6591932c2c3e",
      "approved_at": "2026-11-29T17:10:49.73441+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The Architecture Board approves the Phase A\u2013D set and this contract under the standing delegation; the programme architect prepares the evidence and the recommendation, and the Board's approval is recorded as the contract's gate rather than asserted by the builder.",
        "commitments": "The delivery commits to the 15-check acceptance manifest, the seven Phase A\u2013D artefacts, the authoring lifecycle tests, the asset-review refusals, the output-standard checks and the real-app authoring E2E. Each commitment is executable: the manifest names the check and the tests are the named scenarios in `crates/actions/tests/authoring.rs`, `asset_review.rs`, `authoring_standard.rs` and `apps/web/e2e/authoring.spec.ts`.",
        "compliance": "Compliance is assessed at the retrospective Phase-G review: the implementation landed on main through PRs #632, #659 and #687; `docs/evidence/v2-coverage.md` reports `actions:authoring` = `exists`; the record set is supplied by this rework. The dependency order is refused at the draft attempt, not at publish, and that scoped refusal is named rather than rounded up. T17 stays active; the tranche review decides the final closure.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T17.toml",
        "retrospective": "This contract is retrospective. It binds the rework's record set and the acceptance manifest, not a contemporaneous commitment. Its evidence is the fresh snapshot receipt and the published evidence/closure-review documents; where the two differ, the receipt wins and the difference is recorded."
      },
      "created_at": "2026-11-29T17:10:43.928936+00:00",
      "id": "01a22849-a2b1-7c8b-b65d-5fa5e4aeef41",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 T17 Tenant Asset Authoring (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T17:10:49.73441+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
