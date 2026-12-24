---
document_id: "01a275af-4e40-7657-95e9-81b5400b6f99"
version: 1
title: "Delivery Contract — Eval builder"
project: "S19"
unit: "artefact:S19:delivery-contract:1e1fad7fa1b34f56"
category: "delivery-contract"
published_at: "2026-12-14T17:58:39.011390+00:00"
---

# Delivery Contract — Eval builder

## Commitments

This document is the governed delivery contract `artefact:S19:delivery-contract:1e1fad7fa1b34f56` in category `delivery-contract`, recorded under unit `artefact:S19:delivery-contract:1e1fad7fa1b34f56`. Its contract of record is `01a22941-06d6-7d24-bead-8ce9762d54c1`, titled “Delivery Contract — S19 Eval Builder (retrospective, 2026-11-28)”, at version 2 with status `live` and phase code `f`, held for project `01a1d039-0d31-77b6-80e2-1c7205d63f99`. The record attributes the request to `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` and the approval to `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-29T21:41:00.239787+00:00`, with creation at `2026-11-29T21:40:57.173058+00:00` and last update at `2026-11-29T21:41:00.239787+00:00`.

| Record field | Value |
|---|---|
| Category | `delivery-contract` |
| Natural key | `artefact:S19:delivery-contract:1e1fad7fa1b34f56` |
| Unit | `artefact:S19:delivery-contract:1e1fad7fa1b34f56` |
| Contract id | `01a22941-06d6-7d24-bead-8ce9762d54c1` |
| Contract title | Delivery Contract — S19 Eval Builder (retrospective, 2026-11-28) |
| Status | `live` |
| Version | 2 |
| Phase code | `f` |
| Project id | `01a1d039-0d31-77b6-80e2-1c7205d63f99` |
| Requested by | `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` |
| Approved by | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` |
| Approved at | `2026-11-29T21:41:00.239787+00:00` |
| Created at | `2026-11-29T21:40:57.173058+00:00` |
| Updated at | `2026-11-29T21:41:00.239787+00:00` |

**Commitments.** S19 delivers the eval builder as product rows: the ten tables of §2.19 under forced row-level security; the `approval.eval_id` column and `uq_appr_eval_pending`; thirty-three actions across three scopes; seven events; four jobs; three built-in versioned prompts; and screens 15–20 declared for S12. It commits to one invocation path through S04's engine, one model call through S10, sign-offs as S06 approval rows, the answer key structurally unreachable, and cost derived from the inference ledger with no eval cost column.

**Retrospective basis.** This contract is authored retrospectively for the tranche-8 rework. The build carried no contemporaneous contract in the snapshot, so the commitments are read from the slice plan and the record at the 2026-11-28 snapshot and are not presented as an agreement made before the build.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22941-06d6-7d24-bead-8ce9762d54c1",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: S19 delivers the eval builder as product rows: the ten tables of \u00a72.19 under forced row-level security; the `approval.eval_id` column and `uq_appr_eval_pending`; thirty-three actions across three scopes; seven events; four jobs; three built-in versioned prompts; and screens 15\u201320 declared for S12. It commits to one invocation path through S04's engine, one model call through S10, sign-offs as S06 approval rows, the answer key structurally unreachable, and cost derived from the inference ledger with no eval cost column.",
      "value": "S19 delivers the eval builder as product rows: the ten tables of \u00a72.19 under forced row-level security; the `approval.eval_id` column and `uq_appr_eval_pending`; thirty-three actions across three scopes; seven events; four jobs; three built-in versioned prompts; and screens 15\u201320 declared for S12. It commits to one invocation path through S04's engine, one model call through S10, sign-offs as S06 approval rows, the answer key structurally unreachable, and cost derived from the inference ledger with no eval cost column."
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
      "approval_id": "01a22941-0cdf-7f7f-b50b-edce237771fa",
      "approved_at": "2026-11-29T21:41:00.239787+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, so the record must carry the approver's own decision rather than an inference from silence. The project stays active, and this contract does not close it.",
        "commitments": "S19 delivers the eval builder as product rows: the ten tables of \u00a72.19 under forced row-level security; the `approval.eval_id` column and `uq_appr_eval_pending`; thirty-three actions across three scopes; seven events; four jobs; three built-in versioned prompts; and screens 15\u201320 declared for S12. It commits to one invocation path through S04's engine, one model call through S10, sign-offs as S06 approval rows, the answer key structurally unreachable, and cost derived from the inference ledger with no eval cost column.",
        "compliance": "Compliance is demonstrated by the manifest `acceptance/programme/S19.toml` and the plan's \u00a77 twelve-step gate: the ledger check for migration 0026, the index's own refusal test, the sign-off gate, the isolation and held-out suites, the slot suite, the negative cost-column count, the controls suite, the constraints and registry suites, the served-lock check and the full suite. The plan's commands are recorded in their historical `rbuild` form; the compile verdict comes from the GitHub-hosted preflight and the PR's CI, and a filtered test is listed by exact name before it is run.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "`acceptance/programme/S19.toml` is the manifest of record: fifteen checks over the project row, the approved baseline, the charter asset, the delivery contract, the Phase-G review, the waivers, the PI cadence, the PI plan, the PI objectives, the lessons row, the four typed WSJF inputs, the demo credits, the product findings, the artefact standard and the rework resolution. It declares no closure checks because this project stays active.",
        "retrospective": "This contract is authored retrospectively for the tranche-8 rework. The build carried no contemporaneous contract in the snapshot, so the commitments are read from the slice plan and the record at the 2026-11-28 snapshot and are not presented as an agreement made before the build."
      },
      "created_at": "2026-11-29T21:40:57.173058+00:00",
      "id": "01a22941-06d6-7d24-bead-8ce9762d54c1",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S19 Eval Builder (retrospective, 2026-11-28)",
      "updated_at": "2026-11-29T21:41:00.239787+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

Compliance is recorded for contract `01a22941-06d6-7d24-bead-8ce9762d54c1` (version 2, status `live`, phase code `f`). The contract's compliance field and its supporting acceptance, manifest and instrument statements are set out below exactly as the live record holds them for the project `01a1d039-0d31-77b6-80e2-1c7205d63f99`.

**Compliance.** Compliance is demonstrated by the manifest `acceptance/programme/S19.toml` and the plan's §7 twelve-step gate: the ledger check for migration 0026, the index's own refusal test, the sign-off gate, the isolation and held-out suites, the slot suite, the negative cost-column count, the controls suite, the constraints and registry suites, the served-lock check and the full suite. The plan's commands are recorded in their historical `rbuild` form; the compile verdict comes from the GitHub-hosted preflight and the PR's CI, and a filtered test is listed by exact name before it is run.

**Acceptance snapshot.** 2026-11-28

**Manifest.** `acceptance/programme/S19.toml` is the manifest of record: fifteen checks over the project row, the approved baseline, the charter asset, the delivery contract, the Phase-G review, the waivers, the PI cadence, the PI plan, the PI objectives, the lessons row, the four typed WSJF inputs, the demo credits, the product findings, the artefact standard and the rework resolution. It declares no closure checks because this project stays active.

The contract carries the category `delivery-contract` with natural key `artefact:S19:delivery-contract:1e1fad7fa1b34f56`; the compliance evidence above is the clause-by-clause record named by the contract, and any limitation stated inside it is reproduced verbatim rather than upgraded.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22941-06d6-7d24-bead-8ce9762d54c1",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is demonstrated by the manifest `acceptance/programme/S19.toml` and the plan's \u00a77 twelve-step gate: the ledger check for migration 0026, the index's own refusal test, the sign-off gate, the isolation and held-out suites, the slot suite, the negative cost-column count, the controls suite, the constraints and registry suites, the served-lock check and the full suite. The plan's commands are recorded in their historical `rbuild` form; the compile verdict comes from the GitHub-hosted preflight and the PR's CI, and a filtered test is listed by exact name before it is run.",
      "value": "Compliance is demonstrated by the manifest `acceptance/programme/S19.toml` and the plan's \u00a77 twelve-step gate: the ledger check for migration 0026, the index's own refusal test, the sign-off gate, the isolation and held-out suites, the slot suite, the negative cost-column count, the controls suite, the constraints and registry suites, the served-lock check and the full suite. The plan's commands are recorded in their historical `rbuild` form; the compile verdict comes from the GitHub-hosted preflight and the PR's CI, and a filtered test is listed by exact name before it is run."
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
      "approval_id": "01a22941-0cdf-7f7f-b50b-edce237771fa",
      "approved_at": "2026-11-29T21:41:00.239787+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, so the record must carry the approver's own decision rather than an inference from silence. The project stays active, and this contract does not close it.",
        "commitments": "S19 delivers the eval builder as product rows: the ten tables of \u00a72.19 under forced row-level security; the `approval.eval_id` column and `uq_appr_eval_pending`; thirty-three actions across three scopes; seven events; four jobs; three built-in versioned prompts; and screens 15\u201320 declared for S12. It commits to one invocation path through S04's engine, one model call through S10, sign-offs as S06 approval rows, the answer key structurally unreachable, and cost derived from the inference ledger with no eval cost column.",
        "compliance": "Compliance is demonstrated by the manifest `acceptance/programme/S19.toml` and the plan's \u00a77 twelve-step gate: the ledger check for migration 0026, the index's own refusal test, the sign-off gate, the isolation and held-out suites, the slot suite, the negative cost-column count, the controls suite, the constraints and registry suites, the served-lock check and the full suite. The plan's commands are recorded in their historical `rbuild` form; the compile verdict comes from the GitHub-hosted preflight and the PR's CI, and a filtered test is listed by exact name before it is run.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "`acceptance/programme/S19.toml` is the manifest of record: fifteen checks over the project row, the approved baseline, the charter asset, the delivery contract, the Phase-G review, the waivers, the PI cadence, the PI plan, the PI objectives, the lessons row, the four typed WSJF inputs, the demo credits, the product findings, the artefact standard and the rework resolution. It declares no closure checks because this project stays active.",
        "retrospective": "This contract is authored retrospectively for the tranche-8 rework. The build carried no contemporaneous contract in the snapshot, so the commitments are read from the slice plan and the record at the 2026-11-28 snapshot and are not presented as an agreement made before the build."
      },
      "created_at": "2026-11-29T21:40:57.173058+00:00",
      "id": "01a22941-06d6-7d24-bead-8ce9762d54c1",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S19 Eval Builder (retrospective, 2026-11-28)",
      "updated_at": "2026-11-29T21:41:00.239787+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval of contract `01a22941-06d6-7d24-bead-8ce9762d54c1` is recorded in the contract's approval field and in its linked `contract_approval` row. The contract row shows `requested_by` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, `approved_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, `approved_at` `2026-11-29T21:41:00.239787+00:00`, `status` `live` and `version` 2.

**Approval.** The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, so the record must carry the approver's own decision rather than an inference from silence. The project stays active, and this contract does not close it.

**Delegation reference.** `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`

The `contract_approval` record linked to this contract is `01a22941-0cdf-7f7f-b50b-edce237771fa` — “approval 01a22941-0cdf-7f7f-b50b-edce237771fa — approved” — of kind `contract_approval` with status `approved`. It was requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-29T21:41:00.239787+00:00`.

The live contract row `01a22941-06d6-7d24-bead-8ce9762d54c1` retains status `live` at version 2 under phase code `f` for project `01a1d039-0d31-77b6-80e2-1c7205d63f99`; the approval record above is reproduced from the governance record without alteration.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-29T21:41:00.239787+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22941-0cdf-7f7f-b50b-edce237771fa",
      "kind": "contract_approval",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "approved",
      "title": "approval 01a22941-0cdf-7f7f-b50b-edce237771fa \u2014 approved"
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
      "approval_id": "01a22941-0cdf-7f7f-b50b-edce237771fa",
      "approved_at": "2026-11-29T21:41:00.239787+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, so the record must carry the approver's own decision rather than an inference from silence. The project stays active, and this contract does not close it.",
        "commitments": "S19 delivers the eval builder as product rows: the ten tables of \u00a72.19 under forced row-level security; the `approval.eval_id` column and `uq_appr_eval_pending`; thirty-three actions across three scopes; seven events; four jobs; three built-in versioned prompts; and screens 15\u201320 declared for S12. It commits to one invocation path through S04's engine, one model call through S10, sign-offs as S06 approval rows, the answer key structurally unreachable, and cost derived from the inference ledger with no eval cost column.",
        "compliance": "Compliance is demonstrated by the manifest `acceptance/programme/S19.toml` and the plan's \u00a77 twelve-step gate: the ledger check for migration 0026, the index's own refusal test, the sign-off gate, the isolation and held-out suites, the slot suite, the negative cost-column count, the controls suite, the constraints and registry suites, the served-lock check and the full suite. The plan's commands are recorded in their historical `rbuild` form; the compile verdict comes from the GitHub-hosted preflight and the PR's CI, and a filtered test is listed by exact name before it is run.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "`acceptance/programme/S19.toml` is the manifest of record: fifteen checks over the project row, the approved baseline, the charter asset, the delivery contract, the Phase-G review, the waivers, the PI cadence, the PI plan, the PI objectives, the lessons row, the four typed WSJF inputs, the demo credits, the product findings, the artefact standard and the rework resolution. It declares no closure checks because this project stays active.",
        "retrospective": "This contract is authored retrospectively for the tranche-8 rework. The build carried no contemporaneous contract in the snapshot, so the commitments are read from the slice plan and the record at the 2026-11-28 snapshot and are not presented as an agreement made before the build."
      },
      "created_at": "2026-11-29T21:40:57.173058+00:00",
      "id": "01a22941-06d6-7d24-bead-8ce9762d54c1",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S19 Eval Builder (retrospective, 2026-11-28)",
      "updated_at": "2026-11-29T21:41:00.239787+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
