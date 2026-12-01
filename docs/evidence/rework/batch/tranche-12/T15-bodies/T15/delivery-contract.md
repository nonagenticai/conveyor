# Delivery Contract — Tool authoring and BYO

## Commitments

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
