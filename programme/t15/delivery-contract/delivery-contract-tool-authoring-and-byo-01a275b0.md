---
document_id: "01a275b0-6ba5-75fe-a980-7611228f7c1b"
version: 1
title: "Delivery Contract — Tool authoring and BYO"
project: "T15"
unit: "artefact:T15:delivery-contract:b335485b138de221"
category: "delivery-contract"
published_at: "2026-12-14T17:59:07.217692+00:00"
---

# Delivery Contract — Tool authoring and BYO

## Commitments

This document is the governed delivery contract `artefact:T15:delivery-contract:b335485b138de221` in category `delivery-contract`, recorded under unit `artefact:T15:delivery-contract:b335485b138de221`. Its contract of record is `01a22c6f-3831-7ce4-999c-64173be64fc8`, titled “Delivery Contract — T15 Tool authoring and BYO (retrospective, 2026-11-28)”, at version 2 with status `live` and phase code `f`, held for project `01a1d039-0d37-7f20-9959-979c31daeb5e`. The record attributes the request to `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` and the approval to `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-30T12:30:21.699368+00:00`, with creation at `2026-11-30T12:30:15.90199+00:00` and last update at `2026-11-30T12:30:21.699368+00:00`.

| Record field | Value |
|---|---|
| Category | `delivery-contract` |
| Natural key | `artefact:T15:delivery-contract:b335485b138de221` |
| Unit | `artefact:T15:delivery-contract:b335485b138de221` |
| Contract id | `01a22c6f-3831-7ce4-999c-64173be64fc8` |
| Contract title | Delivery Contract — T15 Tool authoring and BYO (retrospective, 2026-11-28) |
| Status | `live` |
| Version | 2 |
| Phase code | `f` |
| Project id | `01a1d039-0d37-7f20-9959-979c31daeb5e` |
| Requested by | `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` |
| Approved by | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` |
| Approved at | `2026-11-30T12:30:21.699368+00:00` |
| Created at | `2026-11-30T12:30:15.90199+00:00` |
| Updated at | `2026-11-30T12:30:21.699368+00:00` |

**Commitments.** T15 delivers the tool authoring front door: import an OpenAPI document or a service scaffold into a draft, bind a remote MCP subset, validate and replay, publish behind the human-default approval gate, bind a job or tenant with the lower ceiling, audit every call as one tool_call, and promote through a kata or development request. No tenant code executes and no caller-supplied URL is called.

**Change control.** The unit makes exactly one change to an acceptance standard: the T15 manifest's T15-project pin moves from active to closed and its gate text is reconciled to the record and the published closure review. The change is raised and justified in docs/evidence/rework/tranche-12/readiness-gate.md, approved under the standing rule delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and recorded through this pack's Phase-G review. No other baseline, contract or manifest is changed; the WBS acceptance's change request is the ordinary execution change the factory opens, not a scope change.

**Retrospective basis.** This contract is retrospective: it records a project already delivered on main by PR #666 (merge a2ef9194eb2c). Its obligations are the authorships and reconciliations the record set owes, not new construction, and its completion is the green receipt on the manifest.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22c6f-3831-7ce4-999c-64173be64fc8",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: T15 delivers the tool authoring front door: import an OpenAPI document or a service scaffold into a draft, bind a remote MCP subset, validate and replay, publish behind the human-default approval gate, bind a job or tenant with the lower ceiling, audit every call as one tool_call, and promote through a kata or development request. No tenant code executes and no caller-supplied URL is called.",
      "value": "T15 delivers the tool authoring front door: import an OpenAPI document or a service scaffold into a draft, bind a remote MCP subset, validate and replay, publish behind the human-default approval gate, bind a job or tenant with the lower ceiling, audit every call as one tool_call, and promote through a kata or development request. No tenant code executes and no caller-supplied URL is called."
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
      "approval_id": "01a22c6f-43c9-7ecd-9001-8e55af6f8ed7",
      "approved_at": "2026-11-30T12:30:21.699368+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "Acceptance is read at the snapshot the receipt and the tranche-12 exit run against \u2014 taken after the tranche is authorised. The receipt is the instrument: verdict green means every check passed at that head, and a green from an older head proves nothing about this one. The authored set was prepared against the 2026-11-28 readiness snapshot (git_sha 16c4c7cd3), and this retrospective states the delivered acceptance rather than claiming a fresh run at that head.",
        "approval": "The contract is approved by the Board's architecture decision recorded through the Phase-G compliance review in this pack, under the standing delegation. The retrospective record restates the delivered contract; it does not ask the Board to approve a second time or to reopen the build.",
        "change_control": "The unit makes exactly one change to an acceptance standard: the T15 manifest's T15-project pin moves from active to closed and its gate text is reconciled to the record and the published closure review. The change is raised and justified in docs/evidence/rework/tranche-12/readiness-gate.md, approved under the standing rule delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and recorded through this pack's Phase-G review. No other baseline, contract or manifest is changed; the WBS acceptance's change request is the ordinary execution change the factory opens, not a scope change.",
        "commitments": "T15 delivers the tool authoring front door: import an OpenAPI document or a service scaffold into a draft, bind a remote MCP subset, validate and replay, publish behind the human-default approval gate, bind a job or tenant with the lower ceiling, audit every call as one tool_call, and promote through a kata or development request. No tenant code executes and no caller-supplied URL is called.",
        "compliance": "Compliance is judged at the receipt's snapshot \u2014 taken after the tranche is authorised \u2014 against the record, which marks the project closed and measured built, and against the gate's four criteria, proved by the merged suites crates/actions/tests/tool_authoring.rs and byo_tools.rs at PR #666 (merge a2ef9194eb2c, whose checks all concluded SUCCESS). Of the design's eight scenarios, seven are proved by named tests; the eighth (3.1 parse-or-refuse) is exercised by the 3.1 samples in tool_authoring.rs while its dedicated fixture was not created, and risk T15-R1 records that gap as open. The authored set was prepared against the 2026-11-28 readiness snapshot (git_sha 16c4c7cd3); the design's original commands named rbuild, retired by the owner on 2026-11-20, so this contract claims no run of a retired command.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "The acceptance manifest is acceptance/programme/T15.toml. It pins the project's closed status and carries the fifteen gate checks the receipt reads; the pin states the record, and the gate text states the delivered acceptance with the closure review.",
        "retrospective": "This contract is retrospective: it records a project already delivered on main by PR #666 (merge a2ef9194eb2c). Its obligations are the authorships and reconciliations the record set owes, not new construction, and its completion is the green receipt on the manifest."
      },
      "created_at": "2026-11-30T12:30:15.90199+00:00",
      "id": "01a22c6f-3831-7ce4-999c-64173be64fc8",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 T15 Tool authoring and BYO (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T12:30:21.699368+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

Compliance is recorded for contract `01a22c6f-3831-7ce4-999c-64173be64fc8` (version 2, status `live`, phase code `f`). The contract's compliance field and its supporting acceptance, manifest and instrument statements are set out below exactly as the live record holds them for the project `01a1d039-0d37-7f20-9959-979c31daeb5e`.

**Compliance.** Compliance is judged at the receipt's snapshot — taken after the tranche is authorised — against the record, which marks the project closed and measured built, and against the gate's four criteria, proved by the merged suites crates/actions/tests/tool_authoring.rs and byo_tools.rs at PR #666 (merge a2ef9194eb2c, whose checks all concluded SUCCESS). Of the design's eight scenarios, seven are proved by named tests; the eighth (3.1 parse-or-refuse) is exercised by the 3.1 samples in tool_authoring.rs while its dedicated fixture was not created, and risk T15-R1 records that gap as open. The authored set was prepared against the 2026-11-28 readiness snapshot (git_sha 16c4c7cd3); the design's original commands named rbuild, retired by the owner on 2026-11-20, so this contract claims no run of a retired command.

**Acceptance snapshot.** Acceptance is read at the snapshot the receipt and the tranche-12 exit run against — taken after the tranche is authorised. The receipt is the instrument: verdict green means every check passed at that head, and a green from an older head proves nothing about this one. The authored set was prepared against the 2026-11-28 readiness snapshot (git_sha 16c4c7cd3), and this retrospective states the delivered acceptance rather than claiming a fresh run at that head.

**Manifest.** The acceptance manifest is acceptance/programme/T15.toml. It pins the project's closed status and carries the fifteen gate checks the receipt reads; the pin states the record, and the gate text states the delivered acceptance with the closure review.

The contract carries the category `delivery-contract` with natural key `artefact:T15:delivery-contract:b335485b138de221`; the compliance evidence above is the clause-by-clause record named by the contract, and any limitation stated inside it is reproduced verbatim rather than upgraded.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22c6f-3831-7ce4-999c-64173be64fc8",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is judged at the receipt's snapshot \u2014 taken after the tranche is authorised \u2014 against the record, which marks the project closed and measured built, and against the gate's four criteria, proved by the merged suites crates/actions/tests/tool_authoring.rs and byo_tools.rs at PR #666 (merge a2ef9194eb2c, whose checks all concluded SUCCESS). Of the design's eight scenarios, seven are proved by named tests; the eighth (3.1 parse-or-refuse) is exercised by the 3.1 samples in tool_authoring.rs while its dedicated fixture was not created, and risk T15-R1 records that gap as open. The authored set was prepared against the 2026-11-28 readiness snapshot (git_sha 16c4c7cd3); the design's original commands named rbuild, retired by the owner on 2026-11-20, so this contract claims no run of a retired command.",
      "value": "Compliance is judged at the receipt's snapshot \u2014 taken after the tranche is authorised \u2014 against the record, which marks the project closed and measured built, and against the gate's four criteria, proved by the merged suites crates/actions/tests/tool_authoring.rs and byo_tools.rs at PR #666 (merge a2ef9194eb2c, whose checks all concluded SUCCESS). Of the design's eight scenarios, seven are proved by named tests; the eighth (3.1 parse-or-refuse) is exercised by the 3.1 samples in tool_authoring.rs while its dedicated fixture was not created, and risk T15-R1 records that gap as open. The authored set was prepared against the 2026-11-28 readiness snapshot (git_sha 16c4c7cd3); the design's original commands named rbuild, retired by the owner on 2026-11-20, so this contract claims no run of a retired command."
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
      "approval_id": "01a22c6f-43c9-7ecd-9001-8e55af6f8ed7",
      "approved_at": "2026-11-30T12:30:21.699368+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "Acceptance is read at the snapshot the receipt and the tranche-12 exit run against \u2014 taken after the tranche is authorised. The receipt is the instrument: verdict green means every check passed at that head, and a green from an older head proves nothing about this one. The authored set was prepared against the 2026-11-28 readiness snapshot (git_sha 16c4c7cd3), and this retrospective states the delivered acceptance rather than claiming a fresh run at that head.",
        "approval": "The contract is approved by the Board's architecture decision recorded through the Phase-G compliance review in this pack, under the standing delegation. The retrospective record restates the delivered contract; it does not ask the Board to approve a second time or to reopen the build.",
        "change_control": "The unit makes exactly one change to an acceptance standard: the T15 manifest's T15-project pin moves from active to closed and its gate text is reconciled to the record and the published closure review. The change is raised and justified in docs/evidence/rework/tranche-12/readiness-gate.md, approved under the standing rule delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and recorded through this pack's Phase-G review. No other baseline, contract or manifest is changed; the WBS acceptance's change request is the ordinary execution change the factory opens, not a scope change.",
        "commitments": "T15 delivers the tool authoring front door: import an OpenAPI document or a service scaffold into a draft, bind a remote MCP subset, validate and replay, publish behind the human-default approval gate, bind a job or tenant with the lower ceiling, audit every call as one tool_call, and promote through a kata or development request. No tenant code executes and no caller-supplied URL is called.",
        "compliance": "Compliance is judged at the receipt's snapshot \u2014 taken after the tranche is authorised \u2014 against the record, which marks the project closed and measured built, and against the gate's four criteria, proved by the merged suites crates/actions/tests/tool_authoring.rs and byo_tools.rs at PR #666 (merge a2ef9194eb2c, whose checks all concluded SUCCESS). Of the design's eight scenarios, seven are proved by named tests; the eighth (3.1 parse-or-refuse) is exercised by the 3.1 samples in tool_authoring.rs while its dedicated fixture was not created, and risk T15-R1 records that gap as open. The authored set was prepared against the 2026-11-28 readiness snapshot (git_sha 16c4c7cd3); the design's original commands named rbuild, retired by the owner on 2026-11-20, so this contract claims no run of a retired command.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "The acceptance manifest is acceptance/programme/T15.toml. It pins the project's closed status and carries the fifteen gate checks the receipt reads; the pin states the record, and the gate text states the delivered acceptance with the closure review.",
        "retrospective": "This contract is retrospective: it records a project already delivered on main by PR #666 (merge a2ef9194eb2c). Its obligations are the authorships and reconciliations the record set owes, not new construction, and its completion is the green receipt on the manifest."
      },
      "created_at": "2026-11-30T12:30:15.90199+00:00",
      "id": "01a22c6f-3831-7ce4-999c-64173be64fc8",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 T15 Tool authoring and BYO (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T12:30:21.699368+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval of contract `01a22c6f-3831-7ce4-999c-64173be64fc8` is recorded in the contract's approval field and in its linked `contract_approval` row. The contract row shows `requested_by` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, `approved_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, `approved_at` `2026-11-30T12:30:21.699368+00:00`, `status` `live` and `version` 2.

**Approval.** The contract is approved by the Board's architecture decision recorded through the Phase-G compliance review in this pack, under the standing delegation. The retrospective record restates the delivered contract; it does not ask the Board to approve a second time or to reopen the build.

**Delegation reference.** `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`

The `contract_approval` record linked to this contract is `01a22c6f-43c9-7ecd-9001-8e55af6f8ed7` — “approval 01a22c6f-43c9-7ecd-9001-8e55af6f8ed7 — approved” — of kind `contract_approval` with status `approved`. It was requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-30T12:30:21.699368+00:00`.

The live contract row `01a22c6f-3831-7ce4-999c-64173be64fc8` retains status `live` at version 2 under phase code `f` for project `01a1d039-0d37-7f20-9959-979c31daeb5e`; the approval record above is reproduced from the governance record without alteration.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-30T12:30:21.699368+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22c6f-43c9-7ecd-9001-8e55af6f8ed7",
      "kind": "contract_approval",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "approved",
      "title": "approval 01a22c6f-43c9-7ecd-9001-8e55af6f8ed7 \u2014 approved"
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
      "approval_id": "01a22c6f-43c9-7ecd-9001-8e55af6f8ed7",
      "approved_at": "2026-11-30T12:30:21.699368+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "Acceptance is read at the snapshot the receipt and the tranche-12 exit run against \u2014 taken after the tranche is authorised. The receipt is the instrument: verdict green means every check passed at that head, and a green from an older head proves nothing about this one. The authored set was prepared against the 2026-11-28 readiness snapshot (git_sha 16c4c7cd3), and this retrospective states the delivered acceptance rather than claiming a fresh run at that head.",
        "approval": "The contract is approved by the Board's architecture decision recorded through the Phase-G compliance review in this pack, under the standing delegation. The retrospective record restates the delivered contract; it does not ask the Board to approve a second time or to reopen the build.",
        "change_control": "The unit makes exactly one change to an acceptance standard: the T15 manifest's T15-project pin moves from active to closed and its gate text is reconciled to the record and the published closure review. The change is raised and justified in docs/evidence/rework/tranche-12/readiness-gate.md, approved under the standing rule delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, and recorded through this pack's Phase-G review. No other baseline, contract or manifest is changed; the WBS acceptance's change request is the ordinary execution change the factory opens, not a scope change.",
        "commitments": "T15 delivers the tool authoring front door: import an OpenAPI document or a service scaffold into a draft, bind a remote MCP subset, validate and replay, publish behind the human-default approval gate, bind a job or tenant with the lower ceiling, audit every call as one tool_call, and promote through a kata or development request. No tenant code executes and no caller-supplied URL is called.",
        "compliance": "Compliance is judged at the receipt's snapshot \u2014 taken after the tranche is authorised \u2014 against the record, which marks the project closed and measured built, and against the gate's four criteria, proved by the merged suites crates/actions/tests/tool_authoring.rs and byo_tools.rs at PR #666 (merge a2ef9194eb2c, whose checks all concluded SUCCESS). Of the design's eight scenarios, seven are proved by named tests; the eighth (3.1 parse-or-refuse) is exercised by the 3.1 samples in tool_authoring.rs while its dedicated fixture was not created, and risk T15-R1 records that gap as open. The authored set was prepared against the 2026-11-28 readiness snapshot (git_sha 16c4c7cd3); the design's original commands named rbuild, retired by the owner on 2026-11-20, so this contract claims no run of a retired command.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "The acceptance manifest is acceptance/programme/T15.toml. It pins the project's closed status and carries the fifteen gate checks the receipt reads; the pin states the record, and the gate text states the delivered acceptance with the closure review.",
        "retrospective": "This contract is retrospective: it records a project already delivered on main by PR #666 (merge a2ef9194eb2c). Its obligations are the authorships and reconciliations the record set owes, not new construction, and its completion is the green receipt on the manifest."
      },
      "created_at": "2026-11-30T12:30:15.90199+00:00",
      "id": "01a22c6f-3831-7ce4-999c-64173be64fc8",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 T15 Tool authoring and BYO (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T12:30:21.699368+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
