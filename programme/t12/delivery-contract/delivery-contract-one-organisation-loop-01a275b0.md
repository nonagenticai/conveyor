---
document_id: "01a275b0-92b0-7356-8363-ba9d2eba3410"
version: 1
title: "Delivery Contract — One organisation loop"
project: "T12"
unit: "artefact:T12:delivery-contract:1322a08e45b8f9a2"
category: "delivery-contract"
published_at: "2026-12-14T17:59:18.965525+00:00"
---

# Delivery Contract — One organisation loop

## Commitments

This document is the governed delivery contract `artefact:T12:delivery-contract:1322a08e45b8f9a2` in category `delivery-contract`, recorded under unit `artefact:T12:delivery-contract:1322a08e45b8f9a2`. Its contract of record is `01a22d2a-0d0c-7a4c-b513-6bd7f9929335`, titled “Delivery Contract — T12 One organisation loop (retrospective, 2026-11-28)”, at version 2 with status `live` and phase code `f`, held for project `01a1d039-0d36-7de8-891c-4d3dcf110cf5`. The record attributes the request to `01a1e607-17d9-77d3-98d3-a43a87c4633d` and the approval to `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-30T15:54:26.184005+00:00`, with creation at `2026-11-30T15:54:20.075207+00:00` and last update at `2026-11-30T15:54:26.184005+00:00`.

| Record field | Value |
|---|---|
| Category | `delivery-contract` |
| Natural key | `artefact:T12:delivery-contract:1322a08e45b8f9a2` |
| Unit | `artefact:T12:delivery-contract:1322a08e45b8f9a2` |
| Contract id | `01a22d2a-0d0c-7a4c-b513-6bd7f9929335` |
| Contract title | Delivery Contract — T12 One organisation loop (retrospective, 2026-11-28) |
| Status | `live` |
| Version | 2 |
| Phase code | `f` |
| Project id | `01a1d039-0d36-7de8-891c-4d3dcf110cf5` |
| Requested by | `01a1e607-17d9-77d3-98d3-a43a87c4633d` |
| Approved by | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` |
| Approved at | `2026-11-30T15:54:26.184005+00:00` |
| Created at | `2026-11-30T15:54:20.075207+00:00` |
| Updated at | `2026-11-30T15:54:26.184005+00:00` |

**Commitments.** T12 delivers V2's acceptance as one traceable loop: one tenant drives request → PM → delivery jobs → coach interruption → kata → development project → deploy → operations incident → lesson through the registered actions, every transition lands one `audit_event`, spend is summed from `inference_call` at call grain with the pinned price version, and one benefit is baselined before its transition and measured after it with the operational area attributable. The harness adds no production surface.

**Retrospective basis.** This delivery contract is authored retrospectively for the tranche-13 rework. The build carried no contemporaneous contract, so the commitments are read from the inception pair, the evidence document, the record and the tree at the 2026-11-28 snapshot, and they are not presented as an earlier agreement.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22d2a-0d0c-7a4c-b513-6bd7f9929335",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: T12 delivers V2's acceptance as one traceable loop: one tenant drives request \u2192 PM \u2192 delivery jobs \u2192 coach interruption \u2192 kata \u2192 development project \u2192 deploy \u2192 operations incident \u2192 lesson through the registered actions, every transition lands one `audit_event`, spend is summed from `inference_call` at call grain with the pinned price version, and one benefit is baselined before its transition and measured after it with the operational area attributable. The harness adds no production surface.",
      "value": "T12 delivers V2's acceptance as one traceable loop: one tenant drives request \u2192 PM \u2192 delivery jobs \u2192 coach interruption \u2192 kata \u2192 development project \u2192 deploy \u2192 operations incident \u2192 lesson through the registered actions, every transition lands one `audit_event`, spend is summed from `inference_call` at call grain with the pinned price version, and one benefit is baselined before its transition and measured after it with the operational area attributable. The harness adds no production surface."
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
      "approval_id": "01a22d2a-1952-731e-b969-a600836701a6",
      "approved_at": "2026-11-30T15:54:26.184005+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Phase-G review records the level consistent for the record set at the 2026-11-28 snapshot, and the closure decision is taken by an approver other than the requester.",
        "commitments": "T12 delivers V2's acceptance as one traceable loop: one tenant drives request \u2192 PM \u2192 delivery jobs \u2192 coach interruption \u2192 kata \u2192 development project \u2192 deploy \u2192 operations incident \u2192 lesson through the registered actions, every transition lands one `audit_event`, spend is summed from `inference_call` at call grain with the pinned price version, and one benefit is baselined before its transition and measured after it with the operational area attributable. The harness adds no production surface.",
        "compliance": "Compliance is judged at the pinned 2026-11-28 snapshot against the record and the tree. The record carries T12 active with `meta.measured_status: built`, `meta.adm_phase: G`, `meta.plateau: capability`, expected outputs project-brief and evidence, and closure output closure-review. The tree carries `apps/server/tests/organisation_loop.rs` with its twelve scenarios, merged as PR #670 (`64f3d6e`). The design's rollout names `rbuild --gate`; rbuild was retired by the owner on 2026-11-20, so this contract records the repository's GitHub-hosted preflight as the compile verdict and claims no run of a retired command.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T12.toml \u2014 the gate's manifest for this project. Its `T12-project` pin reads closed, which matches the replay row this pack is verified against; its gate text is reconciled by this pack from the false 'NOT built' claim to the delivered-acceptance statement with the open items named.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-13 rework. The build carried no contemporaneous contract, so the commitments are read from the inception pair, the evidence document, the record and the tree at the 2026-11-28 snapshot, and they are not presented as an earlier agreement."
      },
      "created_at": "2026-11-30T15:54:20.075207+00:00",
      "id": "01a22d2a-0d0c-7a4c-b513-6bd7f9929335",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 T12 One organisation loop (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T15:54:26.184005+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

Compliance is recorded for contract `01a22d2a-0d0c-7a4c-b513-6bd7f9929335` (version 2, status `live`, phase code `f`). The contract's compliance field and its supporting acceptance, manifest and instrument statements are set out below exactly as the live record holds them for the project `01a1d039-0d36-7de8-891c-4d3dcf110cf5`.

**Compliance.** Compliance is judged at the pinned 2026-11-28 snapshot against the record and the tree. The record carries T12 active with `meta.measured_status: built`, `meta.adm_phase: G`, `meta.plateau: capability`, expected outputs project-brief and evidence, and closure output closure-review. The tree carries `apps/server/tests/organisation_loop.rs` with its twelve scenarios, merged as PR #670 (`64f3d6e`). The design's rollout names `rbuild --gate`; rbuild was retired by the owner on 2026-11-20, so this contract records the repository's GitHub-hosted preflight as the compile verdict and claims no run of a retired command.

**Acceptance snapshot.** 2026-11-28

**Manifest.** acceptance/programme/T12.toml — the gate's manifest for this project. Its `T12-project` pin reads closed, which matches the replay row this pack is verified against; its gate text is reconciled by this pack from the false 'NOT built' claim to the delivered-acceptance statement with the open items named.

The contract carries the category `delivery-contract` with natural key `artefact:T12:delivery-contract:1322a08e45b8f9a2`; the compliance evidence above is the clause-by-clause record named by the contract, and any limitation stated inside it is reproduced verbatim rather than upgraded.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22d2a-0d0c-7a4c-b513-6bd7f9929335",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is judged at the pinned 2026-11-28 snapshot against the record and the tree. The record carries T12 active with `meta.measured_status: built`, `meta.adm_phase: G`, `meta.plateau: capability`, expected outputs project-brief and evidence, and closure output closure-review. The tree carries `apps/server/tests/organisation_loop.rs` with its twelve scenarios, merged as PR #670 (`64f3d6e`). The design's rollout names `rbuild --gate`; rbuild was retired by the owner on 2026-11-20, so this contract records the repository's GitHub-hosted preflight as the compile verdict and claims no run of a retired command.",
      "value": "Compliance is judged at the pinned 2026-11-28 snapshot against the record and the tree. The record carries T12 active with `meta.measured_status: built`, `meta.adm_phase: G`, `meta.plateau: capability`, expected outputs project-brief and evidence, and closure output closure-review. The tree carries `apps/server/tests/organisation_loop.rs` with its twelve scenarios, merged as PR #670 (`64f3d6e`). The design's rollout names `rbuild --gate`; rbuild was retired by the owner on 2026-11-20, so this contract records the repository's GitHub-hosted preflight as the compile verdict and claims no run of a retired command."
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
      "approval_id": "01a22d2a-1952-731e-b969-a600836701a6",
      "approved_at": "2026-11-30T15:54:26.184005+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Phase-G review records the level consistent for the record set at the 2026-11-28 snapshot, and the closure decision is taken by an approver other than the requester.",
        "commitments": "T12 delivers V2's acceptance as one traceable loop: one tenant drives request \u2192 PM \u2192 delivery jobs \u2192 coach interruption \u2192 kata \u2192 development project \u2192 deploy \u2192 operations incident \u2192 lesson through the registered actions, every transition lands one `audit_event`, spend is summed from `inference_call` at call grain with the pinned price version, and one benefit is baselined before its transition and measured after it with the operational area attributable. The harness adds no production surface.",
        "compliance": "Compliance is judged at the pinned 2026-11-28 snapshot against the record and the tree. The record carries T12 active with `meta.measured_status: built`, `meta.adm_phase: G`, `meta.plateau: capability`, expected outputs project-brief and evidence, and closure output closure-review. The tree carries `apps/server/tests/organisation_loop.rs` with its twelve scenarios, merged as PR #670 (`64f3d6e`). The design's rollout names `rbuild --gate`; rbuild was retired by the owner on 2026-11-20, so this contract records the repository's GitHub-hosted preflight as the compile verdict and claims no run of a retired command.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T12.toml \u2014 the gate's manifest for this project. Its `T12-project` pin reads closed, which matches the replay row this pack is verified against; its gate text is reconciled by this pack from the false 'NOT built' claim to the delivered-acceptance statement with the open items named.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-13 rework. The build carried no contemporaneous contract, so the commitments are read from the inception pair, the evidence document, the record and the tree at the 2026-11-28 snapshot, and they are not presented as an earlier agreement."
      },
      "created_at": "2026-11-30T15:54:20.075207+00:00",
      "id": "01a22d2a-0d0c-7a4c-b513-6bd7f9929335",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 T12 One organisation loop (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T15:54:26.184005+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval of contract `01a22d2a-0d0c-7a4c-b513-6bd7f9929335` is recorded in the contract's approval field and in its linked `contract_approval` row. The contract row shows `requested_by` `01a1e607-17d9-77d3-98d3-a43a87c4633d`, `approved_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, `approved_at` `2026-11-30T15:54:26.184005+00:00`, `status` `live` and `version` 2.

**Approval.** The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Phase-G review records the level consistent for the record set at the 2026-11-28 snapshot, and the closure decision is taken by an approver other than the requester.

**Delegation reference.** `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`

The `contract_approval` record linked to this contract is `01a22d2a-1952-731e-b969-a600836701a6` — “approval 01a22d2a-1952-731e-b969-a600836701a6 — approved” — of kind `contract_approval` with status `approved`. It was requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-30T15:54:26.184005+00:00`.

The live contract row `01a22d2a-0d0c-7a4c-b513-6bd7f9929335` retains status `live` at version 2 under phase code `f` for project `01a1d039-0d36-7de8-891c-4d3dcf110cf5`; the approval record above is reproduced from the governance record without alteration.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-30T15:54:26.184005+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22d2a-1952-731e-b969-a600836701a6",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a22d2a-1952-731e-b969-a600836701a6 \u2014 approved"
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
      "approval_id": "01a22d2a-1952-731e-b969-a600836701a6",
      "approved_at": "2026-11-30T15:54:26.184005+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Phase-G review records the level consistent for the record set at the 2026-11-28 snapshot, and the closure decision is taken by an approver other than the requester.",
        "commitments": "T12 delivers V2's acceptance as one traceable loop: one tenant drives request \u2192 PM \u2192 delivery jobs \u2192 coach interruption \u2192 kata \u2192 development project \u2192 deploy \u2192 operations incident \u2192 lesson through the registered actions, every transition lands one `audit_event`, spend is summed from `inference_call` at call grain with the pinned price version, and one benefit is baselined before its transition and measured after it with the operational area attributable. The harness adds no production surface.",
        "compliance": "Compliance is judged at the pinned 2026-11-28 snapshot against the record and the tree. The record carries T12 active with `meta.measured_status: built`, `meta.adm_phase: G`, `meta.plateau: capability`, expected outputs project-brief and evidence, and closure output closure-review. The tree carries `apps/server/tests/organisation_loop.rs` with its twelve scenarios, merged as PR #670 (`64f3d6e`). The design's rollout names `rbuild --gate`; rbuild was retired by the owner on 2026-11-20, so this contract records the repository's GitHub-hosted preflight as the compile verdict and claims no run of a retired command.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T12.toml \u2014 the gate's manifest for this project. Its `T12-project` pin reads closed, which matches the replay row this pack is verified against; its gate text is reconciled by this pack from the false 'NOT built' claim to the delivered-acceptance statement with the open items named.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-13 rework. The build carried no contemporaneous contract, so the commitments are read from the inception pair, the evidence document, the record and the tree at the 2026-11-28 snapshot, and they are not presented as an earlier agreement."
      },
      "created_at": "2026-11-30T15:54:20.075207+00:00",
      "id": "01a22d2a-0d0c-7a4c-b513-6bd7f9929335",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 T12 One organisation loop (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T15:54:26.184005+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
